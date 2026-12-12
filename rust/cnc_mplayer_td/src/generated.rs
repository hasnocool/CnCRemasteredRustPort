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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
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
        if ((*StubKeyIndex_14_get_mut())
            < (*StubKeyCount_13_get_mut()))
        {
            let mut key: i32 = (*StubKeys_12_get_mut())
                [(*StubKeyIndex_14_get_mut()) as usize];
            (*StubKeyIndex_14_get_mut()).postfix_inc();
            return key;
        }
        return 4123;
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
        return (*StubColorScheme_19_get_mut());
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
pub struct DynamicVectorClass_char_ptr_ {
    pub Items: [*mut c_char; 64],
    pub ItemCount: i32,
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_int_ {
    pub Items: [i32; 64],
    pub ItemCount: i32,
}
impl Default for DynamicVectorClass_int_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_int_ = std::mem::zeroed();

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
    pub SetScenarioNameCalls: i32,
    pub LastScenarioNum: i32,
    pub AddMessageCalls: i32,
    pub LastMessageColor: i32,
    pub LastMessageFlags: i32,
    pub LastMessageDuration: i32,
    pub LastMessageText: [c_char; 160],
    pub IRandomCalls: i32,
    pub SimIRandomCalls: i32,
    pub FileReadCalls: i32,
    pub FileAvailableCalls: i32,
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
                SetScenarioNameCalls: 0_i32,
                LastScenarioNum: 0_i32,
                AddMessageCalls: 0_i32,
                LastMessageColor: 0_i32,
                LastMessageFlags: 0_i32,
                LastMessageDuration: 0_i32,
                LastMessageText: [(0 as c_char); 160],
                IRandomCalls: 0_i32,
                SimIRandomCalls: 0_i32,
                FileReadCalls: 0_i32,
                FileAvailableCalls: 0_i32,
                LastFancyText: [(0 as c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
    pub Pos: i32,
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub unsafe fn operator_post_inc_20(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsHuman: u32,
    pub IsDefeated: u32,
    pub RemapColor: i32,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MessagesClass {}
impl Default for MessagesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessagesClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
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
struct StubKeys_12_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeys_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeys_12_SyncCell<T> {}
unsafe impl<T> Send for StubKeys_12_SyncCell<T> {}

unsafe fn __static_init_StubKeys_12() -> StubKeys_12_SyncCell<[i32; 64]> {
    StubKeys_12_SyncCell(unsafe {  [0_i32; 64]
    })
}

/// The static, initialised exactly once.
pub static StubKeys_12: std::sync::OnceLock<StubKeys_12_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeys_12_get() -> &'static [i32; 64] {
    &StubKeys_12.get_or_init(|| unsafe { __static_init_StubKeys_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeys_12_get_mut() -> &'static mut [i32; 64] {
    let cell = StubKeys_12.get_or_init(|| unsafe { __static_init_StubKeys_12() });
    &mut (*(cell as *const StubKeys_12_SyncCell<[i32; 64]> as *mut StubKeys_12_SyncCell<[i32; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubKeyCount_13_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeyCount_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeyCount_13_SyncCell<T> {}
unsafe impl<T> Send for StubKeyCount_13_SyncCell<T> {}

unsafe fn __static_init_StubKeyCount_13() -> StubKeyCount_13_SyncCell<i32> {
    StubKeyCount_13_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubKeyCount_13: std::sync::OnceLock<StubKeyCount_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeyCount_13_get() -> &'static i32 {
    &StubKeyCount_13.get_or_init(|| unsafe { __static_init_StubKeyCount_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeyCount_13_get_mut() -> &'static mut i32 {
    let cell = StubKeyCount_13.get_or_init(|| unsafe { __static_init_StubKeyCount_13() });
    &mut (*(cell as *const StubKeyCount_13_SyncCell<i32> as *mut StubKeyCount_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubKeyIndex_14_SyncCell<T>(T);
impl<T> std::ops::Deref for StubKeyIndex_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubKeyIndex_14_SyncCell<T> {}
unsafe impl<T> Send for StubKeyIndex_14_SyncCell<T> {}

unsafe fn __static_init_StubKeyIndex_14() -> StubKeyIndex_14_SyncCell<i32> {
    StubKeyIndex_14_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubKeyIndex_14: std::sync::OnceLock<StubKeyIndex_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubKeyIndex_14_get() -> &'static i32 {
    &StubKeyIndex_14.get_or_init(|| unsafe { __static_init_StubKeyIndex_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubKeyIndex_14_get_mut() -> &'static mut i32 {
    let cell = StubKeyIndex_14.get_or_init(|| unsafe { __static_init_StubKeyIndex_14() });
    &mut (*(cell as *const StubKeyIndex_14_SyncCell<i32> as *mut StubKeyIndex_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMainLoopResults_15_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMainLoopResults_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMainLoopResults_15_SyncCell<T> {}
unsafe impl<T> Send for StubMainLoopResults_15_SyncCell<T> {}

unsafe fn __static_init_StubMainLoopResults_15() -> StubMainLoopResults_15_SyncCell<[i32; 16]> {
    StubMainLoopResults_15_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static StubMainLoopResults_15: std::sync::OnceLock<StubMainLoopResults_15_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResults_15_get() -> &'static [i32; 16] {
    &StubMainLoopResults_15.get_or_init(|| unsafe { __static_init_StubMainLoopResults_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResults_15_get_mut() -> &'static mut [i32; 16] {
    let cell = StubMainLoopResults_15.get_or_init(|| unsafe { __static_init_StubMainLoopResults_15() });
    &mut (*(cell as *const StubMainLoopResults_15_SyncCell<[i32; 16]> as *mut StubMainLoopResults_15_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMainLoopResultCount_16_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMainLoopResultCount_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMainLoopResultCount_16_SyncCell<T> {}
unsafe impl<T> Send for StubMainLoopResultCount_16_SyncCell<T> {}

unsafe fn __static_init_StubMainLoopResultCount_16() -> StubMainLoopResultCount_16_SyncCell<i32> {
    StubMainLoopResultCount_16_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubMainLoopResultCount_16: std::sync::OnceLock<StubMainLoopResultCount_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultCount_16_get() -> &'static i32 {
    &StubMainLoopResultCount_16.get_or_init(|| unsafe { __static_init_StubMainLoopResultCount_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultCount_16_get_mut() -> &'static mut i32 {
    let cell = StubMainLoopResultCount_16.get_or_init(|| unsafe { __static_init_StubMainLoopResultCount_16() });
    &mut (*(cell as *const StubMainLoopResultCount_16_SyncCell<i32> as *mut StubMainLoopResultCount_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMainLoopResultIndex_17_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMainLoopResultIndex_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMainLoopResultIndex_17_SyncCell<T> {}
unsafe impl<T> Send for StubMainLoopResultIndex_17_SyncCell<T> {}

unsafe fn __static_init_StubMainLoopResultIndex_17() -> StubMainLoopResultIndex_17_SyncCell<i32> {
    StubMainLoopResultIndex_17_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubMainLoopResultIndex_17: std::sync::OnceLock<StubMainLoopResultIndex_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultIndex_17_get() -> &'static i32 {
    &StubMainLoopResultIndex_17.get_or_init(|| unsafe { __static_init_StubMainLoopResultIndex_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMainLoopResultIndex_17_get_mut() -> &'static mut i32 {
    let cell = StubMainLoopResultIndex_17.get_or_init(|| unsafe { __static_init_StubMainLoopResultIndex_17() });
    &mut (*(cell as *const StubMainLoopResultIndex_17_SyncCell<i32> as *mut StubMainLoopResultIndex_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSerialResult_18_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSerialResult_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSerialResult_18_SyncCell<T> {}
unsafe impl<T> Send for StubSerialResult_18_SyncCell<T> {}

unsafe fn __static_init_StubSerialResult_18() -> StubSerialResult_18_SyncCell<i32> {
    StubSerialResult_18_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubSerialResult_18: std::sync::OnceLock<StubSerialResult_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSerialResult_18_get() -> &'static i32 {
    &StubSerialResult_18.get_or_init(|| unsafe { __static_init_StubSerialResult_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSerialResult_18_get_mut() -> &'static mut i32 {
    let cell = StubSerialResult_18.get_or_init(|| unsafe { __static_init_StubSerialResult_18() });
    &mut (*(cell as *const StubSerialResult_18_SyncCell<i32> as *mut StubSerialResult_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubColorScheme_19_SyncCell<T>(T);
impl<T> std::ops::Deref for StubColorScheme_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubColorScheme_19_SyncCell<T> {}
unsafe impl<T> Send for StubColorScheme_19_SyncCell<T> {}

unsafe fn __static_init_StubColorScheme_19() -> StubColorScheme_19_SyncCell<i32> {
    StubColorScheme_19_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static StubColorScheme_19: std::sync::OnceLock<StubColorScheme_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubColorScheme_19_get() -> &'static i32 {
    &StubColorScheme_19.get_or_init(|| unsafe { __static_init_StubColorScheme_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubColorScheme_19_get_mut() -> &'static mut i32 {
    let cell = StubColorScheme_19.get_or_init(|| unsafe { __static_init_StubColorScheme_19() });
    &mut (*(cell as *const StubColorScheme_19_SyncCell<i32> as *mut StubColorScheme_19_SyncCell<i32>)).0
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
struct SeenBuff_4_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_4_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_4_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_4() -> SeenBuff_4_SyncCell<GraphicBufferClass> {
    SeenBuff_4_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_4: std::sync::OnceLock<SeenBuff_4_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_4_get() -> &'static GraphicBufferClass {
    &SeenBuff_4.get_or_init(|| unsafe { __static_init_SeenBuff_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_4_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_4.get_or_init(|| unsafe { __static_init_SeenBuff_4() });
    &mut (*(cell as *const SeenBuff_4_SyncCell<GraphicBufferClass> as *mut SeenBuff_4_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_5_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_5_SyncCell<T> {}
unsafe impl<T> Send for HidPage_5_SyncCell<T> {}

unsafe fn __static_init_HidPage_5() -> HidPage_5_SyncCell<GraphicBufferClass> {
    HidPage_5_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_5: std::sync::OnceLock<HidPage_5_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_5_get() -> &'static GraphicBufferClass {
    &HidPage_5.get_or_init(|| unsafe { __static_init_HidPage_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_5_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_5.get_or_init(|| unsafe { __static_init_HidPage_5() });
    &mut (*(cell as *const HidPage_5_SyncCell<GraphicBufferClass> as *mut HidPage_5_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_6_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_6_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_6_SyncCell<T> {}

unsafe fn __static_init_CCPalette_6() -> CCPalette_6_SyncCell<PaletteClass> {
    CCPalette_6_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CCPalette_6: std::sync::OnceLock<CCPalette_6_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_6_get() -> &'static PaletteClass {
    &CCPalette_6.get_or_init(|| unsafe { __static_init_CCPalette_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_6_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_6.get_or_init(|| unsafe { __static_init_CCPalette_6() });
    &mut (*(cell as *const CCPalette_6_SyncCell<PaletteClass> as *mut CCPalette_6_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_7_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_7_SyncCell<T> {}

unsafe fn __static_init_Keyboard_7() -> Keyboard_7_SyncCell<*mut KeyboardClass> {
    Keyboard_7_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Keyboard_7: std::sync::OnceLock<Keyboard_7_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_7_get() -> &'static *mut KeyboardClass {
    &Keyboard_7.get_or_init(|| unsafe { __static_init_Keyboard_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_7_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_7.get_or_init(|| unsafe { __static_init_Keyboard_7() });
    &mut (*(cell as *const Keyboard_7_SyncCell<*mut KeyboardClass> as *mut Keyboard_7_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_8_SyncCell<T> {}
unsafe impl<T> Send for Map_8_SyncCell<T> {}

unsafe fn __static_init_Map_8() -> Map_8_SyncCell<MapClass> {
    Map_8_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_8: std::sync::OnceLock<Map_8_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_8_get() -> &'static MapClass {
    &Map_8.get_or_init(|| unsafe { __static_init_Map_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_8_get_mut() -> &'static mut MapClass {
    let cell = Map_8.get_or_init(|| unsafe { __static_init_Map_8() });
    &mut (*(cell as *const Map_8_SyncCell<MapClass> as *mut Map_8_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_9_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_9_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_9_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_9() -> AllSurfaces_9_SyncCell<AllSurfacesClass> {
    AllSurfaces_9_SyncCell(unsafe {
        {
            let mut __v: AllSurfacesClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_9: std::sync::OnceLock<AllSurfaces_9_SyncCell<AllSurfacesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_9_get() -> &'static AllSurfacesClass {
    &AllSurfaces_9.get_or_init(|| unsafe { __static_init_AllSurfaces_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_9_get_mut() -> &'static mut AllSurfacesClass {
    let cell = AllSurfaces_9.get_or_init(|| unsafe { __static_init_AllSurfaces_9() });
    &mut (*(cell as *const AllSurfaces_9_SyncCell<AllSurfacesClass> as *mut AllSurfaces_9_SyncCell<AllSurfacesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_10_SyncCell<T> {}
unsafe impl<T> Send for Session_10_SyncCell<T> {}

unsafe fn __static_init_Session_10() -> Session_10_SyncCell<SessionClass> {
    Session_10_SyncCell(unsafe {
        {
            let mut __v: SessionClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Session_10: std::sync::OnceLock<Session_10_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_10_get() -> &'static SessionClass {
    &Session_10.get_or_init(|| unsafe { __static_init_Session_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_10_get_mut() -> &'static mut SessionClass {
    let cell = Session_10.get_or_init(|| unsafe { __static_init_Session_10() });
    &mut (*(cell as *const Session_10_SyncCell<SessionClass> as *mut Session_10_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_11_SyncCell<T> {}
unsafe impl<T> Send for Ipx_11_SyncCell<T> {}

unsafe fn __static_init_Ipx_11() -> Ipx_11_SyncCell<IPXClass> {
    Ipx_11_SyncCell(unsafe {
    {
        let mut __v: IPXClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Ipx_11: std::sync::OnceLock<Ipx_11_SyncCell<IPXClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_11_get() -> &'static IPXClass {
    &Ipx_11.get_or_init(|| unsafe { __static_init_Ipx_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_11_get_mut() -> &'static mut IPXClass {
    let cell = Ipx_11.get_or_init(|| unsafe { __static_init_Ipx_11() });
    &mut (*(cell as *const Ipx_11_SyncCell<IPXClass> as *mut Ipx_11_SyncCell<IPXClass>)).0
}
pub unsafe fn stub_copy_31(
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubHouses_32_SyncCell<T>(T);
impl<T> std::ops::Deref for StubHouses_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubHouses_32_SyncCell<T> {}
unsafe impl<T> Send for StubHouses_32_SyncCell<T> {}

unsafe fn __static_init_StubHouses_32() -> StubHouses_32_SyncCell<[HouseClass; 10]> {
    StubHouses_32_SyncCell(unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static StubHouses_32: std::sync::OnceLock<StubHouses_32_SyncCell<[HouseClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubHouses_32_get() -> &'static [HouseClass; 10] {
    &StubHouses_32.get_or_init(|| unsafe { __static_init_StubHouses_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubHouses_32_get_mut() -> &'static mut [HouseClass; 10] {
    let cell = StubHouses_32.get_or_init(|| unsafe { __static_init_StubHouses_32() });
    &mut (*(cell as *const StubHouses_32_SyncCell<[HouseClass; 10]> as *mut StubHouses_32_SyncCell<[HouseClass; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRandomState_33_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRandomState_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRandomState_33_SyncCell<T> {}
unsafe impl<T> Send for StubRandomState_33_SyncCell<T> {}

unsafe fn __static_init_StubRandomState_33() -> StubRandomState_33_SyncCell<u32> {
    StubRandomState_33_SyncCell(unsafe {  12345_u32
    })
}

/// The static, initialised exactly once.
pub static StubRandomState_33: std::sync::OnceLock<StubRandomState_33_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRandomState_33_get() -> &'static u32 {
    &StubRandomState_33.get_or_init(|| unsafe { __static_init_StubRandomState_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRandomState_33_get_mut() -> &'static mut u32 {
    let cell = StubRandomState_33.get_or_init(|| unsafe { __static_init_StubRandomState_33() });
    &mut (*(cell as *const StubRandomState_33_SyncCell<u32> as *mut StubRandomState_33_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSimRandomState_34_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSimRandomState_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSimRandomState_34_SyncCell<T> {}
unsafe impl<T> Send for StubSimRandomState_34_SyncCell<T> {}

unsafe fn __static_init_StubSimRandomState_34() -> StubSimRandomState_34_SyncCell<u32> {
    StubSimRandomState_34_SyncCell(unsafe {  12345_u32
    })
}

/// The static, initialised exactly once.
pub static StubSimRandomState_34: std::sync::OnceLock<StubSimRandomState_34_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSimRandomState_34_get() -> &'static u32 {
    &StubSimRandomState_34.get_or_init(|| unsafe { __static_init_StubSimRandomState_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSimRandomState_34_get_mut() -> &'static mut u32 {
    let cell = StubSimRandomState_34.get_or_init(|| unsafe { __static_init_StubSimRandomState_34() });
    &mut (*(cell as *const StubSimRandomState_34_SyncCell<u32> as *mut StubSimRandomState_34_SyncCell<u32>)).0
}
pub unsafe fn Stub_Reset_35() {
    {
        let mut byte_0 = ((&raw mut (*StubRecord_1_get_mut())
            as *mut MplayerStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MplayerStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*StubRecord_1_get_mut())
            as *mut MplayerStubRecord) as *mut c_void)
    };
    (*StubKeyCount_13_get_mut()) = 0;
    (*StubKeyIndex_14_get_mut()) = 0;
    (*StubMainLoopResultCount_16_get_mut()) = 0;
    (*StubMainLoopResultIndex_17_get_mut()) = 0;
    (*StubSerialResult_18_get_mut()) = 0;
    (*StubColorScheme_19_get_mut()) = 3;
    (*VisiblePage_2_get_mut()).Width = 320;
    (*VisiblePage_2_get_mut()).Height = 200;
    (*AllSurfaces_9_get_mut()).SurfacesRestored = 0;
    {
        let mut hi: i32 = 0_i32;
        hi = 0;
        'loop_: while ((hi) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (*StubHouses_32_get_mut())[(hi) as usize]
                    .IsHuman = 0_u32;
                (*StubHouses_32_get_mut())[(hi) as usize]
                    .IsDefeated = 0_u32;
                (*StubHouses_32_get_mut())[(hi) as usize]
                    .RemapColor = 0;
            }
            hi.postfix_inc();
        }
    }
    (*MPlayerMax_22_get_mut()) = 6;
    (*LastMessage_24_get_mut())[(0) as usize] =
        (0 as c_char);
    (*MPlayerScenarios_26_get_mut()).ItemCount = 0;
    (*MPlayerFilenum_27_get_mut()).ItemCount = 0;
    (*StubRandomState_33_get_mut()) = 12345_u32;
    (*StubSimRandomState_34_get_mut()) = 12345_u32;
    (*HiddenPage_3_get_mut()).Width = 320;
    (*HiddenPage_3_get_mut()).Height = 200;
    (*HiddenPage_3_get_mut()).ClearCalls = 0;
    (*HiddenPage_3_get_mut()).BlitCalls = 0;
}
pub unsafe fn Stub_PushKey_36(mut key: i32) {
    if ((*StubKeyCount_13_get_mut()) < (64)) {
        (*StubKeys_12_get_mut())
            [(*StubKeyCount_13_get_mut()) as usize] = key;
        (*StubKeyCount_13_get_mut()).postfix_inc();
    }
}
pub unsafe fn Stub_ClearKeys_37() {
    (*StubKeyCount_13_get_mut()) = 0;
    (*StubKeyIndex_14_get_mut()) = 0;
}
pub unsafe fn Stub_SetMainLoopResults_38(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*StubMainLoopResultCount_16_get_mut()) =
        if ((count) < (16)) { count } else { 16 };
    (*StubMainLoopResultIndex_17_get_mut()) = 0;
    i = 0;
    'loop_: while ((i)
        < (*StubMainLoopResultCount_16_get_mut()))
    {
        'for_body: {
            (*StubMainLoopResults_15_get_mut())
                [(i) as usize] = (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn Stub_ListAdd_39(mut list: *mut ListClass, mut text: *const c_char) {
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
pub unsafe fn Stub_NewNodeName_41(mut name: *const c_char) -> *mut NodeNameType {
    let mut node: *mut NodeNameType = {
        let __p: *mut NodeNameType = Box::leak(Box::new(std::mem::zeroed()));

        __p
    };
    (unsafe {
        let _dst: *mut c_char = (*node).Name.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
        stub_copy_31(_dst, name, _size)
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

pub unsafe fn Set_Logic_Page_42(page: *mut GraphicBufferClass) {
    (*StubRecord_1_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_43() {
    (*StubRecord_1_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_44() {
    (*StubRecord_1_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_45() {
    (*StubRecord_1_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Main_Loop_46() -> bool {
    (*StubRecord_1_get_mut())
        .MainLoopCalls
        .postfix_inc();
    if ((*StubMainLoopResultIndex_17_get_mut())
        < (*StubMainLoopResultCount_16_get_mut()))
    {
        let mut result: i32 =
            (*StubMainLoopResults_15_get_mut())
                [(*StubMainLoopResultIndex_17_get_mut())
                    as usize];
        (*StubMainLoopResultIndex_17_get_mut()).postfix_inc();
        return ((result) != (0));
    }
    return false;
}
pub unsafe fn Load_Title_Page_47(mut _a0: bool) {
    (*StubRecord_1_get_mut())
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_48(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*StubRecord_1_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastDialogX = x;
    (*StubRecord_1_get_mut()).LastDialogY = y;
    (*StubRecord_1_get_mut()).LastDialogW = w;
    (*StubRecord_1_get_mut()).LastDialogH = h;
}
pub unsafe fn Draw_Caption_49(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*StubRecord_1_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastCaptionText = text;
    (*StubRecord_1_get_mut()).LastCaptionX = x;
    (*StubRecord_1_get_mut()).LastCaptionY = y;
    (*StubRecord_1_get_mut()).LastCaptionW = w;
}
pub unsafe fn Fancy_Text_Print_50(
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
        stub_copy_31(_dst, text, _size)
    });
}
pub unsafe fn Fancy_Text_Print_51(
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
        (*buffer_52_get_mut())[(len.postfix_inc()) as usize] =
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
    (*buffer_52_get_mut())[(len.postfix_inc()) as usize] =
        ('T' as c_char);
    (*buffer_52_get_mut())[(len.postfix_inc()) as usize] =
        ('X' as c_char);
    (*buffer_52_get_mut())[(len.postfix_inc()) as usize] =
        ('T' as c_char);
    'loop_: while ((dlen) > (0_u32)) {
        dlen.postfix_dec();
        (*buffer_52_get_mut())[(len.postfix_inc()) as usize] =
            digits[(dlen) as usize];
    }
    (*buffer_52_get_mut())[(len) as usize] =
        (0 as c_char);
    return ((*buffer_52_get_mut()).as_mut_ptr()).cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buffer_52_SyncCell<T>(T);
impl<T> std::ops::Deref for buffer_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buffer_52_SyncCell<T> {}
unsafe impl<T> Send for buffer_52_SyncCell<T> {}

unsafe fn __static_init_buffer_52() -> buffer_52_SyncCell<[c_char; 64]> {
    buffer_52_SyncCell(unsafe {  [(0 as c_char); 64]
    })
}

/// The static, initialised exactly once.
pub static buffer_52: std::sync::OnceLock<buffer_52_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buffer_52_get() -> &'static [c_char; 64] {
    &buffer_52.get_or_init(|| unsafe { __static_init_buffer_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buffer_52_get_mut() -> &'static mut [c_char; 64] {
    let cell = buffer_52.get_or_init(|| unsafe { __static_init_buffer_52() });
    &mut (*(cell as *const buffer_52_SyncCell<[c_char; 64]> as *mut buffer_52_SyncCell<[c_char; 64]>)).0
}
pub unsafe fn Select_Serial_Dialog_53() -> GameEnum {
    (*StubRecord_1_get_mut())
        .SerialDialogCalls
        .postfix_inc();
    return ((*StubSerialResult_18_get_mut()) as GameEnum);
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
impl CCFileClass {
pub unsafe fn Set_Name(this: *mut Self, mut name: *const c_char) {
        (unsafe {
            let _dst: *mut c_char = (*this).Name.as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
            stub_copy_31(_dst, name, _size)
        });
        (*this).Pos = 0;
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        (*StubRecord_1_get_mut())
            .FileAvailableCalls
            .postfix_inc();
        return !((unsafe { StubFindFile_56(((*this).Name.as_mut_ptr()).cast_const(), false) })
            .is_null());
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        let mut f: *mut StubMemFile =
            (unsafe { StubFindFile_56(((*this).Name.as_mut_ptr()).cast_const(), false) });
        (*StubRecord_1_get_mut())
            .FileReadCalls
            .postfix_inc();
        if ((!(!(f).is_null())) || (!(!(buffer).is_null()))) || ((size) <= (0)) {
            return 0;
        }
        let mut avail: i32 = (((*f).Len) - ((*this).Pos));
        if ((avail) < (0)) {
            avail = 0;
        }
        let mut n: i32 = if ((size) < (avail)) { size } else { avail };
        {
            let mut __tmp_6 = {
                ((*f).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const c_void)
            };
            let mut __tmp_7 = { (n as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, buffer, __tmp_7)
            }
            buffer
        };
        (*this).Pos += n;
        return (n as i32);
    }
pub unsafe fn Close(this: *mut Self) {
        (*this).Pos = 0;
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut index: i32 = (house as i32);
        if ((index) < (0)) || ((index) >= (HousesType_HOUSE_COUNT as i32)) {
            index = 0;
        }
        return (&mut (*StubHouses_32_get_mut())
            [(index) as usize] as *mut HouseClass);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_21_SyncCell<T> {}
unsafe impl<T> Send for Messages_21_SyncCell<T> {}

unsafe fn __static_init_Messages_21() -> Messages_21_SyncCell<MessagesClass> {
    Messages_21_SyncCell(unsafe {
        {
            let mut __v: MessagesClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Messages_21: std::sync::OnceLock<Messages_21_SyncCell<MessagesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_21_get() -> &'static MessagesClass {
    &Messages_21.get_or_init(|| unsafe { __static_init_Messages_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_21_get_mut() -> &'static mut MessagesClass {
    let cell = Messages_21.get_or_init(|| unsafe { __static_init_Messages_21() });
    &mut (*(cell as *const Messages_21_SyncCell<MessagesClass> as *mut Messages_21_SyncCell<MessagesClass>)).0
}
impl MessagesClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut text: *const c_char,
        mut color: i32,
        mut flags: i32,
        mut duration: i32,
        mut x: i32,
        mut y: i32,
    ) {
        (*StubRecord_1_get_mut())
            .AddMessageCalls
            .postfix_inc();
        (*StubRecord_1_get_mut()).LastMessageColor = color;
        (*StubRecord_1_get_mut()).LastMessageFlags = flags;
        (*StubRecord_1_get_mut()).LastMessageDuration =
            duration;
        (unsafe {
            let _dst: *mut c_char =
                (*StubRecord_1_get_mut())
                    .LastMessageText
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[c_char; 160]>() as u32);
            stub_copy_31(_dst, text, _size)
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMax_22_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMax_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMax_22_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMax_22_SyncCell<T> {}

unsafe fn __static_init_MPlayerMax_22() -> MPlayerMax_22_SyncCell<i32> {
    MPlayerMax_22_SyncCell(unsafe {  6
    })
}

/// The static, initialised exactly once.
pub static MPlayerMax_22: std::sync::OnceLock<MPlayerMax_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_22_get() -> &'static i32 {
    &MPlayerMax_22.get_or_init(|| unsafe { __static_init_MPlayerMax_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_22_get_mut() -> &'static mut i32 {
    let cell = MPlayerMax_22.get_or_init(|| unsafe { __static_init_MPlayerMax_22() });
    &mut (*(cell as *const MPlayerMax_22_SyncCell<i32> as *mut MPlayerMax_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTColors_23_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTColors_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTColors_23_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTColors_23_SyncCell<T> {}

unsafe fn __static_init_MPlayerTColors_23() -> MPlayerTColors_23_SyncCell<[i32; 6]> {
    MPlayerTColors_23_SyncCell(unsafe {  [5, 8, 2, 1, 3, 10]
    })
}

/// The static, initialised exactly once.
pub static MPlayerTColors_23: std::sync::OnceLock<MPlayerTColors_23_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_23_get() -> &'static [i32; 6] {
    &MPlayerTColors_23.get_or_init(|| unsafe { __static_init_MPlayerTColors_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_23_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerTColors_23.get_or_init(|| unsafe { __static_init_MPlayerTColors_23() });
    &mut (*(cell as *const MPlayerTColors_23_SyncCell<[i32; 6]> as *mut MPlayerTColors_23_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastMessage_24_SyncCell<T>(T);
impl<T> std::ops::Deref for LastMessage_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastMessage_24_SyncCell<T> {}
unsafe impl<T> Send for LastMessage_24_SyncCell<T> {}

unsafe fn __static_init_LastMessage_24() -> LastMessage_24_SyncCell<[c_char; 84]> {
    LastMessage_24_SyncCell(unsafe {  [(0 as c_char); 84]
    })
}

/// The static, initialised exactly once.
pub static LastMessage_24: std::sync::OnceLock<LastMessage_24_SyncCell<[c_char; 84]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastMessage_24_get() -> &'static [c_char; 84] {
    &LastMessage_24.get_or_init(|| unsafe { __static_init_LastMessage_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastMessage_24_get_mut() -> &'static mut [c_char; 84] {
    let cell = LastMessage_24.get_or_init(|| unsafe { __static_init_LastMessage_24() });
    &mut (*(cell as *const LastMessage_24_SyncCell<[c_char; 84]> as *mut LastMessage_24_SyncCell<[c_char; 84]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerDescriptions_25_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerDescriptions_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerDescriptions_25_SyncCell<T> {}
unsafe impl<T> Send for MPlayerDescriptions_25_SyncCell<T> {}

unsafe fn __static_init_MPlayerDescriptions_25() -> MPlayerDescriptions_25_SyncCell<[[c_char; 40]; 100]> {
    MPlayerDescriptions_25_SyncCell(unsafe {  [[(0 as c_char); 40]; 100]
    })
}

/// The static, initialised exactly once.
pub static MPlayerDescriptions_25: std::sync::OnceLock<MPlayerDescriptions_25_SyncCell<[[c_char; 40]; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerDescriptions_25_get() -> &'static [[c_char; 40]; 100] {
    &MPlayerDescriptions_25.get_or_init(|| unsafe { __static_init_MPlayerDescriptions_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerDescriptions_25_get_mut() -> &'static mut [[c_char; 40]; 100] {
    let cell = MPlayerDescriptions_25.get_or_init(|| unsafe { __static_init_MPlayerDescriptions_25() });
    &mut (*(cell as *const MPlayerDescriptions_25_SyncCell<[[c_char; 40]; 100]> as *mut MPlayerDescriptions_25_SyncCell<[[c_char; 40]; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerScenarios_26_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerScenarios_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerScenarios_26_SyncCell<T> {}
unsafe impl<T> Send for MPlayerScenarios_26_SyncCell<T> {}

unsafe fn __static_init_MPlayerScenarios_26() -> MPlayerScenarios_26_SyncCell<DynamicVectorClass_char_ptr_> {
    MPlayerScenarios_26_SyncCell(unsafe {
        {
            let mut __v: DynamicVectorClass_char_ptr_ = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static MPlayerScenarios_26: std::sync::OnceLock<MPlayerScenarios_26_SyncCell<DynamicVectorClass_char_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScenarios_26_get() -> &'static DynamicVectorClass_char_ptr_ {
    &MPlayerScenarios_26.get_or_init(|| unsafe { __static_init_MPlayerScenarios_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScenarios_26_get_mut() -> &'static mut DynamicVectorClass_char_ptr_ {
    let cell = MPlayerScenarios_26.get_or_init(|| unsafe { __static_init_MPlayerScenarios_26() });
    &mut (*(cell as *const MPlayerScenarios_26_SyncCell<DynamicVectorClass_char_ptr_> as *mut MPlayerScenarios_26_SyncCell<DynamicVectorClass_char_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerFilenum_27_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerFilenum_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerFilenum_27_SyncCell<T> {}
unsafe impl<T> Send for MPlayerFilenum_27_SyncCell<T> {}

unsafe fn __static_init_MPlayerFilenum_27() -> MPlayerFilenum_27_SyncCell<DynamicVectorClass_int_> {
    MPlayerFilenum_27_SyncCell(unsafe {
        {
            let mut __v: DynamicVectorClass_int_ = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static MPlayerFilenum_27: std::sync::OnceLock<MPlayerFilenum_27_SyncCell<DynamicVectorClass_int_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerFilenum_27_get() -> &'static DynamicVectorClass_int_ {
    &MPlayerFilenum_27.get_or_init(|| unsafe { __static_init_MPlayerFilenum_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerFilenum_27_get_mut() -> &'static mut DynamicVectorClass_int_ {
    let cell = MPlayerFilenum_27.get_or_init(|| unsafe { __static_init_MPlayerFilenum_27() });
    &mut (*(cell as *const MPlayerFilenum_27_SyncCell<DynamicVectorClass_int_> as *mut MPlayerFilenum_27_SyncCell<DynamicVectorClass_int_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioName_28_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioName_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioName_28_SyncCell<T> {}
unsafe impl<T> Send for ScenarioName_28_SyncCell<T> {}

unsafe fn __static_init_ScenarioName_28() -> ScenarioName_28_SyncCell<[c_char; 512]> {
    ScenarioName_28_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static ScenarioName_28: std::sync::OnceLock<ScenarioName_28_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_28_get() -> &'static [c_char; 512] {
    &ScenarioName_28.get_or_init(|| unsafe { __static_init_ScenarioName_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_28_get_mut() -> &'static mut [c_char; 512] {
    let cell = ScenarioName_28.get_or_init(|| unsafe { __static_init_ScenarioName_28() });
    &mut (*(cell as *const ScenarioName_28_SyncCell<[c_char; 512]> as *mut ScenarioName_28_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubShapeBufferData_54_SyncCell<T>(T);
impl<T> std::ops::Deref for StubShapeBufferData_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubShapeBufferData_54_SyncCell<T> {}
unsafe impl<T> Send for StubShapeBufferData_54_SyncCell<T> {}

unsafe fn __static_init_StubShapeBufferData_54() -> StubShapeBufferData_54_SyncCell<[c_char; 32768]> {
    StubShapeBufferData_54_SyncCell(unsafe {  [(0 as c_char); 32768]
    })
}

/// The static, initialised exactly once.
pub static StubShapeBufferData_54: std::sync::OnceLock<StubShapeBufferData_54_SyncCell<[c_char; 32768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubShapeBufferData_54_get() -> &'static [c_char; 32768] {
    &StubShapeBufferData_54.get_or_init(|| unsafe { __static_init_StubShapeBufferData_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubShapeBufferData_54_get_mut() -> &'static mut [c_char; 32768] {
    let cell = StubShapeBufferData_54.get_or_init(|| unsafe { __static_init_StubShapeBufferData_54() });
    &mut (*(cell as *const StubShapeBufferData_54_SyncCell<[c_char; 32768]> as *mut StubShapeBufferData_54_SyncCell<[c_char; 32768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBuffer_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBuffer_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBuffer_29_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBuffer_29_SyncCell<T> {}

unsafe fn __static_init__ShapeBuffer_29() -> _ShapeBuffer_29_SyncCell<*mut c_char> {
    _ShapeBuffer_29_SyncCell(unsafe {
        (*StubShapeBufferData_54_get_mut()).as_mut_ptr()

    })
}

/// The static, initialised exactly once.
pub static _ShapeBuffer_29: std::sync::OnceLock<_ShapeBuffer_29_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_29_get() -> &'static *mut c_char {
    &_ShapeBuffer_29.get_or_init(|| unsafe { __static_init__ShapeBuffer_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBuffer_29_get_mut() -> &'static mut *mut c_char {
    let cell = _ShapeBuffer_29.get_or_init(|| unsafe { __static_init__ShapeBuffer_29() });
    &mut (*(cell as *const _ShapeBuffer_29_SyncCell<*mut c_char> as *mut _ShapeBuffer_29_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ShapeBufferSize_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _ShapeBufferSize_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ShapeBufferSize_30_SyncCell<T> {}
unsafe impl<T> Send for _ShapeBufferSize_30_SyncCell<T> {}

unsafe fn __static_init__ShapeBufferSize_30() -> _ShapeBufferSize_30_SyncCell<i32> {
    _ShapeBufferSize_30_SyncCell(unsafe {  32768
    })
}

/// The static, initialised exactly once.
pub static _ShapeBufferSize_30: std::sync::OnceLock<_ShapeBufferSize_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_30_get() -> &'static i32 {
    &_ShapeBufferSize_30.get_or_init(|| unsafe { __static_init__ShapeBufferSize_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ShapeBufferSize_30_get_mut() -> &'static mut i32 {
    let cell = _ShapeBufferSize_30.get_or_init(|| unsafe { __static_init__ShapeBufferSize_30() });
    &mut (*(cell as *const _ShapeBufferSize_30_SyncCell<i32> as *mut _ShapeBufferSize_30_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StubMemFile {
    pub Name: [c_char; 64],
    pub Data: [u8; 32768],
    pub Len: i32,
    pub Used: bool,
}
impl Default for StubMemFile {
    fn default() -> Self {
        unsafe {
            StubMemFile {
                Name: [(0 as c_char); 64],
                Data: [0_u8; 32768],
                Len: 0_i32,
                Used: false,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMemFiles_55_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMemFiles_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMemFiles_55_SyncCell<T> {}
unsafe impl<T> Send for StubMemFiles_55_SyncCell<T> {}

unsafe fn __static_init_StubMemFiles_55() -> StubMemFiles_55_SyncCell<*mut StubMemFile> {
    StubMemFiles_55_SyncCell(unsafe {
        ({ let mut __v: ::std::vec::Vec<StubMemFile> = ::std::vec::from_elem(<StubMemFile>::default(), (0..16_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p })

    })
}

/// The static, initialised exactly once.
pub static StubMemFiles_55: std::sync::OnceLock<StubMemFiles_55_SyncCell<*mut StubMemFile>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMemFiles_55_get() -> &'static *mut StubMemFile {
    &StubMemFiles_55.get_or_init(|| unsafe { __static_init_StubMemFiles_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMemFiles_55_get_mut() -> &'static mut *mut StubMemFile {
    let cell = StubMemFiles_55.get_or_init(|| unsafe { __static_init_StubMemFiles_55() });
    &mut (*(cell as *const StubMemFiles_55_SyncCell<*mut StubMemFile> as *mut StubMemFiles_55_SyncCell<*mut StubMemFile>)).0
}
pub unsafe fn StubFindFile_56(mut name: *const c_char, mut create: bool) -> *mut StubMemFile {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if ((*(*StubMemFiles_55_get_mut())
                .offset((i) as isize))
            .Used)
                && ((cnc_strcmp(
                    ((*(*StubMemFiles_55_get_mut())
                        .offset((i) as isize))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    if !(name).is_null() {
                        name
                    } else {
                        c"".as_ptr()
                    },
                )) == (0))
            {
                return (&mut (*(*StubMemFiles_55_get_mut())
                    .offset((i) as isize)) as *mut StubMemFile);
            }
        }
        i.postfix_inc();
    }
    if !(create) {
        return std::ptr::null_mut();
    }
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if !((*(*StubMemFiles_55_get_mut())
                .offset((i) as isize))
            .Used)
            {
                (*(*StubMemFiles_55_get_mut())
                    .offset((i) as isize))
                .Used = true;
                (*(*StubMemFiles_55_get_mut())
                    .offset((i) as isize))
                .Len = 0;
                (unsafe {
                    let _dst: *mut c_char =
                        (*(*StubMemFiles_55_get_mut())
                            .offset((i) as isize))
                        .Name
                        .as_mut_ptr();
                    let _size: u32 = (::std::mem::size_of::<[c_char; 64]>() as u32);
                    stub_copy_31(_dst, name, _size)
                });
                return (&mut (*(*StubMemFiles_55_get_mut())
                    .offset((i) as isize)) as *mut StubMemFile);
            }
        }
        i.postfix_inc();
    }
    return std::ptr::null_mut();
}
pub unsafe fn CNC_File_Put_57(mut name: *const c_char, mut data: *const u8, mut len: i32) {
    let mut f: *mut StubMemFile = (unsafe { StubFindFile_56(name, true) });
    if !(!(f).is_null()) {
        return;
    }
    if ((len) > (32768)) {
        len = 32768;
    }
    {
        let mut __tmp_0 = { ((*f).Data.as_mut_ptr() as *mut c_void) };
        let mut __tmp_1 = { (data as *const c_void) };
        let mut __tmp_2 = { (len as usize) };
        if __tmp_2 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
        }
        __tmp_0
    };
    (*f).Len = len;
}
pub unsafe fn CNC_File_Get_58(
    mut name: *const c_char,
    mut buf: *mut u8,
    mut cap: i32,
) -> i32 {
    let mut f: *mut StubMemFile = (unsafe { StubFindFile_56(name, false) });
    if !(!(f).is_null()) {
        return -1_i32;
    }
    let mut n: i32 = if (((*f).Len) < (cap)) { (*f).Len } else { cap };
    {
        let mut __tmp_3 = { (buf as *mut c_void) };
        let mut __tmp_4 = { ((*f).Data.as_mut_ptr() as *const c_void) };
        let mut __tmp_5 = { (n as usize) };
        if __tmp_5 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
        }
        __tmp_3
    };
    return (*f).Len;
}
pub unsafe fn CNC_File_ClearAll_59() {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            (*(*StubMemFiles_55_get_mut())
                .offset((i) as isize))
            .Used = false;
        }
        i.postfix_inc();
    }
}
pub unsafe fn CNC_File_Exists_60(mut name: *const c_char) -> i32 {
    return ((!((unsafe { StubFindFile_56(name, false) }).is_null())) as i32);
}

pub unsafe fn WWGetPrivateProfileString_61(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *mut c_char,
) -> i32 {
    let mut found: [c_char; 512] = [(0 as c_char); 512];
    let mut have: bool = false;
    found[(0) as usize] = (0 as c_char);
    if !(profile).is_null() {
        let mut current: [c_char; 64] = [(0 as c_char); 64];
        let mut p: *mut c_char = profile;
        current[(0) as usize] = (0 as c_char);
        'loop_: while ((*p) != 0) {
            let mut line: *mut c_char = p;
            let mut nl: *mut c_char =
                (unsafe { cnc_strchr(p, (('\n' as c_char) as i32)) });
            let mut saved: c_char = (0 as c_char);
            if !(nl).is_null() {
                saved = (*nl);
                (*nl) = (0 as c_char);
            }
            {
                let mut s: *mut c_char = line;
                'loop__3: while ((((*s) as i32) == ((' ' as c_char) as i32))
                    || (((*s) as i32) == (('\t' as c_char) as i32)))
                    || (((*s) as i32) == (('\r' as c_char) as i32))
                {
                    s.postfix_inc();
                }
                if (((*s) as i32) == (('[' as c_char) as i32)) {
                    let mut e: *mut c_char = (unsafe {
                        cnc_strchr(s.offset((1) as isize), ((']' as c_char) as i32))
                    });
                    if !(e).is_null() {
                        let mut len: usize = ((((e as usize - (s.offset((1) as isize)) as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as usize);
                        if ((len) >= (::std::mem::size_of::<[c_char; 64]>())) {
                            len = (::std::mem::size_of::<[c_char; 64]>() as usize)
                                .wrapping_sub(1_usize);
                        }
                        {
                            let mut __tmp_8 = { (current.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_9 = { (s.offset((1) as isize) as *const c_void) };
                            if len != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, len)
                            }
                            __tmp_8
                        };
                        current[(len)] = (0 as c_char);
                    }
                } else if ((!(section).is_null())
                    && ((cnc_strcmp((current.as_mut_ptr()).cast_const(), section)) == (0)))
                    && (!(entry).is_null())
                {
                    let mut eq: *mut c_char =
                        (unsafe { cnc_strchr(s, (('=' as c_char) as i32)) });
                    if !(eq).is_null() {
                        let mut key: [c_char; 128] = [(0 as c_char); 128];
                        let mut klen: usize = ((((eq as usize - s as usize)
                            / ::std::mem::size_of::<c_char>())
                            as i64) as usize);
                        'loop__4: while ((klen) > (0_usize))
                            && ((((*s.offset(((klen).wrapping_sub(1_usize)) as isize)) as i32)
                                == ((' ' as c_char) as i32))
                                || (((*s.offset(((klen).wrapping_sub(1_usize)) as isize)) as i32)
                                    == (('\t' as c_char) as i32)))
                        {
                            klen.postfix_dec();
                        }
                        if ((klen) >= (::std::mem::size_of::<[c_char; 128]>())) {
                            klen = (::std::mem::size_of::<[c_char; 128]>() as usize)
                                .wrapping_sub(1_usize);
                        }
                        {
                            let mut __tmp_10 = { (key.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_11 = { (s as *const c_void) };
                            if klen != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, klen)
                            }
                            __tmp_10
                        };
                        key[(klen)] = (0 as c_char);
                        if ((cnc_strcmp((key.as_mut_ptr()).cast_const(), entry)) == (0)) {
                            let mut v: *mut c_char = eq.offset((1) as isize);
                            'loop__5: while (((*v) as i32) == ((' ' as c_char) as i32))
                                || (((*v) as i32) == (('\t' as c_char) as i32))
                            {
                                v.postfix_inc();
                            }
                            let mut e2: *mut c_char =
                                v.offset((cnc_strlen((v).cast_const())) as isize);
                            'loop__6: while ((e2) > (v))
                                && (((((*e2.offset((-1_i32) as isize)) as i32)
                                    == ((' ' as c_char) as i32))
                                    || (((*e2.offset((-1_i32) as isize)) as i32)
                                        == (('\t' as c_char) as i32)))
                                    || (((*e2.offset((-1_i32) as isize)) as i32)
                                        == (('\r' as c_char) as i32)))
                            {
                                *(e2.prefix_dec()) = (0 as c_char);
                            }
                            (unsafe {
                                let _dst: *mut c_char = found.as_mut_ptr();
                                let _size: u32 =
                                    (::std::mem::size_of::<[c_char; 512]>() as u32);
                                stub_copy_31(_dst, (v).cast_const(), _size)
                            });
                            have = true;
                        }
                    }
                }
            }
            if !(!(nl).is_null()) {
                break;
            }
            (*nl) = saved;
            p = nl.offset((1) as isize);
        }
    }
    {
        let mut src: *const c_char = if have {
            (found.as_mut_ptr()).cast_const()
        } else {
            (if !(def).is_null() { def } else { c"".as_ptr() })
        };
        let mut len: i32 = 0;
        if (!(retbuffer).is_null()) && ((retlen) > (0)) {
            'loop_: while ((len) < ((retlen) - (1))) && ((*src.offset((len) as isize)) != 0) {
                (*retbuffer.offset((len) as isize)) = (*src.offset((len) as isize));
                len.postfix_inc();
            }
            (*retbuffer.offset((len) as isize)) = (0 as c_char);
        }
        return len;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Set_Scenario_Name_63(
    mut name: *mut c_char,
    mut scenario: i32,
    mut player: ScenarioPlayerType,
    mut dir: ScenarioDirType,
    mut var: ScenarioVarType,
) {
    (*StubRecord_1_get_mut())
        .SetScenarioNameCalls
        .postfix_inc();
    (*StubRecord_1_get_mut()).LastScenarioNum = scenario;
    if !(name).is_null() {
        (unsafe {
            cnc_sprintf(name as *mut c_char, c"SCEN%03d".as_ptr() as *const c_char, Box::new([(scenario).into()]))
        });
    }
}
pub unsafe fn CNC_MPlayer_Random_Set_64(mut value: u32) {
    (*StubRandomState_33_get_mut()) = value;
    (*StubSimRandomState_34_get_mut()) = value;
}
pub unsafe fn IRandom_65(mut low: i32, mut high: i32) -> i32 {
    (*StubRecord_1_get_mut())
        .IRandomCalls
        .postfix_inc();
    (*StubRandomState_33_get_mut()) =
        (((((*StubRandomState_33_get_mut()) as u64)
            .wrapping_mul((1103515245_u64 as u64)))
        .wrapping_add((12345_u64 as u64))) as u32);
    if ((high) < (low)) {
        return low;
    }
    return ((low)
        + (((((*StubRandomState_33_get_mut()) >> (16))
            & (32767_u32))
            .wrapping_rem(((((high) - (low)) + (1)) as u32))) as i32));
}
pub unsafe fn Sim_IRandom_66(mut low: i32, mut high: i32) -> i32 {
    (*StubRecord_1_get_mut())
        .SimIRandomCalls
        .postfix_inc();
    (*StubSimRandomState_34_get_mut()) =
        (((((*StubSimRandomState_34_get_mut()) as u64)
            .wrapping_mul((1103515245_u64 as u64)))
        .wrapping_add((12345_u64 as u64))) as u32);
    if ((high) < (low)) {
        return low;
    }
    return ((low)
        + (((((*StubSimRandomState_34_get_mut()) >> (16))
            & (32767_u32))
            .wrapping_rem(((((high) - (low)) + (1)) as u32))) as i32));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
    pub unsafe fn Add(this: *mut Self, mut item: *mut c_char) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount) as usize] = item;
            (*this).ItemCount.postfix_inc();
        }
    }
}
impl DynamicVectorClass_int_ {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut i32 {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
    pub unsafe fn Add(this: *mut Self, mut item: i32) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount) as usize] = item;
            (*this).ItemCount.postfix_inc();
        }
    }
}
pub unsafe fn Select_MPlayer_Game_67() -> GameEnum {
    return GameEnum_GAME_NORMAL;
}
pub unsafe fn Read_MultiPlayer_Settings_68() {}
pub unsafe fn Write_MultiPlayer_Settings_69() {}
pub unsafe fn Read_Scenario_Descriptions_70() {
    let mut buffer: *mut c_char = std::ptr::null_mut();
    let mut file: CCFileClass = std::mem::zeroed();
    let mut i: i32 = 0_i32;
    let mut fname: [c_char; 20] = [(0 as c_char); 20];
    (unsafe {
        DynamicVectorClass_char_ptr_::Clear(
            &raw mut (*MPlayerScenarios_26_get_mut()),
        )
    });
    (unsafe {
        DynamicVectorClass_int_::Clear(
            &raw mut (*MPlayerFilenum_27_get_mut()),
        )
    });
    i = 0;
    'loop_: while ((i) < (100)) {
        'for_body: {
            (unsafe {
                Set_Scenario_Name_63(
                    (*ScenarioName_28_get_mut()).as_mut_ptr(),
                    i,
                    ScenarioPlayerType_SCEN_PLAYER_MPLAYER,
                    ScenarioDirType_SCEN_DIR_EAST,
                    ScenarioVarType_SCEN_VAR_A,
                )
            });
            (unsafe {
                cnc_sprintf(
                    fname.as_mut_ptr(),
                    c"%s.INI".as_ptr(),
                    Box::new([
                        CrtArg::Str((*ScenarioName_28_get_mut()).as_mut_ptr()),
                    ]),
                )
            });
            (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
            if (unsafe { CCFileClass::Is_Available(&raw mut file) }) {
                (unsafe {
                    DynamicVectorClass_int_::Add(
                        &raw mut (*MPlayerFilenum_27_get_mut()),
                        i,
                    )
                });
            }
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_int_::Count(
                &raw mut (*MPlayerFilenum_27_get_mut()),
            )
        }))
    {
        'for_body: {
            buffer = (*_ShapeBuffer_29_get_mut());
            {
                let mut __tmp_0 = { (buffer as *mut c_void) };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in
                    0..((*_ShapeBufferSize_30_get_mut())
                        as usize)
                {
                    *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
                }
                __tmp_0
            };
            (unsafe {
                Set_Scenario_Name_63(
                    (*ScenarioName_28_get_mut()).as_mut_ptr(),
                    (*(unsafe {
                        DynamicVectorClass_int_::operator_index(
                            &raw mut (*MPlayerFilenum_27_get_mut()),
                            i,
                        )
                    })),
                    ScenarioPlayerType_SCEN_PLAYER_MPLAYER,
                    ScenarioDirType_SCEN_DIR_EAST,
                    ScenarioVarType_SCEN_VAR_A,
                )
            });
            (unsafe {
                cnc_sprintf(
                    fname.as_mut_ptr(),
                    c"%s.INI".as_ptr(),
                    Box::new([
                        CrtArg::Str((*ScenarioName_28_get_mut()).as_mut_ptr()),
                    ]),
                )
            });
            (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (buffer as *mut c_void),
                    ((*_ShapeBufferSize_30_get_mut()) - (1)),
                )
            });
            (unsafe { CCFileClass::Close(&raw mut file) });
            (unsafe {
                WWGetPrivateProfileString_61(
                    c"Basic".as_ptr(),
                    c"Name".as_ptr(),
                    c"Nulls-Ville".as_ptr(),
                    (*MPlayerDescriptions_25_get_mut())
                        [(i) as usize]
                        .as_mut_ptr(),
                    40,
                    buffer,
                )
            });
            (unsafe {
                DynamicVectorClass_char_ptr_::Add(
                    &raw mut (*MPlayerScenarios_26_get_mut()),
                    (*MPlayerDescriptions_25_get_mut())
                        [(i) as usize]
                        .as_mut_ptr(),
                )
            });
        }
        i.postfix_inc();
    }
}
pub unsafe fn Free_Scenario_Descriptions_72() {
    (unsafe {
        DynamicVectorClass_char_ptr_::Clear(
            &raw mut (*MPlayerScenarios_26_get_mut()),
        )
    });
    (unsafe {
        DynamicVectorClass_int_::Clear(
            &raw mut (*MPlayerFilenum_27_get_mut()),
        )
    });
}
pub unsafe fn Computer_Message_73() {
    let mut color: i32 = 0_i32;
    let mut txt: [c_char; 160] = [(0 as c_char); 160];
    let mut house: HousesType = (0 as c_char);
    let mut ptr: *mut HouseClass = std::ptr::null_mut();
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32)
        < ((HousesType_HOUSE_MULTI1 as i32)
            + (*MPlayerMax_22_get_mut())))
    {
        'for_body: {
            ptr = (unsafe { HouseClass::As_Pointer(house) });
            if ((!(!(ptr).is_null())) || ((*ptr).IsHuman != 0)) || ((*ptr).IsDefeated != 0) {
                break 'for_body;
            }
            color = (*MPlayerTColors_23_get_mut())
                [((*ptr).RemapColor) as usize];
            if ((unsafe { IRandom_65(0, 3) }) == (2)) {
                if ((unsafe { IRandom_65(0, 2) }) == (1)) {
                    (unsafe {
                        Garble_Message_74(
                            (*LastMessage_24_get_mut())
                                .as_mut_ptr(),
                        )
                    });
                }
                if (cnc_strlen(
                    ((*LastMessage_24_get_mut()).as_mut_ptr())
                        .cast_const(),
                ) != 0)
                {
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%s %s".as_ptr(),
                            Box::new([
                                CrtArg::Str(unsafe { Text_String_0(613) }),
                                CrtArg::Str((*LastMessage_24_get_mut()).as_mut_ptr()),
                            ]),
                        )
                    });
                    (unsafe {
                        MessagesClass::Add_Message(
                            &raw mut (*Messages_21_get_mut()),
                            (txt.as_mut_ptr()).cast_const(),
                            color,
                            (((6) | (16384)) | (64)),
                            600,
                            0,
                            0,
                        )
                    });
                }
            } else {
                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        c"%s %s".as_ptr(),
                        Box::new([
                            CrtArg::Str(unsafe { Text_String_0(613) }),
                            CrtArg::Str(unsafe { Text_String_0(((614) + (unsafe { IRandom_65(0, 12) }))) }),
                        ]),
                    )
                });
                (unsafe {
                    MessagesClass::Add_Message(
                        &raw mut (*Messages_21_get_mut()),
                        (txt.as_mut_ptr()).cast_const(),
                        color,
                        (((6) | (16384)) | (64)),
                        600,
                        0,
                        0,
                    )
                });
            };
            return;
        }
        (unsafe {
            let _e: *mut HousesType = &mut house;
            operator_post_inc_20(_e, 0)
        });
    }
}
pub unsafe fn Garble_Message_74(mut buf: *mut c_char) {
    let mut txt: [c_char; 80] = [(0 as c_char); 80];
    let mut punct: [c_char; 20] = [(0 as c_char); 20];
    let mut p: *mut c_char = std::ptr::null_mut();
    let mut numwords: i32 = 0_i32;
    let mut words: [*mut c_char; 40] = [std::ptr::null_mut(); 40];
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    p = buf
        .offset((cnc_strlen((buf).cast_const())) as isize)
        .offset(-((1) as isize));
    'loop_: while true {
        if ((p) < (buf)) {
            break;
        }
        if ((((*p.offset((0) as isize)) as i32) == (('!' as c_char) as i32))
            || (((*p.offset((0) as isize)) as i32) == (('.' as c_char) as i32)))
            || (((*p.offset((0) as isize)) as i32) == (('?' as c_char) as i32))
        {
            p.postfix_dec();
        } else {
            p.postfix_inc();
            break;
        }
        if ((cnc_strlen((p).cast_const()))
            >= ((::std::mem::size_of::<[c_char; 20]>() as usize).wrapping_sub(1_usize)))
        {
            break;
        }
    }
    (unsafe { cnc_strcpy(punct.as_mut_ptr(), (p).cast_const()) });
    (*p.offset((0) as isize)) = (0 as c_char);
    i = 0;
    'loop_: while ((i) < (40)) {
        'for_body: {
            words[(i) as usize] = std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (unsafe { cnc_strcpy(txt.as_mut_ptr(), (buf).cast_const()) });
    p = (unsafe { strtok_75(txt.as_mut_ptr(), c" ".as_ptr()) });
    numwords = 0;
    'loop_: while !(p).is_null() {
        words[(numwords) as usize] = p;
        numwords.postfix_inc();
        p = (unsafe { strtok_75(std::ptr::null_mut(), c" ".as_ptr()) });
    }
    (*buf.offset((0) as isize)) = (0 as c_char);
    i = 0;
    'loop_: while ((i) < (numwords)) {
        'for_body: {
            j = (unsafe { Sim_IRandom_66(0, numwords) });
            if (words[(j) as usize]).is_null() {
                i.postfix_dec();
                break 'for_body;
            }
            (unsafe { cnc_strcat(buf, (words[(j) as usize]).cast_const()) });
            words[(j) as usize] = std::ptr::null_mut();
            if ((i) < ((numwords) - (1))) {
                (unsafe { cnc_strcat(buf, c" ".as_ptr()) });
            }
        }
        i.postfix_inc();
    }
    (unsafe { cnc_strcat(buf, (punct.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Surrender_Dialog_77() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*SeenBuff_4_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_dialog_w: i32 = ((170) * (factor));
    let mut d_dialog_h: i32 = ((53) * (factor));
    let mut d_dialog_x: i32 = ((((320) * (factor)) - (d_dialog_w)) / (2));
    let mut d_dialog_y: i32 = ((((200) * (factor)) - (d_dialog_h)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_txt6_h: i32 = (((6) * (factor)) + (1));
    let mut d_margin: i32 = ((5) * (factor));
    let mut d_topmargin: i32 = ((20) * (factor));
    let mut d_ok_w: i32 = ((45) * (factor));
    let mut d_ok_h: i32 = ((9) * (factor));
    let mut d_ok_x: i32 = (((d_dialog_cx) - (d_ok_w)) - ((5) * (factor)));
    let mut d_ok_y: i32 = ((((d_dialog_y) + (d_dialog_h)) - (d_ok_h)) - (d_margin));
    let mut d_cancel_w: i32 = ((45) * (factor));
    let mut d_cancel_h: i32 = ((9) * (factor));
    let mut d_cancel_x: i32 = ((d_dialog_cx) + ((5) * (factor)));
    let mut d_cancel_y: i32 = ((((d_dialog_y) + (d_dialog_h)) - (d_cancel_h)) - (d_margin));
    let mut display: RedrawType = 0_u32;
    let mut process: bool = false;
    let mut input: i32 = 0_i32;
    let mut retcode: i32 = 0_i32;
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut okbtn,
            (anon_78_BUTTON_OK as u32),
            37,
            ((((256) | (6)) | (16384)) | (16)),
            d_ok_x,
            d_ok_y,
            d_ok_w,
            d_ok_h
        );
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancelbtn,
            (anon_78_BUTTON_CANCEL as u32),
            27,
            ((((256) | (6)) | (16384)) | (16)),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h
        );
    (unsafe {
        Set_Logic_Page_42(&mut (*SeenBuff_4_get_mut()))
    });
    commands = (&raw mut okbtn as *mut ControlClass);
    (unsafe { ControlClass::Add_Tail((&raw mut cancelbtn as *mut ControlClass), &mut (*commands)) });
    display = RedrawType_REDRAW_ALL;
    process = true;
    'loop_: while process {
        if ((*AllSurfaces_9_get_mut()).SurfacesRestored != 0) {
            (*AllSurfaces_9_get_mut()).SurfacesRestored = 0;
            display = RedrawType_REDRAW_ALL;
        }
        if (unsafe { Main_Loop_46() }) {
            retcode = 0;
            process = false;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_43() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe { Dialog_Box_48(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_49(0, d_dialog_x, d_dialog_y, d_dialog_w) });
                (unsafe {
                    Fancy_Text_Print_50(
                        (unsafe { Text_String_0(659) }),
                        d_dialog_cx,
                        ((d_dialog_y) + (d_topmargin)),
                        3,
                        0,
                        ((((256) | (6)) | (16384)) | (16)),
                    )
                });
            }
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { ControlClass::Flag_List_To_Redraw(&raw mut (*commands)) });
            }
            (unsafe { Show_Mouse_44() });
            display = RedrawType_REDRAW_NONE;
        }
        input = (unsafe { ControlClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == (4109) || __v == ((anon_78_BUTTON_OK as i32) | (32768)) => {
                    retcode = 1;
                    process = false;
                    break 'switch;
                }
                __v if __v == (4123) || __v == ((anon_78_BUTTON_CANCEL as i32) | (32768)) => {
                    retcode = 0;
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
        GraphicBufferClass::Clear(
            &raw mut (*HiddenPage_3_get_mut()),
        )
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*Map_8_get_mut()),
            (true as i32),
        )
    });
    (unsafe { MapClass::Render(&raw mut (*Map_8_get_mut())) });
    return (retcode);
}
pub type anon_78 = u32;
pub const anon_78_BUTTON_OK: anon_78 = 100;
pub const anon_78_BUTTON_CANCEL: anon_78 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
pub unsafe fn __cpp2rust_init_globals() {
    *StubRecord_1_get();
    *StubKeys_12_get();
    *StubKeyCount_13_get();
    *StubKeyIndex_14_get();
    *StubMainLoopResults_15_get();
    *StubMainLoopResultCount_16_get();
    *StubMainLoopResultIndex_17_get();
    *StubSerialResult_18_get();
    *StubColorScheme_19_get();
    *VisiblePage_2_get();
    *SeenBuff_4_get();
    *HidPage_5_get();
    *CCPalette_6_get();
    *Keyboard_7_get();
    *Map_8_get();
    *AllSurfaces_9_get();
    *Session_10_get();
    *Ipx_11_get();
    *StubHouses_32_get();
    *StubRandomState_33_get();
    *StubSimRandomState_34_get();
    *HiddenPage_3_get();
    *Messages_21_get();
    *MPlayerMax_22_get();
    *MPlayerTColors_23_get();
    *LastMessage_24_get();
    *MPlayerDescriptions_25_get();
    *MPlayerScenarios_26_get();
    *MPlayerFilenum_27_get();
    *ScenarioName_28_get();
    *StubShapeBufferData_54_get();
    *_ShapeBuffer_29_get();
    *_ShapeBufferSize_30_get();
    *StubMemFiles_55_get();
}

pub static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_75(mut s: *mut c_char, delim: *const c_char) -> *mut c_char {
    if s.is_null() { s = CNC_STRTOK_SAVE; }
    if s.is_null() || (*s) == 0 { CNC_STRTOK_SAVE = std::ptr::null_mut(); return std::ptr::null_mut(); }
    let start = s;
    while (*s) != 0 && !std::ffi::CStr::from_ptr(delim).to_bytes().contains(&((*s) as u8)) { s = s.add(1); }
    if (*s) != 0 {
        *s = 0;
        CNC_STRTOK_SAVE = s.add(1);
    } else { CNC_STRTOK_SAVE = s; }
    start
}
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst; while (*d) != 0 { d = d.add(1); }
    let mut s = src; while (*s) != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0; dst
}
