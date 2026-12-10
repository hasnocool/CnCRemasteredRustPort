use std::ffi::{c_char, c_void};
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub BlitCalls: i32,
    pub ClearCalls: i32,
}
impl GraphicBufferClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
    ) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).BlitCalls).write(0_i32);
        (&raw mut (*this).ClearCalls).write(0_i32);
        (*this).Width = w;
        (*this).Height = h;
        (*this).BlitCalls = 0;
        (*this).ClearCalls = 0;
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Blit(this: *mut Self, source: *mut GraphicBufferClass) {
        (*this).BlitCalls.postfix_inc();
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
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
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub SetCalls: i32,
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub ClearCalls: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsOn: u32,
    pub ID: u32,
    pub Next: *mut ControlClass,
    pub Prev: *mut ControlClass,
}
impl ControlClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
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
        (&raw mut (*this).IsOn).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = 0_u32;
        (*this).IsOn = 0_u32;
        (*this).ID = id;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
    }
pub unsafe fn Add_Tail(this: *mut Self, object: *mut ControlClass) -> *mut ControlClass {
        let mut ptr: *mut ControlClass = std::ptr::null_mut();
        let mut link: *mut ControlClass = std::ptr::null_mut();
        (*StubRecord_1_get_mut())
            .AddTailCalls
            .postfix_inc();
        (*StubRecord_1_get_mut()).LastAddTailThisId =
            ((*this).ID as i32);
        (*StubRecord_1_get_mut()).LastAddTailObjectId =
            ((*object).ID as i32);
        ptr = (object);
        'loop_: while !((*ptr).Next).is_null() {
            ptr = (*ptr).Next;
        }
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        link = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*StubRecord_1_get_mut())
            .InputCalls
            .postfix_inc();
        if ((*StubKeyIndex_13_get_mut())
            < (*StubKeyCount_12_get_mut()))
        {
            let mut key: i32 = (*StubKeys_11_get_mut())
                [(*StubKeyIndex_13_get_mut()) as usize];
            (*StubKeyIndex_13_get_mut()).postfix_inc();
            return key;
        }
        return 27;
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        let mut ptr: *mut ControlClass = this;
        (*StubRecord_1_get_mut())
            .FlagListRedrawCalls
            .postfix_inc();
        'loop_: while !(ptr).is_null() {
            (*ptr).IsToRepaint = 1_u32;
            ptr = (*ptr).Next;
        }
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = 1_u32;
        (*StubRecord_1_get_mut())
            .FlagRedrawCalls
            .postfix_inc();
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = 1_u32;
        (*StubRecord_1_get_mut())
            .TurnOnCalls
            .postfix_inc();
        (*StubRecord_1_get_mut()).LastTurnOnId =
            ((*this).ID as i32);
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = 0_u32;
        (*StubRecord_1_get_mut())
            .TurnOffCalls
            .postfix_inc();
        (*StubRecord_1_get_mut()).LastTurnOffId =
            ((*this).ID as i32);
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        (*StubRecord_1_get_mut())
            .DrawMeCalls
            .postfix_inc();
        (*StubRecord_1_get_mut()).LastDrawMeId =
            ((*this).ID as i32);
        (*StubRecord_1_get_mut()).LastDrawMeForced = forced;
        return 0;
    }
pub unsafe fn Get_Color_Scheme() -> i32 {
        return (*StubColorScheme_18_get_mut());
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = std::mem::zeroed();
                
                __v
            }
        }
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
    pub IsOn: u32,
    pub ID: u32,
    pub Next: *mut ControlClass,
    pub Prev: *mut ControlClass,
    pub TextID: i32,
    pub PrintFlags: u32,
    pub IsPressed: u32,
    pub String: *const c_char,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (unsafe { ControlClass::construct_1(this as *mut ControlClass, id, x, y, w, h, 0, 0) });
        (&raw mut (*this).TextID).write(0_i32);
        (&raw mut (*this).PrintFlags).write(0_u32);
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null());
        (*this).TextID = text;
        (*this).PrintFlags = (style as u32);
        (*this).IsPressed = 0_u32;
        (*this).String = (unsafe { Text_String_0(text) });
        (*StubRecord_1_get_mut())
            .ButtonCtorCalls
            .postfix_inc();
        (*StubRecord_1_get_mut()).LastButtonId = (id as i32);
        (*StubRecord_1_get_mut()).LastButtonText = text;
        (*StubRecord_1_get_mut()).LastButtonX = x;
        (*StubRecord_1_get_mut()).LastButtonY = y;
        (*StubRecord_1_get_mut()).LastButtonW = w;
        (*StubRecord_1_get_mut()).LastButtonH = h;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub FlagRedrawCalls: i32,
    pub RenderCalls: i32,
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameEnum,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ListClass {
    pub Items: [*mut c_void; 64],
    pub ItemCount: i32,
    pub FlagRedrawCalls: i32,
    pub RemoveCalls: i32,
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NodeNameType {
    pub Name: [c_char; 64],
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXClass {
    pub Active: i32,
}
impl Default for IPXClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MplayerStubRecord {
    pub SetLogicPageCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub CallBackCalls: i32,
    pub MainLoopCalls: i32,
    pub LoadTitleCalls: i32,
    pub DialogBoxCalls: i32,
    pub DrawCaptionCalls: i32,
    pub FancyTextIntCalls: i32,
    pub FancyTextStrCalls: i32,
    pub TextStringCalls: i32,
    pub SerialDialogCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub AddTailCalls: i32,
    pub FlagListRedrawCalls: i32,
    pub FlagRedrawCalls: i32,
    pub DrawMeCalls: i32,
    pub InputCalls: i32,
    pub KeyboardClearCalls: i32,
    pub PaletteSetCalls: i32,
    pub ButtonCtorCalls: i32,
    pub LastDialogX: i32,
    pub LastDialogY: i32,
    pub LastDialogW: i32,
    pub LastDialogH: i32,
    pub LastCaptionText: i32,
    pub LastCaptionX: i32,
    pub LastCaptionY: i32,
    pub LastCaptionW: i32,
    pub LastFancyTextId: i32,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyFlags: i32,
    pub LastTurnOnId: i32,
    pub LastTurnOffId: i32,
    pub LastDrawMeId: i32,
    pub LastDrawMeForced: i32,
    pub LastButtonId: i32,
    pub LastButtonText: i32,
    pub LastButtonX: i32,
    pub LastButtonY: i32,
    pub LastButtonW: i32,
    pub LastButtonH: i32,
    pub LastAddTailThisId: i32,
    pub LastAddTailObjectId: i32,
    pub LastTextStringId: i32,
    pub LastFancyText: [c_char; 64],
}
impl Default for MplayerStubRecord {
    fn default() -> Self {
        unsafe {
            MplayerStubRecord {
                SetLogicPageCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                CallBackCalls: 0_i32,
                MainLoopCalls: 0_i32,
                LoadTitleCalls: 0_i32,
                DialogBoxCalls: 0_i32,
                DrawCaptionCalls: 0_i32,
                FancyTextIntCalls: 0_i32,
                FancyTextStrCalls: 0_i32,
                TextStringCalls: 0_i32,
                SerialDialogCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                AddTailCalls: 0_i32,
                FlagListRedrawCalls: 0_i32,
                FlagRedrawCalls: 0_i32,
                DrawMeCalls: 0_i32,
                InputCalls: 0_i32,
                KeyboardClearCalls: 0_i32,
                PaletteSetCalls: 0_i32,
                ButtonCtorCalls: 0_i32,
                LastDialogX: 0_i32,
                LastDialogY: 0_i32,
                LastDialogW: 0_i32,
                LastDialogH: 0_i32,
                LastCaptionText: 0_i32,
                LastCaptionX: 0_i32,
                LastCaptionY: 0_i32,
                LastCaptionW: 0_i32,
                LastFancyTextId: 0_i32,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyFlags: 0_i32,
                LastTurnOnId: 0_i32,
                LastTurnOffId: 0_i32,
                LastDrawMeId: 0_i32,
                LastDrawMeForced: 0_i32,
                LastButtonId: 0_i32,
                LastButtonText: 0_i32,
                LastButtonX: 0_i32,
                LastButtonY: 0_i32,
                LastButtonW: 0_i32,
                LastButtonH: 0_i32,
                LastAddTailThisId: 0_i32,
                LastAddTailObjectId: 0_i32,
                LastTextStringId: 0_i32,
                LastFancyText: [(0 as c_char); 64],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRecord_1_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRecord_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRecord_1_SyncCell<T> {}
unsafe impl<T> Send for StubRecord_1_SyncCell<T> {}

unsafe fn __static_init_StubRecord_1() -> StubRecord_1_SyncCell<MplayerStubRecord> {
    StubRecord_1_SyncCell(unsafe {  <MplayerStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static StubRecord_1: std::sync::OnceLock<StubRecord_1_SyncCell<MplayerStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_1_get() -> &'static MplayerStubRecord {
    &StubRecord_1.get_or_init(|| unsafe { __static_init_StubRecord_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRecord_1_get_mut() -> &'static mut MplayerStubRecord {
    let cell = StubRecord_1.get_or_init(|| unsafe { __static_init_StubRecord_1() });
    &mut (*(cell as *const StubRecord_1_SyncCell<MplayerStubRecord> as *mut StubRecord_1_SyncCell<MplayerStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubKeys_11_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeys_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeys_11_SyncCell<T> {}
unsafe impl<T> Send for StubKeys_11_SyncCell<T> {}

unsafe fn __static_init_StubKeys_11() -> StubKeys_11_SyncCell<[i32; 64]> {
    StubKeys_11_SyncCell(unsafe {  [0_i32; 64] 
    })
}

/// The static, initialised exactly once.
pub static StubKeys_11: std::sync::OnceLock<StubKeys_11_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeys_11_get() -> &'static [i32; 64] {
    &StubKeys_11.get_or_init(|| unsafe { __static_init_StubKeys_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeys_11_get_mut() -> &'static mut [i32; 64] {
    let cell = StubKeys_11.get_or_init(|| unsafe { __static_init_StubKeys_11() });
    &mut (*(cell as *const StubKeys_11_SyncCell<[i32; 64]> as *mut StubKeys_11_SyncCell<[i32; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubKeyCount_12_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeyCount_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeyCount_12_SyncCell<T> {}
unsafe impl<T> Send for StubKeyCount_12_SyncCell<T> {}

unsafe fn __static_init_StubKeyCount_12() -> StubKeyCount_12_SyncCell<i32> {
    StubKeyCount_12_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubKeyCount_12: std::sync::OnceLock<StubKeyCount_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeyCount_12_get() -> &'static i32 {
    &StubKeyCount_12.get_or_init(|| unsafe { __static_init_StubKeyCount_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeyCount_12_get_mut() -> &'static mut i32 {
    let cell = StubKeyCount_12.get_or_init(|| unsafe { __static_init_StubKeyCount_12() });
    &mut (*(cell as *const StubKeyCount_12_SyncCell<i32> as *mut StubKeyCount_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubKeyIndex_13_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeyIndex_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeyIndex_13_SyncCell<T> {}
unsafe impl<T> Send for StubKeyIndex_13_SyncCell<T> {}

unsafe fn __static_init_StubKeyIndex_13() -> StubKeyIndex_13_SyncCell<i32> {
    StubKeyIndex_13_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubKeyIndex_13: std::sync::OnceLock<StubKeyIndex_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeyIndex_13_get() -> &'static i32 {
    &StubKeyIndex_13.get_or_init(|| unsafe { __static_init_StubKeyIndex_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeyIndex_13_get_mut() -> &'static mut i32 {
    let cell = StubKeyIndex_13.get_or_init(|| unsafe { __static_init_StubKeyIndex_13() });
    &mut (*(cell as *const StubKeyIndex_13_SyncCell<i32> as *mut StubKeyIndex_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMainLoopResults_14_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMainLoopResults_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMainLoopResults_14_SyncCell<T> {}
unsafe impl<T> Send for StubMainLoopResults_14_SyncCell<T> {}

unsafe fn __static_init_StubMainLoopResults_14() -> StubMainLoopResults_14_SyncCell<[i32; 16]> {
    StubMainLoopResults_14_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static StubMainLoopResults_14: std::sync::OnceLock<StubMainLoopResults_14_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResults_14_get() -> &'static [i32; 16] {
    &StubMainLoopResults_14.get_or_init(|| unsafe { __static_init_StubMainLoopResults_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResults_14_get_mut() -> &'static mut [i32; 16] {
    let cell = StubMainLoopResults_14.get_or_init(|| unsafe { __static_init_StubMainLoopResults_14() });
    &mut (*(cell as *const StubMainLoopResults_14_SyncCell<[i32; 16]> as *mut StubMainLoopResults_14_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMainLoopResultCount_15_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMainLoopResultCount_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMainLoopResultCount_15_SyncCell<T> {}
unsafe impl<T> Send for StubMainLoopResultCount_15_SyncCell<T> {}

unsafe fn __static_init_StubMainLoopResultCount_15() -> StubMainLoopResultCount_15_SyncCell<i32> {
    StubMainLoopResultCount_15_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubMainLoopResultCount_15: std::sync::OnceLock<StubMainLoopResultCount_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultCount_15_get() -> &'static i32 {
    &StubMainLoopResultCount_15.get_or_init(|| unsafe { __static_init_StubMainLoopResultCount_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultCount_15_get_mut() -> &'static mut i32 {
    let cell = StubMainLoopResultCount_15.get_or_init(|| unsafe { __static_init_StubMainLoopResultCount_15() });
    &mut (*(cell as *const StubMainLoopResultCount_15_SyncCell<i32> as *mut StubMainLoopResultCount_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMainLoopResultIndex_16_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMainLoopResultIndex_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMainLoopResultIndex_16_SyncCell<T> {}
unsafe impl<T> Send for StubMainLoopResultIndex_16_SyncCell<T> {}

unsafe fn __static_init_StubMainLoopResultIndex_16() -> StubMainLoopResultIndex_16_SyncCell<i32> {
    StubMainLoopResultIndex_16_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubMainLoopResultIndex_16: std::sync::OnceLock<StubMainLoopResultIndex_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultIndex_16_get() -> &'static i32 {
    &StubMainLoopResultIndex_16.get_or_init(|| unsafe { __static_init_StubMainLoopResultIndex_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultIndex_16_get_mut() -> &'static mut i32 {
    let cell = StubMainLoopResultIndex_16.get_or_init(|| unsafe { __static_init_StubMainLoopResultIndex_16() });
    &mut (*(cell as *const StubMainLoopResultIndex_16_SyncCell<i32> as *mut StubMainLoopResultIndex_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSerialResult_17_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSerialResult_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSerialResult_17_SyncCell<T> {}
unsafe impl<T> Send for StubSerialResult_17_SyncCell<T> {}

unsafe fn __static_init_StubSerialResult_17() -> StubSerialResult_17_SyncCell<i32> {
    StubSerialResult_17_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubSerialResult_17: std::sync::OnceLock<StubSerialResult_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSerialResult_17_get() -> &'static i32 {
    &StubSerialResult_17.get_or_init(|| unsafe { __static_init_StubSerialResult_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSerialResult_17_get_mut() -> &'static mut i32 {
    let cell = StubSerialResult_17.get_or_init(|| unsafe { __static_init_StubSerialResult_17() });
    &mut (*(cell as *const StubSerialResult_17_SyncCell<i32> as *mut StubSerialResult_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubColorScheme_18_SyncCell<T>(T);
impl<T> std::ops::Deref for StubColorScheme_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubColorScheme_18_SyncCell<T> {}
unsafe impl<T> Send for StubColorScheme_18_SyncCell<T> {}

unsafe fn __static_init_StubColorScheme_18() -> StubColorScheme_18_SyncCell<i32> {
    StubColorScheme_18_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static StubColorScheme_18: std::sync::OnceLock<StubColorScheme_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubColorScheme_18_get() -> &'static i32 {
    &StubColorScheme_18.get_or_init(|| unsafe { __static_init_StubColorScheme_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubColorScheme_18_get_mut() -> &'static mut i32 {
    let cell = StubColorScheme_18.get_or_init(|| unsafe { __static_init_StubColorScheme_18() });
    &mut (*(cell as *const StubColorScheme_18_SyncCell<i32> as *mut StubColorScheme_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_2_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_2_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_2() -> VisiblePage_2_SyncCell<GraphicBufferClass> {
    VisiblePage_2_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_2: std::sync::OnceLock<VisiblePage_2_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_2_get() -> &'static GraphicBufferClass {
    &VisiblePage_2.get_or_init(|| unsafe { __static_init_VisiblePage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_2_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_2.get_or_init(|| unsafe { __static_init_VisiblePage_2() });
    &mut (*(cell as *const VisiblePage_2_SyncCell<GraphicBufferClass> as *mut VisiblePage_2_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_3_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_3_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_3() -> SeenBuff_3_SyncCell<GraphicBufferClass> {
    SeenBuff_3_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_3: std::sync::OnceLock<SeenBuff_3_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get() -> &'static GraphicBufferClass {
    &SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() });
    &mut (*(cell as *const SeenBuff_3_SyncCell<GraphicBufferClass> as *mut SeenBuff_3_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_4_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_4_SyncCell<T> {}
unsafe impl<T> Send for HidPage_4_SyncCell<T> {}

unsafe fn __static_init_HidPage_4() -> HidPage_4_SyncCell<GraphicBufferClass> {
    HidPage_4_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_4: std::sync::OnceLock<HidPage_4_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_4_get() -> &'static GraphicBufferClass {
    &HidPage_4.get_or_init(|| unsafe { __static_init_HidPage_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_4_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_4.get_or_init(|| unsafe { __static_init_HidPage_4() });
    &mut (*(cell as *const HidPage_4_SyncCell<GraphicBufferClass> as *mut HidPage_4_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_5_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_5_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_5_SyncCell<T> {}

unsafe fn __static_init_CCPalette_5() -> CCPalette_5_SyncCell<PaletteClass> {
    CCPalette_5_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CCPalette_5: std::sync::OnceLock<CCPalette_5_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_5_get() -> &'static PaletteClass {
    &CCPalette_5.get_or_init(|| unsafe { __static_init_CCPalette_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_5_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_5.get_or_init(|| unsafe { __static_init_CCPalette_5() });
    &mut (*(cell as *const CCPalette_5_SyncCell<PaletteClass> as *mut CCPalette_5_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_6_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_6_SyncCell<T> {}

unsafe fn __static_init_Keyboard_6() -> Keyboard_6_SyncCell<*mut KeyboardClass> {
    Keyboard_6_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Keyboard_6: std::sync::OnceLock<Keyboard_6_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_6_get() -> &'static *mut KeyboardClass {
    &Keyboard_6.get_or_init(|| unsafe { __static_init_Keyboard_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_6_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_6.get_or_init(|| unsafe { __static_init_Keyboard_6() });
    &mut (*(cell as *const Keyboard_6_SyncCell<*mut KeyboardClass> as *mut Keyboard_6_SyncCell<*mut KeyboardClass>)).0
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
    Map_7_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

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
struct AllSurfaces_8_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_8_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_8_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_8() -> AllSurfaces_8_SyncCell<AllSurfacesClass> {
    AllSurfaces_8_SyncCell(unsafe { 
        {
            let mut __v: AllSurfacesClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_8: std::sync::OnceLock<AllSurfaces_8_SyncCell<AllSurfacesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_8_get() -> &'static AllSurfacesClass {
    &AllSurfaces_8.get_or_init(|| unsafe { __static_init_AllSurfaces_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_8_get_mut() -> &'static mut AllSurfacesClass {
    let cell = AllSurfaces_8.get_or_init(|| unsafe { __static_init_AllSurfaces_8() });
    &mut (*(cell as *const AllSurfaces_8_SyncCell<AllSurfacesClass> as *mut AllSurfaces_8_SyncCell<AllSurfacesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_9_SyncCell<T> {}
unsafe impl<T> Send for Session_9_SyncCell<T> {}

unsafe fn __static_init_Session_9() -> Session_9_SyncCell<SessionClass> {
    Session_9_SyncCell(unsafe { 
    {
        let mut __v: SessionClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_9: std::sync::OnceLock<Session_9_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_9_get() -> &'static SessionClass {
    &Session_9.get_or_init(|| unsafe { __static_init_Session_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_9_get_mut() -> &'static mut SessionClass {
    let cell = Session_9.get_or_init(|| unsafe { __static_init_Session_9() });
    &mut (*(cell as *const Session_9_SyncCell<SessionClass> as *mut Session_9_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_10_SyncCell<T> {}
unsafe impl<T> Send for Ipx_10_SyncCell<T> {}

unsafe fn __static_init_Ipx_10() -> Ipx_10_SyncCell<IPXClass> {
    Ipx_10_SyncCell(unsafe { 
    {
        let mut __v: IPXClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Ipx_10: std::sync::OnceLock<Ipx_10_SyncCell<IPXClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_10_get() -> &'static IPXClass {
    &Ipx_10.get_or_init(|| unsafe { __static_init_Ipx_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_10_get_mut() -> &'static mut IPXClass {
    let cell = Ipx_10.get_or_init(|| unsafe { __static_init_Ipx_10() });
    &mut (*(cell as *const Ipx_10_SyncCell<IPXClass> as *mut Ipx_10_SyncCell<IPXClass>)).0
}
pub unsafe fn stub_copy_19(
    mut dst: *mut c_char,
    mut src: *const c_char,
    mut size: u32,
) {
    let mut i: u32 = 0_u32;
    if ((size) == (0_u32)) {
        return;
    }
    i = 0_u32;
    'loop_: while (((i).wrapping_add(1_u32)) < (size)) {
        'for_body: {
            (*dst.offset((i) as isize)) = (if !(src).is_null() {
                ((*src.offset((i) as isize)) as i32)
            } else {
                0
            } as c_char);
            if (!(src).is_null()) && (((*src.offset((i) as isize)) as i32) == (0)) {
                return;
            }
        }
        i.postfix_inc();
    }
    (*dst.offset(((size).wrapping_sub(1_u32)) as isize)) = (0 as c_char);
}
pub unsafe fn Stub_Reset_20() {
    {
        let mut byte_0 = ((&raw mut (*StubRecord_1_get_mut())
            as *mut MplayerStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MplayerStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*StubRecord_1_get_mut())
            as *mut MplayerStubRecord) as *mut c_void)
    };
    (*StubKeyCount_12_get_mut()) = 0;
    (*StubKeyIndex_13_get_mut()) = 0;
    (*StubMainLoopResultCount_15_get_mut()) = 0;
    (*StubMainLoopResultIndex_16_get_mut()) = 0;
    (*StubSerialResult_17_get_mut()) = 0;
    (*StubColorScheme_18_get_mut()) = 3;
    (*VisiblePage_2_get_mut()).Width = 320;
    (*VisiblePage_2_get_mut()).Height = 200;
    (*AllSurfaces_8_get_mut()).SurfacesRestored = 0;
}
pub unsafe fn Stub_PushKey_21(mut key: i32) {
    if ((*StubKeyCount_12_get_mut()) < (64)) {
        (*StubKeys_11_get_mut())
            [(*StubKeyCount_12_get_mut()) as usize] = key;
        (*StubKeyCount_12_get_mut()).postfix_inc();
    }
}
pub unsafe fn Stub_ClearKeys_22() {
    (*StubKeyCount_12_get_mut()) = 0;
    (*StubKeyIndex_13_get_mut()) = 0;
}
pub unsafe fn Stub_SetMainLoopResults_23(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*StubMainLoopResultCount_15_get_mut()) =
        if ((count) < (16)) { count } else { 16 };
    (*StubMainLoopResultIndex_16_get_mut()) = 0;
    i = 0;
    'loop_: while ((i)
        < (*StubMainLoopResultCount_15_get_mut()))
    {
        'for_body: {
            (*StubMainLoopResults_14_get_mut())
                [(i) as usize] = (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn Stub_ListAdd_24(mut list: *mut ListClass, mut text: *const c_char) {
    if ((!(list).is_null()) && (((*list).ItemCount) < (64))) && (!(text).is_null()) {
        let mut len: u32 = 0_u32;
        let mut copy: *mut c_char = std::ptr::null_mut();
        'loop_: while ((*text.offset((len) as isize)) != 0) {
            len.postfix_inc();
        }
        copy = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((len).wrapping_add(1_u32)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (unsafe { cnc_strcpy(copy, text) });
        (*list).Items[((*list).ItemCount) as usize] = (copy as *mut c_void);
        (*list).ItemCount.postfix_inc();
    }
}
pub unsafe fn Stub_NewNodeName_26(mut name: *const c_char) -> *mut NodeNameType {
    let mut node: *mut NodeNameType = {
        let mut __p: *mut NodeNameType = Box::leak(Box::new(std::mem::zeroed()));
        
        __p
    };
    (unsafe {
        let _dst: *mut c_char = (*node).Name.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
        stub_copy_19(_dst, name, _size)
    });
    return node;
}

impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
        (*StubRecord_1_get_mut())
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
        (*StubRecord_1_get_mut())
            .KeyboardClearCalls
            .postfix_inc();
    }
}

impl MapClass {
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut forced: i32) {
        (*this).FlagRedrawCalls.postfix_inc();
    }
pub unsafe fn Render(this: *mut Self) {
        (*this).RenderCalls.postfix_inc();
    }
}

impl IPXClass {
    pub unsafe fn Is_IPX(this: *mut Self) -> i32 {
        return (*this).Active;
    }
}
impl ListClass {
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *mut c_void {
        if ((index) < (0)) || ((index) >= ((*this).ItemCount)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Remove_Item(this: *mut Self, mut item: *mut c_void) {
        let mut i: i32 = 0_i32;
        (*this).RemoveCalls.postfix_inc();
        i = 0;
        'loop_: while ((i) < ((*this).ItemCount)) {
            'for_body: {
                if (((*this).Items[(i) as usize]) == (item)) {
                    let mut j: i32 = 0_i32;
                    j = i;
                    'loop__2: while (((j) + (1)) < ((*this).ItemCount)) {
                        'for_body_2: {
                            (*this).Items[(j) as usize] = (*this).Items[((j) + (1)) as usize];
                        }
                        j.postfix_inc();
                    }
                    (*this).ItemCount.postfix_dec();
                    return;
                }
            }
            i.postfix_inc();
        }
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).FlagRedrawCalls.postfix_inc();
        (*StubRecord_1_get_mut())
            .FlagRedrawCalls
            .postfix_inc();
    }
}

pub unsafe fn Set_Logic_Page_27(page: *mut GraphicBufferClass) {
    (*StubRecord_1_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_28() {
    (*StubRecord_1_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_29() {
    (*StubRecord_1_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_30() {
    (*StubRecord_1_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Main_Loop_31() -> bool {
    (*StubRecord_1_get_mut())
        .MainLoopCalls
        .postfix_inc();
    if ((*StubMainLoopResultIndex_16_get_mut())
        < (*StubMainLoopResultCount_15_get_mut()))
    {
        let mut result: i32 =
            (*StubMainLoopResults_14_get_mut())
                [(*StubMainLoopResultIndex_16_get_mut())
                    as usize];
        (*StubMainLoopResultIndex_16_get_mut()).postfix_inc();
        return ((result) != (0));
    }
    return false;
}
pub unsafe fn Load_Title_Page_32(mut _a0: bool) {
    (*StubRecord_1_get_mut())
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_33(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*StubRecord_1_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastDialogX = x;
    (*StubRecord_1_get_mut()).LastDialogY = y;
    (*StubRecord_1_get_mut()).LastDialogW = w;
    (*StubRecord_1_get_mut()).LastDialogH = h;
}
pub unsafe fn Draw_Caption_34(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*StubRecord_1_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastCaptionText = text;
    (*StubRecord_1_get_mut()).LastCaptionX = x;
    (*StubRecord_1_get_mut()).LastCaptionY = y;
    (*StubRecord_1_get_mut()).LastCaptionW = w;
}
pub unsafe fn Fancy_Text_Print_35(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*StubRecord_1_get_mut())
        .FancyTextStrCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastFancyX = x;
    (*StubRecord_1_get_mut()).LastFancyY = y;
    (*StubRecord_1_get_mut()).LastFancyFlags = flags;
    (unsafe {
        let _dst: *mut c_char =
            (*StubRecord_1_get_mut())
                .LastFancyText
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
        stub_copy_19(_dst, text, _size)
    });
}
pub unsafe fn Fancy_Text_Print_36(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*StubRecord_1_get_mut())
        .FancyTextIntCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastFancyTextId = text;
    (*StubRecord_1_get_mut()).LastFancyX = x;
    (*StubRecord_1_get_mut()).LastFancyY = y;
    (*StubRecord_1_get_mut()).LastFancyFlags = flags;
    (*StubRecord_1_get_mut()).LastFancyText[(0) as usize] =
        (0 as c_char);
}
pub unsafe fn Text_String_0(mut text: i32) -> *const c_char {
    let mut len: u32 = 0_u32;
    let mut value: i32 = text;
    let mut digits: [c_char; 16] = [(0 as c_char); 16];
    let mut dlen: u32 = 0_u32;
    (*StubRecord_1_get_mut())
        .TextStringCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastTextStringId = text;
    if ((value) < (0)) {
        (*buffer_37_get_mut())[(len.postfix_inc()) as usize] =
            ('-' as c_char);
        value = -value;
    }
    if ((value) == (0)) {
        digits[(dlen.postfix_inc()) as usize] = ('0' as c_char);
    }
    'loop_: while ((value) > (0)) {
        digits[(dlen.postfix_inc()) as usize] =
            (((('0' as c_char) as i32) + ((value) % (10))) as c_char);
        value /= 10;
    }
    (*buffer_37_get_mut())[(len.postfix_inc()) as usize] =
        ('T' as c_char);
    (*buffer_37_get_mut())[(len.postfix_inc()) as usize] =
        ('X' as c_char);
    (*buffer_37_get_mut())[(len.postfix_inc()) as usize] =
        ('T' as c_char);
    'loop_: while ((dlen) > (0_u32)) {
        dlen.postfix_dec();
        (*buffer_37_get_mut())[(len.postfix_inc()) as usize] =
            digits[(dlen) as usize];
    }
    (*buffer_37_get_mut())[(len) as usize] =
        (0 as c_char);
    return ((*buffer_37_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_37_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_37_SyncCell<T> {}
unsafe impl<T> Send for buffer_37_SyncCell<T> {}

unsafe fn __static_init_buffer_37() -> buffer_37_SyncCell<[c_char; 64]> {
    buffer_37_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static buffer_37: std::sync::OnceLock<buffer_37_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_37_get() -> &'static [c_char; 64] {
    &buffer_37.get_or_init(|| unsafe { __static_init_buffer_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_37_get_mut() -> &'static mut [c_char; 64] {
    let cell = buffer_37.get_or_init(|| unsafe { __static_init_buffer_37() });
    &mut (*(cell as *const buffer_37_SyncCell<[c_char; 64]> as *mut buffer_37_SyncCell<[c_char; 64]>)).0
}
pub unsafe fn Select_Serial_Dialog_38() -> GameEnum {
    (*StubRecord_1_get_mut())
        .SerialDialogCalls
        .postfix_inc();
    return ((*StubSerialResult_17_get_mut()) as GameEnum);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    pub Items: [*mut NodeNameType; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_NodeNameType_ptr_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut NodeNameType {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_NodeNameType_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ItemCount: 0_i32,
            }
        }
    }
}
pub unsafe fn Select_MPlayer_Game_39() -> GameEnum {
    let mut d_dialog_w: i32 = ((190) * (2));
    let mut d_dialog_h: i32 = ((78) * (2));
    let mut d_dialog_y: i32 = ((90) * (2));
    let mut d_dialog_x: i32 = ((((320) * (2)) - (d_dialog_w)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_txt6_h: i32 = ((7) * (2));
    let mut d_margin: i32 = ((7) * (2));
    let mut d_modemserial_w: i32 = ((80) * (2));
    let mut d_modemserial_h: i32 = ((9) * (2));
    let mut d_modemserial_x: i32 = ((d_dialog_cx) - ((d_modemserial_w) / (2)));
    let mut d_modemserial_y: i32 = ((((d_dialog_y) + (d_margin)) + (d_txt6_h)) + (d_margin));
    let mut d_skirmish_w: i32 = ((80) * (2));
    let mut d_skirmish_h: i32 = ((9) * (2));
    let mut d_skirmish_x: i32 = ((d_dialog_cx) - ((d_skirmish_w) / (2)));
    let mut d_skirmish_y: i32 = (((d_modemserial_y) + (d_modemserial_h)) + ((2) * (2)));
    let mut d_ipx_w: i32 = ((80) * (2));
    let mut d_ipx_h: i32 = ((9) * (2));
    let mut d_ipx_x: i32 = ((d_dialog_cx) - ((d_ipx_w) / (2)));
    let mut d_ipx_y: i32 = (((d_skirmish_y) + (d_skirmish_h)) + ((2) * (2)));
    let mut d_cancel_w: i32 = ((60) * (2));
    let mut d_cancel_h: i32 = ((9) * (2));
    let mut d_cancel_x: i32 = ((d_dialog_cx) - ((d_cancel_w) / (2)));
    let mut d_cancel_y: i32 = (((d_ipx_y) + (d_ipx_h)) + (d_margin));
    let mut seen_buff_save: GraphicBufferClass = std::mem::zeroed();
    GraphicBufferClass::construct_1(&raw mut seen_buff_save, 
            (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*VisiblePage_2_get_mut()),
                )
            }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*VisiblePage_2_get_mut()),
                )
            }),
            std::ptr::null_mut()
        );
    let mut num_of_buttons: i32 = ((anon_40_NUM_OF_BUTTONS as i32)
        - (if ((unsafe {
            IPXClass::Is_IPX(&raw mut (*Ipx_10_get_mut()))
        }) != 0)
        {
            0
        } else {
            1
        }));
    let mut input: i32 = 0_i32;
    let mut process: bool = false;
    let mut display: RedrawType = 0_u32;
    let mut retval: GameEnum = 0_u32;
    let mut selection: i32 = 0_i32;
    let mut pressed: bool = false;
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 4] = [std::ptr::null_mut(); 4];
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut modemserialbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut modemserialbtn, 
            (anon_40_BUTTON_MODEMSERIAL as u32),
            187,
            (((256) | (6)) | (16)),
            d_modemserial_x,
            d_modemserial_y,
            d_modemserial_w,
            d_modemserial_h
        );
    let mut skirmishbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut skirmishbtn, 
            (anon_40_BUTTON_SKIRMISH as u32),
            482,
            (((256) | (6)) | (16)),
            d_skirmish_x,
            d_skirmish_y,
            d_skirmish_w,
            d_skirmish_h
        );
    let mut ipxbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut ipxbtn, 
            (anon_40_BUTTON_IPX as u32),
            188,
            (((256) | (6)) | (16)),
            d_ipx_x,
            d_ipx_y,
            d_ipx_w,
            d_ipx_h
        );
    if !((unsafe {
        IPXClass::Is_IPX(&raw mut (*Ipx_10_get_mut()))
    }) != 0)
    {
        d_cancel_y = d_ipx_y;
        d_dialog_h -= d_cancel_h;
    }
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancelbtn, 
            (anon_40_BUTTON_CANCEL as u32),
            19,
            (((256) | (6)) | (16)),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h
        );
    (unsafe {
        Set_Logic_Page_27(&mut (*SeenBuff_3_get_mut()))
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*VisiblePage_2_get_mut()),
            &mut seen_buff_save,
        )
    });
    commands = (&raw mut modemserialbtn as *mut ControlClass);
    (unsafe { ControlClass::Add_Tail((&raw mut skirmishbtn as *mut ControlClass), &mut (*commands)) });
    if ((unsafe {
        IPXClass::Is_IPX(&raw mut (*Ipx_10_get_mut()))
    }) != 0)
    {
        (unsafe { ControlClass::Add_Tail((&raw mut ipxbtn as *mut ControlClass), &mut (*commands)) });
    }
    (unsafe { ControlClass::Add_Tail((&raw mut cancelbtn as *mut ControlClass), &mut (*commands)) });
    curbutton = 0;
    buttons[(0) as usize] = (&mut modemserialbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut skirmishbtn as *mut TextButtonClass);
    if ((unsafe {
        IPXClass::Is_IPX(&raw mut (*Ipx_10_get_mut()))
    }) != 0)
    {
        buttons[(2) as usize] = (&mut ipxbtn as *mut TextButtonClass);
        buttons[(3) as usize] = (&mut cancelbtn as *mut TextButtonClass);
    } else {
        buttons[(2) as usize] = (&mut cancelbtn as *mut TextButtonClass);
    }
    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_6_get_mut())),
        )
    });
    (unsafe {
        Fancy_Text_Print_36(
            0,
            0,
            0,
            (unsafe { ControlClass::Get_Color_Scheme() }),
            0,
            ((256) | ((6) | (16))),
        )
    });
    display = RedrawType_REDRAW_ALL;
    process = true;
    pressed = false;
    'loop_: while process {
        if ((*AllSurfaces_8_get_mut()).SurfacesRestored != 0) {
            (*AllSurfaces_8_get_mut()).SurfacesRestored = 0;
            (unsafe {
                GraphicBufferClass::Blit(
                    &raw mut seen_buff_save,
                    &mut (*VisiblePage_2_get_mut()),
                )
            });
            display = RedrawType_REDRAW_ALL;
        }
        (unsafe { Call_Back_30() });
        if (display != 0) {
            (unsafe { Hide_Mouse_28() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe { Load_Title_Page_32(true) });
                (unsafe {
                    PaletteClass::Set(
                        &raw mut (*CCPalette_5_get_mut()),
                    )
                });
                (unsafe { Dialog_Box_33(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_34(186, d_dialog_x, d_dialog_y, d_dialog_w) });
            }
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { ControlClass::Flag_List_To_Redraw(&raw mut (*commands)) });
            }
            (unsafe { Show_Mouse_29() });
            display = RedrawType_REDRAW_NONE;
        }
        input = (unsafe { ControlClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_40_BUTTON_MODEMSERIAL as i32) | (32768)) => {
                    selection = (anon_40_BUTTON_MODEMSERIAL as i32);
                    pressed = true;
                    break 'switch;
                }
                __v if __v == ((anon_40_BUTTON_SKIRMISH as i32) | (32768)) => {
                    selection = (anon_40_BUTTON_SKIRMISH as i32);
                    pressed = true;
                    break 'switch;
                }
                __v if __v == ((anon_40_BUTTON_IPX as i32) | (32768)) => {
                    selection = (anon_40_BUTTON_IPX as i32);
                    pressed = true;
                    break 'switch;
                }
                __v if __v == (27) || __v == ((anon_40_BUTTON_CANCEL as i32) | (32768)) => {
                    selection = (anon_40_BUTTON_CANCEL as i32);
                    pressed = true;
                    break 'switch;
                }
                __v if __v == 38 => {
                    (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass))
                    });
                    curbutton.postfix_dec();
                    if ((curbutton) < (0)) {
                        curbutton = ((num_of_buttons) - (1));
                    }
                    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass))
                    });
                    break 'switch;
                }
                __v if __v == 40 => {
                    (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass))
                    });
                    curbutton.postfix_inc();
                    if ((curbutton) > ((num_of_buttons) - (1))) {
                        curbutton = 0;
                    }
                    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass))
                    });
                    break 'switch;
                }
                __v if __v == 13 => {
                    selection = ((curbutton) + (anon_40_BUTTON_MODEMSERIAL as i32));
                    pressed = true;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if pressed {
            (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
            (unsafe { ControlClass::Flag_To_Redraw((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
            curbutton = ((selection) - (anon_40_BUTTON_MODEMSERIAL as i32));
            if ((selection) == (anon_40_BUTTON_CANCEL as i32))
                && (!((unsafe {
                    IPXClass::Is_IPX(
                        &raw mut (*Ipx_10_get_mut()),
                    )
                }) != 0))
            {
                curbutton.postfix_dec();
            }
            (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
            (*buttons[(curbutton) as usize]).IsPressed = (true as u32);
            (unsafe {
                ControlClass::Draw_Me((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass), (true as i32))
            });
            'switch: {
                match { selection } {
                    __v if __v == ((anon_40_BUTTON_MODEMSERIAL) as i32) => {
                        retval = (unsafe { Select_Serial_Dialog_38() });
                        if ((retval as i32) != (GameEnum_GAME_NORMAL as i32)) {
                            process = false;
                        } else {
                            (*buttons[(curbutton) as usize]).IsPressed = (false as u32);
                            display = RedrawType_REDRAW_ALL;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_40_BUTTON_SKIRMISH) as i32) => {
                        (*Session_9_get_mut()).Type =
                            GameEnum_GAME_SKIRMISH;
                        break 'switch;
                    }
                    __v if __v == ((anon_40_BUTTON_IPX) as i32) => {
                        retval = GameEnum_GAME_IPX;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_40_BUTTON_CANCEL) as i32) => {
                        retval = GameEnum_GAME_NORMAL;
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
            pressed = false;
        }
    }
    return (retval);
}
pub type anon_40 = u32;
pub const anon_40_BUTTON_MODEMSERIAL: anon_40 = 100;
pub const anon_40_BUTTON_SKIRMISH: anon_40 = 101;
pub const anon_40_BUTTON_IPX: anon_40 = 102;
pub const anon_40_BUTTON_CANCEL: anon_40 = 103;
pub const anon_40_NUM_OF_BUTTONS: anon_40 = 4;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
pub unsafe fn Clear_Listbox_41(mut list: *mut ListClass) {
    let mut item: *mut c_char = std::ptr::null_mut();
    'loop_: while ((unsafe { ListClass::Count(&raw mut (*list)) }) != 0) {
        item = ((unsafe { ListClass::Get_Item(&raw mut (*list), 0) }) as *mut c_char);
        (unsafe { ListClass::Remove_Item(&raw mut (*list), (item as *mut c_void)) });
        {
            let mut __p = item;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };
    }
    (unsafe { ListClass::Flag_To_Redraw(&raw mut (*list)) });
}
pub unsafe fn Clear_Vector_42(mut vector: *mut DynamicVectorClass_NodeNameType_ptr_) {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i)
        < (unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw mut (*vector)) }))
    {
        'for_body: {
            {
                let mut __p = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index(&raw mut (*vector), i)
                }));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        i.postfix_inc();
    }
    (unsafe { DynamicVectorClass_NodeNameType_ptr_::Clear(&raw mut (*vector)) });
}
pub unsafe fn Computer_Message_43() {}
pub unsafe fn Surrender_Dialog_44(mut text: i32) -> i32 {
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut okbtn, 
            (anon_46_BUTTON_OK as u32),
            23,
            (((256) | (6)) | (16)),
            (anon_45_D_OK_X as i32),
            (anon_45_D_OK_Y as i32),
            (anon_45_D_OK_W as i32),
            (anon_45_D_OK_H as i32)
        );
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancelbtn, 
            (anon_46_BUTTON_CANCEL as u32),
            19,
            (((256) | (6)) | (16)),
            (anon_45_D_CANCEL_X as i32),
            (anon_45_D_CANCEL_Y as i32),
            (anon_45_D_CANCEL_W as i32),
            (anon_45_D_CANCEL_H as i32)
        );
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 2] = [std::ptr::null_mut(); 2];
    curbutton = 0;
    (unsafe {
        Set_Logic_Page_27(&mut (*SeenBuff_3_get_mut()))
    });
    commands = (&raw mut okbtn as *mut ControlClass);
    (unsafe { ControlClass::Add_Tail((&raw mut cancelbtn as *mut ControlClass), &mut (*commands)) });
    buttons[(0) as usize] = (&mut okbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut cancelbtn as *mut TextButtonClass);
    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
    let mut retcode: i32 = 0;
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if (((*Session_9_get_mut()).Type as i32)
            != (GameEnum_GAME_SKIRMISH as i32))
        {
            if (unsafe { Main_Loop_31() }) {
                retcode = 0;
                process = false;
            }
        }
        if display {
            display = false;
            (unsafe { Hide_Mouse_28() });
            (unsafe {
                Dialog_Box_33(
                    (anon_45_D_DIALOG_X as i32),
                    (anon_45_D_DIALOG_Y as i32),
                    (anon_45_D_DIALOG_W as i32),
                    (anon_45_D_DIALOG_H as i32),
                )
            });
            (unsafe {
                Draw_Caption_34(
                    0,
                    (anon_45_D_DIALOG_X as i32),
                    (anon_45_D_DIALOG_Y as i32),
                    (anon_45_D_DIALOG_W as i32),
                )
            });
            (unsafe {
                Fancy_Text_Print_35(
                    (unsafe { Text_String_0(text) }),
                    (anon_45_D_DIALOG_CX as i32),
                    ((anon_45_D_DIALOG_Y as i32) + (anon_45_D_TOPMARGIN as i32)),
                    (unsafe { ControlClass::Get_Color_Scheme() }),
                    0,
                    ((256) | ((6) | (16))),
                )
            });
            (unsafe { ControlClass::Flag_List_To_Redraw(&raw mut (*commands)) });
            (unsafe { Show_Mouse_29() });
        }
        let mut input: i32 = (unsafe { ControlClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_46_BUTTON_OK as i32) | (32768)) => {
                    retcode = 1;
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_46_BUTTON_CANCEL as i32) | (32768)) => {
                    retcode = 0;
                    process = false;
                    break 'switch;
                }
                __v if __v == (13) => {
                    if ((curbutton) == (0)) {
                        retcode = 1;
                    } else {
                        retcode = 0;
                    }
                    process = false;
                    break 'switch;
                }
                __v if __v == (27) => {
                    retcode = 0;
                    process = false;
                    break 'switch;
                }
                __v if __v == (39) => {
                    (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    curbutton.postfix_inc();
                    if ((curbutton) > (1)) {
                        curbutton = 0;
                    }
                    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    break 'switch;
                }
                __v if __v == (37) => {
                    (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    curbutton.postfix_dec();
                    if ((curbutton) < (0)) {
                        curbutton = 1;
                    }
                    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HidPage_4_get_mut()),
        )
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*Map_7_get_mut()),
            (true as i32),
        )
    });
    (unsafe { MapClass::Render(&raw mut (*Map_7_get_mut())) });
    return (retcode);
}
pub type anon_45 = u32;
pub const anon_45_D_DIALOG_W: anon_45 = 480;
pub const anon_45_D_DIALOG_H: anon_45 = 126;
pub const anon_45_D_DIALOG_X: anon_45 = 80;
pub const anon_45_D_DIALOG_Y: anon_45 = 137;
pub const anon_45_D_DIALOG_CX: anon_45 = 320;
pub const anon_45_D_TXT6_H: anon_45 = 14;
pub const anon_45_D_MARGIN: anon_45 = 10;
pub const anon_45_D_TOPMARGIN: anon_45 = 40;
pub const anon_45_D_OK_W: anon_45 = 90;
pub const anon_45_D_OK_H: anon_45 = 18;
pub const anon_45_D_OK_X: anon_45 = 220;
pub const anon_45_D_OK_Y: anon_45 = 225;
pub const anon_45_D_CANCEL_W: anon_45 = 90;
pub const anon_45_D_CANCEL_H: anon_45 = 18;
pub const anon_45_D_CANCEL_X: anon_45 = 330;
pub const anon_45_D_CANCEL_Y: anon_45 = 225;
pub type anon_46 = u32;
pub const anon_46_BUTTON_OK: anon_46 = 100;
pub const anon_46_BUTTON_CANCEL: anon_46 = 101;
pub unsafe fn Abort_Dialog_47() -> i32 {
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut yesbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut yesbtn, 
            (anon_49_BUTTON_YES as u32),
            13,
            (((256) | (6)) | (16)),
            (anon_48_D_YES_X as i32),
            (anon_48_D_YES_Y as i32),
            (anon_48_D_YES_W as i32),
            (anon_48_D_YES_H as i32)
        );
    let mut nobtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut nobtn, 
            (anon_49_BUTTON_NO as u32),
            14,
            (((256) | (6)) | (16)),
            (anon_48_D_NO_X as i32),
            (anon_48_D_NO_Y as i32),
            (anon_48_D_NO_W as i32),
            (anon_48_D_NO_H as i32)
        );
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 2] = [std::ptr::null_mut(); 2];
    curbutton = 0;
    (unsafe {
        Set_Logic_Page_27(&mut (*SeenBuff_3_get_mut()))
    });
    commands = (&raw mut yesbtn as *mut ControlClass);
    (unsafe { ControlClass::Add_Tail((&raw mut nobtn as *mut ControlClass), &mut (*commands)) });
    buttons[(0) as usize] = (&mut yesbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut nobtn as *mut TextButtonClass);
    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
    let mut retcode: i32 = 0;
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if (((*Session_9_get_mut()).Type as i32)
            != (GameEnum_GAME_SKIRMISH as i32))
        {
            if (unsafe { Main_Loop_31() }) {
                retcode = 0;
                process = false;
            }
        }
        if display {
            display = false;
            (unsafe { Hide_Mouse_28() });
            (unsafe {
                Dialog_Box_33(
                    (anon_48_D_DIALOG_X as i32),
                    (anon_48_D_DIALOG_Y as i32),
                    (anon_48_D_DIALOG_W as i32),
                    (anon_48_D_DIALOG_H as i32),
                )
            });
            (unsafe {
                Draw_Caption_34(
                    0,
                    (anon_48_D_DIALOG_X as i32),
                    (anon_48_D_DIALOG_Y as i32),
                    (anon_48_D_DIALOG_W as i32),
                )
            });
            (unsafe {
                Fancy_Text_Print_35(
                    (unsafe { Text_String_0(159) }),
                    (anon_48_D_DIALOG_CX as i32),
                    ((anon_48_D_DIALOG_Y as i32) + (anon_48_D_TOPMARGIN as i32)),
                    (unsafe { ControlClass::Get_Color_Scheme() }),
                    0,
                    ((256) | ((6) | (16))),
                )
            });
            (unsafe { ControlClass::Flag_List_To_Redraw(&raw mut (*commands)) });
            (unsafe { Show_Mouse_29() });
        }
        let mut input: i32 = (unsafe { ControlClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_49_BUTTON_YES as i32) | (32768)) => {
                    retcode = 1;
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_NO as i32) | (32768)) => {
                    retcode = 0;
                    process = false;
                    break 'switch;
                }
                __v if __v == (13) => {
                    if ((curbutton) == (0)) {
                        retcode = 1;
                    } else {
                        retcode = 0;
                    }
                    process = false;
                    break 'switch;
                }
                __v if __v == (27) => {
                    retcode = 0;
                    process = false;
                    break 'switch;
                }
                __v if __v == (39) => {
                    (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    curbutton.postfix_inc();
                    if ((curbutton) > (1)) {
                        curbutton = 0;
                    }
                    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    break 'switch;
                }
                __v if __v == (37) => {
                    (unsafe { ControlClass::Turn_Off((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    curbutton.postfix_dec();
                    if ((curbutton) < (0)) {
                        curbutton = 1;
                    }
                    (unsafe { ControlClass::Turn_On((&raw mut (*buttons[(curbutton) as usize]) as *mut ControlClass)) });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*HidPage_4_get_mut()),
        )
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*Map_7_get_mut()),
            (true as i32),
        )
    });
    (unsafe { MapClass::Render(&raw mut (*Map_7_get_mut())) });
    return (retcode);
}
pub type anon_48 = u32;
pub const anon_48_D_DIALOG_W: anon_48 = 340;
pub const anon_48_D_DIALOG_H: anon_48 = 126;
pub const anon_48_D_DIALOG_X: anon_48 = 150;
pub const anon_48_D_DIALOG_Y: anon_48 = 137;
pub const anon_48_D_DIALOG_CX: anon_48 = 320;
pub const anon_48_D_TXT6_H: anon_48 = 14;
pub const anon_48_D_MARGIN: anon_48 = 10;
pub const anon_48_D_TOPMARGIN: anon_48 = 40;
pub const anon_48_D_YES_W: anon_48 = 90;
pub const anon_48_D_YES_H: anon_48 = 18;
pub const anon_48_D_YES_X: anon_48 = 220;
pub const anon_48_D_YES_Y: anon_48 = 225;
pub const anon_48_D_NO_W: anon_48 = 90;
pub const anon_48_D_NO_H: anon_48 = 18;
pub const anon_48_D_NO_X: anon_48 = 330;
pub const anon_48_D_NO_Y: anon_48 = 225;
pub type anon_49 = u32;
pub const anon_49_BUTTON_YES: anon_49 = 100;
pub const anon_49_BUTTON_NO: anon_49 = 101;
pub unsafe fn __cpp2rust_init_globals() {
    *StubRecord_1_get();
    *StubKeys_11_get();
    *StubKeyCount_12_get();
    *StubKeyIndex_13_get();
    *StubMainLoopResults_14_get();
    *StubMainLoopResultCount_15_get();
    *StubMainLoopResultIndex_16_get();
    *StubSerialResult_17_get();
    *StubColorScheme_18_get();
    *VisiblePage_2_get();
    *SeenBuff_3_get();
    *HidPage_4_get();
    *CCPalette_5_get();
    *Keyboard_6_get();
    *Map_7_get();
    *AllSurfaces_8_get();
    *Session_9_get();
    *Ipx_10_get();
}
