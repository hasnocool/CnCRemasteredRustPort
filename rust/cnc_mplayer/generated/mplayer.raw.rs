extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
                LastFancyText: [(0 as libc::c_char); 64],
            }
        }
    }
}
pub static mut StubRecord_1: std::cell::LazyCell<MplayerStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MplayerStubRecord>::default() });
pub static mut StubKeys_11: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
pub static mut StubKeyCount_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubKeyIndex_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubMainLoopResults_14: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut StubMainLoopResultCount_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubMainLoopResultIndex_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubSerialResult_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut StubColorScheme_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut VisiblePage_2: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_3: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_4: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CCPalette_5: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Keyboard_6: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_7: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut AllSurfaces_8: std::cell::LazyCell<AllSurfacesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Session_9: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionClass = <SessionClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Ipx_10: std::cell::LazyCell<IPXClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: IPXClass = <IPXClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub unsafe fn stub_copy_19(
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
pub unsafe fn Stub_Reset_20() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            as *mut MplayerStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MplayerStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
            as *mut MplayerStubRecord) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_13)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_15)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSerialResult_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubColorScheme_18)) = 3;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_8)).SurfacesRestored = 0;
}
pub unsafe fn Stub_PushKey_21(mut key: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_12)) < (64)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeys_11))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_12)) as usize] = key;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_12)).postfix_inc();
    }
}
pub unsafe fn Stub_ClearKeys_22() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_13)) = 0;
}
pub unsafe fn Stub_SetMainLoopResults_23(mut results: *const i32, mut count: i32) {
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_15)) =
        if ((count) < (16)) { count } else { 16 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_16)) = 0;
    i = 0;
    'loop_: while ((i)
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_15)))
    {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResults_14))
                [(i) as usize] = (*results.offset((i) as isize));
        }
        i.postfix_inc();
    }
}
pub unsafe fn Stub_ListAdd_24(mut list: *mut ListClass, mut text: *const libc::c_char) {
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
        (unsafe { strcpy_25(copy, text) });
        (*list).Items[((*list).ItemCount) as usize] = (copy as *mut ::libc::c_void);
        (*list).ItemCount.postfix_inc();
    }
}
pub unsafe fn Stub_NewNodeName_26(mut name: *const libc::c_char) -> *mut NodeNameType {
    let mut node: *mut NodeNameType = {
        let __p: *mut NodeNameType = Box::leak(Box::new(<NodeNameType>::zero_init()));
        DefaultConstructibleUnsafe::default_constructor(__p);
        __p
    };
    (unsafe {
        let _dst: *mut libc::c_char = (*node).Name.as_mut_ptr();
        let _size: u32 = (::std::mem::size_of::<[libc::c_char; 64]>() as u32);
        stub_copy_19(_dst, name, _size)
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_13))
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyCount_12)))
        {
            let mut key: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeys_11))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_13)) as usize];
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubKeyIndex_13)).postfix_inc();
            return key;
        }
        return 27;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubColorScheme_18));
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
pub unsafe fn Set_Logic_Page_27(page: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_28() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_29() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_30() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Main_Loop_31() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .MainLoopCalls
        .postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_16))
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultCount_15)))
    {
        let mut result: i32 =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResults_14))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_16))
                    as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMainLoopResultIndex_16)).postfix_inc();
        return ((result) != (0));
    }
    return false;
}
pub unsafe fn Load_Title_Page_32(mut _a0: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_33(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastDialogH = h;
}
pub unsafe fn Draw_Caption_34(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionText = text;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1)).LastCaptionW = w;
}
pub unsafe fn Fancy_Text_Print_35(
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37))[(len.postfix_inc()) as usize] =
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37))[(len.postfix_inc()) as usize] =
        ('T' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37))[(len.postfix_inc()) as usize] =
        ('X' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37))[(len.postfix_inc()) as usize] =
        ('T' as libc::c_char);
    'loop_: while ((dlen) > (0_u32)) {
        dlen.postfix_dec();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37))[(len.postfix_inc()) as usize] =
            digits[(dlen) as usize];
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37))[(len) as usize] =
        (0 as libc::c_char);
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buffer_37)).as_mut_ptr()).cast_const();
}
static mut buffer_37: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub unsafe fn Select_Serial_Dialog_38() -> GameEnum {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubRecord_1))
        .SerialDialogCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubSerialResult_17)) as GameEnum);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    object_unsafe!(
        seen_buff_save,
        GraphicBufferClass::construct_1(
            (unsafe {
                GraphicBufferClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
                )
            }),
            (unsafe {
                GraphicBufferClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
                )
            }),
            std::ptr::null_mut()
        )
    );
    let mut num_of_buttons: i32 = ((anon_40_NUM_OF_BUTTONS as i32)
        - (if ((unsafe {
            IPXClass::Is_IPX(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_10)))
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
    object_unsafe!(
        modemserialbtn,
        TextButtonClass(
            (anon_40_BUTTON_MODEMSERIAL as u32),
            187,
            (((256) | (6)) | (16)),
            d_modemserial_x,
            d_modemserial_y,
            d_modemserial_w,
            d_modemserial_h
        )
    );
    object_unsafe!(
        skirmishbtn,
        TextButtonClass(
            (anon_40_BUTTON_SKIRMISH as u32),
            482,
            (((256) | (6)) | (16)),
            d_skirmish_x,
            d_skirmish_y,
            d_skirmish_w,
            d_skirmish_h
        )
    );
    object_unsafe!(
        ipxbtn,
        TextButtonClass(
            (anon_40_BUTTON_IPX as u32),
            188,
            (((256) | (6)) | (16)),
            d_ipx_x,
            d_ipx_y,
            d_ipx_w,
            d_ipx_h
        )
    );
    if !((unsafe {
        IPXClass::Is_IPX(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_10)))
    }) != 0)
    {
        d_cancel_y = d_ipx_y;
        d_dialog_h -= d_cancel_h;
    }
    object_unsafe!(
        cancelbtn,
        TextButtonClass(
            (anon_40_BUTTON_CANCEL as u32),
            19,
            (((256) | (6)) | (16)),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h
        )
    );
    (unsafe {
        Set_Logic_Page_27(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)))
    });
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
            &mut seen_buff_save,
        )
    });
    commands = (&mut modemserialbtn as *mut TextButtonClass);
    (unsafe { ControlClass::Add_Tail(&raw mut skirmishbtn, &mut (*commands)) });
    if ((unsafe {
        IPXClass::Is_IPX(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_10)))
    }) != 0)
    {
        (unsafe { ControlClass::Add_Tail(&raw mut ipxbtn, &mut (*commands)) });
    }
    (unsafe { ControlClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
    curbutton = 0;
    buttons[(0) as usize] = (&mut modemserialbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut skirmishbtn as *mut TextButtonClass);
    if ((unsafe {
        IPXClass::Is_IPX(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_10)))
    }) != 0)
    {
        buttons[(2) as usize] = (&mut ipxbtn as *mut TextButtonClass);
        buttons[(3) as usize] = (&mut cancelbtn as *mut TextButtonClass);
    } else {
        buttons[(2) as usize] = (&mut cancelbtn as *mut TextButtonClass);
    }
    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_6))),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_8)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_8)).SurfacesRestored = 0;
            (unsafe {
                GraphicBufferClass::Blit(
                    &raw mut seen_buff_save,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_2)),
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_5)),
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
                    (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    curbutton.postfix_dec();
                    if ((curbutton) < (0)) {
                        curbutton = ((num_of_buttons) - (1));
                    }
                    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    break 'switch;
                }
                __v if __v == 40 => {
                    (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                    });
                    curbutton.postfix_inc();
                    if ((curbutton) > ((num_of_buttons) - (1))) {
                        curbutton = 0;
                    }
                    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                    (unsafe {
                        ControlClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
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
            (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
            (unsafe { ControlClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize])) });
            curbutton = ((selection) - (anon_40_BUTTON_MODEMSERIAL as i32));
            if ((selection) == (anon_40_BUTTON_CANCEL as i32))
                && (!((unsafe {
                    IPXClass::Is_IPX(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_10)),
                    )
                }) != 0))
            {
                curbutton.postfix_dec();
            }
            (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
            (*buttons[(curbutton) as usize]).IsPressed = (true as u32);
            (unsafe {
                ControlClass::Draw_Me(&raw mut (*buttons[(curbutton) as usize]), (true as i32))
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_9)).Type =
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
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    'loop_: while ((unsafe { ListClass::Count(&raw mut (*list)) }) != 0) {
        item = ((unsafe { ListClass::Get_Item(&raw mut (*list), 0) }) as *mut libc::c_char);
        (unsafe { ListClass::Remove_Item(&raw mut (*list), (item as *mut ::libc::c_void)) });
        {
            let __p = item;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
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
                let __p = (*(unsafe {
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
    object_unsafe!(
        okbtn,
        TextButtonClass(
            (anon_46_BUTTON_OK as u32),
            23,
            (((256) | (6)) | (16)),
            (anon_45_D_OK_X as i32),
            (anon_45_D_OK_Y as i32),
            (anon_45_D_OK_W as i32),
            (anon_45_D_OK_H as i32)
        )
    );
    object_unsafe!(
        cancelbtn,
        TextButtonClass(
            (anon_46_BUTTON_CANCEL as u32),
            19,
            (((256) | (6)) | (16)),
            (anon_45_D_CANCEL_X as i32),
            (anon_45_D_CANCEL_Y as i32),
            (anon_45_D_CANCEL_W as i32),
            (anon_45_D_CANCEL_H as i32)
        )
    );
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 2] = [std::ptr::null_mut(); 2];
    curbutton = 0;
    (unsafe {
        Set_Logic_Page_27(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)))
    });
    commands = (&mut okbtn as *mut TextButtonClass);
    (unsafe { ControlClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
    buttons[(0) as usize] = (&mut okbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut cancelbtn as *mut TextButtonClass);
    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
    let mut retcode: i32 = 0;
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_9)).Type as i32)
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
                    (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    curbutton.postfix_inc();
                    if ((curbutton) > (1)) {
                        curbutton = 0;
                    }
                    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                    break 'switch;
                }
                __v if __v == (37) => {
                    (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    curbutton.postfix_dec();
                    if ((curbutton) < (0)) {
                        curbutton = 1;
                    }
                    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_4)),
        )
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
            (true as i32),
        )
    });
    (unsafe { MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7))) });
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
    object_unsafe!(
        yesbtn,
        TextButtonClass(
            (anon_49_BUTTON_YES as u32),
            13,
            (((256) | (6)) | (16)),
            (anon_48_D_YES_X as i32),
            (anon_48_D_YES_Y as i32),
            (anon_48_D_YES_W as i32),
            (anon_48_D_YES_H as i32)
        )
    );
    object_unsafe!(
        nobtn,
        TextButtonClass(
            (anon_49_BUTTON_NO as u32),
            14,
            (((256) | (6)) | (16)),
            (anon_48_D_NO_X as i32),
            (anon_48_D_NO_Y as i32),
            (anon_48_D_NO_W as i32),
            (anon_48_D_NO_H as i32)
        )
    );
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 2] = [std::ptr::null_mut(); 2];
    curbutton = 0;
    (unsafe {
        Set_Logic_Page_27(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)))
    });
    commands = (&mut yesbtn as *mut TextButtonClass);
    (unsafe { ControlClass::Add_Tail(&raw mut nobtn, &mut (*commands)) });
    buttons[(0) as usize] = (&mut yesbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut nobtn as *mut TextButtonClass);
    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
    let mut retcode: i32 = 0;
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_9)).Type as i32)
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
                    (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    curbutton.postfix_inc();
                    if ((curbutton) > (1)) {
                        curbutton = 0;
                    }
                    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                    break 'switch;
                }
                __v if __v == (37) => {
                    (unsafe { ControlClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                    curbutton.postfix_dec();
                    if ((curbutton) < (0)) {
                        curbutton = 1;
                    }
                    (unsafe { ControlClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_4)),
        )
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
            (true as i32),
        )
    });
    (unsafe { MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7))) });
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
impl DefaultConstructibleUnsafe for DynamicVectorClass_NodeNameType_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("DynamicVectorClass_NodeNameType_ptr_::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubRecord_1);
    std::cell::LazyCell::force(&*&raw const StubKeys_11);
    std::cell::LazyCell::force(&*&raw const StubKeyCount_12);
    std::cell::LazyCell::force(&*&raw const StubKeyIndex_13);
    std::cell::LazyCell::force(&*&raw const StubMainLoopResults_14);
    std::cell::LazyCell::force(&*&raw const StubMainLoopResultCount_15);
    std::cell::LazyCell::force(&*&raw const StubMainLoopResultIndex_16);
    std::cell::LazyCell::force(&*&raw const StubSerialResult_17);
    std::cell::LazyCell::force(&*&raw const StubColorScheme_18);
    std::cell::LazyCell::force(&*&raw const VisiblePage_2);
    std::cell::LazyCell::force(&*&raw const SeenBuff_3);
    std::cell::LazyCell::force(&*&raw const HidPage_4);
    std::cell::LazyCell::force(&*&raw const CCPalette_5);
    std::cell::LazyCell::force(&*&raw const Keyboard_6);
    std::cell::LazyCell::force(&*&raw const Map_7);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_8);
    std::cell::LazyCell::force(&*&raw const Session_9);
    std::cell::LazyCell::force(&*&raw const Ipx_10);
}
