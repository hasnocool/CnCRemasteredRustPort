extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
        mut buffer: *mut ::libc::c_void,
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
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).BlitCalls).write(0_i32);
        (&raw mut (*this).ClearCalls).write(0_i32);
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).BlitCalls = 0;
        (*this).ClearCalls = 0;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PaletteClass {
    pub SetCalls: i32,
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SetCalls).write(0_i32);
        (*this).SetCalls = 0;
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardClass {
    pub ClearCalls: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ClearCalls).write(0_i32);
        (*this).ClearCalls = 0;
    }
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
}
impl DefaultConstructibleUnsafe for ControlClass {
    unsafe fn default_constructor(this: *mut Self) {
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
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = 0_u32;
        (*this).IsOn = 0_u32;
        (*this).ID = 0_u32;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = <ControlClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {
    pub TextID: i32,
    pub PrintFlags: u32,
    pub IsPressed: u32,
    pub String: *const libc::c_char,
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
        (&raw mut (*this).TextID).write(0_i32);
        (&raw mut (*this).PrintFlags).write(0_u32);
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).String).write(std::ptr::null());
        (*this).TextID = text;
        (*this).PrintFlags = (style as u32);
        (*this).IsPressed = 0_u32;
        (*this).String = (unsafe { Text_String_0(text) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .ButtonCtorCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastButtonId = (id as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastButtonText = text;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastButtonX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastButtonY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastButtonW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastButtonH = h;
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub FlagRedrawCalls: i32,
    pub RenderCalls: i32,
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FlagRedrawCalls).write(0_i32);
        (&raw mut (*this).RenderCalls).write(0_i32);
        (*this).FlagRedrawCalls = 0;
        (*this).RenderCalls = 0;
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl DefaultConstructibleUnsafe for AllSurfacesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(0_i32);
        (*this).SurfacesRestored = 0;
    }
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameEnum,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0_u32);
        (*this).Type = GameEnum_GAME_NORMAL;
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ListClass {
    pub Items: [*mut ::libc::c_void; 64],
    pub ItemCount: i32,
    pub FlagRedrawCalls: i32,
    pub RemoveCalls: i32,
}
impl DefaultConstructibleUnsafe for ListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0_i32);
        (&raw mut (*this).FlagRedrawCalls).write(0_i32);
        (&raw mut (*this).RemoveCalls).write(0_i32);
        (*this).ItemCount = 0;
        (*this).FlagRedrawCalls = 0;
        (*this).RemoveCalls = 0;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ListClass = <ListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NodeNameType {
    pub Name: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for NodeNameType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = <NodeNameType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ptr_ {
    pub Items: [*mut libc::c_char; 64],
    pub ItemCount: i32,
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    <DynamicVectorClass_char_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_int_ {
    pub Items: [i32; 64],
    pub ItemCount: i32,
}
impl Default for DynamicVectorClass_int_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_int_ = <DynamicVectorClass_int_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXClass {
    pub Active: i32,
}
impl DefaultConstructibleUnsafe for IPXClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Active).write(0_i32);
        (*this).Active = 0;
    }
}
impl Default for IPXClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXClass = <IPXClass>::zero_init();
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
)]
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
    pub LastMessageText: [libc::c_char; 160],
    pub IRandomCalls: i32,
    pub SimIRandomCalls: i32,
    pub FileReadCalls: i32,
    pub FileAvailableCalls: i32,
    pub LastFancyText: [libc::c_char; 64],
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
                LastMessageText: [(0 as libc::c_char); 160],
                IRandomCalls: 0_i32,
                SimIRandomCalls: 0_i32,
                FileReadCalls: 0_i32,
                FileAvailableCalls: 0_i32,
                LastFancyText: [(0 as libc::c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
    pub Pos: i32,
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Pos).write(0);
        (*this).Name[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type HousesType = libc::c_char;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub IsHuman: u32,
    pub IsDefeated: u32,
    pub RemapColor: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsDefeated).write(0_u32);
        (&raw mut (*this).RemapColor).write(0);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MessagesClass {}
impl DefaultConstructibleUnsafe for MessagesClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for MessagesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessagesClass = <MessagesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = libc::c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub static mut StubRecord_1: std::cell::LazyCell<MplayerStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MplayerStubRecord>::default() });
pub static mut StubKeys_12: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
pub static mut StubKeyCount_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubKeyIndex_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubMainLoopResults_15: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut StubMainLoopResultCount_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubMainLoopResultIndex_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubSerialResult_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubColorScheme_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut VisiblePage_2: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_4: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_5: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CCPalette_6: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Keyboard_7: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_8: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut AllSurfaces_9: std::cell::LazyCell<AllSurfacesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Session_10: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionClass = <SessionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Ipx_11: std::cell::LazyCell<IPXClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: IPXClass = <IPXClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub unsafe fn stub_copy_31(
    mut dst: *mut libc::c_char,
    mut src: *const libc::c_char,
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
            } as libc::c_char);
            if (!(src).is_null()) && (((*src.offset((i) as isize)) as i32) == (0)) {
                return;
            }
        }
        i.postfix_inc();
    }
    (*dst.offset(((size).wrapping_sub(1_u32)) as isize)) = (0 as libc::c_char);
}
pub static mut StubHouses_32: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut StubRandomState_33: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 12345_u32 });
pub static mut StubSimRandomState_34: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 12345_u32 });
pub unsafe fn Stub_Reset_35() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            as *mut MplayerStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MplayerStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            as *mut MplayerStubRecord) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_13)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_14)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSerialResult_18)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubColorScheme_19)) = 3;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9)).SurfacesRestored = 0;
    {
        let mut hi: i32 = 0_i32;
        hi = 0;
        'loop_: while ((hi) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHouses_32))[(hi) as usize]
                    .IsHuman = 0_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHouses_32))[(hi) as usize]
                    .IsDefeated = 0_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHouses_32))[(hi) as usize]
                    .RemapColor = 0;
            }
            hi.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_22)) = 6;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastMessage_24))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScenarios_26)).ItemCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_27)).ItemCount = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRandomState_33)) = 12345_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSimRandomState_34)) = 12345_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).ClearCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).BlitCalls = 0;
}
pub unsafe fn Stub_PushKey_36(mut key: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_13)) < (64)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeys_12))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_13)) as usize] = key;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_13)).postfix_inc();
    }
}
pub unsafe fn Stub_ClearKeys_37() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_13)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_14)) = 0;
}
pub unsafe fn Stub_SetMainLoopResults_38(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_16)) =
        if ((count) < (16)) { count } else { 16 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_17)) = 0;
    i = 0;
    'loop_: while ((i)
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_16)))
    {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResults_15))
                [(i) as usize] = (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn Stub_ListAdd_39(mut list: *mut ListClass, mut text: *const libc::c_char) {
    if ((!(list).is_null()) && (((*list).ItemCount) < (64))) && (!(text).is_null()) {
        let mut len: u32 = 0_u32;
        let mut copy: *mut libc::c_char = std::ptr::null_mut();
        'loop_: while ((*text.offset((len) as isize)) != 0) {
            len.postfix_inc();
        }
        copy = Box::leak(
            (0..(((len).wrapping_add(1_u32)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (unsafe { strcpy_40(copy, text) });
        (*list).Items[((*list).ItemCount) as usize] = (copy as *mut ::libc::c_void);
        (*list).ItemCount.postfix_inc();
    }
}
pub unsafe fn Stub_NewNodeName_41(mut name: *const libc::c_char) -> *mut NodeNameType {
    let mut node: *mut NodeNameType = {
        let __p: *mut NodeNameType = Box::leak(Box::new(<NodeNameType>::zero_init()));
        DefaultConstructibleUnsafe::default_constructor(__p);
        __p
    };
    (unsafe {
        let _dst: *mut libc::c_char = (*node).Name.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
        stub_copy_31(_dst, name, _size)
    });
    return node;
}
impl GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(this: *mut Self, source: *mut GraphicBufferClass) {
        (*this).BlitCalls.postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .KeyboardClearCalls
            .postfix_inc();
    }
}
impl ControlClass {}
impl ControlClass {
    pub unsafe fn Add_Tail(this: *mut Self, object: *mut ControlClass) -> *mut ControlClass {
        let mut ptr: *mut ControlClass = std::ptr::null_mut();
        let mut link: *mut ControlClass = std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .AddTailCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastAddTailThisId =
            ((*this).ID as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastAddTailObjectId =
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
}
impl ControlClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .InputCalls
            .postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_14))
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_13)))
        {
            let mut key: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeys_12))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_14)) as usize];
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_14)).postfix_inc();
            return key;
        }
        return 4123;
    }
}
impl ControlClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        let mut ptr: *mut ControlClass = this;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .FlagListRedrawCalls
            .postfix_inc();
        'loop_: while !(ptr).is_null() {
            (*ptr).IsToRepaint = 1_u32;
            ptr = (*ptr).Next;
        }
    }
}
impl ControlClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = 1_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .FlagRedrawCalls
            .postfix_inc();
    }
}
impl ControlClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = 1_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .TurnOnCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastTurnOnId =
            ((*this).ID as i32);
    }
}
impl ControlClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = 0_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .TurnOffCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastTurnOffId =
            ((*this).ID as i32);
    }
}
impl ControlClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .DrawMeCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDrawMeId =
            ((*this).ID as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDrawMeForced = forced;
        return 0;
    }
}
impl ControlClass {
    pub unsafe fn Get_Color_Scheme() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubColorScheme_19));
    }
}
impl TextButtonClass {}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut forced: i32) {
        (*this).FlagRedrawCalls.postfix_inc();
    }
}
impl MapClass {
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
}
impl ListClass {
    pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *mut ::libc::c_void {
        if ((index) < (0)) || ((index) >= ((*this).ItemCount)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(index) as usize];
    }
}
impl ListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut item: *mut ::libc::c_void) {
        let mut i: i32 = 0_i32;
        (*this).RemoveCalls.postfix_inc();
        i = 0;
        'loop_: while ((i) < ((*this).ItemCount)) {
            'for_body: {
                if (((*this).Items[(i) as usize]) == (item)) {
                    let mut j: i32 = 0_i32;
                    j = i;
                    'loop_: while (((j) + (1)) < ((*this).ItemCount)) {
                        'for_body: {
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
}
impl ListClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).FlagRedrawCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .FlagRedrawCalls
            .postfix_inc();
    }
}
pub unsafe fn Set_Logic_Page_42(page: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_43() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_44() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_45() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Main_Loop_46() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .MainLoopCalls
        .postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_17))
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_16)))
    {
        let mut result: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResults_15))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_17))
                    as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_17)).postfix_inc();
        return ((result) != (0));
    }
    return false;
}
pub unsafe fn Load_Title_Page_47(mut _a0: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_48(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogH = h;
}
pub unsafe fn Draw_Caption_49(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionText = text;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionW = w;
}
pub unsafe fn Fancy_Text_Print_50(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .FancyTextStrCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyFlags = flags;
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
                .LastFancyText
                .as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .FancyTextIntCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyTextId = text;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyFlags = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastFancyText[(0) as usize] =
        (0 as libc::c_char);
}
pub unsafe fn Text_String_0(mut text: i32) -> *const libc::c_char {
    let mut len: u32 = 0_u32;
    let mut value: i32 = text;
    let mut digits: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut dlen: u32 = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .TextStringCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastTextStringId = text;
    if ((value) < (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52))[(len.postfix_inc()) as usize] =
            ('-' as libc::c_char);
        value = -value;
    }
    if ((value) == (0)) {
        digits[(dlen.postfix_inc()) as usize] = ('0' as libc::c_char);
    }
    'loop_: while ((value) > (0)) {
        digits[(dlen.postfix_inc()) as usize] =
            (((('0' as libc::c_char) as i32) + ((value) % (10))) as libc::c_char);
        value /= 10;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52))[(len.postfix_inc()) as usize] =
        ('T' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52))[(len.postfix_inc()) as usize] =
        ('X' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52))[(len.postfix_inc()) as usize] =
        ('T' as libc::c_char);
    'loop_: while ((dlen) > (0_u32)) {
        dlen.postfix_dec();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52))[(len.postfix_inc()) as usize] =
            digits[(dlen) as usize];
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52))[(len) as usize] =
        (0 as libc::c_char);
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_52)).as_mut_ptr()).cast_const();
}
static mut buffer_52: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub unsafe fn Select_Serial_Dialog_53() -> GameEnum {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .SerialDialogCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubSerialResult_18)) as GameEnum);
}
pub static mut HiddenPage_3: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl CCFileClass {
    pub unsafe fn Set_Name(this: *mut Self, mut name: *const libc::c_char) {
        (unsafe {
            let _dst: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
            stub_copy_31(_dst, name, _size)
        });
        (*this).Pos = 0;
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut index: i32 = (house as i32);
        if ((index) < (0)) || ((index) >= (HousesType_HOUSE_COUNT as i32)) {
            index = 0;
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHouses_32))
            [(index) as usize] as *mut HouseClass);
    }
}
pub static mut Messages_21: std::cell::LazyCell<MessagesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: MessagesClass = <MessagesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl MessagesClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut color: i32,
        mut flags: i32,
        mut duration: i32,
        mut x: i32,
        mut y: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .AddMessageCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastMessageColor = color;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastMessageFlags = flags;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastMessageDuration =
            duration;
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
                    .LastMessageText
                    .as_mut_ptr();
            let _size: u32 = (::std::mem::size_of::<[libc::c_char; 160]>() as u32);
            stub_copy_31(_dst, text, _size)
        });
    }
}
pub static mut MPlayerMax_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut MPlayerTColors_23: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [5, 8, 2, 1, 3, 10] });
pub static mut LastMessage_24: std::cell::LazyCell<[libc::c_char; 84]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 84] });
pub static mut MPlayerDescriptions_25: std::cell::LazyCell<[[libc::c_char; 40]; 100]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 40]; 100] });
pub static mut MPlayerScenarios_26: std::cell::LazyCell<DynamicVectorClass_char_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_char_ptr_ = <DynamicVectorClass_char_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MPlayerFilenum_27: std::cell::LazyCell<DynamicVectorClass_int_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_int_ = <DynamicVectorClass_int_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ScenarioName_28: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut StubShapeBufferData_54: std::cell::LazyCell<[libc::c_char; 32768]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32768] });
pub static mut _ShapeBuffer_29: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubShapeBufferData_54)).as_mut_ptr()
    });
pub static mut _ShapeBufferSize_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32768 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct StubMemFile {
    pub Name: [libc::c_char; 64],
    pub Data: [u8; 32768],
    pub Len: i32,
    pub Used: bool,
}
impl Default for StubMemFile {
    fn default() -> Self {
        unsafe {
            StubMemFile {
                Name: [(0 as libc::c_char); 64],
                Data: [0_u8; 32768],
                Len: 0_i32,
                Used: false,
            }
        }
    }
}
pub static mut StubMemFiles_55: std::cell::LazyCell<*mut StubMemFile> =
    std::cell::LazyCell::new(|| unsafe {
        Box::leak(
            (0..16_usize)
                .map(|_| <StubMemFile>::default())
                .collect::<Box<[StubMemFile]>>(),
        )
        .as_mut_ptr()
    });
pub unsafe fn StubFindFile_56(mut name: *const libc::c_char, mut create: bool) -> *mut StubMemFile {
    let mut i: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                .offset((i) as isize))
            .Used)
                && ((libc::strcmp(
                    ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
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
                return (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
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
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                .offset((i) as isize))
            .Used)
            {
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                    .offset((i) as isize))
                .Used = true;
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                    .offset((i) as isize))
                .Len = 0;
                (unsafe {
                    let _dst: *mut libc::c_char =
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                            .offset((i) as isize))
                        .Name
                        .as_mut_ptr();
                    let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
                    stub_copy_31(_dst, name, _size)
                });
                return (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                    .offset((i) as isize)) as *mut StubMemFile);
            }
        }
        i.postfix_inc();
    }
    return std::ptr::null_mut();
}
pub unsafe fn CNC_File_Put_57(mut name: *const libc::c_char, mut data: *const u8, mut len: i32) {
    let mut f: *mut StubMemFile = (unsafe { StubFindFile_56(name, true) });
    if !(!(f).is_null()) {
        return;
    }
    if ((len) > (32768)) {
        len = 32768;
    }
    {
        let mut __tmp_0 = { ((*f).Data.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { (data as *const ::libc::c_void) };
        let mut __tmp_2 = { (len as usize) };
        if __tmp_2 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
        }
        __tmp_0
    };
    (*f).Len = len;
}
pub unsafe fn CNC_File_Get_58(
    mut name: *const libc::c_char,
    mut buf: *mut u8,
    mut cap: i32,
) -> i32 {
    let mut f: *mut StubMemFile = (unsafe { StubFindFile_56(name, false) });
    if !(!(f).is_null()) {
        return -1_i32;
    }
    let mut n: i32 = if (((*f).Len) < (cap)) { (*f).Len } else { cap };
    {
        let mut __tmp_3 = { (buf as *mut ::libc::c_void) };
        let mut __tmp_4 = { ((*f).Data.as_mut_ptr() as *const ::libc::c_void) };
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
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMemFiles_55))
                .offset((i) as isize))
            .Used = false;
        }
        i.postfix_inc();
    }
}
pub unsafe fn CNC_File_Exists_60(mut name: *const libc::c_char) -> i32 {
    return ((!((unsafe { StubFindFile_56(name, false) }).is_null())) as i32);
}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            .FileAvailableCalls
            .postfix_inc();
        return !((unsafe { StubFindFile_56(((*this).Name.as_mut_ptr()).cast_const(), false) })
            .is_null());
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut f: *mut StubMemFile =
            (unsafe { StubFindFile_56(((*this).Name.as_mut_ptr()).cast_const(), false) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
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
                ((*f).Data.as_mut_ptr().offset(((*this).Pos) as isize) as *const ::libc::c_void)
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
}
impl CCFileClass {
    pub unsafe fn Close(this: *mut Self) {
        (*this).Pos = 0;
    }
}
pub unsafe fn WWGetPrivateProfileString_61(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *mut libc::c_char,
) -> i32 {
    let mut found: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut have: bool = false;
    found[(0) as usize] = (0 as libc::c_char);
    if !(profile).is_null() {
        let mut current: [libc::c_char; 64] = [(0 as libc::c_char); 64];
        let mut p: *mut libc::c_char = profile;
        current[(0) as usize] = (0 as libc::c_char);
        'loop_: while ((*p) != 0) {
            let mut line: *mut libc::c_char = p;
            let mut nl: *mut libc::c_char =
                (unsafe { strchr_62(p, (('\n' as libc::c_char) as i32)) });
            let mut saved: libc::c_char = (0 as libc::c_char);
            if !(nl).is_null() {
                saved = (*nl);
                (*nl) = (0 as libc::c_char);
            }
            {
                let mut s: *mut libc::c_char = line;
                'loop_: while ((((*s) as i32) == ((' ' as libc::c_char) as i32))
                    || (((*s) as i32) == (('\t' as libc::c_char) as i32)))
                    || (((*s) as i32) == (('\r' as libc::c_char) as i32))
                {
                    s.postfix_inc();
                }
                if (((*s) as i32) == (('[' as libc::c_char) as i32)) {
                    let mut e: *mut libc::c_char = (unsafe {
                        strchr_62(s.offset((1) as isize), ((']' as libc::c_char) as i32))
                    });
                    if !(e).is_null() {
                        let mut len: usize = ((((e as usize - (s.offset((1) as isize)) as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as usize);
                        if ((len) >= (::std::mem::size_of::<[libc::c_char; 64]>())) {
                            len = (::std::mem::size_of::<[libc::c_char; 64]>() as usize)
                                .wrapping_sub(1_usize);
                        }
                        {
                            let mut __tmp_8 = { (current.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_9 = { (s.offset((1) as isize) as *const ::libc::c_void) };
                            if len != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, len)
                            }
                            __tmp_8
                        };
                        current[(len)] = (0 as libc::c_char);
                    }
                } else if ((!(section).is_null())
                    && ((libc::strcmp((current.as_mut_ptr()).cast_const(), section)) == (0)))
                    && (!(entry).is_null())
                {
                    let mut eq: *mut libc::c_char =
                        (unsafe { strchr_62(s, (('=' as libc::c_char) as i32)) });
                    if !(eq).is_null() {
                        let mut key: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                        let mut klen: usize = ((((eq as usize - s as usize)
                            / ::std::mem::size_of::<libc::c_char>())
                            as i64) as usize);
                        'loop_: while ((klen) > (0_usize))
                            && ((((*s.offset(((klen).wrapping_sub(1_usize)) as isize)) as i32)
                                == ((' ' as libc::c_char) as i32))
                                || (((*s.offset(((klen).wrapping_sub(1_usize)) as isize)) as i32)
                                    == (('\t' as libc::c_char) as i32)))
                        {
                            klen.postfix_dec();
                        }
                        if ((klen) >= (::std::mem::size_of::<[libc::c_char; 128]>())) {
                            klen = (::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                                .wrapping_sub(1_usize);
                        }
                        {
                            let mut __tmp_10 = { (key.as_mut_ptr() as *mut ::libc::c_void) };
                            let mut __tmp_11 = { (s as *const ::libc::c_void) };
                            if klen != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, klen)
                            }
                            __tmp_10
                        };
                        key[(klen)] = (0 as libc::c_char);
                        if ((libc::strcmp((key.as_mut_ptr()).cast_const(), entry)) == (0)) {
                            let mut v: *mut libc::c_char = eq.offset((1) as isize);
                            'loop_: while (((*v) as i32) == ((' ' as libc::c_char) as i32))
                                || (((*v) as i32) == (('\t' as libc::c_char) as i32))
                            {
                                v.postfix_inc();
                            }
                            let mut e2: *mut libc::c_char =
                                v.offset((libc::strlen((v).cast_const())) as isize);
                            'loop_: while ((e2) > (v))
                                && (((((*e2.offset((-1_i32) as isize)) as i32)
                                    == ((' ' as libc::c_char) as i32))
                                    || (((*e2.offset((-1_i32) as isize)) as i32)
                                        == (('\t' as libc::c_char) as i32)))
                                    || (((*e2.offset((-1_i32) as isize)) as i32)
                                        == (('\r' as libc::c_char) as i32)))
                            {
                                (*(*e2.prefix_dec())) = (0 as libc::c_char);
                            }
                            (unsafe {
                                let _dst: *mut libc::c_char = found.as_mut_ptr();
                                let _size: u32 =
                                    (::std::mem::size_of::<[libc::c_char; 512]>() as u32);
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
        let mut src: *const libc::c_char = if have {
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
            (*retbuffer.offset((len) as isize)) = (0 as libc::c_char);
        }
        return len;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Set_Scenario_Name_63(
    mut name: *mut libc::c_char,
    mut scenario: i32,
    mut player: ScenarioPlayerType,
    mut dir: ScenarioDirType,
    mut var: ScenarioVarType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .SetScenarioNameCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastScenarioNum = scenario;
    if !(name).is_null() {
        (unsafe {
            libc::snprintf(
                name as *mut libc::c_char,
                512_usize as usize,
                c"SCEN%03d".as_ptr() as *const libc::c_char,
                (scenario),
            )
        });
    }
}
pub unsafe fn CNC_MPlayer_Random_Set_64(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRandomState_33)) = value;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSimRandomState_34)) = value;
}
pub unsafe fn IRandom_65(mut low: i32, mut high: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .IRandomCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRandomState_33)) =
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRandomState_33)) as u64)
            .wrapping_mul((1103515245_u64 as u64)))
        .wrapping_add((12345_u64 as u64))) as u32);
    if ((high) < (low)) {
        return low;
    }
    return ((low)
        + (((((*std::cell::LazyCell::force_mut(&mut *&raw mut StubRandomState_33)) >> (16))
            & (32767_u32))
            .wrapping_rem(((((high) - (low)) + (1)) as u32))) as i32));
}
pub unsafe fn Sim_IRandom_66(mut low: i32, mut high: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .SimIRandomCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSimRandomState_34)) =
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut StubSimRandomState_34)) as u64)
            .wrapping_mul((1103515245_u64 as u64)))
        .wrapping_add((12345_u64 as u64))) as u32);
    if ((high) < (low)) {
        return low;
    }
    return ((low)
        + (((((*std::cell::LazyCell::force_mut(&mut *&raw mut StubSimRandomState_34)) >> (16))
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
    pub unsafe fn Add(this: *mut Self, mut item: *mut libc::c_char) {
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
    let mut buffer: *mut libc::c_char = std::ptr::null_mut();
    object_unsafe!(file, CCFileClass);
    let mut i: i32 = 0_i32;
    let mut fname: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    (unsafe {
        DynamicVectorClass_char_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScenarios_26)),
        )
    });
    (unsafe {
        DynamicVectorClass_int_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_27)),
        )
    });
    i = 0;
    'loop_: while ((i) < (100)) {
        'for_body: {
            (unsafe {
                Set_Scenario_Name_63(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_28)).as_mut_ptr(),
                    i,
                    ScenarioPlayerType_SCEN_PLAYER_MPLAYER,
                    ScenarioDirType_SCEN_DIR_EAST,
                    ScenarioVarType_SCEN_VAR_A,
                )
            });
            (unsafe {
                sprintf_71(
                    fname.as_mut_ptr(),
                    c"%s.INI".as_ptr(),
                    Box::new([
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_28))
                            .as_mut_ptr())
                        .into(),
                    ]),
                )
            });
            (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
            if (unsafe { CCFileClass::Is_Available(&raw mut file) }) {
                (unsafe {
                    DynamicVectorClass_int_::Add(
                        &raw mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MPlayerFilenum_27,
                        )),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_27)),
            )
        }))
    {
        'for_body: {
            buffer = (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_29));
            {
                let mut __tmp_0 = { (buffer as *mut ::libc::c_void) };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in
                    0..((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_30))
                        as usize)
                {
                    *byte_0.offset(offset as isize) = (('\0' as libc::c_char) as i32) as u8;
                }
                __tmp_0
            };
            (unsafe {
                Set_Scenario_Name_63(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_28)).as_mut_ptr(),
                    (*(unsafe {
                        DynamicVectorClass_int_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerFilenum_27,
                            )),
                            i,
                        )
                    })),
                    ScenarioPlayerType_SCEN_PLAYER_MPLAYER,
                    ScenarioDirType_SCEN_DIR_EAST,
                    ScenarioVarType_SCEN_VAR_A,
                )
            });
            (unsafe {
                sprintf_71(
                    fname.as_mut_ptr(),
                    c"%s.INI".as_ptr(),
                    Box::new([
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_28))
                            .as_mut_ptr())
                        .into(),
                    ]),
                )
            });
            (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (buffer as *mut ::libc::c_void),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_30)) - (1)),
                )
            });
            (unsafe { CCFileClass::Close(&raw mut file) });
            (unsafe {
                WWGetPrivateProfileString_61(
                    c"Basic".as_ptr(),
                    c"Name".as_ptr(),
                    c"Nulls-Ville".as_ptr(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerDescriptions_25))
                        [(i) as usize]
                        .as_mut_ptr(),
                    40,
                    buffer,
                )
            });
            (unsafe {
                DynamicVectorClass_char_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScenarios_26)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerDescriptions_25))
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScenarios_26)),
        )
    });
    (unsafe {
        DynamicVectorClass_int_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_27)),
        )
    });
}
pub unsafe fn Computer_Message_73() {
    let mut color: i32 = 0_i32;
    let mut txt: [libc::c_char; 160] = [(0 as libc::c_char); 160];
    let mut house: HousesType = (0 as libc::c_char);
    let mut ptr: *mut HouseClass = std::ptr::null_mut();
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32)
        < ((HousesType_HOUSE_MULTI1 as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_22))))
    {
        'for_body: {
            ptr = (unsafe { HouseClass::As_Pointer(house) });
            if ((!(!(ptr).is_null())) || ((*ptr).IsHuman != 0)) || ((*ptr).IsDefeated != 0) {
                break 'for_body;
            }
            color = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_23))
                [((*ptr).RemapColor) as usize];
            if ((unsafe { IRandom_65(0, 3) }) == (2)) {
                if ((unsafe { IRandom_65(0, 2) }) == (1)) {
                    (unsafe {
                        Garble_Message_74(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut LastMessage_24))
                                .as_mut_ptr(),
                        )
                    });
                }
                if (libc::strlen(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastMessage_24)).as_mut_ptr())
                        .cast_const(),
                ) != 0)
                {
                    (unsafe {
                        sprintf_71(
                            txt.as_mut_ptr(),
                            c"%s %s".as_ptr(),
                            Box::new([
                                (unsafe { Text_String_0(613) }).into(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastMessage_24))
                                    .as_mut_ptr())
                                .into(),
                            ]),
                        )
                    });
                    (unsafe {
                        MessagesClass::Add_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_21)),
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
                    sprintf_71(
                        txt.as_mut_ptr(),
                        c"%s %s".as_ptr(),
                        Box::new([
                            (unsafe { Text_String_0(613) }).into(),
                            (unsafe { Text_String_0(((614) + (unsafe { IRandom_65(0, 12) }))) })
                                .into(),
                        ]),
                    )
                });
                (unsafe {
                    MessagesClass::Add_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_21)),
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
pub unsafe fn Garble_Message_74(mut buf: *mut libc::c_char) {
    let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    let mut punct: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    let mut p: *mut libc::c_char = std::ptr::null_mut();
    let mut numwords: i32 = 0_i32;
    let mut words: [*mut libc::c_char; 40] = [std::ptr::null_mut(); 40];
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    p = buf
        .offset((libc::strlen((buf).cast_const())) as isize)
        .offset(-((1) as isize));
    'loop_: while true {
        if ((p) < (buf)) {
            break;
        }
        if ((((*p.offset((0) as isize)) as i32) == (('!' as libc::c_char) as i32))
            || (((*p.offset((0) as isize)) as i32) == (('.' as libc::c_char) as i32)))
            || (((*p.offset((0) as isize)) as i32) == (('?' as libc::c_char) as i32))
        {
            p.postfix_dec();
        } else {
            p.postfix_inc();
            break;
        }
        if ((libc::strlen((p).cast_const()))
            >= ((::std::mem::size_of::<[libc::c_char; 20]>() as usize).wrapping_sub(1_usize)))
        {
            break;
        }
    }
    (unsafe { strcpy_40(punct.as_mut_ptr(), (p).cast_const()) });
    (*p.offset((0) as isize)) = (0 as libc::c_char);
    i = 0;
    'loop_: while ((i) < (40)) {
        'for_body: {
            words[(i) as usize] = std::ptr::null_mut();
        }
        i.postfix_inc();
    }
    (unsafe { strcpy_40(txt.as_mut_ptr(), (buf).cast_const()) });
    p = (unsafe { strtok_75(txt.as_mut_ptr(), c" ".as_ptr()) });
    numwords = 0;
    'loop_: while !(p).is_null() {
        words[(numwords) as usize] = p;
        numwords.postfix_inc();
        p = (unsafe { strtok_75(std::ptr::null_mut(), c" ".as_ptr()) });
    }
    (*buf.offset((0) as isize)) = (0 as libc::c_char);
    i = 0;
    'loop_: while ((i) < (numwords)) {
        'for_body: {
            j = (unsafe { Sim_IRandom_66(0, numwords) });
            if (words[(j) as usize]).is_null() {
                i.postfix_dec();
                break 'for_body;
            }
            (unsafe { strcat_76(buf, (words[(j) as usize]).cast_const()) });
            words[(j) as usize] = std::ptr::null_mut();
            if ((i) < ((numwords) - (1))) {
                (unsafe { strcat_76(buf, c" ".as_ptr()) });
            }
        }
        i.postfix_inc();
    }
    (unsafe { strcat_76(buf, (punct.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Surrender_Dialog_77() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4)),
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
    object_unsafe!(
        okbtn,
        TextButtonClass(
            (anon_78_BUTTON_OK as u32),
            37,
            ((((256) | (6)) | (16384)) | (16)),
            d_ok_x,
            d_ok_y,
            d_ok_w,
            d_ok_h
        )
    );
    object_unsafe!(
        cancelbtn,
        TextButtonClass(
            (anon_78_BUTTON_CANCEL as u32),
            27,
            ((((256) | (6)) | (16384)) | (16)),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h
        )
    );
    (unsafe {
        Set_Logic_Page_42(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4)))
    });
    commands = (&mut okbtn as *mut TextButtonClass);
    (unsafe { ControlClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
    display = RedrawType_REDRAW_ALL;
    process = true;
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9)).SurfacesRestored = 0;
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)),
        )
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
            (true as i32),
        )
    });
    (unsafe { MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8))) });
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
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_char_ptr_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_int_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_int_::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubRecord_1);
    std::cell::LazyCell::force(&*&raw const StubKeys_12);
    std::cell::LazyCell::force(&*&raw const StubKeyCount_13);
    std::cell::LazyCell::force(&*&raw const StubKeyIndex_14);
    std::cell::LazyCell::force(&*&raw const StubMainLoopResults_15);
    std::cell::LazyCell::force(&*&raw const StubMainLoopResultCount_16);
    std::cell::LazyCell::force(&*&raw const StubMainLoopResultIndex_17);
    std::cell::LazyCell::force(&*&raw const StubSerialResult_18);
    std::cell::LazyCell::force(&*&raw const StubColorScheme_19);
    std::cell::LazyCell::force(&*&raw const VisiblePage_2);
    std::cell::LazyCell::force(&*&raw const SeenBuff_4);
    std::cell::LazyCell::force(&*&raw const HidPage_5);
    std::cell::LazyCell::force(&*&raw const CCPalette_6);
    std::cell::LazyCell::force(&*&raw const Keyboard_7);
    std::cell::LazyCell::force(&*&raw const Map_8);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_9);
    std::cell::LazyCell::force(&*&raw const Session_10);
    std::cell::LazyCell::force(&*&raw const Ipx_11);
    std::cell::LazyCell::force(&*&raw const StubHouses_32);
    std::cell::LazyCell::force(&*&raw const StubRandomState_33);
    std::cell::LazyCell::force(&*&raw const StubSimRandomState_34);
    std::cell::LazyCell::force(&*&raw const HiddenPage_3);
    std::cell::LazyCell::force(&*&raw const Messages_21);
    std::cell::LazyCell::force(&*&raw const MPlayerMax_22);
    std::cell::LazyCell::force(&*&raw const MPlayerTColors_23);
    std::cell::LazyCell::force(&*&raw const LastMessage_24);
    std::cell::LazyCell::force(&*&raw const MPlayerDescriptions_25);
    std::cell::LazyCell::force(&*&raw const MPlayerScenarios_26);
    std::cell::LazyCell::force(&*&raw const MPlayerFilenum_27);
    std::cell::LazyCell::force(&*&raw const ScenarioName_28);
    std::cell::LazyCell::force(&*&raw const StubShapeBufferData_54);
    std::cell::LazyCell::force(&*&raw const _ShapeBuffer_29);
    std::cell::LazyCell::force(&*&raw const _ShapeBufferSize_30);
    std::cell::LazyCell::force(&*&raw const StubMemFiles_55);
}
