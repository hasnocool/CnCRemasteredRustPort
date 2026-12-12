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
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type TeamMissionType = libc::c_char;
pub const TeamMissionType_TMISSION_NONE: TeamMissionType = -1;
pub const TeamMissionType_TMISSION_ATTACKBASE: TeamMissionType = 0;
pub const TeamMissionType_TMISSION_ATTACKUNITS: TeamMissionType = 1;
pub const TeamMissionType_TMISSION_ATTACKCIVILIANS: TeamMissionType = 2;
pub const TeamMissionType_TMISSION_RAMPAGE: TeamMissionType = 3;
pub const TeamMissionType_TMISSION_DEFENDBASE: TeamMissionType = 4;
pub const TeamMissionType_TMISSION_MOVE: TeamMissionType = 5;
pub const TeamMissionType_TMISSION_MOVECELL: TeamMissionType = 6;
pub const TeamMissionType_TMISSION_RETREAT: TeamMissionType = 7;
pub const TeamMissionType_TMISSION_GUARD: TeamMissionType = 8;
pub const TeamMissionType_TMISSION_LOOP: TeamMissionType = 9;
pub const TeamMissionType_TMISSION_ATTACKTARCOM: TeamMissionType = 10;
pub const TeamMissionType_TMISSION_UNLOAD: TeamMissionType = 11;
pub const TeamMissionType_TMISSION_COUNT: TeamMissionType = 12;
pub const TeamMissionType_TMISSION_FIRST: TeamMissionType = 0;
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
pub struct TeamMissionTag {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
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
pub struct ObjectTypeClass {
    pub Idx: i32,
    pub IniName: [libc::c_char; 32],
    pub Name: i32,
}
impl ObjectTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Name).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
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
pub struct TechnoTypeClass {}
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub Suffix: [libc::c_char; 16],
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 16]);
        (*this).Suffix[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
    pub IsActive: bool,
    pub IsRoundAbout: bool,
    pub IsLearning: bool,
    pub IsSuicide: bool,
    pub IsAutocreate: bool,
    pub IsMercenary: bool,
    pub IsPrebuilt: bool,
    pub IsReinforcable: bool,
    pub IsTransient: bool,
    pub RecruitPriority: i32,
    pub InitNum: i32,
    pub MaxAllowed: i32,
    pub Fear: i32,
    pub House: HousesType,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionTag; 20],
    pub ClassCount: i32,
    pub Class: [*const TechnoTypeClass; 5],
    pub DesiredNum: [i32; 5],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsRoundAbout).write(false);
        (&raw mut (*this).IsLearning).write(false);
        (&raw mut (*this).IsSuicide).write(false);
        (&raw mut (*this).IsAutocreate).write(false);
        (&raw mut (*this).IsMercenary).write(false);
        (&raw mut (*this).IsPrebuilt).write(true);
        (&raw mut (*this).IsReinforcable).write(true);
        (&raw mut (*this).IsTransient).write(false);
        (&raw mut (*this).RecruitPriority).write(7);
        (&raw mut (*this).InitNum).write(0);
        (&raw mut (*this).MaxAllowed).write(0);
        (&raw mut (*this).Fear).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).MissionCount).write(0);
        (&raw mut (*this).MissionList).write([<TeamMissionTag>::default(); 20]);
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Class).write([std::ptr::null(); 5]);
        (&raw mut (*this).DesiredNum).write([0_i32; 5]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32)) {
                'for_body: {
                    (*this).Class[(i) as usize] = std::ptr::null();
                    (*this).DesiredNum[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS as i32)) {
                'for_body: {
                    (*this).MissionList[(i) as usize].Mission = TeamMissionType_TMISSION_NONE;
                    (*this).MissionList[(i) as usize].Argument = 0;
                }
                i.postfix_inc();
            }
        }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypesClass {
    pub Count_: i32,
    pub Items: [*mut TeamTypeClass; 64],
}
impl TeamTypesClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TeamTypeClass {
        return (*this).Items[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for TeamTypesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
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
    pub Id: i32,
    pub OnOff: i32,
}
impl GadgetClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct ListClass {
    pub Items: [*const libc::c_char; 64],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub Tabs: [i32; 2],
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write([0_i32; 2]);
        (*this).Id = id;
        (*this).Tabs[(0) as usize] = {
            (*this).Tabs[(1) as usize] = 0;
            (*this).Tabs[(1) as usize]
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .ListCtorCalls
            .postfix_inc();
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe { <ListClass>::zero_init() }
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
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
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_5(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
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
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_5(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
pub type EditClass_EditType = u32;
pub const EditClass_EditType_ALPHANUMERIC: EditClass_EditType = 0;
pub const EditClass_EditType_NUMERIC: EditClass_EditType = 1;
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
pub struct EditClass {
    pub ButtonId: i32,
    pub Kind: i32,
    pub MaxLen: i32,
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
}
impl EditClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut buf: *mut libc::c_char,
        mut len: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut kind: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).Kind).write(kind);
        (&raw mut (*this).MaxLen).write(len);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .EditCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Data: [u8; 64],
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 64]);
        {
            let mut __tmp_0 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 64]>() {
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
pub struct TickCountClass {}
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
pub struct SurfacesType {
    pub SurfacesRestored: bool,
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
pub struct CCMessageBoxClass {}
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
pub struct ObjectClass {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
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
pub struct MapedtmTdStubRecord {
    pub NewTeamFails: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub RemoveCalls: i32,
    pub LastRemoveIdx: i32,
    pub SetNameCalls: i32,
    pub LastSetNameHash: i64,
    pub MessageBoxCalls: i32,
    pub LastMessage: [libc::c_char; 128],
    pub VerifyHouseCalls: i32,
    pub LastVerifyHouse: i32,
    pub LastVerifyObjIdx: i32,
    pub VerifyHouseResult: i32,
    pub SetHouseButtonsCalls: i32,
    pub LastHouseButtonsHouse: i32,
    pub LastHouseButtonsBase: i32,
    pub TeamCountScripted: i32,
    pub InputSeq: [i32; 32],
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
    pub SetLogicPageCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub EditCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastAddItemHash: i64,
    pub RemoveItemCalls: i32,
    pub LastRemovedItemHash: i64,
    pub GetItemCalls: i32,
    pub SetTabsCalls: i32,
    pub LastTabs: [i32; 4],
    pub DrawAllCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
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
    pub HiresCalls: i32,
    pub LastHiresHash: i64,
    pub EditSetTextCalls: i32,
    pub LastEditSetTextId: i32,
    pub LastEditSetTextHash: i64,
    pub LastEditSetTextLen: i32,
    pub TeamListIndex: i32,
    pub Mission1Index: i32,
    pub Mission2Index: i32,
    pub TickValue: i64,
}
impl Default for MapedtmTdStubRecord {
    fn default() -> Self {
        unsafe {
            MapedtmTdStubRecord {
                NewTeamFails: 0_i32,
                NewCalls: 0_i32,
                DeleteCalls: 0_i32,
                RemoveCalls: 0_i32,
                LastRemoveIdx: 0_i32,
                SetNameCalls: 0_i32,
                LastSetNameHash: 0_i64,
                MessageBoxCalls: 0_i32,
                LastMessage: [(0 as libc::c_char); 128],
                VerifyHouseCalls: 0_i32,
                LastVerifyHouse: 0_i32,
                LastVerifyObjIdx: 0_i32,
                VerifyHouseResult: 0_i32,
                SetHouseButtonsCalls: 0_i32,
                LastHouseButtonsHouse: 0_i32,
                LastHouseButtonsBase: 0_i32,
                TeamCountScripted: 0_i32,
                InputSeq: [0_i32; 32],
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
                SetLogicPageCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                EditCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastAddItemHash: 0_i64,
                RemoveItemCalls: 0_i32,
                LastRemovedItemHash: 0_i64,
                GetItemCalls: 0_i32,
                SetTabsCalls: 0_i32,
                LastTabs: [0_i32; 4],
                DrawAllCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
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
                HiresCalls: 0_i32,
                LastHiresHash: 0_i64,
                EditSetTextCalls: 0_i32,
                LastEditSetTextId: 0_i32,
                LastEditSetTextHash: 0_i64,
                LastEditSetTextLen: 0_i32,
                TeamListIndex: 0_i32,
                Mission1Index: 0_i32,
                Mission2Index: 0_i32,
                TickValue: 0_i64,
            }
        }
    }
}
pub static mut record_4: std::cell::LazyCell<MapedtmTdStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapedtmTdStubRecord>::default() });
pub static mut TeamTable_15: std::cell::LazyCell<[TeamTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TypeTable_16: std::cell::LazyCell<[TechnoTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe { [<TechnoTypeClass>::default(); 64] });
pub static mut HouseTable_17: std::cell::LazyCell<[HouseTypeClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_18: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_19: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut messageBox_20: std::cell::LazyCell<CCMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <CCMessageBoxClass>::default() });
pub static mut GreenInstance_21: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TanInstance_22: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuffStorage_23: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut TeamTypes_3: std::cell::LazyCell<TeamTypesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TeamTypesClass = <TeamTypesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_6: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_7: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_19))
            as *mut GraphicViewPortClass)
    });
pub static mut SeenBuff_8: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_23)).as_mut_ptr()
            as *mut ::libc::c_void)
    });
pub static mut Keyboard_9: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_18))
            as *mut KeyboardClass)
    });
pub static mut CC_GREEN_1: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GreenInstance_21))
            as *mut RemapControlType)
    });
pub static mut CC_TAN_2: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TanInstance_22))
            as *mut RemapControlType)
    });
pub static mut TickCount_10: std::cell::LazyCell<TickCountClass> =
    std::cell::LazyCell::new(|| unsafe { <TickCountClass>::default() });
pub static mut AllSurfaces_11: std::cell::LazyCell<SurfacesType> =
    std::cell::LazyCell::new(|| unsafe { <SurfacesType>::default() });
pub static mut ScenPlayer_0: std::cell::LazyCell<ScenarioPlayerType> =
    std::cell::LazyCell::new(|| unsafe { ScenarioPlayerType_SCEN_PLAYER_GDI });
pub static mut WindowList_12: std::cell::LazyCell<[[i32; 4]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 4]; 16] });
pub static mut WinW_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 640 });
pub static mut WinH_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 400 });
pub unsafe fn hash_cstr_5(mut s: *const libc::c_char) -> i64 {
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .NewCalls
            .postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).NewTeamFails != 0) {
            return std::ptr::null_mut();
        }
        let mut ptr: *mut ::libc::c_void = libcc2rs::malloc_unsafe(size);
        if !(ptr).is_null() {
            {
                let byte_0 = ptr as *mut u8;
                for offset in 0..size {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return ptr;
    }
}
impl TeamTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .DeleteCalls
            .postfix_inc();
        libcc2rs::free_unsafe(ptr);
    }
}
impl TeamTypeClass {
    pub unsafe fn Remove(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .RemoveCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastRemoveIdx = -1_i32;
        (*this).IsActive = false;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Count_))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Items
                        [(i) as usize])
                        == (this))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastRemoveIdx =
                            i;
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1))
                                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3))
                                    .Count_))
                            {
                                'for_body: {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3))
                                        .Items[(j) as usize] = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_3,
                                    ))
                                    .Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3))
                            .Count_
                            .postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Set_Name(this: *mut Self, mut buf: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .SetNameCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastSetNameHash =
            (unsafe { hash_cstr_5(buf) });
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_24(
                ___dest,
                if !(buf).is_null() { buf } else { c"".as_ptr() },
                ___n,
            )
        });
        (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
    }
}
impl TeamTypeClass {
    pub unsafe fn Name_From_Mission(mut mission: TeamMissionType) -> *const libc::c_char {
        if ((mission as i32) < (0)) || ((mission as i32) >= (TeamMissionType_TMISSION_COUNT as i32))
        {
            return c"".as_ptr();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut TMissions_25))[(mission) as usize];
    }
}
static mut TMissions_25: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Attack Base".as_ptr(),
            c"Attack Units".as_ptr(),
            c"Attack Civil.".as_ptr(),
            c"Rampage".as_ptr(),
            c"Defend Base".as_ptr(),
            c"Move".as_ptr(),
            c"Move to Cell".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Loop".as_ptr(),
            c"Attack Tarcom".as_ptr(),
            c"Unload".as_ptr(),
        ]
    });
impl TechnoTypeClass {
    pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .DisplayCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDisplayIdx = (*this).Idx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDisplayX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDisplayY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDisplayWindow = window;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDisplayHouse =
            (house as i32);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))[(id) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
            [((20) + (id)) as usize];
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
            [(((20) + (5)) + (id)) as usize];
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_17))
            [((house as i32) + (1)) as usize];
    }
}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastAddItemHash =
            (unsafe { hash_cstr_5(item) });
        if (((*this).Count_) < (64)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl ListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .RemoveItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastRemovedItemHash =
            (unsafe { hash_cstr_5(item) });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).Count_.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl ListClass {
    pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .GetItemCalls
            .postfix_inc();
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return c"".as_ptr();
        }
        return (*this).Items[(index) as usize];
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*this).Id) == (100))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TeamListIndex) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TeamListIndex;
        }
        if (((*this).Id) == (122))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission1Index) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission1Index;
        }
        if (((*this).Id) == (123))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission2Index) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission2Index;
        }
        return (*this).SelectedIndex;
    }
}
impl ListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
}
impl ListClass {
    pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .SetTabsCalls
            .postfix_inc();
        (*this).Tabs[(0) as usize] = (*tabs.offset((0) as isize));
        (*this).Tabs[(1) as usize] = (*tabs.offset((1) as isize));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastTabs[(0) as usize] =
            (*tabs.offset((0) as isize));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastTabs[(1) as usize] =
            (*tabs.offset((1) as isize));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastTabs[(2) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastTabs[(3) as usize] = 0;
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl TextButtonClass {}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *const libc::c_char, mut maxlen: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .EditSetTextCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastEditSetTextId =
            (*this).ButtonId;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastEditSetTextHash =
            (unsafe { hash_cstr_5(text) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastEditSetTextLen = maxlen;
    }
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .TurnOnCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .TurnOffCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputSeqLen))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputSeq
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .AddTailCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .RenderCalls
            .postfix_inc();
    }
}
impl TickCountClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TickValue as i32);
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFillX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFillY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFillX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFillY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFillColor = color;
    }
}
pub unsafe fn Get_Mouse_X_26() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))).MouseQX;
}
pub unsafe fn Get_Mouse_Y_27() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_9))).MouseQY;
}
pub unsafe fn Set_Logic_Page_28(mut page: *mut ::libc::c_void) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .SetLogicPageCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8));
}
pub unsafe fn fancy_record_29(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFancyTextHash = text_hash;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFancyFlags = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_30(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_29((text as i64), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_31(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_29((unsafe { hash_cstr_5(text) }), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_32(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe { fancy_record_29((unsafe { hash_cstr_5(text) }), x, y, back, flags, quant) });
}
pub unsafe fn Dialog_Box_33(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastBoxH = h;
}
pub unsafe fn Draw_Caption_34(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastCaptionText = text;
}
pub unsafe fn Draw_Box_35(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .DrawBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDrawBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDrawBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDrawBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDrawBoxH = h;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window_36(mut window: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .ChangeWindowCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastChangeWindow = window;
}
pub unsafe fn Hide_Mouse_37() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_38() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_39() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw_40(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Hires_Retrieve_41(mut filename: *const libc::c_char) -> *const ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        .HiresCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastHiresHash =
        (unsafe { hash_cstr_5(filename) });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_23)).as_mut_ptr()
        as *const ::libc::c_void);
}
impl CCMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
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
pub unsafe fn CCMessageBox_42() -> *mut CCMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_20));
}
impl MapEditClass {
    pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .VerifyHouseCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastVerifyHouse = (house as i32);
        if !(!(objtype).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastVerifyObjIdx = -1_i32;
        } else {
            let mut off: i64 = ((((objtype as *const libc::c_char) as usize
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16)).as_mut_ptr()
                    as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64);
            let mut sz: i64 = (::std::mem::size_of::<TechnoTypeClass>() as i64);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastVerifyObjIdx =
                if ((((off) >= (0_i64)) && ((off) < ((64_i64) * (sz))))
                    && (((off) % (sz)) == (0_i64)))
                {
                    (((off) / (sz)) as i32)
                } else {
                    -2_i32
                };
        }
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).VerifyHouseResult)
            != (0));
    }
}
impl MapEditClass {
    pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            .SetHouseButtonsCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastHouseButtonsHouse =
            (house as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastHouseButtonsBase = base_id;
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Record_Get_43() -> *mut MapedtmTdStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
        as *mut MapedtmTdStubRecord);
}
pub unsafe fn CNC_MAPEDTM_TD_Record_Reset_44() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            as *mut MapedtmTdStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedtmTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4))
            as *mut MapedtmTdStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TeamTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_17)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_17)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_18))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_18))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_12)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_12)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(i) as usize]
                    .IsActive = true;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(i) as usize]
                    .RecruitPriority = 7;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(i) as usize]
                    .IsPrebuilt = true;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(i) as usize]
                    .IsReinforcable = true;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(i) as usize]
                    .House = HousesType_HOUSE_NONE;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut suffixes: [*const libc::c_char; 12] = [
            c"".as_ptr(),
            c"GDI".as_ptr(),
            c"NOD".as_ptr(),
            c"NEU".as_ptr(),
            c"JP".as_ptr(),
            c"M1".as_ptr(),
            c"M2".as_ptr(),
            c"M3".as_ptr(),
            c"M4".as_ptr(),
            c"M5".as_ptr(),
            c"M6".as_ptr(),
            c"".as_ptr(),
        ];
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (12)) {
                'for_body: {
                    (unsafe {
                        libc::snprintf(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_17))
                                [(i) as usize]
                                .Suffix
                                .as_mut_ptr() as *mut libc::c_char,
                            ::std::mem::size_of::<[libc::c_char; 16]>() as usize,
                            c"%s".as_ptr() as *const libc::c_char,
                            (suffixes[(i) as usize]),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Items[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_13)) = 640;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_14)) = 400;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TickValue = 0_i64;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).VerifyHouseResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TeamListIndex = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission1Index = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission2Index = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).LastRemoveIdx = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_0)) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
}
pub unsafe fn CNC_MAPEDTM_TD_NewFails_Set_45(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).NewTeamFails = value;
}
pub unsafe fn CNC_MAPEDTM_TD_Input_Set_46(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputSeqLen))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Input_Clear_47() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputSeqLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).InputPos = 0;
}
pub unsafe fn CNC_MAPEDTM_TD_Tick_Set_48(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TickValue = (value as i64);
}
pub unsafe fn CNC_MAPEDTM_TD_Mouse_Set_49(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_18)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_18)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDTM_TD_Win_Set_50(mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_13)) = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_14)) = h;
}
pub unsafe fn CNC_MAPEDTM_TD_VerifyHouse_Set_51(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDTM_TD_ListIndex_Set_52(mut which: i32, mut idx: i32) {
    if ((which) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).TeamListIndex = idx;
    } else if ((which) == (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission1Index = idx;
    } else if ((which) == (2)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_4)).Mission2Index = idx;
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Surfaces_Set_53(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored =
        ((value) != (0));
}
pub unsafe fn CNC_MAPEDTM_TD_ScenPlayer_Set_54(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_0)) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn team_register_55(mut idx: i32) {
    if (((idx) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Count_)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Count_ = ((idx) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)).Items[(idx) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(idx) as usize]
                as *mut TeamTypeClass);
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Team_Set_56(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TeamTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(idx) as usize]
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
                (*t).Class[(0) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 3 => {
                (*t).DesiredNum[(0) as usize] = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*t).Class[(1) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 5 => {
                (*t).DesiredNum[(1) as usize] = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*t).Class[(2) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 7 => {
                (*t).DesiredNum[(2) as usize] = (value as i32);
                break 'switch;
            }
            __v if __v == 8 => {
                (*t).Class[(3) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 9 => {
                (*t).DesiredNum[(3) as usize] = (value as i32);
                break 'switch;
            }
            __v if __v == 10 => {
                (*t).Class[(4) as usize] =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
                        [(value) as usize] as *mut TechnoTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 11 => {
                (*t).DesiredNum[(4) as usize] = (value as i32);
                break 'switch;
            }
            __v if __v == 12 => {
                (*t).RecruitPriority = (value as i32);
                break 'switch;
            }
            __v if __v == 13 => {
                (*t).MaxAllowed = (value as i32);
                break 'switch;
            }
            __v if __v == 14 => {
                (*t).InitNum = (value as i32);
                break 'switch;
            }
            __v if __v == 15 => {
                (*t).Fear = (value as i32);
                break 'switch;
            }
            __v if __v == 16 => {
                (*t).House = ((value) as HousesType);
                break 'switch;
            }
            __v if __v == 17 => {
                (*t).MissionCount = (value as i32);
                break 'switch;
            }
            __v if __v == 18 => {
                (*t).IsRoundAbout = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 19 => {
                (*t).IsLearning = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 20 => {
                (*t).IsSuicide = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 21 => {
                (*t).IsAutocreate = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 22 => {
                (*t).IsMercenary = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 23 => {
                (*t).IsPrebuilt = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 24 => {
                (*t).IsReinforcable = ((value) != (0_i64));
                break 'switch;
            }
            _ => {
                let mut mi: i32 = (((field) - (25)) / (2));
                if ((mi) >= (0)) && ((mi) < (20)) {
                    if ((((field) - (25)) % (2)) == (0)) {
                        (*t).MissionList[(mi) as usize].Mission = ((value) as TeamMissionType);
                    } else {
                        (*t).MissionList[(mi) as usize].Argument = (value as i32);
                    }
                }
                break 'switch;
            }
        }
    };
    (unsafe { team_register_55(idx) });
}
pub unsafe fn CNC_MAPEDTM_TD_TeamName_Set_57(mut idx: i32, mut name: *const libc::c_char) {
    if !(name).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 9]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
    (unsafe { team_register_55(idx) });
}
pub unsafe fn CNC_MAPEDTM_TD_Team_Get_58(mut idx: i32, mut field: i32) -> i64 {
    let mut t: *mut TeamTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(idx) as usize]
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
                return (if !((*t).Class[(0) as usize]).is_null() {
                    (*(*t).Class[(0) as usize]).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 3 => {
                return ((*t).DesiredNum[(0) as usize] as i64);
            }
            __v if __v == 4 => {
                return (if !((*t).Class[(1) as usize]).is_null() {
                    (*(*t).Class[(1) as usize]).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 5 => {
                return ((*t).DesiredNum[(1) as usize] as i64);
            }
            __v if __v == 6 => {
                return (if !((*t).Class[(2) as usize]).is_null() {
                    (*(*t).Class[(2) as usize]).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 7 => {
                return ((*t).DesiredNum[(2) as usize] as i64);
            }
            __v if __v == 8 => {
                return (if !((*t).Class[(3) as usize]).is_null() {
                    (*(*t).Class[(3) as usize]).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 9 => {
                return ((*t).DesiredNum[(3) as usize] as i64);
            }
            __v if __v == 10 => {
                return (if !((*t).Class[(4) as usize]).is_null() {
                    (*(*t).Class[(4) as usize]).Idx
                } else {
                    -1_i32
                } as i64);
            }
            __v if __v == 11 => {
                return ((*t).DesiredNum[(4) as usize] as i64);
            }
            __v if __v == 12 => {
                return ((*t).RecruitPriority as i64);
            }
            __v if __v == 13 => {
                return ((*t).MaxAllowed as i64);
            }
            __v if __v == 14 => {
                return ((*t).InitNum as i64);
            }
            __v if __v == 15 => {
                return ((*t).Fear as i64);
            }
            __v if __v == 16 => {
                return (((*t).House as i32) as i64);
            }
            __v if __v == 17 => {
                return ((*t).MissionCount as i64);
            }
            __v if __v == 18 => {
                return (if (*t).IsRoundAbout { 1 } else { 0 } as i64);
            }
            __v if __v == 19 => {
                return (if (*t).IsLearning { 1 } else { 0 } as i64);
            }
            __v if __v == 20 => {
                return (if (*t).IsSuicide { 1 } else { 0 } as i64);
            }
            __v if __v == 21 => {
                return (if (*t).IsAutocreate { 1 } else { 0 } as i64);
            }
            __v if __v == 22 => {
                return (if (*t).IsMercenary { 1 } else { 0 } as i64);
            }
            __v if __v == 23 => {
                return (if (*t).IsPrebuilt { 1 } else { 0 } as i64);
            }
            __v if __v == 24 => {
                return (if (*t).IsReinforcable { 1 } else { 0 } as i64);
            }
            _ => {
                let mut mi: i32 = (((field) - (25)) / (2));
                if ((mi) >= (0)) && ((mi) < (20)) {
                    if ((((field) - (25)) % (2)) == (0)) {
                        return (((*t).MissionList[(mi) as usize].Mission as i32) as i64);
                    }
                    return ((*t).MissionList[(mi) as usize].Argument as i64);
                }
                return 0_i64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_MAPEDTM_TD_Team_Ptr_59(mut idx: i32) -> *mut TeamTypeClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTable_15))[(idx) as usize]
        as *mut TeamTypeClass);
}
pub unsafe fn CNC_MAPEDTM_TD_TypeName_Set_60(mut global_idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((global_idx) >= (0))) && ((global_idx) < (64)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))
                    [(global_idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_16))[(global_idx) as usize]
            .Name = global_idx;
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
                    if ((unsafe { MapEditClass::Edit_Team(this) }) == (0)) {
                        (*this).Changed = 1;
                    }
                } else {
                    if ((rc) == (2)) {
                        (*this).CurTeam = {
                            let __p: *mut TeamTypeClass =
                                Box::leak(Box::new(<TeamTypeClass>::zero_init()));
                            DefaultConstructibleUnsafe::default_constructor(__p);
                            __p
                        };
                        if !((*this).CurTeam).is_null() {
                            if ((unsafe { MapEditClass::Edit_Team(this) }) == (-1_i32)) {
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
                        } else {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox_42() })),
                                    c"No more teams available.".as_ptr(),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_6,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_40(true) });
                            (unsafe { MouseClass::Render(this) });
                        }
                    } else {
                        if ((rc) == (3)) {
                            if !((*this).CurTeam).is_null() {
                                (unsafe { TeamTypeClass::Remove(&raw mut (*(*this).CurTeam)) });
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
    pub unsafe fn Select_Team(this: *mut Self, mut caption: *const libc::c_char) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut teamtext: [*mut libc::c_char; 61] = [std::ptr::null_mut(); 61];
        let mut input: i32 = 0_i32;
        let mut edit_team: bool = false;
        let mut new_team: bool = false;
        let mut del_team: bool = false;
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut def_idx: i32 = 0_i32;
        let mut txt: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        object_unsafe!(
            teamlist,
            ListClass(
                (anon_62_TEAM_LIST as i32),
                (anon_61_D_LIST_X as i32),
                (anon_61_D_LIST_Y as i32),
                (anon_61_D_LIST_W as i32),
                (anon_61_D_LIST_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve_41(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_41(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            editbtn,
            TextButtonClass::construct_2(
                (anon_62_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_EDIT_X as i32),
                (anon_61_D_EDIT_Y as i32),
                (anon_61_D_EDIT_W as i32),
                (anon_61_D_EDIT_H as i32)
            )
        );
        object_unsafe!(
            newbtn,
            TextButtonClass::construct_2(
                (anon_62_BUTTON_NEW as i32),
                c"New".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_NEW_X as i32),
                (anon_61_D_NEW_Y as i32),
                (anon_61_D_NEW_W as i32),
                (anon_61_D_NEW_H as i32)
            )
        );
        object_unsafe!(
            deletebtn,
            TextButtonClass::construct_2(
                (anon_62_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_DELETE_X as i32),
                (anon_61_D_DELETE_Y as i32),
                (anon_61_D_DELETE_W as i32),
                (anon_61_D_DELETE_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_62_BUTTON_OK as i32),
                100,
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_OK_X as i32),
                (anon_61_D_OK_Y as i32),
                (anon_61_D_OK_W as i32),
                (anon_61_D_OK_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_28((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)))
        });
        def_idx = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TeamTypesClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                )
            }))
        {
            'for_body: {
                teamtext[(i) as usize] = Box::leak(
                    (0..255_usize)
                        .map(|_| (0 as libc::c_char))
                        .collect::<Box<[libc::c_char]>>(),
                );
                (unsafe {
                    let ___dest: *mut libc::c_char = teamtext[(i) as usize];
                    let ___src: *const libc::c_char = ((*(unsafe {
                        TeamTypesClass::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                            i,
                        )
                    }))
                    .IniName
                    .as_mut_ptr())
                    .cast_const();
                    strcpy_64(___dest, ___src)
                });
                (unsafe { strcat_65(teamtext[(i) as usize], c"\t".as_ptr()) });
                (unsafe {
                    let ___dest: *mut libc::c_char = teamtext[(i) as usize];
                    let ___src: *const libc::c_char = (*(unsafe {
                        HouseTypeClass::As_Reference(
                            (*(unsafe {
                                TeamTypesClass::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_3,
                                    )),
                                    i,
                                )
                            }))
                            .House,
                        )
                    }))
                    .Suffix
                    .as_ptr();
                    strcat_65(___dest, ___src)
                });
                (unsafe { strcat_65(teamtext[(i) as usize], c"\t".as_ptr()) });
                j = 0;
                'loop_: while ((j)
                    < ((*(unsafe {
                        TeamTypesClass::Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                            i,
                        )
                    }))
                    .ClassCount))
                {
                    'for_body: {
                        (unsafe {
                            sprintf_66(
                                txt.as_mut_ptr(),
                                c"%s:%d".as_ptr(),
                                Box::new([
                                    ((*(*(unsafe {
                                        TeamTypesClass::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut TeamTypes_3,
                                            )),
                                            i,
                                        )
                                    }))
                                    .Class[(j) as usize])
                                        .IniName
                                        .as_ptr())
                                    .into(),
                                    ((*(unsafe {
                                        TeamTypesClass::Ptr(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut TeamTypes_3,
                                            )),
                                            i,
                                        )
                                    }))
                                    .DesiredNum[(j) as usize])
                                        .into(),
                                ]),
                            )
                        });
                        if ((((libc::strlen((txt.as_mut_ptr()).cast_const()))
                            .wrapping_add(libc::strlen((teamtext[(i) as usize]).cast_const())))
                        .wrapping_add(6_usize))
                            < (anon_61_TEAMTXT_LEN as usize))
                        {
                            if ((j) > (0)) {
                                (unsafe { strcat_65(teamtext[(i) as usize], c", ".as_ptr()) });
                            }
                            (unsafe {
                                strcat_65(teamtext[(i) as usize], (txt.as_mut_ptr()).cast_const())
                            });
                        } else {
                            (unsafe { strcat_65(teamtext[(i) as usize], c"...".as_ptr()) });
                            break 'loop_;
                        }
                    }
                    j.postfix_inc();
                }
                if ((unsafe {
                    TeamTypesClass::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                        i,
                    )
                }) == ((*this).CurTeam))
                {
                    def_idx = i;
                }
                (unsafe {
                    ListClass::Add_Item(&raw mut teamlist, (teamtext[(i) as usize]).cast_const())
                });
            }
            i.postfix_inc();
        }
        if ((unsafe {
            TeamTypesClass::Count(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
            )
        }) == (0))
        {
            (*this).CurTeam = std::ptr::null_mut();
        } else {
            if !(!((*this).CurTeam).is_null()) {
                (*this).CurTeam = (unsafe {
                    TeamTypesClass::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                        def_idx,
                    )
                });
            }
        }
        commands = (&mut teamlist as *mut ListClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
        (unsafe {
            ListClass::Set_Tabs(
                &raw mut teamlist,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut tabs_63)).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_39() });
            if (display != 0) {
                (unsafe { Hide_Mouse_37() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_33(
                            (anon_61_D_DIALOG_X as i32),
                            (anon_61_D_DIALOG_Y as i32),
                            (anon_61_D_DIALOG_W as i32),
                            (anon_61_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_34(
                            0,
                            (anon_61_D_DIALOG_X as i32),
                            (anon_61_D_DIALOG_Y as i32),
                            (anon_61_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            caption,
                            (anon_61_D_DIALOG_CX as i32),
                            ((anon_61_D_DIALOG_Y as i32) + (anon_61_D_MARGIN as i32)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((1) | (4)) | (8)) | (16)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_38() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_62_TEAM_LIST as i32) | (32768)) => {
                        def_idx = (unsafe { ListClass::Current_Index(&raw mut teamlist) });
                        if ((def_idx)
                            < (unsafe {
                                TeamTypesClass::Count(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_3,
                                    )),
                                )
                            }))
                        {
                            (*this).CurTeam = (unsafe {
                                TeamTypesClass::Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_3,
                                    )),
                                    def_idx,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_62_BUTTON_EDIT as i32) | (32768)) => {
                        if !((*this).CurTeam).is_null() {
                            process = false;
                            edit_team = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_62_BUTTON_NEW as i32) | (32768)) => {
                        process = false;
                        new_team = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_62_BUTTON_DELETE as i32) | (32768)) => {
                        process = false;
                        del_team = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_62_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_6)),
            )
        });
        (unsafe { Flag_To_Redraw_40(true) });
        (unsafe { MouseClass::Render(this) });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TeamTypesClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                )
            }))
        {
            'for_body: {
                {
                    let __p = teamtext[(i) as usize];
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
            }
            i.postfix_inc();
        }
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
pub type anon_61 = u32;
pub const anon_61_D_DIALOG_W: anon_61 = 528;
pub const anon_61_D_DIALOG_H: anon_61 = 290;
pub const anon_61_D_DIALOG_X: anon_61 = 56;
pub const anon_61_D_DIALOG_Y: anon_61 = 55;
pub const anon_61_D_DIALOG_CX: anon_61 = 320;
pub const anon_61_D_TXT8_H: anon_61 = 22;
pub const anon_61_D_MARGIN: anon_61 = 14;
pub const anon_61_D_LIST_W: anon_61 = 500;
pub const anon_61_D_LIST_H: anon_61 = 208;
pub const anon_61_D_LIST_X: anon_61 = 70;
pub const anon_61_D_LIST_Y: anon_61 = 91;
pub const anon_61_D_EDIT_W: anon_61 = 90;
pub const anon_61_D_EDIT_H: anon_61 = 18;
pub const anon_61_D_EDIT_X: anon_61 = 77;
pub const anon_61_D_EDIT_Y: anon_61 = 313;
pub const anon_61_D_NEW_W: anon_61 = 90;
pub const anon_61_D_NEW_H: anon_61 = 18;
pub const anon_61_D_NEW_X: anon_61 = 209;
pub const anon_61_D_NEW_Y: anon_61 = 313;
pub const anon_61_D_DELETE_W: anon_61 = 90;
pub const anon_61_D_DELETE_H: anon_61 = 18;
pub const anon_61_D_DELETE_X: anon_61 = 341;
pub const anon_61_D_DELETE_Y: anon_61 = 313;
pub const anon_61_D_OK_W: anon_61 = 90;
pub const anon_61_D_OK_H: anon_61 = 18;
pub const anon_61_D_OK_X: anon_61 = 473;
pub const anon_61_D_OK_Y: anon_61 = 313;
pub const anon_61_TEAMTXT_LEN: anon_61 = 43;
pub type anon_62 = u32;
pub const anon_62_TEAM_LIST: anon_62 = 100;
pub const anon_62_BUTTON_EDIT: anon_62 = 101;
pub const anon_62_BUTTON_NEW: anon_62 = 102;
pub const anon_62_BUTTON_DELETE: anon_62 = 103;
pub const anon_62_BUTTON_OK: anon_62 = 104;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
static mut tabs_63: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [120, 180] });
impl MapEditClass {
    pub unsafe fn Edit_Team(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut name_buf: [libc::c_char; 12] = [(0 as libc::c_char); 12];
        let mut recr_buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
        let mut maxnum_buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
        let mut initnum_buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
        let mut fear_buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
        let mut house: HousesType = (0 as libc::c_char);
        let mut roundabout: i32 = 0_i32;
        let mut learning: i32 = 0_i32;
        let mut suicide: i32 = 0_i32;
        let mut autocreate: i32 = 0_i32;
        let mut mercenary: i32 = 0_i32;
        let mut prebuilt: i32 = 0_i32;
        let mut reinforce: i32 = 0_i32;
        let mut missioncount: i32 = 0_i32;
        let mut missions: [TeamMissionTag; 20] = [<TeamMissionTag>::default(); 20];
        let mut missionbuf: [[libc::c_char; 20]; 20] = [[(0 as libc::c_char); 20]; 20];
        let mut curmission: i32 = 0_i32;
        let mut arg_buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        object_unsafe!(
            name_edt,
            EditClass(
                (anon_68_BUTTON_NAME as i32),
                name_buf.as_mut_ptr(),
                8,
                (((4) | (8)) | (16)),
                (anon_67_D_NAME_X as i32),
                (anon_67_D_NAME_Y as i32),
                (anon_67_D_NAME_W as i32),
                (anon_67_D_NAME_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            )
        );
        object_unsafe!(
            recr_edt,
            EditClass(
                (anon_68_BUTTON_RECRUIT as i32),
                recr_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_PRIORITY_X as i32),
                (anon_67_D_PRIORITY_Y as i32),
                (anon_67_D_PRIORITY_W as i32),
                (anon_67_D_PRIORITY_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            maxnum_edt,
            EditClass(
                (anon_68_BUTTON_MAXNUM as i32),
                maxnum_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_MAXNUM_X as i32),
                (anon_67_D_MAXNUM_Y as i32),
                (anon_67_D_MAXNUM_W as i32),
                (anon_67_D_MAXNUM_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            initnum_edt,
            EditClass(
                (anon_68_BUTTON_INITNUM as i32),
                initnum_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_INITNUM_X as i32),
                (anon_67_D_INITNUM_Y as i32),
                (anon_67_D_INITNUM_W as i32),
                (anon_67_D_INITNUM_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            fear_edt,
            EditClass(
                (anon_68_BUTTON_FEAR as i32),
                fear_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_FEAR_X as i32),
                (anon_67_D_FEAR_Y as i32),
                (anon_67_D_FEAR_W as i32),
                (anon_67_D_FEAR_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            )
        );
        object_unsafe!(
            gdibtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_GDI_X as i32),
                (anon_67_D_GDI_Y as i32),
                (anon_67_D_GDI_W as i32),
                (anon_67_D_GDI_H as i32)
            )
        );
        object_unsafe!(
            nodbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_NOD_X as i32),
                (anon_67_D_NOD_Y as i32),
                (anon_67_D_NOD_W as i32),
                (anon_67_D_NOD_H as i32)
            )
        );
        object_unsafe!(
            neubtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_NEU as i32),
                c"NEUTRAL".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_NEU_X as i32),
                (anon_67_D_NEU_Y as i32),
                (anon_67_D_NEU_W as i32),
                (anon_67_D_NEU_H as i32)
            )
        );
        object_unsafe!(
            multi1btn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_MULTI1 as i32),
                c"M1".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI1_X as i32),
                (anon_67_D_MULTI1_Y as i32),
                (anon_67_D_MULTI1_W as i32),
                (anon_67_D_MULTI1_H as i32)
            )
        );
        object_unsafe!(
            multi2btn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_MULTI2 as i32),
                c"M2".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI2_X as i32),
                (anon_67_D_MULTI2_Y as i32),
                (anon_67_D_MULTI2_W as i32),
                (anon_67_D_MULTI2_H as i32)
            )
        );
        object_unsafe!(
            multi3btn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_MULTI3 as i32),
                c"M3".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI3_X as i32),
                (anon_67_D_MULTI3_Y as i32),
                (anon_67_D_MULTI3_W as i32),
                (anon_67_D_MULTI3_H as i32)
            )
        );
        object_unsafe!(
            multi4btn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_MULTI4 as i32),
                c"M4".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI4_X as i32),
                (anon_67_D_MULTI4_Y as i32),
                (anon_67_D_MULTI4_W as i32),
                (anon_67_D_MULTI4_H as i32)
            )
        );
        object_unsafe!(
            roundbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_ROUNDABOUT as i32),
                c"Roundabout".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_ROUNDABOUT_X as i32),
                (anon_67_D_ROUNDABOUT_Y as i32),
                (anon_67_D_ROUNDABOUT_W as i32),
                (anon_67_D_ROUNDABOUT_H as i32)
            )
        );
        object_unsafe!(
            learnbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_LEARNING as i32),
                c"Learning".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_LEARNING_X as i32),
                (anon_67_D_LEARNING_Y as i32),
                (anon_67_D_LEARNING_W as i32),
                (anon_67_D_LEARNING_H as i32)
            )
        );
        object_unsafe!(
            suicidebtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_SUICIDE as i32),
                c"Suicide".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_SUICIDE_X as i32),
                (anon_67_D_SUICIDE_Y as i32),
                (anon_67_D_SUICIDE_W as i32),
                (anon_67_D_SUICIDE_H as i32)
            )
        );
        object_unsafe!(
            autocreatebtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_AUTO as i32),
                c"Autocreate".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_AUTOCREATE_X as i32),
                (anon_67_D_AUTOCREATE_Y as i32),
                (anon_67_D_AUTOCREATE_W as i32),
                (anon_67_D_AUTOCREATE_H as i32)
            )
        );
        object_unsafe!(
            mercbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_MERCENARY as i32),
                c"Mercenary".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MERCENARY_X as i32),
                (anon_67_D_MERCENARY_Y as i32),
                (anon_67_D_MERCENARY_W as i32),
                (anon_67_D_MERCENARY_H as i32)
            )
        );
        object_unsafe!(
            prebuiltbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_PREBUILT as i32),
                c"Prebuild".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_PREBUILT_X as i32),
                (anon_67_D_PREBUILT_Y as i32),
                (anon_67_D_PREBUILT_W as i32),
                (anon_67_D_PREBUILT_H as i32)
            )
        );
        object_unsafe!(
            reinforcebtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_REINFORCE as i32),
                c"Reinforce".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_REINFORCE_X as i32),
                (anon_67_D_REINFORCE_Y as i32),
                (anon_67_D_REINFORCE_W as i32),
                (anon_67_D_REINFORCE_H as i32)
            )
        );
        object_unsafe!(
            missionlist1,
            ListClass(
                (anon_68_BUTTON_MISSION1 as i32),
                (anon_67_D_MISSION1_X as i32),
                (anon_67_D_MISSION1_Y as i32),
                (anon_67_D_MISSION1_W as i32),
                (anon_67_D_MISSION1_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve_41(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_41(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            missionlist2,
            ListClass(
                (anon_68_BUTTON_MISSION2 as i32),
                (anon_67_D_MISSION2_X as i32),
                (anon_67_D_MISSION2_Y as i32),
                (anon_67_D_MISSION2_W as i32),
                (anon_67_D_MISSION2_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve_41(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve_41(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        object_unsafe!(
            addbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_ADD as i32),
                c"Add >>".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_ADD_X as i32),
                (anon_67_D_ADD_Y as i32),
                (anon_67_D_ADD_W as i32),
                (anon_67_D_ADD_H as i32)
            )
        );
        object_unsafe!(
            insertbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_INSERT as i32),
                c"Insert".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_INSERT_X as i32),
                (anon_67_D_INSERT_Y as i32),
                (anon_67_D_INSERT_W as i32),
                (anon_67_D_INSERT_H as i32)
            )
        );
        object_unsafe!(
            delbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_DEL as i32),
                c"Delete".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_DEL_X as i32),
                (anon_67_D_DEL_Y as i32),
                (anon_67_D_DEL_W as i32),
                (anon_67_D_DEL_H as i32)
            )
        );
        object_unsafe!(
            arg_edt,
            EditClass(
                (anon_68_BUTTON_ARG as i32),
                arg_buf.as_mut_ptr(),
                4,
                (((4) | (8)) | (16)),
                (anon_67_D_ARG_X as i32),
                (anon_67_D_ARG_Y as i32),
                (anon_67_D_ARG_W as i32),
                (anon_67_D_ARG_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            )
        );
        object_unsafe!(
            membersbtn,
            TextButtonClass::construct_2(
                (anon_68_BUTTON_MEMBERS as i32),
                c"Members".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MEMBERS_X as i32),
                (anon_67_D_MEMBERS_Y as i32),
                (anon_67_D_MEMBERS_W as i32),
                (anon_67_D_MEMBERS_H as i32)
            )
        );
        object_unsafe!(
            okbtn,
            TextButtonClass::construct_1(
                (anon_68_BUTTON_OK as i32),
                100,
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_OK_X as i32),
                (anon_67_D_OK_Y as i32),
                (anon_67_D_OK_W as i32),
                (anon_67_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_68_BUTTON_CANCEL as i32),
                101,
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_CANCEL_X as i32),
                (anon_67_D_CANCEL_Y as i32),
                (anon_67_D_CANCEL_W as i32),
                (anon_67_D_CANCEL_H as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_28((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)))
        });
        (unsafe {
            strcpy_64(
                name_buf.as_mut_ptr(),
                ((*(*this).CurTeam).IniName.as_mut_ptr()).cast_const(),
            )
        });
        (unsafe {
            sprintf_66(
                recr_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).RecruitPriority).into()]),
            )
        });
        (unsafe {
            sprintf_66(
                maxnum_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).MaxAllowed).into()]),
            )
        });
        (unsafe {
            sprintf_66(
                initnum_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).InitNum).into()]),
            )
        });
        (unsafe {
            sprintf_66(
                fear_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).Fear).into()]),
            )
        });
        roundabout = ((*(*this).CurTeam).IsRoundAbout as i32);
        learning = ((*(*this).CurTeam).IsLearning as i32);
        suicide = ((*(*this).CurTeam).IsSuicide as i32);
        house = (*(*this).CurTeam).House;
        autocreate = ((*(*this).CurTeam).IsAutocreate as i32);
        mercenary = ((*(*this).CurTeam).IsMercenary as i32);
        prebuilt = ((*(*this).CurTeam).IsPrebuilt as i32);
        reinforce = ((*(*this).CurTeam).IsReinforcable as i32);
        i = 0;
        'loop_: while ((i) < (TeamMissionType_TMISSION_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    ListClass::Add_Item(
                        &raw mut missionlist1,
                        (unsafe { TeamTypeClass::Name_From_Mission(((i) as TeamMissionType)) }),
                    )
                });
            }
            i.postfix_inc();
        }
        missioncount = (*(*this).CurTeam).MissionCount;
        i = 0;
        'loop_: while ((i) < (missioncount)) {
            'for_body: {
                missions[(i) as usize] = (*(*this).CurTeam).MissionList[(i) as usize];
            }
            i.postfix_inc();
        }
        (unsafe {
            MapEditClass::Build_Mission_List(
                this,
                missioncount,
                missions.as_mut_ptr(),
                missionbuf.as_mut_ptr(),
                (&mut missionlist2 as *mut ListClass),
            )
        });
        curmission = 0;
        if (missioncount != 0) {
            if ((missions[(curmission) as usize].Mission as i32)
                == (TeamMissionType_TMISSION_MOVE as i32))
                || ((missions[(curmission) as usize].Mission as i32)
                    == (TeamMissionType_TMISSION_UNLOAD as i32))
            {
                (unsafe {
                    sprintf_66(
                        arg_buf.as_mut_ptr(),
                        c"%c".as_ptr(),
                        Box::new([((missions[(curmission) as usize].Argument)
                            + (('A' as libc::c_char) as i32))
                            .into()]),
                    )
                });
            } else {
                (unsafe {
                    sprintf_66(
                        arg_buf.as_mut_ptr(),
                        c"%d".as_ptr(),
                        Box::new([(missions[(curmission) as usize].Argument).into()]),
                    )
                });
            }
        }
        (unsafe {
            ListClass::Set_Tabs(
                &raw mut missionlist2,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut tabs_69)).as_mut_ptr(),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut name_edt, (name_buf.as_mut_ptr()).cast_const(), 8)
        });
        (unsafe {
            EditClass::Set_Text(&raw mut recr_edt, (recr_buf.as_mut_ptr()).cast_const(), 3)
        });
        (unsafe {
            EditClass::Set_Text(
                &raw mut maxnum_edt,
                (maxnum_buf.as_mut_ptr()).cast_const(),
                3,
            )
        });
        (unsafe {
            EditClass::Set_Text(
                &raw mut initnum_edt,
                (initnum_buf.as_mut_ptr()).cast_const(),
                3,
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut fear_edt, (fear_buf.as_mut_ptr()).cast_const(), 3)
        });
        (unsafe { EditClass::Set_Text(&raw mut arg_edt, (arg_buf.as_mut_ptr()).cast_const(), 3) });
        if (roundabout != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut roundbtn) });
        }
        if (learning != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut learnbtn) });
        }
        if (suicide != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut suicidebtn) });
        }
        if (autocreate != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut autocreatebtn) });
        }
        if (mercenary != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut mercbtn) });
        }
        if (reinforce != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut reinforcebtn) });
        }
        if (prebuilt != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut prebuiltbtn) });
        }
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut membersbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut name_edt, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut recr_edt, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut maxnum_edt, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut initnum_edt, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut fear_edt, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut neubtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut roundbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut learnbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut suicidebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut autocreatebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut mercbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut prebuiltbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut reinforcebtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut missionlist1, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut missionlist2, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut addbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut insertbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut delbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut arg_edt, &mut (*commands)) });
        (unsafe {
            MapEditClass::Set_House_Buttons(this, house, commands, (anon_68_BUTTON_GDI as i32))
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_39() });
            if (display != 0) {
                (unsafe { Hide_Mouse_37() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_33(
                            (anon_67_D_DIALOG_X as i32),
                            (anon_67_D_DIALOG_Y as i32),
                            (anon_67_D_DIALOG_W as i32),
                            (anon_67_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_34(
                            0,
                            (anon_67_D_DIALOG_X as i32),
                            (anon_67_D_DIALOG_Y as i32),
                            (anon_67_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Team Edit".as_ptr(),
                            (anon_67_D_DIALOG_CX as i32),
                            ((anon_67_D_DIALOG_Y as i32) + (anon_67_D_MARGIN as i32)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((1) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Name".as_ptr(),
                            ((anon_67_D_NAME_X as i32) - (5)),
                            (anon_67_D_NAME_Y as i32),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Priority".as_ptr(),
                            ((anon_67_D_PRIORITY_X as i32) - (5)),
                            (anon_67_D_PRIORITY_Y as i32),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Max Num".as_ptr(),
                            ((anon_67_D_MAXNUM_X as i32) - (5)),
                            (anon_67_D_MAXNUM_Y as i32),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Init Num".as_ptr(),
                            ((anon_67_D_INITNUM_X as i32) - (5)),
                            (anon_67_D_INITNUM_Y as i32),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Fear".as_ptr(),
                            ((anon_67_D_FEAR_X as i32) - (5)),
                            (anon_67_D_FEAR_Y as i32),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_38() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_68_BUTTON_NAME as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_RECRUIT as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_MAXNUM as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_INITNUM as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_FEAR as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_ROUNDABOUT as i32) | (32768)) => {
                        if (roundabout != 0) {
                            roundabout = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut roundbtn) });
                        } else {
                            roundabout = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut roundbtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_LEARNING as i32) | (32768)) => {
                        if (learning != 0) {
                            learning = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut learnbtn) });
                        } else {
                            learning = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut learnbtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_SUICIDE as i32) | (32768)) => {
                        if (suicide != 0) {
                            suicide = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut suicidebtn) });
                        } else {
                            suicide = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut suicidebtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_AUTO as i32) | (32768)) => {
                        if (autocreate != 0) {
                            autocreate = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut autocreatebtn) });
                        } else {
                            autocreate = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut autocreatebtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_MERCENARY as i32) | (32768)) => {
                        if (mercenary != 0) {
                            mercenary = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut mercbtn) });
                        } else {
                            mercenary = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut mercbtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_PREBUILT as i32) | (32768)) => {
                        if (prebuilt != 0) {
                            prebuilt = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut prebuiltbtn) });
                        } else {
                            prebuilt = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut prebuiltbtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_REINFORCE as i32) | (32768)) => {
                        if (reinforce != 0) {
                            reinforce = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut reinforcebtn) });
                        } else {
                            reinforce = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut reinforcebtn) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_MISSION1 as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_MISSION2 as i32) | (32768)) => {
                        if ((unsafe { ListClass::Count(&raw mut missionlist2) }) > (0))
                            && ((unsafe { ListClass::Current_Index(&raw mut missionlist2) })
                                != (curmission))
                        {
                            curmission =
                                (unsafe { ListClass::Current_Index(&raw mut missionlist2) });
                            if ((missions[(curmission) as usize].Mission as i32)
                                == (TeamMissionType_TMISSION_MOVE as i32))
                                || ((missions[(curmission) as usize].Mission as i32)
                                    == (TeamMissionType_TMISSION_UNLOAD as i32))
                            {
                                (unsafe {
                                    sprintf_66(
                                        arg_buf.as_mut_ptr(),
                                        c"%c".as_ptr(),
                                        Box::new([((missions[(curmission) as usize].Argument)
                                            + (('A' as libc::c_char) as i32))
                                            .into()]),
                                    )
                                });
                            } else {
                                (unsafe {
                                    sprintf_66(
                                        arg_buf.as_mut_ptr(),
                                        c"%d".as_ptr(),
                                        Box::new([
                                            (missions[(curmission) as usize].Argument).into()
                                        ]),
                                    )
                                });
                            }
                            (unsafe {
                                EditClass::Set_Text(
                                    &raw mut arg_edt,
                                    (arg_buf.as_mut_ptr()).cast_const(),
                                    3,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_ADD as i32) | (32768))
                        || __v == ((anon_68_BUTTON_INSERT as i32) | (32768)) =>
                    {
                        if ((missioncount)
                            < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS as i32))
                        {
                            if ((input) == ((anon_68_BUTTON_ADD as i32) | (32768))) {
                                i = ((unsafe { ListClass::Current_Index(&raw mut missionlist2) })
                                    + (1));
                                if ((i) < (0)) {
                                    i = 0;
                                }
                                if ((i) > (missioncount)) {
                                    i = missioncount;
                                }
                            } else {
                                i = (unsafe { ListClass::Current_Index(&raw mut missionlist2) });
                                if ((i) < (0)) {
                                    i = 0;
                                }
                                if ((i) >= (missioncount)) && ((missioncount) > (0)) {
                                    i = ((missioncount) - (1));
                                }
                            }
                            j = missioncount;
                            'loop_: while ((j) > (i)) {
                                'for_body: {
                                    missions[(j) as usize] = missions[((j) - (1)) as usize];
                                }
                                j.postfix_dec();
                            }
                            missions[(i) as usize].Mission = (((TeamMissionType_TMISSION_FIRST
                                as i32)
                                + (unsafe { ListClass::Current_Index(&raw mut missionlist1) }))
                                as TeamMissionType);
                            if ((missions[(i) as usize].Mission as i32)
                                == (TeamMissionType_TMISSION_MOVE as i32))
                                || ((missions[(i) as usize].Mission as i32)
                                    == (TeamMissionType_TMISSION_UNLOAD as i32))
                            {
                                missions[(i) as usize].Argument = (({
                                    let mut __tmp_0 = { (arg_buf[(0) as usize] as i32) };
                                    if (0..=255).contains(&__tmp_0) {
                                        (__tmp_0 as u8).to_ascii_uppercase() as i32
                                    } else {
                                        __tmp_0
                                    }
                                }) - (('A' as libc::c_char)
                                    as i32));
                            } else {
                                missions[(i) as usize].Argument =
                                    (unsafe { atoi_70((arg_buf.as_mut_ptr()).cast_const()) });
                            }
                            missioncount.postfix_inc();
                            (unsafe {
                                MapEditClass::Build_Mission_List(
                                    this,
                                    missioncount,
                                    missions.as_mut_ptr(),
                                    missionbuf.as_mut_ptr(),
                                    (&mut missionlist2 as *mut ListClass),
                                )
                            });
                            (unsafe { ListClass::Set_Selected_Index(&raw mut missionlist2, i) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_DEL as i32) | (32768)) => {
                        if ((missioncount) > (0)) {
                            i = (unsafe { ListClass::Current_Index(&raw mut missionlist2) });
                            if ((i) < (0)) || ((i) >= (missioncount)) {
                                break 'switch;
                            }
                            j = i;
                            'loop_: while ((j) < ((missioncount) - (1))) {
                                'for_body: {
                                    missions[(j) as usize] = missions[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                            missioncount.postfix_dec();
                            (unsafe {
                                MapEditClass::Build_Mission_List(
                                    this,
                                    missioncount,
                                    missions.as_mut_ptr(),
                                    missionbuf.as_mut_ptr(),
                                    (&mut missionlist2 as *mut ListClass),
                                )
                            });
                            if ((i) >= (missioncount)) {
                                i.postfix_dec();
                                if ((i) < (0)) {
                                    i = 0;
                                }
                                (unsafe {
                                    ListClass::Set_Selected_Index(&raw mut missionlist2, i)
                                });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_GDI as i32) | (32768))
                        || __v == ((anon_68_BUTTON_NOD as i32) | (32768))
                        || __v == ((anon_68_BUTTON_NEU as i32) | (32768))
                        || __v == ((anon_68_BUTTON_MULTI1 as i32) | (32768))
                        || __v == ((anon_68_BUTTON_MULTI2 as i32) | (32768))
                        || __v == ((anon_68_BUTTON_MULTI3 as i32) | (32768))
                        || __v == ((anon_68_BUTTON_MULTI4 as i32) | (32768)) =>
                    {
                        house =
                            ((((input) & (!32768)) - (anon_68_BUTTON_GDI as i32)) as HousesType);
                        (unsafe {
                            MapEditClass::Set_House_Buttons(
                                this,
                                house,
                                commands,
                                (anon_68_BUTTON_GDI as i32),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_MEMBERS as i32) | (32768)) => {
                        (unsafe { GadgetClass::Turn_Off(&raw mut membersbtn) });
                        (unsafe { MapEditClass::Team_Members(this, house) });
                        display = RedrawType_REDRAW_ALL;
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_6)),
            )
        });
        (unsafe { Flag_To_Redraw_40(true) });
        (unsafe { MouseClass::Render(this) });
        if cancel {
            return (-1_i32);
        }
        (unsafe {
            TeamTypeClass::Set_Name(
                &raw mut (*(*this).CurTeam),
                (name_buf.as_mut_ptr()).cast_const(),
            )
        });
        (*(*this).CurTeam).RecruitPriority =
            (unsafe { atoi_70((recr_buf.as_mut_ptr()).cast_const()) });
        (*(*this).CurTeam).MaxAllowed =
            (unsafe { atoi_70((maxnum_buf.as_mut_ptr()).cast_const()) });
        (*(*this).CurTeam).InitNum = (unsafe { atoi_70((initnum_buf.as_mut_ptr()).cast_const()) });
        (*(*this).CurTeam).IsRoundAbout = (roundabout != 0);
        (*(*this).CurTeam).IsLearning = (learning != 0);
        (*(*this).CurTeam).IsSuicide = (suicide != 0);
        (*(*this).CurTeam).IsAutocreate = (autocreate != 0);
        (*(*this).CurTeam).IsPrebuilt = (prebuilt != 0);
        (*(*this).CurTeam).IsReinforcable = (reinforce != 0);
        (*(*this).CurTeam).IsMercenary = (mercenary != 0);
        (*(*this).CurTeam).House = house;
        (*(*this).CurTeam).MissionCount = missioncount;
        i = 0;
        'loop_: while ((i) < (missioncount)) {
            'for_body: {
                (*(*this).CurTeam).MissionList[(i) as usize] = missions[(i) as usize];
            }
            i.postfix_inc();
        }
        return (0);
    }
}
pub type anon_67 = u32;
pub const anon_67_D_DIALOG_W: anon_67 = 516;
pub const anon_67_D_DIALOG_H: anon_67 = 376;
pub const anon_67_D_DIALOG_X: anon_67 = 62;
pub const anon_67_D_DIALOG_Y: anon_67 = 12;
pub const anon_67_D_DIALOG_CX: anon_67 = 320;
pub const anon_67_D_TXT8_H: anon_67 = 22;
pub const anon_67_D_MARGIN: anon_67 = 14;
pub const anon_67_D_NAME_W: anon_67 = 120;
pub const anon_67_D_NAME_H: anon_67 = 18;
pub const anon_67_D_NAME_X: anon_67 = 176;
pub const anon_67_D_NAME_Y: anon_67 = 48;
pub const anon_67_D_PRIORITY_W: anon_67 = 120;
pub const anon_67_D_PRIORITY_H: anon_67 = 18;
pub const anon_67_D_PRIORITY_X: anon_67 = 176;
pub const anon_67_D_PRIORITY_Y: anon_67 = 66;
pub const anon_67_D_MAXNUM_W: anon_67 = 120;
pub const anon_67_D_MAXNUM_H: anon_67 = 18;
pub const anon_67_D_MAXNUM_X: anon_67 = 176;
pub const anon_67_D_MAXNUM_Y: anon_67 = 84;
pub const anon_67_D_INITNUM_W: anon_67 = 120;
pub const anon_67_D_INITNUM_H: anon_67 = 18;
pub const anon_67_D_INITNUM_X: anon_67 = 176;
pub const anon_67_D_INITNUM_Y: anon_67 = 102;
pub const anon_67_D_FEAR_W: anon_67 = 120;
pub const anon_67_D_FEAR_H: anon_67 = 18;
pub const anon_67_D_FEAR_X: anon_67 = 176;
pub const anon_67_D_FEAR_Y: anon_67 = 120;
pub const anon_67_D_GDI_W: anon_67 = 100;
pub const anon_67_D_GDI_H: anon_67 = 18;
pub const anon_67_D_GDI_X: anon_67 = 310;
pub const anon_67_D_GDI_Y: anon_67 = 75;
pub const anon_67_D_NOD_W: anon_67 = 100;
pub const anon_67_D_NOD_H: anon_67 = 18;
pub const anon_67_D_NOD_X: anon_67 = 310;
pub const anon_67_D_NOD_Y: anon_67 = 93;
pub const anon_67_D_NEU_W: anon_67 = 100;
pub const anon_67_D_NEU_H: anon_67 = 18;
pub const anon_67_D_NEU_X: anon_67 = 310;
pub const anon_67_D_NEU_Y: anon_67 = 111;
pub const anon_67_D_MULTI1_W: anon_67 = 50;
pub const anon_67_D_MULTI1_H: anon_67 = 18;
pub const anon_67_D_MULTI1_X: anon_67 = 310;
pub const anon_67_D_MULTI1_Y: anon_67 = 75;
pub const anon_67_D_MULTI2_W: anon_67 = 50;
pub const anon_67_D_MULTI2_H: anon_67 = 18;
pub const anon_67_D_MULTI2_X: anon_67 = 360;
pub const anon_67_D_MULTI2_Y: anon_67 = 75;
pub const anon_67_D_MULTI3_W: anon_67 = 50;
pub const anon_67_D_MULTI3_H: anon_67 = 18;
pub const anon_67_D_MULTI3_X: anon_67 = 310;
pub const anon_67_D_MULTI3_Y: anon_67 = 93;
pub const anon_67_D_MULTI4_W: anon_67 = 50;
pub const anon_67_D_MULTI4_H: anon_67 = 18;
pub const anon_67_D_MULTI4_X: anon_67 = 360;
pub const anon_67_D_MULTI4_Y: anon_67 = 93;
pub const anon_67_D_ROUNDABOUT_W: anon_67 = 130;
pub const anon_67_D_ROUNDABOUT_H: anon_67 = 18;
pub const anon_67_D_ROUNDABOUT_X: anon_67 = 434;
pub const anon_67_D_ROUNDABOUT_Y: anon_67 = 38;
pub const anon_67_D_LEARNING_W: anon_67 = 130;
pub const anon_67_D_LEARNING_H: anon_67 = 18;
pub const anon_67_D_LEARNING_X: anon_67 = 434;
pub const anon_67_D_LEARNING_Y: anon_67 = 56;
pub const anon_67_D_SUICIDE_W: anon_67 = 130;
pub const anon_67_D_SUICIDE_H: anon_67 = 18;
pub const anon_67_D_SUICIDE_X: anon_67 = 434;
pub const anon_67_D_SUICIDE_Y: anon_67 = 74;
pub const anon_67_D_AUTOCREATE_W: anon_67 = 130;
pub const anon_67_D_AUTOCREATE_H: anon_67 = 18;
pub const anon_67_D_AUTOCREATE_X: anon_67 = 434;
pub const anon_67_D_AUTOCREATE_Y: anon_67 = 92;
pub const anon_67_D_MERCENARY_W: anon_67 = 130;
pub const anon_67_D_MERCENARY_H: anon_67 = 18;
pub const anon_67_D_MERCENARY_X: anon_67 = 434;
pub const anon_67_D_MERCENARY_Y: anon_67 = 110;
pub const anon_67_D_PREBUILT_W: anon_67 = 130;
pub const anon_67_D_PREBUILT_H: anon_67 = 18;
pub const anon_67_D_PREBUILT_X: anon_67 = 434;
pub const anon_67_D_PREBUILT_Y: anon_67 = 128;
pub const anon_67_D_REINFORCE_W: anon_67 = 130;
pub const anon_67_D_REINFORCE_H: anon_67 = 18;
pub const anon_67_D_REINFORCE_X: anon_67 = 434;
pub const anon_67_D_REINFORCE_Y: anon_67 = 146;
pub const anon_67_D_MISSION1_W: anon_67 = 180;
pub const anon_67_D_MISSION1_H: anon_67 = 128;
pub const anon_67_D_MISSION1_X: anon_67 = 76;
pub const anon_67_D_MISSION1_Y: anon_67 = 178;
pub const anon_67_D_MISSION2_W: anon_67 = 180;
pub const anon_67_D_MISSION2_H: anon_67 = 128;
pub const anon_67_D_MISSION2_X: anon_67 = 384;
pub const anon_67_D_MISSION2_Y: anon_67 = 178;
pub const anon_67_D_ADD_W: anon_67 = 100;
pub const anon_67_D_ADD_H: anon_67 = 18;
pub const anon_67_D_ADD_X: anon_67 = 270;
pub const anon_67_D_ADD_Y: anon_67 = 196;
pub const anon_67_D_INSERT_W: anon_67 = 100;
pub const anon_67_D_INSERT_H: anon_67 = 18;
pub const anon_67_D_INSERT_X: anon_67 = 270;
pub const anon_67_D_INSERT_Y: anon_67 = 214;
pub const anon_67_D_DEL_W: anon_67 = 100;
pub const anon_67_D_DEL_H: anon_67 = 18;
pub const anon_67_D_DEL_X: anon_67 = 270;
pub const anon_67_D_DEL_Y: anon_67 = 232;
pub const anon_67_D_ARG_W: anon_67 = 100;
pub const anon_67_D_ARG_H: anon_67 = 18;
pub const anon_67_D_ARG_X: anon_67 = 270;
pub const anon_67_D_ARG_Y: anon_67 = 250;
pub const anon_67_D_MEMBERS_W: anon_67 = 100;
pub const anon_67_D_MEMBERS_H: anon_67 = 18;
pub const anon_67_D_MEMBERS_X: anon_67 = 98;
pub const anon_67_D_MEMBERS_Y: anon_67 = 356;
pub const anon_67_D_CANCEL_W: anon_67 = 100;
pub const anon_67_D_CANCEL_H: anon_67 = 18;
pub const anon_67_D_CANCEL_X: anon_67 = 270;
pub const anon_67_D_CANCEL_Y: anon_67 = 356;
pub const anon_67_D_OK_W: anon_67 = 100;
pub const anon_67_D_OK_H: anon_67 = 18;
pub const anon_67_D_OK_X: anon_67 = 442;
pub const anon_67_D_OK_Y: anon_67 = 356;
pub type anon_68 = u32;
pub const anon_68_BUTTON_NAME: anon_68 = 100;
pub const anon_68_BUTTON_RECRUIT: anon_68 = 101;
pub const anon_68_BUTTON_MAXNUM: anon_68 = 102;
pub const anon_68_BUTTON_INITNUM: anon_68 = 103;
pub const anon_68_BUTTON_FEAR: anon_68 = 104;
pub const anon_68_BUTTON_GDI: anon_68 = 105;
pub const anon_68_BUTTON_NOD: anon_68 = 106;
pub const anon_68_BUTTON_NEU: anon_68 = 107;
pub const anon_68_BUTTON_JP: anon_68 = 108;
pub const anon_68_BUTTON_MULTI1: anon_68 = 109;
pub const anon_68_BUTTON_MULTI2: anon_68 = 110;
pub const anon_68_BUTTON_MULTI3: anon_68 = 111;
pub const anon_68_BUTTON_MULTI4: anon_68 = 112;
pub const anon_68_BUTTON_MULTI5: anon_68 = 113;
pub const anon_68_BUTTON_MULTI6: anon_68 = 114;
pub const anon_68_BUTTON_ROUNDABOUT: anon_68 = 115;
pub const anon_68_BUTTON_LEARNING: anon_68 = 116;
pub const anon_68_BUTTON_SUICIDE: anon_68 = 117;
pub const anon_68_BUTTON_AUTO: anon_68 = 118;
pub const anon_68_BUTTON_MERCENARY: anon_68 = 119;
pub const anon_68_BUTTON_PREBUILT: anon_68 = 120;
pub const anon_68_BUTTON_REINFORCE: anon_68 = 121;
pub const anon_68_BUTTON_MISSION1: anon_68 = 122;
pub const anon_68_BUTTON_MISSION2: anon_68 = 123;
pub const anon_68_BUTTON_ADD: anon_68 = 124;
pub const anon_68_BUTTON_INSERT: anon_68 = 125;
pub const anon_68_BUTTON_DEL: anon_68 = 126;
pub const anon_68_BUTTON_ARG: anon_68 = 127;
pub const anon_68_BUTTON_MEMBERS: anon_68 = 128;
pub const anon_68_BUTTON_OK: anon_68 = 129;
pub const anon_68_BUTTON_CANCEL: anon_68 = 130;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
static mut tabs_69: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [130, 180] });
pub type anon_71 = u32;
pub const anon_71_D_DIALOG_W: anon_71 = 608;
pub const anon_71_D_DIALOG_X: anon_71 = 16;
pub const anon_71_D_DIALOG_CX: anon_71 = 320;
pub const anon_71_D_TXT6_H: anon_71 = 14;
pub const anon_71_D_MARGIN: anon_71 = 14;
pub const anon_71_D_PICTURE_W: anon_71 = 64;
pub const anon_71_D_PICTURE_H: anon_71 = 48;
pub const anon_71_D_ROW_H: anon_71 = 54;
pub const anon_71_D_OK_W: anon_71 = 100;
pub const anon_71_D_OK_H: anon_71 = 18;
pub const anon_71_D_OK_X: anon_71 = 210;
pub const anon_71_D_OK_Y: anon_71 = 0;
pub const anon_71_D_CANCEL_W: anon_71 = 100;
pub const anon_71_D_CANCEL_H: anon_71 = 18;
pub const anon_71_D_CANCEL_X: anon_71 = 330;
pub const anon_71_D_CANCEL_Y: anon_71 = 0;
impl MapEditClass {
    pub unsafe fn Team_Members(this: *mut Self, mut house: HousesType) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut teamclass: *mut *const TechnoTypeClass = std::ptr::null_mut();
        let mut teamcount: *mut i32 = std::ptr::null_mut();
        let mut numcols: i32 = 0_i32;
        let mut numrows: i32 = 0_i32;
        let mut dlg_y: i32 = 0_i32;
        let mut dlg_h: i32 = 0_i32;
        let mut dlg_picture_top: i32 = 0_i32;
        let mut msg_y: i32 = 0_i32;
        let mut i_id: i32 = 0_i32;
        let mut a_id: i32 = 0_i32;
        let mut u_id: i32 = 0_i32;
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
                (anon_72_BUTTON_OK as i32),
                100,
                ((((1) | (4)) | (8)) | (16)),
                (anon_71_D_OK_X as i32),
                (anon_71_D_OK_Y as i32),
                (anon_71_D_OK_W as i32),
                (anon_71_D_OK_H as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_72_BUTTON_CANCEL as i32),
                101,
                ((((1) | (4)) | (8)) | (16)),
                (anon_71_D_CANCEL_X as i32),
                (anon_71_D_CANCEL_Y as i32),
                (anon_71_D_CANCEL_W as i32),
                (anon_71_D_CANCEL_H as i32)
            )
        );
        teamclass = ((Box::leak(
            (0..((((20) + (5)) + (22)) as usize))
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut TechnoTypeClass]>>(),
        )) as *mut *const TechnoTypeClass);
        teamcount = Box::leak(
            (0..((((20) + (5)) + (22)) as usize))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        );
        i = 0;
        i_id = 0;
        'loop_: while ((i_id) < (20)) {
            'for_body: {
                if (unsafe {
                    MapEditClass::Verify_House(
                        this,
                        house,
                        (unsafe { InfantryTypeClass::As_Reference(i_id) }),
                    )
                }) {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { InfantryTypeClass::As_Reference(i_id) });
                    i.postfix_inc();
                }
            }
            i_id.postfix_inc();
        }
        a_id = 0;
        'loop_: while ((a_id) < (5)) {
            'for_body: {
                if (unsafe {
                    MapEditClass::Verify_House(
                        this,
                        house,
                        (unsafe { AircraftTypeClass::As_Reference(a_id) }),
                    )
                }) {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { AircraftTypeClass::As_Reference(a_id) });
                    i.postfix_inc();
                }
            }
            a_id.postfix_inc();
        }
        u_id = 0;
        'loop_: while ((u_id) < (22)) {
            'for_body: {
                if (unsafe {
                    MapEditClass::Verify_House(
                        this,
                        house,
                        (unsafe { UnitTypeClass::As_Reference(u_id) }),
                    )
                }) {
                    (*teamclass.offset((i) as isize)) =
                        (unsafe { UnitTypeClass::As_Reference(u_id) });
                    i.postfix_inc();
                }
            }
            u_id.postfix_inc();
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
                        if (((*(*this).CurTeam).Class[(i) as usize])
                            == (*teamclass.offset((j) as isize)))
                        {
                            (*teamcount.offset((j) as isize)) =
                                (*(*this).CurTeam).DesiredNum[(i) as usize];
                            break 'loop_;
                        }
                    }
                    j.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        numclasses = (*(*this).CurTeam).ClassCount;
        numcols = (((anon_71_D_DIALOG_W as i32) - (16)) / (anon_71_D_PICTURE_W as i32));
        numrows = ((((maxclasses) + (numcols)) - (1)) / (numcols));
        dlg_h = (((((((((anon_71_D_MARGIN as i32) + (anon_71_D_TXT6_H as i32))
            + (anon_71_D_MARGIN as i32))
            + ((numrows) * (anon_71_D_ROW_H as i32)))
            + (anon_71_D_MARGIN as i32))
            + (anon_71_D_TXT6_H as i32))
            + (anon_71_D_MARGIN as i32))
            + (anon_71_D_OK_H as i32))
            + (anon_71_D_MARGIN as i32));
        if ((dlg_h) > (400)) {
            dlg_h = 400;
        }
        dlg_y = (((400) - (dlg_h)) / (2));
        dlg_picture_top = ((((dlg_y) + (anon_71_D_MARGIN as i32)) + (anon_71_D_TXT6_H as i32))
            + (anon_71_D_MARGIN as i32));
        msg_y = ((((((dlg_y) + (anon_71_D_MARGIN as i32)) + (anon_71_D_TXT6_H as i32))
            + (anon_71_D_MARGIN as i32))
            + ((numrows) * (anon_71_D_ROW_H as i32)))
            + (anon_71_D_MARGIN as i32));
        okbtn.Y = ((((dlg_y) + (dlg_h)) - (anon_71_D_MARGIN as i32)) - (anon_71_D_OK_H as i32));
        cancelbtn.Y =
            ((((dlg_y) + (dlg_h)) - (anon_71_D_MARGIN as i32)) - (anon_71_D_CANCEL_H as i32));
        (unsafe {
            Set_Logic_Page_28((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)))
        });
        if ((((((house as i32) != (HousesType_HOUSE_GOOD as i32))
            && ((house as i32) != (HousesType_HOUSE_BAD as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI1 as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI2 as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI3 as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI4 as i32))
        {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_0)) as i32)
                == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
            {
                house = HousesType_HOUSE_MULTI1;
            } else {
                house = HousesType_HOUSE_GOOD;
            }
        }
        commands = (&mut okbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_11)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_39() });
            if (display != 0) {
                (unsafe { Hide_Mouse_37() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_33(
                            (anon_71_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_71_D_DIALOG_W as i32),
                            dlg_h,
                        )
                    });
                    (unsafe {
                        Draw_Caption_34(
                            0,
                            (anon_71_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_71_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Team Members".as_ptr(),
                            (anon_71_D_DIALOG_CX as i32),
                            ((dlg_y) + (anon_71_D_MARGIN as i32)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                            0,
                            ((((1) | (4)) | (8)) | (16)),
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
                                MapEditClass::Draw_Member(
                                    this,
                                    _ptr,
                                    _index,
                                    _quant,
                                    house,
                                    ((anon_71_D_DIALOG_X as i32) + (16)),
                                    dlg_picture_top,
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                    if ((curclass as u32) < (maxclasses as u32)) {
                        (unsafe {
                            Fancy_Text_Print_30(
                                (unsafe {
                                    ObjectTypeClass::Full_Name(
                                        &raw const (*(*teamclass.offset((curclass) as isize))),
                                    )
                                }),
                                ((anon_71_D_DIALOG_X as i32) + ((anon_71_D_DIALOG_W as i32) / (2))),
                                msg_y,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_TAN_2)),
                                0,
                                ((((1) | (4)) | (8)) | (16)),
                            )
                        });
                    }
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_38() });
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
                    __v if __v == ((anon_72_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_72_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        i = (((((unsafe { Get_Mouse_X_26() }) - (16))
                            - (anon_71_D_DIALOG_X as i32))
                            / (anon_71_D_PICTURE_W as i32))
                            + ((((unsafe { Get_Mouse_Y_27() }) - (dlg_picture_top))
                                / (anon_71_D_ROW_H as i32))
                                * (numcols)));
                        if ((i) != (curclass)) {
                            curclass = i;
                            (unsafe { Hide_Mouse_37() });
                            (unsafe {
                                let _y1: i32 = msg_y;
                                let _y2: i32 = ((msg_y) + (anon_71_D_TXT6_H as i32));
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut LogicPage_7,
                                    ))),
                                    ((anon_71_D_DIALOG_X as i32) + (8)),
                                    _y1,
                                    (((anon_71_D_DIALOG_X as i32) + (anon_71_D_DIALOG_W as i32))
                                        - (9)),
                                    _y2,
                                    0,
                                )
                            });
                            if ((curclass as u32) < (maxclasses as u32)) {
                                (unsafe {
                                    Fancy_Text_Print_30(
                                        (unsafe {
                                            ObjectTypeClass::Full_Name(
                                                &raw const (*(*teamclass
                                                    .offset((curclass) as isize))),
                                            )
                                        }),
                                        ((anon_71_D_DIALOG_X as i32)
                                            + ((anon_71_D_DIALOG_W as i32) / (2))),
                                        msg_y,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CC_GREEN_1,
                                        )),
                                        0,
                                        ((((1) | (4)) | (8)) | (16)),
                                    )
                                });
                            }
                            lheld = 0;
                            rheld = 0;
                            (unsafe { Show_Mouse_38() });
                        }
                        break 'switch;
                    }
                }
            };
            if (lheld != 0) {
                if (((unsafe {
                    TickCountClass::Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_10)),
                    )
                }) - (heldtime))
                    > (tdelay[(tindex) as usize]))
                {
                    heldtime = (unsafe {
                        TickCountClass::Time(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_10)),
                        )
                    });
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
                        MapEditClass::Draw_Member(
                            this,
                            _ptr,
                            _index,
                            _quant,
                            house,
                            ((anon_71_D_DIALOG_X as i32) + (16)),
                            dlg_picture_top,
                        )
                    });
                }
            } else {
                if (rheld != 0) {
                    if (((unsafe {
                        TickCountClass::Time(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_10)),
                        )
                    }) - (heldtime))
                        > (tdelay[(tindex) as usize]))
                    {
                        if (tindex != 0) {
                            tindex.postfix_dec();
                        }
                        heldtime = (unsafe {
                            TickCountClass::Time(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TickCount_10,
                                )),
                            )
                        });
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
                            MapEditClass::Draw_Member(
                                this,
                                _ptr,
                                _index,
                                _quant,
                                house,
                                ((anon_71_D_DIALOG_X as i32) + (16)),
                                dlg_picture_top,
                            )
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
                        (*(*this).CurTeam).DesiredNum[(i) as usize] =
                            (*teamcount.offset((j) as isize));
                        (*(*this).CurTeam).Class[(i) as usize] = (*teamclass.offset((j) as isize));
                        i.postfix_inc();
                    }
                }
                j.postfix_inc();
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_6)),
            )
        });
        (unsafe { Flag_To_Redraw_40(true) });
        (unsafe { MouseClass::Render(this) });
        {
            let __p = teamclass;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*const TechnoTypeClass>(),
                )))
            }
        };
        {
            let __p = teamcount;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
        if cancel {
            return (-1_i32);
        }
        return (0);
    }
}
pub type anon_72 = u32;
pub const anon_72_BUTTON_OK: anon_72 = 100;
pub const anon_72_BUTTON_CANCEL: anon_72 = 101;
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
        mut pic_x: i32,
        mut pic_y: i32,
    ) {
        let mut numcols: i32 =
            (((anon_71_D_DIALOG_W as i32) - (32)) / (anon_71_D_PICTURE_W as i32));
        let mut col: i32 = ((index) % (numcols));
        let mut row: i32 = ((index) / (numcols));
        let mut x: i32 = ((pic_x) + ((col) * (anon_71_D_PICTURE_W as i32)));
        let mut y: i32 = ((pic_y) + ((row) * (anon_71_D_ROW_H as i32)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_12))[(7) as usize]
            [(0) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_12))[(7) as usize]
            [(1) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_12))[(7) as usize]
            [(2) as usize] = ((640) / (8));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_12))[(7) as usize]
            [(3) as usize] = 400;
        (unsafe { Change_Window_36(7) });
        (unsafe { Hide_Mouse_37() });
        (unsafe {
            Draw_Box_35(
                x,
                y,
                (anon_71_D_PICTURE_W as i32),
                (anon_71_D_PICTURE_H as i32),
                1,
                true,
            )
        });
        (unsafe {
            TechnoTypeClass::Display(
                &raw const (*ptr),
                ((x) + ((anon_71_D_PICTURE_W as i32) / (2))),
                ((y) + ((anon_71_D_PICTURE_H as i32) / (2))),
                7,
                house,
            )
        });
        if ((quant) > (0)) {
            (unsafe {
                Fancy_Text_Print_32(
                    c"%d".as_ptr(),
                    ((x) + (1)),
                    (((y) + (anon_71_D_PICTURE_H as i32)) - (16)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_1)),
                    0,
                    (((4) | (8)) | (32)),
                    quant,
                )
            });
        }
        (unsafe { Show_Mouse_38() });
    }
}
impl MapEditClass {
    pub unsafe fn Build_Mission_List(
        this: *mut Self,
        mut missioncount: i32,
        mut missions: *mut TeamMissionTag,
        mut missionbuf: *mut [libc::c_char; 20],
        mut list: *mut ListClass,
    ) {
        'loop_: while ((unsafe { ListClass::Count(&raw mut (*list)) }) != 0) {
            (unsafe {
                let _item: *const libc::c_char =
                    (unsafe { ListClass::Get_Item(&raw mut (*list), 0) });
                ListClass::Remove_Item(&raw mut (*list), _item)
            });
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (missioncount)) {
                'for_body: {
                    if (((*missions.offset((i) as isize)).Mission as i32)
                        == (TeamMissionType_TMISSION_MOVE as i32))
                        || (((*missions.offset((i) as isize)).Mission as i32)
                            == (TeamMissionType_TMISSION_UNLOAD as i32))
                    {
                        (unsafe {
                            sprintf_66(
                                (*missionbuf.offset((i) as isize)).as_mut_ptr(),
                                c"%s\t%c".as_ptr(),
                                Box::new([
                                    (unsafe {
                                        TeamTypeClass::Name_From_Mission(
                                            (*missions.offset((i) as isize)).Mission,
                                        )
                                    })
                                    .into(),
                                    (((*missions.offset((i) as isize)).Argument)
                                        + (('A' as libc::c_char) as i32))
                                        .into(),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_66(
                                (*missionbuf.offset((i) as isize)).as_mut_ptr(),
                                c"%s\t%d".as_ptr(),
                                Box::new([
                                    (unsafe {
                                        TeamTypeClass::Name_From_Mission(
                                            (*missions.offset((i) as isize)).Mission,
                                        )
                                    })
                                    .into(),
                                    ((*missions.offset((i) as isize)).Argument).into(),
                                ]),
                            )
                        });
                    }
                    (unsafe {
                        ListClass::Add_Item(
                            &raw mut (*list),
                            ((*missionbuf.offset((i) as isize)).as_mut_ptr()).cast_const(),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_4);
    std::cell::LazyCell::force(&*&raw const TeamTable_15);
    std::cell::LazyCell::force(&*&raw const TypeTable_16);
    std::cell::LazyCell::force(&*&raw const HouseTable_17);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_18);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_19);
    std::cell::LazyCell::force(&*&raw const messageBox_20);
    std::cell::LazyCell::force(&*&raw const GreenInstance_21);
    std::cell::LazyCell::force(&*&raw const TanInstance_22);
    std::cell::LazyCell::force(&*&raw const SeenBuffStorage_23);
    std::cell::LazyCell::force(&*&raw const TeamTypes_3);
    std::cell::LazyCell::force(&*&raw const HiddenPage_6);
    std::cell::LazyCell::force(&*&raw const LogicPage_7);
    std::cell::LazyCell::force(&*&raw const SeenBuff_8);
    std::cell::LazyCell::force(&*&raw const Keyboard_9);
    std::cell::LazyCell::force(&*&raw const CC_GREEN_1);
    std::cell::LazyCell::force(&*&raw const CC_TAN_2);
    std::cell::LazyCell::force(&*&raw const TickCount_10);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_11);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_0);
    std::cell::LazyCell::force(&*&raw const WindowList_12);
    std::cell::LazyCell::force(&*&raw const WinW_13);
    std::cell::LazyCell::force(&*&raw const WinH_14);
}
