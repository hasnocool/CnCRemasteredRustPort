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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_COUNT: HousesType = 13;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemapControlType {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
    }
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = <RemapControlType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub Idx: i32,
    pub NameBuf: [libc::c_char; 64],
}
impl TechnoTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> *const libc::c_char {
        return (*this).NameBuf.as_ptr();
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 64]);
        (*this).NameBuf[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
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
pub struct InfantryTypeClass {}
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
pub struct AircraftTypeClass {}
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
pub struct UnitTypeClass {}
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
pub struct VesselTypeClass {}
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass_TeamMember {
    pub Class: *const TechnoTypeClass,
    pub Quantity: i32,
}
impl DefaultConstructibleUnsafe for TeamTypeClass_TeamMember {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Quantity).write(0);
    }
}
impl Default for TeamTypeClass_TeamMember {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass_TeamMember = <TeamTypeClass_TeamMember>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub Name: [libc::c_char; 64],
    pub IsActive: bool,
    pub Idx: i32,
    pub ClassCount: i32,
    pub Members: [TeamTypeClass_TeamMember; 5],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).IsActive).write(true);
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Members).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: TeamTypeClass_TeamMember = <TeamTypeClass_TeamMember>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*mut TeamTypeClass , construct_1, value)]
pub struct CCPtr_TeamTypeClass_ {
    pub Ptr: *mut TeamTypeClass,
}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut p: *mut TeamTypeClass) {
        (&raw mut (*this).Ptr).write(p);
    }
}
impl DefaultConstructibleUnsafe for CCPtr_TeamTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
}
impl Default for CCPtr_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TeamTypeClass_ = <CCPtr_TeamTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypesClass {
    pub Count_: i32,
    pub Items: [*mut TeamTypeClass; 16],
}
impl TeamTypesClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> CCPtr_TeamTypeClass_ {
        return {
            let mut __v: CCPtr_TeamTypeClass_ = <CCPtr_TeamTypeClass_>::zero_init();
            CCPtr_TeamTypeClass_::construct_1(&raw mut __v, (*this).Items[(index) as usize]);
            __v
        };
    }
}
impl DefaultConstructibleUnsafe for TeamTypesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
    }
}
impl Default for TeamTypesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypesClass = <TeamTypesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub IsPressed: bool,
    pub OnOff: i32,
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {}
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeDummy_1));
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsPressed).write(false);
        (&raw mut (*this).OnOff).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TListClass_CCPtr_TeamTypeClass__ {
    pub Items: [CCPtr_TeamTypeClass_; 16],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub Tabs: [i32; 4],
}
impl TListClass_CCPtr_TeamTypeClass__ {
    pub unsafe fn Add_Item(this: *mut Self, mut item: CCPtr_TeamTypeClass_) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .AddItemCalls
            .postfix_inc();
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut CCPtr_TeamTypeClass_ {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Set_Selected_Index_6(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
    pub unsafe fn Set_Selected_Index_7(this: *mut Self, mut team: *mut TeamTypeClass) {
        (*this).SelectedIndex = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize].Ptr) == (team)) {
                        (*this).SelectedIndex = i;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Current_Item(this: *mut Self) -> *mut TeamTypeClass {
        if (((*this).SelectedIndex) < (0)) || (((*this).SelectedIndex) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[((*this).SelectedIndex) as usize].Ptr;
    }
    pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .SetTabsCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).Tabs[(i) as usize] = (*tabs.offset((i) as isize));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastTabs
                        [(i) as usize] = (*tabs.offset((i) as isize));
                }
                i.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for TListClass_CCPtr_TeamTypeClass__ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write(std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: CCPtr_TeamTypeClass_ = <CCPtr_TeamTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write([0_i32; 4]);
        (*this).Tabs[(0) as usize] = {
            (*this).Tabs[(1) as usize] = {
                (*this).Tabs[(2) as usize] = {
                    (*this).Tabs[(3) as usize] = 0;
                    (*this).Tabs[(3) as usize]
                };
                (*this).Tabs[(2) as usize]
            };
            (*this).Tabs[(1) as usize]
        };
    }
}
impl Default for TListClass_CCPtr_TeamTypeClass__ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TListClass_CCPtr_TeamTypeClass__ =
                    <TListClass_CCPtr_TeamTypeClass__>::zero_init();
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
    pub ButtonId: i32,
    pub TextId: i32,
    pub TextHash: i64,
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).TextHash).write(0_i64);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_4(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_4(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Data: [u8; 65536],
}
impl GraphicBufferClass {
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 65536]);
        {
            let mut __tmp_0 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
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
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0);
        (&raw mut (*this).MouseQY).write(0);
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
pub struct WWMessageBoxClass {}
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
pub struct MFCD {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapEditClass {
    pub CurTeam: *mut TeamTypeClass,
    pub Changed: i32,
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CurTeam).write(std::ptr::null_mut());
        (&raw mut (*this).Changed).write(0);
    }
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = <MapEditClass>::zero_init();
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
pub struct MapedtmStubRecord {
    pub EditResult: i32,
    pub NewTeamFails: i32,
    pub EditCalls: i32,
    pub LastEditIdx: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub DetachAllCalls: i32,
    pub LastDetachTarget: i64,
    pub MessageBoxCalls: i32,
    pub LastMessage: [libc::c_char; 128],
    pub TeamCountScripted: i32,
    pub InputSeq: [i32; 16],
    pub InputSeqLen: i32,
    pub InputPos: i32,
    pub InputCalls: i32,
    pub CallBackCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub RenderCalls: i32,
    pub DialogBoxCalls: i32,
    pub LastBoxX: i32,
    pub LastBoxY: i32,
    pub LastBoxW: i32,
    pub LastBoxH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaptionText: i32,
    pub FancyCalls: i32,
    pub LastFancyTextHash: i64,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub LastFancyQuant: i32,
    pub MFCDCalls: i32,
    pub LastMFCDName: [libc::c_char; 64],
    pub SetLogicPageCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub SetTabsCalls: i32,
    pub LastTabs: [i32; 4],
    pub SortCalls: i32,
    pub DrawAllCalls: i32,
    pub DisplayCalls: i32,
    pub LastDisplayIdx: i32,
    pub LastDisplayX: i32,
    pub LastDisplayY: i32,
    pub LastDisplayWindow: i32,
    pub LastDisplayHouse: i32,
    pub DrawBoxCalls: i32,
    pub LastDrawBoxX: i32,
    pub LastDrawBoxY: i32,
    pub LastDrawBoxW: i32,
    pub LastDrawBoxH: i32,
    pub LastDrawBoxStyle: i32,
    pub ChangeWindowCalls: i32,
    pub LastChangeWindow: i32,
    pub FillRectCalls: i32,
    pub LastFillX1: i32,
    pub LastFillY1: i32,
    pub LastFillX2: i32,
    pub LastFillY2: i32,
    pub LastFillColor: i32,
    pub TickValue: i32,
}
impl Default for MapedtmStubRecord {
    fn default() -> Self {
        unsafe {
            MapedtmStubRecord {
                EditResult: 0_i32,
                NewTeamFails: 0_i32,
                EditCalls: 0_i32,
                LastEditIdx: 0_i32,
                NewCalls: 0_i32,
                DeleteCalls: 0_i32,
                DetachAllCalls: 0_i32,
                LastDetachTarget: 0_i64,
                MessageBoxCalls: 0_i32,
                LastMessage: [(0 as libc::c_char); 128],
                TeamCountScripted: 0_i32,
                InputSeq: [0_i32; 16],
                InputSeqLen: 0_i32,
                InputPos: 0_i32,
                InputCalls: 0_i32,
                CallBackCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                HidClearCalls: 0_i32,
                FlagRedrawCalls: 0_i32,
                RenderCalls: 0_i32,
                DialogBoxCalls: 0_i32,
                LastBoxX: 0_i32,
                LastBoxY: 0_i32,
                LastBoxW: 0_i32,
                LastBoxH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaptionText: 0_i32,
                FancyCalls: 0_i32,
                LastFancyTextHash: 0_i64,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                LastFancyQuant: 0_i32,
                MFCDCalls: 0_i32,
                LastMFCDName: [(0 as libc::c_char); 64],
                SetLogicPageCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                SetTabsCalls: 0_i32,
                LastTabs: [0_i32; 4],
                SortCalls: 0_i32,
                DrawAllCalls: 0_i32,
                DisplayCalls: 0_i32,
                LastDisplayIdx: 0_i32,
                LastDisplayX: 0_i32,
                LastDisplayY: 0_i32,
                LastDisplayWindow: 0_i32,
                LastDisplayHouse: 0_i32,
                DrawBoxCalls: 0_i32,
                LastDrawBoxX: 0_i32,
                LastDrawBoxY: 0_i32,
                LastDrawBoxW: 0_i32,
                LastDrawBoxH: 0_i32,
                LastDrawBoxStyle: 0_i32,
                ChangeWindowCalls: 0_i32,
                LastChangeWindow: 0_i32,
                FillRectCalls: 0_i32,
                LastFillX1: 0_i32,
                LastFillY1: 0_i32,
                LastFillX2: 0_i32,
                LastFillY2: 0_i32,
                LastFillColor: 0_i32,
                TickValue: 0_i32,
            }
        }
    }
}
pub static mut record_3: std::cell::LazyCell<MapedtmStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapedtmStubRecord>::default() });
pub static mut TeamTable_14: std::cell::LazyCell<[TeamTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TypeTable_15: std::cell::LazyCell<[TechnoTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_16: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_17: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut messageBox_18: std::cell::LazyCell<WWMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <WWMessageBoxClass>::default() });
pub static mut SchemeInstance_19: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuffStorage_20: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut ColorRemaps_0: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TeamTypes_2: std::cell::LazyCell<TeamTypesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TeamTypesClass = <TeamTypesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SchemeDummy_1: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_19))
            as *mut RemapControlType)
    });
pub static mut SysMemPage_5: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_6: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_7: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_17))
            as *mut GraphicViewPortClass)
    });
pub static mut SeenBuff_8: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_20)).as_mut_ptr()
            as *mut ::libc::c_void)
    });
pub static mut Keyboard_9: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_16))
            as *mut KeyboardClass)
    });
pub static mut WindowList_10: std::cell::LazyCell<[[i32; 4]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 4]; 16] });
pub static mut WinW_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 640 });
pub static mut WinH_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 400 });
pub static mut TickCount_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn hash_cstr_4(mut s: *const libc::c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
impl TeamTypeClass {
    pub unsafe fn operator_new(mut size: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .NewCalls
            .postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).NewTeamFails != 0) {
            return std::ptr::null_mut();
        }
        return libcc2rs::malloc_unsafe(size);
    }
}
impl TeamTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .DeleteCalls
            .postfix_inc();
        libcc2rs::free_unsafe(ptr);
    }
}
impl TeamTypeClass {
    pub unsafe fn Edit(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .EditCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastEditIdx = (*this).Idx;
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).EditResult) != (0));
    }
}
impl TeamTypeClass {
    pub unsafe fn As_Target(this: *mut Self) -> i32 {
        return ((1000) + ((*this).Idx));
    }
}
impl TechnoTypeClass {
    pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .DisplayCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDisplayIdx = (*this).Idx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDisplayX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDisplayY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDisplayWindow = window;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDisplayHouse =
            (house as i32);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))[(id) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
            [((3) + (id)) as usize];
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
            [(((3) + (2)) + (id)) as usize];
    }
}
impl VesselTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
            [((((3) + (2)) + (4)) + (id)) as usize];
    }
}
pub unsafe fn PNBubble_Sort_21(mut arr: *mut CCPtr_TeamTypeClass_, mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .SortCalls
        .postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (((j) + (1)) < ((count) - (i))) {
                        'for_body: {
                            let mut a: *const libc::c_char = if !((*arr.offset((j) as isize)).Ptr)
                                .is_null()
                            {
                                ((*(*arr.offset((j) as isize)).Ptr).Name.as_mut_ptr()).cast_const()
                            } else {
                                c"".as_ptr()
                            };
                            let mut b: *const libc::c_char =
                                if !((*arr.offset(((j) + (1)) as isize)).Ptr).is_null() {
                                    ((*(*arr.offset(((j) + (1)) as isize)).Ptr).Name.as_mut_ptr())
                                        .cast_const()
                                } else {
                                    c"".as_ptr()
                                };
                            if ((libc::strcmp(a, b)) > (0)) {
                                let mut tmp: CCPtr_TeamTypeClass_ = (*arr.offset((j) as isize));
                                (*arr.offset((j) as isize)) = (*arr.offset(((j) + (1)) as isize));
                                (*arr.offset(((j) + (1)) as isize)) = tmp;
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl TextButtonClass {}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputSeqLen))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputSeq
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .AddTailCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .HidClearCalls
            .postfix_inc();
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .RenderCalls
            .postfix_inc();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFillX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFillY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFillX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFillY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFillColor = color;
    }
}
pub unsafe fn Get_Mouse_X_22() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))).MouseQX;
}
pub unsafe fn Get_Mouse_Y_23() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))).MouseQY;
}
pub unsafe fn Set_Logic_Page_24(mut page: *mut ::libc::c_void) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .SetLogicPageCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8));
}
pub unsafe fn fancy_record_25(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFancyTextHash = text_hash;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFancyFlags = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_26(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_25((text as i64), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_27(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_25((unsafe { hash_cstr_4(text) }), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_28(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe { fancy_record_25((unsafe { hash_cstr_4(text) }), x, y, back, flags, quant) });
}
pub unsafe fn Dialog_Box_29(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastBoxH = h;
}
pub unsafe fn Draw_Caption_30(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastCaptionText = text;
}
pub unsafe fn Draw_Box_31(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .DrawBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDrawBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDrawBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDrawBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDrawBoxH = h;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window_32(mut window: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .ChangeWindowCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastChangeWindow = window;
}
pub unsafe fn Hide_Mouse_33() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_34() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_35() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw_36(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Detach_This_From_All_37(mut target: i32, mut all: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        .DetachAllCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).LastDetachTarget = (target as i64);
}
impl WWMessageBoxClass {
    pub unsafe fn Process_1(this: *mut Self, mut message: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
                    .LastMessage
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }),
            )
        });
    }
}
impl WWMessageBoxClass {
    pub unsafe fn Process_2(this: *mut Self, mut message: i32, mut button: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
                    .LastMessage
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"MSG %d".as_ptr() as *const libc::c_char,
                (message),
            )
        });
    }
}
pub unsafe fn WWMessageBox_38() -> *mut WWMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_18));
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            .MFCDCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
                    .LastMFCDName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                }),
            )
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_20)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
pub unsafe fn CNC_MAPEDTM_Record_Get_39() -> *mut MapedtmStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
        as *mut MapedtmStubRecord);
}
pub unsafe fn CNC_MAPEDTM_Record_Reset_40() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            as *mut MapedtmStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedtmStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3))
            as *mut MapedtmStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TeamTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_16))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_16))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_10)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_10)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(i) as usize].Idx =
                    i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(i) as usize]
                    .IsActive = true;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Items[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_11)) = 640;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_12)) = 400;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_13)) = 0;
}
pub unsafe fn CNC_MAPEDTM_Edit_Set_41(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).EditResult = result;
}
pub unsafe fn CNC_MAPEDTM_NewFails_Set_42(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).NewTeamFails = value;
}
pub unsafe fn CNC_MAPEDTM_Input_Set_43(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputSeqLen))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDTM_Input_Clear_44() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputSeqLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).InputPos = 0;
}
pub unsafe fn CNC_MAPEDTM_Tick_Set_45(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_3)).TickValue = value;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_13)) = value;
}
pub unsafe fn CNC_MAPEDTM_Mouse_Set_46(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_16)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_16)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDTM_Win_Set_47(mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_11)) = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_12)) = h;
}
pub unsafe fn CNC_MAPEDTM_Team_Set_48(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TeamTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(idx) as usize]
            as *mut TeamTypeClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*t).IsActive = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 1 => {
                (*t).ClassCount = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*t).Members[(0) as usize].Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 3 => {
                (*t).Members[(0) as usize].Quantity = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*t).Members[(1) as usize].Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 5 => {
                (*t).Members[(1) as usize].Quantity = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*t).Members[(2) as usize].Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 7 => {
                (*t).Members[(2) as usize].Quantity = (value as i32);
                break 'switch;
            }
            __v if __v == 8 => {
                (*t).Members[(3) as usize].Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 9 => {
                (*t).Members[(3) as usize].Quantity = (value as i32);
                break 'switch;
            }
            __v if __v == 10 => {
                (*t).Members[(4) as usize].Class =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 11 => {
                (*t).Members[(4) as usize].Quantity = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Count_)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Items[(idx) as usize] = t;
    }
}
pub unsafe fn CNC_MAPEDTM_TeamName_Set_49(mut idx: i32, mut name: *const libc::c_char) {
    if !(name).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(idx) as usize]
                    .Name
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Count_)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)).Items[(idx) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(idx) as usize]
                as *mut TeamTypeClass);
    }
}
pub unsafe fn CNC_MAPEDTM_Team_Get_50(mut idx: i32, mut field: i32) -> i64 {
    let mut t: *mut TeamTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(idx) as usize]
            as *mut TeamTypeClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                return (if (*t).IsActive { 1 } else { 0 } as i64);
            }
            __v if __v == 1 => {
                return ((*t).ClassCount as i64);
            }
            __v if __v == 2 => {
                return (if !((*t).Members[(0) as usize].Class).is_null() {
                    (*(*t).Members[(0) as usize].Class).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 3 => {
                return ((*t).Members[(0) as usize].Quantity as i64);
            }
            __v if __v == 4 => {
                return (if !((*t).Members[(1) as usize].Class).is_null() {
                    (*(*t).Members[(1) as usize].Class).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 5 => {
                return ((*t).Members[(1) as usize].Quantity as i64);
            }
            __v if __v == 6 => {
                return (if !((*t).Members[(2) as usize].Class).is_null() {
                    (*(*t).Members[(2) as usize].Class).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 7 => {
                return ((*t).Members[(2) as usize].Quantity as i64);
            }
            __v if __v == 8 => {
                return (if !((*t).Members[(3) as usize].Class).is_null() {
                    (*(*t).Members[(3) as usize].Class).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 9 => {
                return ((*t).Members[(3) as usize].Quantity as i64);
            }
            __v if __v == 10 => {
                return (if !((*t).Members[(4) as usize].Class).is_null() {
                    (*(*t).Members[(4) as usize].Class).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 11 => {
                return ((*t).Members[(4) as usize].Quantity as i64);
            }
            _ => {
                return 0_i64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_MAPEDTM_Team_Ptr_51(mut idx: i32) -> *mut TeamTypeClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_14))[(idx) as usize]
        as *mut TeamTypeClass);
}
pub unsafe fn CNC_MAPEDTM_TypeName_Set_52(mut global_idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((global_idx) >= (0))) && ((global_idx) < (16)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_15))
                    [(global_idx) as usize]
                    .NameBuf
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl MapEditClass {
    pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const libc::c_char) {
        let mut rc: i32 = 0_i32;
        'loop_: while true {
            rc = (unsafe { MapEditClass::Select_Team(this, caption) });
            if ((rc) == (0)) {
                break;
            } else {
                if ((rc) == (1)) && (!((*this).CurTeam).is_null()) {
                    if (unsafe { TeamTypeClass::Edit(&raw mut (*(*this).CurTeam)) }) {
                        (*this).Changed = 1;
                    }
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_6)),
                        )
                    });
                    (unsafe { Flag_To_Redraw_36(true) });
                    (unsafe { MouseClass::Render(this) });
                } else {
                    if ((rc) == (2)) {
                        (*this).CurTeam = {
                            let __p: *mut TeamTypeClass =
                                Box::leak(Box::new(<TeamTypeClass>::zero_init()));
                            DefaultConstructibleUnsafe::default_constructor(__p);
                            __p
                        };
                        if !((*this).CurTeam).is_null() {
                            if !(unsafe { TeamTypeClass::Edit(&raw mut (*(*this).CurTeam)) }) {
                                {
                                    let __p = (*this).CurTeam;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                                (*this).CurTeam = std::ptr::null_mut();
                            } else {
                                (*this).Changed = 1;
                            }
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_6,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_36(true) });
                            (unsafe { MouseClass::Render(this) });
                        } else {
                            (unsafe {
                                WWMessageBoxClass::Process_1(
                                    &raw mut (*(unsafe { WWMessageBox_38() })),
                                    c"No more teams available.".as_ptr(),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_6,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_36(true) });
                            (unsafe { MouseClass::Render(this) });
                        }
                    } else {
                        if ((rc) == (3)) {
                            if !((*this).CurTeam).is_null() {
                                (unsafe {
                                    Detach_This_From_All_37(
                                        (unsafe {
                                            TeamTypeClass::As_Target(&raw mut (*(*this).CurTeam))
                                        }),
                                        true,
                                    )
                                });
                                {
                                    let __p = (*this).CurTeam;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };
                                (*this).CurTeam = std::ptr::null_mut();
                            }
                        }
                    }
                }
            };
        }
    }
}
impl MapEditClass {
    pub unsafe fn Select_Team(this: *mut Self, mut _a0: *const libc::c_char) -> i32 {
        let mut edit_team: bool = false;
        let mut new_team: bool = false;
        let mut del_team: bool = false;
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        object_unsafe!(
            teamlist,
            TListClass_CCPtr_TeamTypeClass__::construct_1(
                (anon_54_TEAM_LIST as i32),
                (anon_53_D_LIST_X as i32),
                (anon_53_D_LIST_Y as i32),
                (anon_53_D_LIST_W as i32),
                (anon_53_D_LIST_H as i32),
                ((8) | (32)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            editbtn,
            TextButtonClass::construct_3(
                (anon_54_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                16,
                (anon_53_D_EDIT_X as i32),
                (anon_53_D_EDIT_Y as i32),
                (anon_53_D_EDIT_W as i32)
            )
        );
        object_unsafe!(
            newbtn,
            TextButtonClass::construct_3(
                (anon_54_BUTTON_NEW as i32),
                c"New".as_ptr(),
                16,
                (anon_53_D_NEW_X as i32),
                (anon_53_D_NEW_Y as i32),
                (anon_53_D_NEW_W as i32)
            )
        );
        object_unsafe!(
            deletebtn,
            TextButtonClass::construct_3(
                (anon_54_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                16,
                (anon_53_D_DELETE_X as i32),
                (anon_53_D_DELETE_Y as i32),
                (anon_53_D_DELETE_W as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_3(
                (anon_54_BUTTON_OK as i32),
                c"OK".as_ptr(),
                16,
                (anon_53_D_OK_X as i32),
                (anon_53_D_OK_Y as i32),
                (anon_53_D_OK_W as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_24((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)))
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamTypesClass::Count(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        TListClass_CCPtr_TeamTypeClass__::Add_Item(
                            &raw mut teamlist,
                            (unsafe {
                                TeamTypesClass::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_2,
                                    )),
                                    index,
                                )
                            }),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        (unsafe {
            let _arr: *mut CCPtr_TeamTypeClass_ = (&mut (*(unsafe {
                TListClass_CCPtr_TeamTypeClass__::operator_index(&raw mut teamlist, 0)
            })) as *mut CCPtr_TeamTypeClass_);
            let _count: i32 =
                (unsafe { TListClass_CCPtr_TeamTypeClass__::Count(&raw mut teamlist) });
            PNBubble_Sort_21(_arr, _count)
        });
        if (!(!((*this).CurTeam).is_null())) || (!((*(*this).CurTeam).IsActive)) {
            (*this).CurTeam = std::ptr::null_mut();
        }
        if !((*this).CurTeam).is_null() {
            (unsafe {
                TListClass_CCPtr_TeamTypeClass__::Set_Selected_Index_7(
                    &raw mut teamlist,
                    (*this).CurTeam,
                )
            });
            (*this).CurTeam =
                (unsafe { TListClass_CCPtr_TeamTypeClass__::Current_Item(&raw mut teamlist) });
        } else {
            (unsafe {
                TListClass_CCPtr_TeamTypeClass__::Set_Selected_Index_6(&raw mut teamlist, 0)
            });
            if ((unsafe {
                TeamTypesClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_2)),
                )
            }) != 0)
            {
                (*this).CurTeam =
                    (unsafe { TListClass_CCPtr_TeamTypeClass__::Current_Item(&raw mut teamlist) });
            }
        }
        commands = (&mut teamlist as *mut TListClass_CCPtr_TeamTypeClass__);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe {
            TListClass_CCPtr_TeamTypeClass__::Set_Tabs(
                &raw mut teamlist,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut tabs_55)).as_mut_ptr(),
            )
        });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back_35() });
            if display {
                (unsafe { Hide_Mouse_33() });
                (unsafe {
                    Dialog_Box_29(
                        (anon_53_D_DIALOG_X as i32),
                        (anon_53_D_DIALOG_Y as i32),
                        (anon_53_D_DIALOG_W as i32),
                        (anon_53_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_30(
                        200,
                        (anon_53_D_DIALOG_X as i32),
                        (anon_53_D_DIALOG_Y as i32),
                        (anon_53_D_DIALOG_W as i32),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                (unsafe { Show_Mouse_34() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_54_TEAM_LIST as i32) | (32768)) => {
                        (*this).CurTeam = (unsafe {
                            TListClass_CCPtr_TeamTypeClass__::Current_Item(&raw mut teamlist)
                        });
                        break 'switch;
                    }
                    __v if __v == ((anon_54_BUTTON_EDIT as i32) | (32768)) => {
                        if ((unsafe { TListClass_CCPtr_TeamTypeClass__::Count(&raw mut teamlist) })
                            != 0)
                        {
                            process = false;
                            edit_team = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_54_BUTTON_NEW as i32) | (32768)) => {
                        process = false;
                        new_team = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_54_BUTTON_DELETE as i32) | (32768)) => {
                        process = false;
                        del_team = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_54_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_6)),
            )
        });
        (unsafe { Flag_To_Redraw_36(true) });
        (unsafe { MouseClass::Render(this) });
        if edit_team {
            return (1);
        }
        if new_team {
            return (2);
        }
        if del_team {
            return (3);
        }
        return (0);
    }
}
pub type anon_53 = u32;
pub const anon_53_D_DIALOG_W: anon_53 = 400;
pub const anon_53_D_DIALOG_H: anon_53 = 250;
pub const anon_53_D_DIALOG_X: anon_53 = 0;
pub const anon_53_D_DIALOG_Y: anon_53 = 0;
pub const anon_53_D_TXT8_H: anon_53 = 11;
pub const anon_53_D_MARGIN: anon_53 = 25;
pub const anon_53_D_LIST_W: anon_53 = 330;
pub const anon_53_D_LIST_X: anon_53 = 35;
pub const anon_53_D_LIST_Y: anon_53 = 20;
pub const anon_53_D_LIST_H: anon_53 = 180;
pub const anon_53_BUTTON_W: anon_53 = 45;
pub const anon_53_BUTTON_H: anon_53 = 9;
pub const anon_53_D_EDIT_W: anon_53 = 45;
pub const anon_53_D_EDIT_H: anon_53 = 9;
pub const anon_53_D_EDIT_X: anon_53 = 155;
pub const anon_53_D_EDIT_Y: anon_53 = 221;
pub const anon_53_D_NEW_W: anon_53 = 45;
pub const anon_53_D_NEW_H: anon_53 = 9;
pub const anon_53_D_NEW_X: anon_53 = 210;
pub const anon_53_D_NEW_Y: anon_53 = 221;
pub const anon_53_D_DELETE_W: anon_53 = 45;
pub const anon_53_D_DELETE_H: anon_53 = 9;
pub const anon_53_D_DELETE_X: anon_53 = 265;
pub const anon_53_D_DELETE_Y: anon_53 = 221;
pub const anon_53_D_OK_W: anon_53 = 45;
pub const anon_53_D_OK_H: anon_53 = 9;
pub const anon_53_D_OK_X: anon_53 = 320;
pub const anon_53_D_OK_Y: anon_53 = 221;
pub const anon_53_TEAMTXT_LEN: anon_53 = 43;
pub type anon_54 = u32;
pub const anon_54_TEAM_LIST: anon_54 = 100;
pub const anon_54_BUTTON_EDIT: anon_54 = 101;
pub const anon_54_BUTTON_NEW: anon_54 = 102;
pub const anon_54_BUTTON_DELETE: anon_54 = 103;
pub const anon_54_BUTTON_OK: anon_54 = 104;
static mut tabs_55: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [35, 60, 80, 100] });
pub type anon_56 = u32;
pub const anon_56_D_DIALOG_W: anon_56 = 640;
pub const anon_56_D_DIALOG_X: anon_56 = 0;
pub const anon_56_D_DIALOG_CX: anon_56 = 320;
pub const anon_56_D_TXT6_H: anon_56 = 7;
pub const anon_56_D_MARGIN: anon_56 = 7;
pub const anon_56_D_PICTURE_W: anon_56 = 64;
pub const anon_56_D_PICTURE_H: anon_56 = 48;
pub const anon_56_D_ROW_H: anon_56 = 51;
pub const anon_56_D_OK_W: anon_56 = 50;
pub const anon_56_D_OK_H: anon_56 = 9;
pub const anon_56_D_OK_X: anon_56 = 265;
pub const anon_56_D_OK_Y: anon_56 = 0;
pub const anon_56_D_CANCEL_W: anon_56 = 50;
pub const anon_56_D_CANCEL_H: anon_56 = 9;
pub const anon_56_D_CANCEL_X: anon_56 = 325;
pub const anon_56_D_CANCEL_Y: anon_56 = 0;
impl MapEditClass {
    pub unsafe fn Team_Members(this: *mut Self, mut house: HousesType) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut teamclass: *mut *const TechnoTypeClass = std::ptr::null_mut();
        let mut teamcount: *mut i32 = std::ptr::null_mut();
        let mut numcols: i32 = 0_i32;
        let mut numrows: i32 = 0_i32;
        let mut dlg_y: i32 = 0_i32;
        let mut dlg_h: i32 = 0_i32;
        let mut msg_y: i32 = 0_i32;
        let mut curclass: i32 = -1_i32;
        let mut numclasses: i32 = 0_i32;
        let mut maxclasses: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut lheld: i32 = 0;
        let mut rheld: i32 = 0;
        let mut tdelay: [i32; 3] = [5, 20, 0];
        let mut tindex: i32 = 0;
        let mut heldtime: i32 = 0_i32;
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_57_BUTTON_OK as i32),
                100,
                (((1) | (8)) | (32)),
                (anon_56_D_OK_X as i32),
                (anon_56_D_OK_Y as i32),
                (anon_56_D_OK_W as i32),
                (anon_56_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_57_BUTTON_CANCEL as i32),
                101,
                (((1) | (8)) | (32)),
                (anon_56_D_CANCEL_X as i32),
                (anon_56_D_CANCEL_Y as i32),
                (anon_56_D_CANCEL_W as i32),
                (anon_56_D_CANCEL_H as i32)
            )
        );
        teamclass = ((unsafe {
            GraphicBufferClass::Get_Buffer(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_5)),
            )
        }) as *mut *const TechnoTypeClass);
        teamcount = ((unsafe {
            GraphicBufferClass::Get_Buffer(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SysMemPage_5)),
            )
        }) as *mut i32)
            .offset(
                ((16_usize).wrapping_mul((::std::mem::size_of::<*mut TechnoTypeClass>() as usize)))
                    as isize,
            );
        i = 0;
        {
            let mut i_id: i32 = 0;
            'loop_: while ((i_id) < (3)) {
                'for_body: {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { InfantryTypeClass::As_Reference(i_id) });
                    i.postfix_inc();
                }
                i_id.postfix_inc();
            }
        }
        {
            let mut a_id: i32 = 0;
            'loop_: while ((a_id) < (2)) {
                'for_body: {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { AircraftTypeClass::As_Reference(a_id) });
                    i.postfix_inc();
                }
                a_id.postfix_inc();
            }
        }
        {
            let mut u_id: i32 = 0;
            'loop_: while ((u_id) < (4)) {
                'for_body: {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { UnitTypeClass::As_Reference(u_id) });
                    i.postfix_inc();
                }
                u_id.postfix_inc();
            }
        }
        {
            let mut v_id: i32 = 0;
            'loop_: while ((v_id) < (2)) {
                'for_body: {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { VesselTypeClass::As_Reference(v_id) });
                    i.postfix_inc();
                }
                v_id.postfix_inc();
            }
        }
        maxclasses = i;
        j = 0;
        'loop_: while ((j) < (maxclasses)) {
            'for_body: {
                (*teamcount.offset((j) as isize)) = 0;
            }
            j.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < ((*(*this).CurTeam).ClassCount)) {
            'for_body: {
                j = 0;
                'loop_: while ((j) < (maxclasses)) {
                    'for_body: {
                        if (((*(*this).CurTeam).Members[(i) as usize].Class)
                            == (*teamclass.offset((j) as isize)))
                        {
                            (*teamcount.offset((j) as isize)) =
                                (*(*this).CurTeam).Members[(i) as usize].Quantity;
                            break 'loop_;
                        }
                    }
                    j.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        numclasses = (*(*this).CurTeam).ClassCount;
        numcols = (((anon_56_D_DIALOG_W as i32) - (16)) / (anon_56_D_PICTURE_W as i32));
        numrows = ((((maxclasses) + (numcols)) - (1)) / (numcols));
        dlg_h = 400;
        dlg_y = 0;
        msg_y = ((((dlg_y) + (dlg_h)) - (26)) - (15));
        okbtn.Y =
            (((((dlg_y) + (dlg_h)) - (anon_56_D_MARGIN as i32)) - (anon_56_D_OK_H as i32)) - (15));
        cancelbtn.Y = (((((dlg_y) + (dlg_h)) - (anon_56_D_MARGIN as i32))
            - (anon_56_D_CANCEL_H as i32))
            - (15));
        (unsafe {
            Set_Logic_Page_24((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)))
        });
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            (unsafe { Call_Back_35() });
            if (display != 0) {
                (unsafe { Hide_Mouse_33() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_29(
                            (anon_56_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_56_D_DIALOG_W as i32),
                            dlg_h,
                        )
                    });
                    (unsafe {
                        Draw_Caption_30(
                            201,
                            (anon_56_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_56_D_DIALOG_W as i32),
                        )
                    });
                    i = 0;
                    'loop_: while ((i) < (maxclasses)) {
                        'for_body: {
                            (unsafe {
                                let _ptr: *const TechnoTypeClass =
                                    (*teamclass.offset((i) as isize));
                                let _index: i32 = i;
                                let _quant: i32 = (*teamcount.offset((i) as isize));
                                MapEditClass::Draw_Member(this, _ptr, _index, _quant, house)
                            });
                        }
                        i.postfix_inc();
                    }
                    if ((curclass as u32) < (maxclasses as u32)) {
                        (unsafe {
                            Fancy_Text_Print_27(
                                (unsafe {
                                    TechnoTypeClass::Full_Name(
                                        &raw const (*(*teamclass.offset((curclass) as isize))),
                                    )
                                }),
                                ((anon_56_D_DIALOG_X as i32) + ((anon_56_D_DIALOG_W as i32) / (2))),
                                msg_y,
                                (&mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut ColorRemaps_0,
                                ))[(7) as usize]
                                    as *mut RemapControlType),
                                0,
                                (((1) | (8)) | (32)),
                            )
                        });
                    }
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_34() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == (513) => {
                        if ((curclass) >= (0)) && ((curclass) < (maxclasses)) {
                            lheld = 1;
                            tindex = 2;
                            heldtime = 0;
                        }
                        break 'switch;
                    }
                    __v if __v == (514) => {
                        if ((curclass) >= (0)) && ((curclass) < (maxclasses)) {
                            rheld = 1;
                            tindex = 2;
                            heldtime = 0;
                        }
                        break 'switch;
                    }
                    __v if __v == ((513) | (16384)) => {
                        lheld = 0;
                        break 'switch;
                    }
                    __v if __v == ((514) | (16384)) => {
                        rheld = 0;
                        break 'switch;
                    }
                    __v if __v == ((anon_57_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_57_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        i = (((((unsafe { Get_Mouse_X_22() }) - (32))
                            - (anon_56_D_DIALOG_X as i32))
                            / (anon_56_D_PICTURE_W as i32))
                            + ((((unsafe { Get_Mouse_Y_23() }) - (((dlg_y) + (8)) + (11)))
                                / (anon_56_D_ROW_H as i32))
                                * (numcols)));
                        if ((i) != (curclass)) {
                            curclass = i;
                            (unsafe { Hide_Mouse_33() });
                            (unsafe {
                                let _y1: i32 = msg_y;
                                let _y2: i32 = ((msg_y) + (anon_56_D_TXT6_H as i32));
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_7,
                                    ))),
                                    ((anon_56_D_DIALOG_X as i32) + (32)),
                                    _y1,
                                    (((anon_56_D_DIALOG_X as i32) + (anon_56_D_DIALOG_W as i32))
                                        - (64)),
                                    _y2,
                                    0,
                                )
                            });
                            if ((curclass as u32) < (maxclasses as u32)) {
                                (unsafe {
                                    Fancy_Text_Print_27(
                                        (unsafe {
                                            TechnoTypeClass::Full_Name(
                                                &raw const (*(*teamclass
                                                    .offset((curclass) as isize))),
                                            )
                                        }),
                                        ((anon_56_D_DIALOG_X as i32)
                                            + ((anon_56_D_DIALOG_W as i32) / (2))),
                                        msg_y,
                                        scheme,
                                        0,
                                        (((1) | (8)) | (32)),
                                    )
                                });
                            }
                            lheld = 0;
                            rheld = 0;
                            (unsafe { Show_Mouse_34() });
                        }
                        break 'switch;
                    }
                }
            };
            if (lheld != 0) {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_13)) - (heldtime))
                    > (tdelay[(tindex) as usize]))
                {
                    heldtime = (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_13));
                    if (tindex != 0) {
                        tindex.postfix_dec();
                    }
                    if ((*teamcount.offset((curclass) as isize)) == (0)) {
                        if ((numclasses)
                            == (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32))
                        {
                            continue 'loop_;
                        }
                        numclasses.postfix_inc();
                    }
                    (*teamcount.offset((curclass) as isize)).postfix_inc();
                    (unsafe {
                        let _ptr: *const TechnoTypeClass = (*teamclass.offset((curclass) as isize));
                        let _index: i32 = curclass;
                        let _quant: i32 = (*teamcount.offset((curclass) as isize));
                        MapEditClass::Draw_Member(this, _ptr, _index, _quant, house)
                    });
                }
            } else {
                if (rheld != 0) {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_13))
                        - (heldtime))
                        > (tdelay[(tindex) as usize]))
                    {
                        if (tindex != 0) {
                            tindex.postfix_dec();
                        }
                        heldtime = (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_13));
                        if ((*teamcount.offset((curclass) as isize)) > (0)) {
                            (*teamcount.offset((curclass) as isize)).postfix_dec();
                            if ((*teamcount.offset((curclass) as isize)) == (0)) {
                                numclasses.postfix_dec();
                            }
                        }
                        (unsafe {
                            let _ptr: *const TechnoTypeClass =
                                (*teamclass.offset((curclass) as isize));
                            let _index: i32 = curclass;
                            let _quant: i32 = (*teamcount.offset((curclass) as isize));
                            MapEditClass::Draw_Member(this, _ptr, _index, _quant, house)
                        });
                    }
                }
            }
        }
        if !(cancel) {
            (*(*this).CurTeam).ClassCount = numclasses;
            i = 0;
            j = 0;
            'loop_: while ((j) < (maxclasses)) {
                'for_body: {
                    if ((*teamcount.offset((j) as isize)) > (0)) {
                        (*(*this).CurTeam).Members[(i) as usize].Quantity =
                            (*teamcount.offset((j) as isize));
                        (*(*this).CurTeam).Members[(i) as usize].Class =
                            (*teamclass.offset((j) as isize));
                        i.postfix_inc();
                    }
                }
                j.postfix_inc();
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_6)),
            )
        });
        (unsafe { Flag_To_Redraw_36(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        return (0);
    }
}
pub type anon_57 = u32;
pub const anon_57_BUTTON_OK: anon_57 = 100;
pub const anon_57_BUTTON_CANCEL: anon_57 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
impl MapEditClass {
    pub unsafe fn Draw_Member(
        this: *mut Self,
        mut ptr: *const TechnoTypeClass,
        mut index: i32,
        mut quant: i32,
        mut house: HousesType,
    ) {
        let mut numcols: i32 =
            (((anon_56_D_DIALOG_W as i32) - (64)) / (anon_56_D_PICTURE_W as i32));
        let mut col: i32 = ((index) % (numcols));
        let mut row: i32 = ((index) / (numcols));
        let mut dlg_y: i32 = 0;
        let mut x: i32 =
            (((anon_56_D_DIALOG_X as i32) + (32)) + ((col) * (anon_56_D_PICTURE_W as i32)));
        let mut y: i32 = ((((dlg_y) + (8)) + (13)) + ((row) * (anon_56_D_ROW_H as i32)));
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_10))[(7) as usize]
            [(0) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_10))[(7) as usize]
            [(1) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_10))[(7) as usize]
            [(2) as usize] = (anon_56_D_PICTURE_W as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_10))[(7) as usize]
            [(3) as usize] = (anon_56_D_PICTURE_H as i32);
        (unsafe { Change_Window_32(7) });
        (unsafe { Hide_Mouse_33() });
        (unsafe {
            Draw_Box_31(
                x,
                y,
                (anon_56_D_PICTURE_W as i32),
                (anon_56_D_PICTURE_H as i32),
                1,
                true,
            )
        });
        (unsafe {
            TechnoTypeClass::Display(
                &raw const (*ptr),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_11)) / (2)),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_12)) >> (1)),
                7,
                house,
            )
        });
        if ((quant) > (0)) {
            (unsafe {
                Fancy_Text_Print_28(
                    c"%d".as_ptr(),
                    ((x) + (1)),
                    ((y) + (1)),
                    scheme,
                    0,
                    ((64) | (128)),
                    quant,
                )
            });
        }
        (unsafe { Show_Mouse_34() });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_3);
    std::cell::LazyCell::force(&*&raw const TeamTable_14);
    std::cell::LazyCell::force(&*&raw const TypeTable_15);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_16);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_17);
    std::cell::LazyCell::force(&*&raw const messageBox_18);
    std::cell::LazyCell::force(&*&raw const SchemeInstance_19);
    std::cell::LazyCell::force(&*&raw const SeenBuffStorage_20);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_0);
    std::cell::LazyCell::force(&*&raw const TeamTypes_2);
    std::cell::LazyCell::force(&*&raw const SchemeDummy_1);
    std::cell::LazyCell::force(&*&raw const SysMemPage_5);
    std::cell::LazyCell::force(&*&raw const HidPage_6);
    std::cell::LazyCell::force(&*&raw const LogicPage_7);
    std::cell::LazyCell::force(&*&raw const SeenBuff_8);
    std::cell::LazyCell::force(&*&raw const Keyboard_9);
    std::cell::LazyCell::force(&*&raw const WindowList_10);
    std::cell::LazyCell::force(&*&raw const WinW_11);
    std::cell::LazyCell::force(&*&raw const WinH_12);
    std::cell::LazyCell::force(&*&raw const TickCount_13);
}
