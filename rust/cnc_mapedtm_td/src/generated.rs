use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type TeamMissionType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct TeamMissionTag {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub Idx: i32,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub Idx: i32,
    pub IniName: [c_char; 32],
    pub Name: i32,
}
impl ObjectTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoTypeClass {
    pub Idx: i32,
    pub IniName: [c_char; 32],
    pub Name: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub Suffix: [c_char; 16],
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();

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
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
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
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TeamTypesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypesClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl GadgetClass {
pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
        (*record_4_get_mut())
            .TurnOnCalls
            .postfix_inc();
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
        (*record_4_get_mut())
            .TurnOffCalls
            .postfix_inc();
    }
pub unsafe fn Draw_All(this: *mut Self) {
        (*record_4_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_4_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_4_get_mut()).InputPos)
            < ((*record_4_get_mut()).InputSeqLen))
        {
            return (*record_4_get_mut()).InputSeq
                [((*record_4_get_mut())
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*record_4_get_mut())
            .AddTailCalls
            .postfix_inc();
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
#[derive(Copy, Clone)]
pub struct ListClass {
    pub Id: i32,
    pub OnOff: i32,

    pub Items: [*const c_char; 64],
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
        mut up: *const c_void,
        mut down: *const c_void,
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
        (*record_4_get_mut())
            .ListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_4_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_4_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (64)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Remove_Item(this: *mut Self, mut item: *const c_char) {
        (*record_4_get_mut())
            .RemoveItemCalls
            .postfix_inc();
        (*record_4_get_mut()).LastRemovedItemHash =
            (unsafe { hash_cstr(item) });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body_2: {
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
pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *const c_char {
        (*record_4_get_mut())
            .GetItemCalls
            .postfix_inc();
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return c"".as_ptr();
        }
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*this).Id) == (100))
            && (((*record_4_get_mut()).TeamListIndex) >= (0))
        {
            return (*record_4_get_mut()).TeamListIndex;
        }
        if (((*this).Id) == (122))
            && (((*record_4_get_mut()).Mission1Index) >= (0))
        {
            return (*record_4_get_mut()).Mission1Index;
        }
        if (((*this).Id) == (123))
            && (((*record_4_get_mut()).Mission2Index) >= (0))
        {
            return (*record_4_get_mut()).Mission2Index;
        }
        return (*this).SelectedIndex;
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*record_4_get_mut())
            .SetTabsCalls
            .postfix_inc();
        (*this).Tabs[(0) as usize] = (*tabs.offset((0) as isize));
        (*this).Tabs[(1) as usize] = (*tabs.offset((1) as isize));
        (*record_4_get_mut()).LastTabs[(0) as usize] =
            (*tabs.offset((0) as isize));
        (*record_4_get_mut()).LastTabs[(1) as usize] =
            (*tabs.offset((1) as isize));
        (*record_4_get_mut()).LastTabs[(2) as usize] = 0;
        (*record_4_get_mut()).LastTabs[(3) as usize] = 0;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub Id: i32,
    pub OnOff: i32,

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
        (*record_4_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*record_4_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(0);
        (*record_4_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
pub type EditClass_EditType = u32;
pub const EditClass_EditType_ALPHANUMERIC: EditClass_EditType = 0;
pub const EditClass_EditType_NUMERIC: EditClass_EditType = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EditClass {
    pub Id: i32,
    pub OnOff: i32,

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
        mut buf: *mut c_char,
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
        (*record_4_get_mut())
            .EditCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *const c_char, mut maxlen: i32) {
        (*record_4_get_mut())
            .EditSetTextCalls
            .postfix_inc();
        (*record_4_get_mut()).LastEditSetTextId =
            (*this).ButtonId;
        (*record_4_get_mut()).LastEditSetTextHash =
            (unsafe { hash_cstr(text) });
        (*record_4_get_mut()).LastEditSetTextLen = maxlen;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Data: [u8; 64],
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
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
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
#[derive(Copy, Clone, Default)]
pub struct TickCountClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfacesType {
    pub SurfacesRestored: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Idx: i32,
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapEditClass {
    pub CurTeam: *mut TeamTypeClass,
    pub Changed: i32,
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapedtmTdStubRecord {
    pub NewTeamFails: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub RemoveCalls: i32,
    pub LastRemoveIdx: i32,
    pub SetNameCalls: i32,
    pub LastSetNameHash: i64,
    pub MessageBoxCalls: i32,
    pub LastMessage: [c_char; 128],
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
                LastMessage: [(0 as c_char); 128],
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_4_SyncCell<T>(T);
impl<T> std::ops::Deref for record_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_4_SyncCell<T> {}
unsafe impl<T> Send for record_4_SyncCell<T> {}

unsafe fn __static_init_record_4() -> record_4_SyncCell<MapedtmTdStubRecord> {
    record_4_SyncCell(unsafe {  <MapedtmTdStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_4: std::sync::OnceLock<record_4_SyncCell<MapedtmTdStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_4_get() -> &'static MapedtmTdStubRecord {
    &record_4.get_or_init(|| unsafe { __static_init_record_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_4_get_mut() -> &'static mut MapedtmTdStubRecord {
    let cell = record_4.get_or_init(|| unsafe { __static_init_record_4() });
    &mut (*(cell as *const record_4_SyncCell<MapedtmTdStubRecord> as *mut record_4_SyncCell<MapedtmTdStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTable_15_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTable_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTable_15_SyncCell<T> {}
unsafe impl<T> Send for TeamTable_15_SyncCell<T> {}

unsafe fn __static_init_TeamTable_15() -> TeamTable_15_SyncCell<[TeamTypeClass; 64]> {
    TeamTable_15_SyncCell(unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TeamTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TeamTable_15: std::sync::OnceLock<TeamTable_15_SyncCell<[TeamTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTable_15_get() -> &'static [TeamTypeClass; 64] {
    &TeamTable_15.get_or_init(|| unsafe { __static_init_TeamTable_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTable_15_get_mut() -> &'static mut [TeamTypeClass; 64] {
    let cell = TeamTable_15.get_or_init(|| unsafe { __static_init_TeamTable_15() });
    &mut (*(cell as *const TeamTable_15_SyncCell<[TeamTypeClass; 64]> as *mut TeamTable_15_SyncCell<[TeamTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeTable_16_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeTable_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeTable_16_SyncCell<T> {}
unsafe impl<T> Send for TypeTable_16_SyncCell<T> {}

unsafe fn __static_init_TypeTable_16() -> TypeTable_16_SyncCell<[TechnoTypeClass; 64]> {
    TypeTable_16_SyncCell(unsafe {  [<TechnoTypeClass>::default(); 64]
    })
}

/// The static, initialised exactly once.
pub static TypeTable_16: std::sync::OnceLock<TypeTable_16_SyncCell<[TechnoTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_16_get() -> &'static [TechnoTypeClass; 64] {
    &TypeTable_16.get_or_init(|| unsafe { __static_init_TypeTable_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_16_get_mut() -> &'static mut [TechnoTypeClass; 64] {
    let cell = TypeTable_16.get_or_init(|| unsafe { __static_init_TypeTable_16() });
    &mut (*(cell as *const TypeTable_16_SyncCell<[TechnoTypeClass; 64]> as *mut TypeTable_16_SyncCell<[TechnoTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_17_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_17_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_17_SyncCell<T> {}

unsafe fn __static_init_HouseTable_17() -> HouseTable_17_SyncCell<[HouseTypeClass; 16]> {
    HouseTable_17_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTable_17: std::sync::OnceLock<HouseTable_17_SyncCell<[HouseTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_17_get() -> &'static [HouseTypeClass; 16] {
    &HouseTable_17.get_or_init(|| unsafe { __static_init_HouseTable_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_17_get_mut() -> &'static mut [HouseTypeClass; 16] {
    let cell = HouseTable_17.get_or_init(|| unsafe { __static_init_HouseTable_17() });
    &mut (*(cell as *const HouseTable_17_SyncCell<[HouseTypeClass; 16]> as *mut HouseTable_17_SyncCell<[HouseTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_18_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_18_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_18_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_18() -> KeyboardInstance_18_SyncCell<KeyboardClass> {
    KeyboardInstance_18_SyncCell(unsafe {
        {
            let mut __v: KeyboardClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_18: std::sync::OnceLock<KeyboardInstance_18_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_18_get() -> &'static KeyboardClass {
    &KeyboardInstance_18.get_or_init(|| unsafe { __static_init_KeyboardInstance_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_18_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_18.get_or_init(|| unsafe { __static_init_KeyboardInstance_18() });
    &mut (*(cell as *const KeyboardInstance_18_SyncCell<KeyboardClass> as *mut KeyboardInstance_18_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_19_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_19_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_19_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_19() -> LogicPageInstance_19_SyncCell<GraphicViewPortClass> {
    LogicPageInstance_19_SyncCell(unsafe {  <GraphicViewPortClass>::default()
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_19: std::sync::OnceLock<LogicPageInstance_19_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_19_get() -> &'static GraphicViewPortClass {
    &LogicPageInstance_19.get_or_init(|| unsafe { __static_init_LogicPageInstance_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_19_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = LogicPageInstance_19.get_or_init(|| unsafe { __static_init_LogicPageInstance_19() });
    &mut (*(cell as *const LogicPageInstance_19_SyncCell<GraphicViewPortClass> as *mut LogicPageInstance_19_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_20_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_20_SyncCell<T> {}
unsafe impl<T> Send for messageBox_20_SyncCell<T> {}

unsafe fn __static_init_messageBox_20() -> messageBox_20_SyncCell<CCMessageBoxClass> {
    messageBox_20_SyncCell(unsafe {  <CCMessageBoxClass>::default()
    })
}

/// The static, initialised exactly once.
pub static messageBox_20: std::sync::OnceLock<messageBox_20_SyncCell<CCMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_20_get() -> &'static CCMessageBoxClass {
    &messageBox_20.get_or_init(|| unsafe { __static_init_messageBox_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_20_get_mut() -> &'static mut CCMessageBoxClass {
    let cell = messageBox_20.get_or_init(|| unsafe { __static_init_messageBox_20() });
    &mut (*(cell as *const messageBox_20_SyncCell<CCMessageBoxClass> as *mut messageBox_20_SyncCell<CCMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GreenInstance_21_SyncCell<T>(T);
impl<T> std::ops::Deref for GreenInstance_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GreenInstance_21_SyncCell<T> {}
unsafe impl<T> Send for GreenInstance_21_SyncCell<T> {}

unsafe fn __static_init_GreenInstance_21() -> GreenInstance_21_SyncCell<RemapControlType> {
    GreenInstance_21_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static GreenInstance_21: std::sync::OnceLock<GreenInstance_21_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GreenInstance_21_get() -> &'static RemapControlType {
    &GreenInstance_21.get_or_init(|| unsafe { __static_init_GreenInstance_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GreenInstance_21_get_mut() -> &'static mut RemapControlType {
    let cell = GreenInstance_21.get_or_init(|| unsafe { __static_init_GreenInstance_21() });
    &mut (*(cell as *const GreenInstance_21_SyncCell<RemapControlType> as *mut GreenInstance_21_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TanInstance_22_SyncCell<T>(T);
impl<T> std::ops::Deref for TanInstance_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TanInstance_22_SyncCell<T> {}
unsafe impl<T> Send for TanInstance_22_SyncCell<T> {}

unsafe fn __static_init_TanInstance_22() -> TanInstance_22_SyncCell<RemapControlType> {
    TanInstance_22_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static TanInstance_22: std::sync::OnceLock<TanInstance_22_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TanInstance_22_get() -> &'static RemapControlType {
    &TanInstance_22.get_or_init(|| unsafe { __static_init_TanInstance_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TanInstance_22_get_mut() -> &'static mut RemapControlType {
    let cell = TanInstance_22.get_or_init(|| unsafe { __static_init_TanInstance_22() });
    &mut (*(cell as *const TanInstance_22_SyncCell<RemapControlType> as *mut TanInstance_22_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffStorage_23_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffStorage_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffStorage_23_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffStorage_23_SyncCell<T> {}

unsafe fn __static_init_SeenBuffStorage_23() -> SeenBuffStorage_23_SyncCell<[c_char; 8]> {
    SeenBuffStorage_23_SyncCell(unsafe {  [(0 as c_char); 8]
    })
}

/// The static, initialised exactly once.
pub static SeenBuffStorage_23: std::sync::OnceLock<SeenBuffStorage_23_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_23_get() -> &'static [c_char; 8] {
    &SeenBuffStorage_23.get_or_init(|| unsafe { __static_init_SeenBuffStorage_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_23_get_mut() -> &'static mut [c_char; 8] {
    let cell = SeenBuffStorage_23.get_or_init(|| unsafe { __static_init_SeenBuffStorage_23() });
    &mut (*(cell as *const SeenBuffStorage_23_SyncCell<[c_char; 8]> as *mut SeenBuffStorage_23_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_3_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_3_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_3_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_3() -> TeamTypes_3_SyncCell<TeamTypesClass> {
    TeamTypes_3_SyncCell(unsafe {
        {
            let mut __v: TeamTypesClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static TeamTypes_3: std::sync::OnceLock<TeamTypes_3_SyncCell<TeamTypesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_3_get() -> &'static TeamTypesClass {
    &TeamTypes_3.get_or_init(|| unsafe { __static_init_TeamTypes_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_3_get_mut() -> &'static mut TeamTypesClass {
    let cell = TeamTypes_3.get_or_init(|| unsafe { __static_init_TeamTypes_3() });
    &mut (*(cell as *const TeamTypes_3_SyncCell<TeamTypesClass> as *mut TeamTypes_3_SyncCell<TeamTypesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_6_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_6_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_6_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_6() -> HiddenPage_6_SyncCell<GraphicBufferClass> {
    HiddenPage_6_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HiddenPage_6: std::sync::OnceLock<HiddenPage_6_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_6_get() -> &'static GraphicBufferClass {
    &HiddenPage_6.get_or_init(|| unsafe { __static_init_HiddenPage_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_6_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_6.get_or_init(|| unsafe { __static_init_HiddenPage_6() });
    &mut (*(cell as *const HiddenPage_6_SyncCell<GraphicBufferClass> as *mut HiddenPage_6_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_7_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_7_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_7_SyncCell<T> {}

unsafe fn __static_init_LogicPage_7() -> LogicPage_7_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_7_SyncCell(unsafe {
        (&raw mut (*LogicPageInstance_19_get_mut())
            as *mut GraphicViewPortClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_7: std::sync::OnceLock<LogicPage_7_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_7_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_7.get_or_init(|| unsafe { __static_init_LogicPage_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_7_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_7.get_or_init(|| unsafe { __static_init_LogicPage_7() });
    &mut (*(cell as *const LogicPage_7_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_7_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_8_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_8_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_8_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_8() -> SeenBuff_8_SyncCell<*mut c_void> {
    SeenBuff_8_SyncCell(unsafe {
        ((*SeenBuffStorage_23_get_mut()).as_mut_ptr()
            as *mut c_void)

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_8: std::sync::OnceLock<SeenBuff_8_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_8_get() -> &'static *mut c_void {
    &SeenBuff_8.get_or_init(|| unsafe { __static_init_SeenBuff_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_8_get_mut() -> &'static mut *mut c_void {
    let cell = SeenBuff_8.get_or_init(|| unsafe { __static_init_SeenBuff_8() });
    &mut (*(cell as *const SeenBuff_8_SyncCell<*mut c_void> as *mut SeenBuff_8_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_9_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_9_SyncCell<T> {}

unsafe fn __static_init_Keyboard_9() -> Keyboard_9_SyncCell<*mut KeyboardClass> {
    Keyboard_9_SyncCell(unsafe {
        (&raw mut (*KeyboardInstance_18_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static Keyboard_9: std::sync::OnceLock<Keyboard_9_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_9_get() -> &'static *mut KeyboardClass {
    &Keyboard_9.get_or_init(|| unsafe { __static_init_Keyboard_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_9_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_9.get_or_init(|| unsafe { __static_init_Keyboard_9() });
    &mut (*(cell as *const Keyboard_9_SyncCell<*mut KeyboardClass> as *mut Keyboard_9_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CC_GREEN_1_SyncCell<T>(T);
impl<T> std::ops::Deref for CC_GREEN_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CC_GREEN_1_SyncCell<T> {}
unsafe impl<T> Send for CC_GREEN_1_SyncCell<T> {}

unsafe fn __static_init_CC_GREEN_1() -> CC_GREEN_1_SyncCell<*mut RemapControlType> {
    CC_GREEN_1_SyncCell(unsafe {
        (&raw mut (*GreenInstance_21_get_mut())
            as *mut RemapControlType)

    })
}

/// The static, initialised exactly once.
pub static CC_GREEN_1: std::sync::OnceLock<CC_GREEN_1_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CC_GREEN_1_get() -> &'static *mut RemapControlType {
    &CC_GREEN_1.get_or_init(|| unsafe { __static_init_CC_GREEN_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CC_GREEN_1_get_mut() -> &'static mut *mut RemapControlType {
    let cell = CC_GREEN_1.get_or_init(|| unsafe { __static_init_CC_GREEN_1() });
    &mut (*(cell as *const CC_GREEN_1_SyncCell<*mut RemapControlType> as *mut CC_GREEN_1_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CC_TAN_2_SyncCell<T>(T);
impl<T> std::ops::Deref for CC_TAN_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CC_TAN_2_SyncCell<T> {}
unsafe impl<T> Send for CC_TAN_2_SyncCell<T> {}

unsafe fn __static_init_CC_TAN_2() -> CC_TAN_2_SyncCell<*mut RemapControlType> {
    CC_TAN_2_SyncCell(unsafe {
        (&raw mut (*TanInstance_22_get_mut())
            as *mut RemapControlType)

    })
}

/// The static, initialised exactly once.
pub static CC_TAN_2: std::sync::OnceLock<CC_TAN_2_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CC_TAN_2_get() -> &'static *mut RemapControlType {
    &CC_TAN_2.get_or_init(|| unsafe { __static_init_CC_TAN_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CC_TAN_2_get_mut() -> &'static mut *mut RemapControlType {
    let cell = CC_TAN_2.get_or_init(|| unsafe { __static_init_CC_TAN_2() });
    &mut (*(cell as *const CC_TAN_2_SyncCell<*mut RemapControlType> as *mut CC_TAN_2_SyncCell<*mut RemapControlType>)).0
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

unsafe fn __static_init_TickCount_10() -> TickCount_10_SyncCell<TickCountClass> {
    TickCount_10_SyncCell(unsafe {  <TickCountClass>::default()
    })
}

/// The static, initialised exactly once.
pub static TickCount_10: std::sync::OnceLock<TickCount_10_SyncCell<TickCountClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_10_get() -> &'static TickCountClass {
    &TickCount_10.get_or_init(|| unsafe { __static_init_TickCount_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_10_get_mut() -> &'static mut TickCountClass {
    let cell = TickCount_10.get_or_init(|| unsafe { __static_init_TickCount_10() });
    &mut (*(cell as *const TickCount_10_SyncCell<TickCountClass> as *mut TickCount_10_SyncCell<TickCountClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_11_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_11_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_11_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_11() -> AllSurfaces_11_SyncCell<SurfacesType> {
    AllSurfaces_11_SyncCell(unsafe {  <SurfacesType>::default()
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_11: std::sync::OnceLock<AllSurfaces_11_SyncCell<SurfacesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_11_get() -> &'static SurfacesType {
    &AllSurfaces_11.get_or_init(|| unsafe { __static_init_AllSurfaces_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_11_get_mut() -> &'static mut SurfacesType {
    let cell = AllSurfaces_11.get_or_init(|| unsafe { __static_init_AllSurfaces_11() });
    &mut (*(cell as *const AllSurfaces_11_SyncCell<SurfacesType> as *mut AllSurfaces_11_SyncCell<SurfacesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_0_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_0_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_0_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_0() -> ScenPlayer_0_SyncCell<ScenarioPlayerType> {
    ScenPlayer_0_SyncCell(unsafe {  ScenarioPlayerType_SCEN_PLAYER_GDI
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_0: std::sync::OnceLock<ScenPlayer_0_SyncCell<ScenarioPlayerType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_0_get() -> &'static ScenarioPlayerType {
    &ScenPlayer_0.get_or_init(|| unsafe { __static_init_ScenPlayer_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_0_get_mut() -> &'static mut ScenarioPlayerType {
    let cell = ScenPlayer_0.get_or_init(|| unsafe { __static_init_ScenPlayer_0() });
    &mut (*(cell as *const ScenPlayer_0_SyncCell<ScenarioPlayerType> as *mut ScenPlayer_0_SyncCell<ScenarioPlayerType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_12_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_12_SyncCell<T> {}
unsafe impl<T> Send for WindowList_12_SyncCell<T> {}

unsafe fn __static_init_WindowList_12() -> WindowList_12_SyncCell<[[i32; 4]; 16]> {
    WindowList_12_SyncCell(unsafe {  [[0_i32; 4]; 16]
    })
}

/// The static, initialised exactly once.
pub static WindowList_12: std::sync::OnceLock<WindowList_12_SyncCell<[[i32; 4]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_12_get() -> &'static [[i32; 4]; 16] {
    &WindowList_12.get_or_init(|| unsafe { __static_init_WindowList_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_12_get_mut() -> &'static mut [[i32; 4]; 16] {
    let cell = WindowList_12.get_or_init(|| unsafe { __static_init_WindowList_12() });
    &mut (*(cell as *const WindowList_12_SyncCell<[[i32; 4]; 16]> as *mut WindowList_12_SyncCell<[[i32; 4]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinW_13_SyncCell<T>(T);
impl<T> std::ops::Deref for WinW_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinW_13_SyncCell<T> {}
unsafe impl<T> Send for WinW_13_SyncCell<T> {}

unsafe fn __static_init_WinW_13() -> WinW_13_SyncCell<i32> {
    WinW_13_SyncCell(unsafe {  640
    })
}

/// The static, initialised exactly once.
pub static WinW_13: std::sync::OnceLock<WinW_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinW_13_get() -> &'static i32 {
    &WinW_13.get_or_init(|| unsafe { __static_init_WinW_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinW_13_get_mut() -> &'static mut i32 {
    let cell = WinW_13.get_or_init(|| unsafe { __static_init_WinW_13() });
    &mut (*(cell as *const WinW_13_SyncCell<i32> as *mut WinW_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinH_14_SyncCell<T>(T);
impl<T> std::ops::Deref for WinH_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinH_14_SyncCell<T> {}
unsafe impl<T> Send for WinH_14_SyncCell<T> {}

unsafe fn __static_init_WinH_14() -> WinH_14_SyncCell<i32> {
    WinH_14_SyncCell(unsafe {  400
    })
}

/// The static, initialised exactly once.
pub static WinH_14: std::sync::OnceLock<WinH_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinH_14_get() -> &'static i32 {
    &WinH_14.get_or_init(|| unsafe { __static_init_WinH_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinH_14_get_mut() -> &'static mut i32 {
    let cell = WinH_14.get_or_init(|| unsafe { __static_init_WinH_14() });
    &mut (*(cell as *const WinH_14_SyncCell<i32> as *mut WinH_14_SyncCell<i32>)).0
}
pub unsafe fn hash_cstr(mut s: *const c_char) -> i64 {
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
pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsRoundAbout).write(false);
        (&raw mut (*this).IsLearning).write(false);
        (&raw mut (*this).IsSuicide).write(false);
        (&raw mut (*this).IsAutocreate).write(false);
        (&raw mut (*this).IsMercenary).write(false);
        (&raw mut (*this).IsPrebuilt).write(true);
        (&raw mut (*this).IsReinforcable).write(true);
        (&raw mut (*this).IsTransient).write(false);
        (&raw mut (*this).RecruitPriority).write(7_i32);
        (&raw mut (*this).InitNum).write(0_i32);
        (&raw mut (*this).MaxAllowed).write(0_i32);
        (&raw mut (*this).Fear).write(0_i32);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).MissionCount).write(0_i32);
        (&raw mut (*this).MissionList).write([TeamMissionTag { Mission: TeamMissionType_TMISSION_NONE, Argument: 0 }; 20]);
        (&raw mut (*this).ClassCount).write(0_i32);
        (&raw mut (*this).Class).write([std::ptr::null(); 5]);
        (&raw mut (*this).DesiredNum).write([0_i32; 5]);
    }
pub unsafe fn operator_new(mut size: usize) -> *mut c_void {
        (*record_4_get_mut())
            .NewCalls
            .postfix_inc();
        if ((*record_4_get_mut()).NewTeamFails != 0) {
            return std::ptr::null_mut();
        }
        let mut ptr: *mut c_void = cnc_malloc(size);
        if !(ptr).is_null() {
            {
                let mut byte_0 = ptr as *mut u8;
                for offset in 0..size {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return ptr;
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*record_4_get_mut())
            .DeleteCalls
            .postfix_inc();
        cnc_free(ptr);
    }
pub unsafe fn Remove(this: *mut Self) {
        (*record_4_get_mut())
            .RemoveCalls
            .postfix_inc();
        (*record_4_get_mut()).LastRemoveIdx = -1_i32;
        (*this).IsActive = false;
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*TeamTypes_3_get_mut()).Count_))
            {
                'for_body: {
                    if (((*TeamTypes_3_get_mut()).Items
                        [(i) as usize])
                        == (this))
                    {
                        (*record_4_get_mut()).LastRemoveIdx =
                            i;
                        {
                            let mut j: i32 = i;
                            'loop__3: while (((j) + (1))
                                < ((*TeamTypes_3_get_mut())
                                    .Count_))
                            {
                                'for_body_3: {
                                    (*TeamTypes_3_get_mut())
                                        .Items[(j) as usize] = (*TeamTypes_3_get_mut())
                                    .Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*TeamTypes_3_get_mut())
                            .Count_
                            .postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Name(this: *mut Self, mut buf: *const c_char) {
        (*record_4_get_mut())
            .SetNameCalls
            .postfix_inc();
        (*record_4_get_mut()).LastSetNameHash =
            (unsafe { hash_cstr(buf) });
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(
                ___dest,
                if !(buf).is_null() { buf } else { c"".as_ptr() },
                ___n,
            )
        });
        (*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
    }
pub unsafe fn Name_From_Mission(mut mission: TeamMissionType) -> *const c_char {
        if ((mission as i32) < (0)) || ((mission as i32) >= (TeamMissionType_TMISSION_COUNT as i32))
        {
            return c"".as_ptr();
        }
        return (*TMissions_25_get_mut())[(mission) as usize];
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TMissions_25_SyncCell<T>(T);
impl<T> std::ops::Deref for TMissions_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TMissions_25_SyncCell<T> {}
unsafe impl<T> Send for TMissions_25_SyncCell<T> {}

unsafe fn __static_init_TMissions_25() -> TMissions_25_SyncCell<[*const c_char; 12]> {
    TMissions_25_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static TMissions_25: std::sync::OnceLock<TMissions_25_SyncCell<[*const c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TMissions_25_get() -> &'static [*const c_char; 12] {
    &TMissions_25.get_or_init(|| unsafe { __static_init_TMissions_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TMissions_25_get_mut() -> &'static mut [*const c_char; 12] {
    let cell = TMissions_25.get_or_init(|| unsafe { __static_init_TMissions_25() });
    &mut (*(cell as *const TMissions_25_SyncCell<[*const c_char; 12]> as *mut TMissions_25_SyncCell<[*const c_char; 12]>)).0
}
impl TechnoTypeClass {
    pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*record_4_get_mut())
            .DisplayCalls
            .postfix_inc();
        (*record_4_get_mut()).LastDisplayIdx = (*this).Idx;
        (*record_4_get_mut()).LastDisplayX = x;
        (*record_4_get_mut()).LastDisplayY = y;
        (*record_4_get_mut()).LastDisplayWindow = window;
        (*record_4_get_mut()).LastDisplayHouse =
            (house as i32);
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_16_get_mut())[(id) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_16_get_mut())
            [((20) + (id)) as usize];
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_16_get_mut())
            [(((20) + (5)) + (id)) as usize];
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &(*HouseTable_17_get_mut())
            [((house as i32) + (1)) as usize];
    }
}

impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_4_get_mut())
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*record_4_get_mut())
            .RenderCalls
            .postfix_inc();
    }
}
impl TickCountClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return ((*record_4_get_mut()).TickValue as i32);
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
        (*record_4_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_4_get_mut()).LastFillX1 = x1;
        (*record_4_get_mut()).LastFillY1 = y1;
        (*record_4_get_mut()).LastFillX2 = x2;
        (*record_4_get_mut()).LastFillY2 = y2;
        (*record_4_get_mut()).LastFillColor = color;
    }
}
pub unsafe fn Get_Mouse_X() -> i32 {
    return (*(*Keyboard_9_get_mut())).MouseQX;
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    return (*(*Keyboard_9_get_mut())).MouseQY;
}
pub unsafe fn Set_Logic_Page(mut page: *mut c_void) -> *mut c_void {
    (*record_4_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
    return (*SeenBuff_8_get_mut());
}
pub unsafe fn fancy_record(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (*record_4_get_mut())
        .FancyCalls
        .postfix_inc();
    (*record_4_get_mut()).LastFancyTextHash = text_hash;
    (*record_4_get_mut()).LastFancyX = x;
    (*record_4_get_mut()).LastFancyY = y;
    (*record_4_get_mut()).LastFancyBack = back;
    (*record_4_get_mut()).LastFancyFlags = flags;
    (*record_4_get_mut()).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_30(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record((text as i64), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_31(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record((unsafe { hash_cstr(text) }), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_32(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe { fancy_record((unsafe { hash_cstr(text) }), x, y, back, flags, quant) });
}
pub unsafe fn Dialog_Box(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_4_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_4_get_mut()).LastBoxX = x;
    (*record_4_get_mut()).LastBoxY = y;
    (*record_4_get_mut()).LastBoxW = w;
    (*record_4_get_mut()).LastBoxH = h;
}
pub unsafe fn Draw_Caption(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_4_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_4_get_mut()).LastCaptionText = text;
}
pub unsafe fn Draw_Box(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*record_4_get_mut())
        .DrawBoxCalls
        .postfix_inc();
    (*record_4_get_mut()).LastDrawBoxX = x;
    (*record_4_get_mut()).LastDrawBoxY = y;
    (*record_4_get_mut()).LastDrawBoxW = w;
    (*record_4_get_mut()).LastDrawBoxH = h;
    (*record_4_get_mut()).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window(mut window: i32) {
    (*record_4_get_mut())
        .ChangeWindowCalls
        .postfix_inc();
    (*record_4_get_mut()).LastChangeWindow = window;
}
pub unsafe fn Hide_Mouse() {
    (*record_4_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse() {
    (*record_4_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back() {
    (*record_4_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw(mut redraw: bool) {
    (*record_4_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Hires_Retrieve(mut filename: *const c_char) -> *const c_void {
    (*record_4_get_mut())
        .HiresCalls
        .postfix_inc();
    (*record_4_get_mut()).LastHiresHash =
        (unsafe { hash_cstr(filename) });
    return ((*SeenBuffStorage_23_get_mut()).as_mut_ptr()
        as *const c_void);
}
impl CCMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: *const c_char) {
        (*record_4_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_4_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
}
pub unsafe fn CCMessageBox() -> *mut CCMessageBoxClass {
    return &mut (*messageBox_20_get_mut());
}
impl MapEditClass {
pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        (*record_4_get_mut())
            .VerifyHouseCalls
            .postfix_inc();
        (*record_4_get_mut()).LastVerifyHouse = (house as i32);
        if !(!(objtype).is_null()) {
            (*record_4_get_mut()).LastVerifyObjIdx = -1_i32;
        } else {
            let mut off: i64 = ((((objtype as *const c_char) as usize
                - ((*TypeTable_16_get_mut()).as_mut_ptr()
                    as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64);
            let mut sz: i64 = (::std::mem::size_of::<TechnoTypeClass>() as i64);
            (*record_4_get_mut()).LastVerifyObjIdx =
                if ((((off) >= (0_i64)) && ((off) < ((64_i64) * (sz))))
                    && (((off) % (sz)) == (0_i64)))
                {
                    (((off) / (sz)) as i32)
                } else {
                    -2_i32
                };
        }
        return (((*record_4_get_mut()).VerifyHouseResult)
            != (0));
    }
pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*record_4_get_mut())
            .SetHouseButtonsCalls
            .postfix_inc();
        (*record_4_get_mut()).LastHouseButtonsHouse =
            (house as i32);
        (*record_4_get_mut()).LastHouseButtonsBase = base_id;
    }
pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const c_char) {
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
                            let mut __p: *mut TeamTypeClass =
                                (TeamTypeClass::operator_new(::std::mem::size_of::<TeamTypeClass>())
                                    as *mut TeamTypeClass);
                            if !__p.is_null() {
                                TeamTypeClass::construct(__p);
                            }
                            __p
                        };
                        if !((*this).CurTeam).is_null() {
                            if ((unsafe { MapEditClass::Edit_Team(this) }) == (-1_i32)) {
                                {
                                    let mut __p = (*this).CurTeam;
                                    if !__p.is_null() {
                                        TeamTypeClass::operator_delete(__p as *mut c_void)
                                    }
                                };
                                (*this).CurTeam = std::ptr::null_mut();
                            } else {
                                (*this).Changed = 1;
                            }
                        } else {
                            (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox() })),
                                    c"No more teams available.".as_ptr(),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_6_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
pub unsafe fn Select_Team(this: *mut Self, mut caption: *const c_char) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut teamtext: [*mut c_char; 61] = [std::ptr::null_mut(); 61];
        let mut input: i32 = 0_i32;
        let mut edit_team: bool = false;
        let mut new_team: bool = false;
        let mut del_team: bool = false;
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut def_idx: i32 = 0_i32;
        let mut txt: [c_char; 10] = [(0 as c_char); 10];
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        let mut teamlist: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut teamlist,
                (anon_62_TEAM_LIST as i32),
                (anon_61_D_LIST_X as i32),
                (anon_61_D_LIST_Y as i32),
                (anon_61_D_LIST_W as i32),
                (anon_61_D_LIST_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut editbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut editbtn,
                (anon_62_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_EDIT_X as i32),
                (anon_61_D_EDIT_Y as i32),
                (anon_61_D_EDIT_W as i32),
                (anon_61_D_EDIT_H as i32)
            );
        let mut newbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut newbtn,
                (anon_62_BUTTON_NEW as i32),
                c"New".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_NEW_X as i32),
                (anon_61_D_NEW_Y as i32),
                (anon_61_D_NEW_W as i32),
                (anon_61_D_NEW_H as i32)
            );
        let mut deletebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut deletebtn,
                (anon_62_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_DELETE_X as i32),
                (anon_61_D_DELETE_Y as i32),
                (anon_61_D_DELETE_W as i32),
                (anon_61_D_DELETE_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn,
                (anon_62_BUTTON_OK as i32),
                100,
                ((((1) | (4)) | (8)) | (16)),
                (anon_61_D_OK_X as i32),
                (anon_61_D_OK_Y as i32),
                (anon_61_D_OK_W as i32),
                (anon_61_D_OK_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_8_get_mut()))
        });
        def_idx = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TeamTypesClass::Count(
                    &raw mut (*TeamTypes_3_get_mut()),
                )
            }))
        {
            'for_body: {
                teamtext[(i) as usize] = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..255_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                (unsafe {
                    let ___dest: *mut c_char = teamtext[(i) as usize];
                    let ___src: *const c_char = ((*(unsafe {
                        TeamTypesClass::Ptr(
                            &raw mut (*TeamTypes_3_get_mut()),
                            i,
                        )
                    }))
                    .IniName
                    .as_mut_ptr())
                    .cast_const();
                    cnc_strcpy(___dest, ___src)
                });
                (unsafe { cnc_strcat(teamtext[(i) as usize], c"\t".as_ptr()) });
                (unsafe {
                    let ___dest: *mut c_char = teamtext[(i) as usize];
                    let ___src: *const c_char = (*(unsafe {
                        HouseTypeClass::As_Reference(
                            (*(unsafe {
                                TeamTypesClass::Ptr(
                                    &raw mut (*TeamTypes_3_get_mut()),
                                    i,
                                )
                            }))
                            .House,
                        )
                    }))
                    .Suffix
                    .as_ptr();
                    cnc_strcat(___dest, ___src)
                });
                (unsafe { cnc_strcat(teamtext[(i) as usize], c"\t".as_ptr()) });
                j = 0;
                'loop__4: while ((j)
                    < ((*(unsafe {
                        TeamTypesClass::Ptr(
                            &raw mut (*TeamTypes_3_get_mut()),
                            i,
                        )
                    }))
                    .ClassCount))
                {
                    'for_body_4: {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s:%d".as_ptr(),
                                Box::new([
                                    CrtArg::Str(((*(*(unsafe {
                                        TeamTypesClass::Ptr(
                                            &raw mut (*TeamTypes_3_get_mut()),
                                            i,
                                        )
                                    }))
                                    .Class[(j) as usize])
                                        .IniName
                                        .as_ptr())),
                                    ((*(unsafe {
                                        TeamTypesClass::Ptr(
                                            &raw mut (*TeamTypes_3_get_mut()),
                                            i,
                                        )
                                    }))
                                    .DesiredNum[(j) as usize])
                                        .into(),
                                ]),
                            )
                        });
                        if ((((cnc_strlen((txt.as_mut_ptr()).cast_const()))
                            .wrapping_add(cnc_strlen((teamtext[(i) as usize]).cast_const())))
                        .wrapping_add(6_usize))
                            < (anon_61_TEAMTXT_LEN as usize))
                        {
                            if ((j) > (0)) {
                                (unsafe { cnc_strcat(teamtext[(i) as usize], c", ".as_ptr()) });
                            }
                            (unsafe {
                                cnc_strcat(teamtext[(i) as usize], (txt.as_mut_ptr()).cast_const())
                            });
                        } else {
                            (unsafe { cnc_strcat(teamtext[(i) as usize], c"...".as_ptr()) });
                            break 'loop__4;
                        }
                    }
                    j.postfix_inc();
                }
                if ((unsafe {
                    TeamTypesClass::Ptr(
                        &raw mut (*TeamTypes_3_get_mut()),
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
                &raw mut (*TeamTypes_3_get_mut()),
            )
        }) == (0))
        {
            (*this).CurTeam = std::ptr::null_mut();
        } else {
            if !(!((*this).CurTeam).is_null()) {
                (*this).CurTeam = (unsafe {
                    TeamTypesClass::Ptr(
                        &raw mut (*TeamTypes_3_get_mut()),
                        def_idx,
                    )
                });
            }
        }
        commands = (&raw mut teamlist as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe {
            ListClass::Set_Tabs(
                &raw mut teamlist,
                (*tabs_63_get_mut()).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_11_get_mut()).SurfacesRestored {
                (*AllSurfaces_11_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_61_D_DIALOG_X as i32),
                            (anon_61_D_DIALOG_Y as i32),
                            (anon_61_D_DIALOG_W as i32),
                            (anon_61_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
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
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((1) | (4)) | (8)) | (16)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse() });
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
                                    &raw mut (*TeamTypes_3_get_mut()),
                                )
                            }))
                        {
                            (*this).CurTeam = (unsafe {
                                TeamTypesClass::Ptr(
                                    &raw mut (*TeamTypes_3_get_mut()),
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
                &raw mut (*HiddenPage_6_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TeamTypesClass::Count(
                    &raw mut (*TeamTypes_3_get_mut()),
                )
            }))
        {
            'for_body: {
                {
                    let mut __p = teamtext[(i) as usize];
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            cnc_malloc_usable_size(__p as *mut c_void)
                                / ::std::mem::size_of::<c_char>(),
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
pub unsafe fn Edit_Team(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut name_buf: [c_char; 12] = [(0 as c_char); 12];
        let mut recr_buf: [c_char; 4] = [(0 as c_char); 4];
        let mut maxnum_buf: [c_char; 4] = [(0 as c_char); 4];
        let mut initnum_buf: [c_char; 4] = [(0 as c_char); 4];
        let mut fear_buf: [c_char; 4] = [(0 as c_char); 4];
        let mut house: HousesType = (0 as c_char);
        let mut roundabout: i32 = 0_i32;
        let mut learning: i32 = 0_i32;
        let mut suicide: i32 = 0_i32;
        let mut autocreate: i32 = 0_i32;
        let mut mercenary: i32 = 0_i32;
        let mut prebuilt: i32 = 0_i32;
        let mut reinforce: i32 = 0_i32;
        let mut missioncount: i32 = 0_i32;
        let mut missions: [TeamMissionTag; 20] = [<TeamMissionTag>::default(); 20];
        let mut missionbuf: [[c_char; 20]; 20] = [[(0 as c_char); 20]; 20];
        let mut curmission: i32 = 0_i32;
        let mut arg_buf: [c_char; 4] = [(0 as c_char); 4];
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        let mut name_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut name_edt,
                (anon_68_BUTTON_NAME as i32),
                name_buf.as_mut_ptr(),
                8,
                (((4) | (8)) | (16)),
                (anon_67_D_NAME_X as i32),
                (anon_67_D_NAME_Y as i32),
                (anon_67_D_NAME_W as i32),
                (anon_67_D_NAME_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            );
        let mut recr_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut recr_edt,
                (anon_68_BUTTON_RECRUIT as i32),
                recr_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_PRIORITY_X as i32),
                (anon_67_D_PRIORITY_Y as i32),
                (anon_67_D_PRIORITY_W as i32),
                (anon_67_D_PRIORITY_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut maxnum_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut maxnum_edt,
                (anon_68_BUTTON_MAXNUM as i32),
                maxnum_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_MAXNUM_X as i32),
                (anon_67_D_MAXNUM_Y as i32),
                (anon_67_D_MAXNUM_W as i32),
                (anon_67_D_MAXNUM_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut initnum_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut initnum_edt,
                (anon_68_BUTTON_INITNUM as i32),
                initnum_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_INITNUM_X as i32),
                (anon_67_D_INITNUM_Y as i32),
                (anon_67_D_INITNUM_W as i32),
                (anon_67_D_INITNUM_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut fear_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut fear_edt,
                (anon_68_BUTTON_FEAR as i32),
                fear_buf.as_mut_ptr(),
                3,
                (((4) | (8)) | (16)),
                (anon_67_D_FEAR_X as i32),
                (anon_67_D_FEAR_Y as i32),
                (anon_67_D_FEAR_W as i32),
                (anon_67_D_FEAR_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut gdibtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut gdibtn,
                (anon_68_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_GDI_X as i32),
                (anon_67_D_GDI_Y as i32),
                (anon_67_D_GDI_W as i32),
                (anon_67_D_GDI_H as i32)
            );
        let mut nodbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut nodbtn,
                (anon_68_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_NOD_X as i32),
                (anon_67_D_NOD_Y as i32),
                (anon_67_D_NOD_W as i32),
                (anon_67_D_NOD_H as i32)
            );
        let mut neubtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut neubtn,
                (anon_68_BUTTON_NEU as i32),
                c"NEUTRAL".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_NEU_X as i32),
                (anon_67_D_NEU_Y as i32),
                (anon_67_D_NEU_W as i32),
                (anon_67_D_NEU_H as i32)
            );
        let mut multi1btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi1btn,
                (anon_68_BUTTON_MULTI1 as i32),
                c"M1".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI1_X as i32),
                (anon_67_D_MULTI1_Y as i32),
                (anon_67_D_MULTI1_W as i32),
                (anon_67_D_MULTI1_H as i32)
            );
        let mut multi2btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi2btn,
                (anon_68_BUTTON_MULTI2 as i32),
                c"M2".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI2_X as i32),
                (anon_67_D_MULTI2_Y as i32),
                (anon_67_D_MULTI2_W as i32),
                (anon_67_D_MULTI2_H as i32)
            );
        let mut multi3btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi3btn,
                (anon_68_BUTTON_MULTI3 as i32),
                c"M3".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI3_X as i32),
                (anon_67_D_MULTI3_Y as i32),
                (anon_67_D_MULTI3_W as i32),
                (anon_67_D_MULTI3_H as i32)
            );
        let mut multi4btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi4btn,
                (anon_68_BUTTON_MULTI4 as i32),
                c"M4".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MULTI4_X as i32),
                (anon_67_D_MULTI4_Y as i32),
                (anon_67_D_MULTI4_W as i32),
                (anon_67_D_MULTI4_H as i32)
            );
        let mut roundbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut roundbtn,
                (anon_68_BUTTON_ROUNDABOUT as i32),
                c"Roundabout".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_ROUNDABOUT_X as i32),
                (anon_67_D_ROUNDABOUT_Y as i32),
                (anon_67_D_ROUNDABOUT_W as i32),
                (anon_67_D_ROUNDABOUT_H as i32)
            );
        let mut learnbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut learnbtn,
                (anon_68_BUTTON_LEARNING as i32),
                c"Learning".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_LEARNING_X as i32),
                (anon_67_D_LEARNING_Y as i32),
                (anon_67_D_LEARNING_W as i32),
                (anon_67_D_LEARNING_H as i32)
            );
        let mut suicidebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut suicidebtn,
                (anon_68_BUTTON_SUICIDE as i32),
                c"Suicide".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_SUICIDE_X as i32),
                (anon_67_D_SUICIDE_Y as i32),
                (anon_67_D_SUICIDE_W as i32),
                (anon_67_D_SUICIDE_H as i32)
            );
        let mut autocreatebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut autocreatebtn,
                (anon_68_BUTTON_AUTO as i32),
                c"Autocreate".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_AUTOCREATE_X as i32),
                (anon_67_D_AUTOCREATE_Y as i32),
                (anon_67_D_AUTOCREATE_W as i32),
                (anon_67_D_AUTOCREATE_H as i32)
            );
        let mut mercbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut mercbtn,
                (anon_68_BUTTON_MERCENARY as i32),
                c"Mercenary".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MERCENARY_X as i32),
                (anon_67_D_MERCENARY_Y as i32),
                (anon_67_D_MERCENARY_W as i32),
                (anon_67_D_MERCENARY_H as i32)
            );
        let mut prebuiltbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut prebuiltbtn,
                (anon_68_BUTTON_PREBUILT as i32),
                c"Prebuild".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_PREBUILT_X as i32),
                (anon_67_D_PREBUILT_Y as i32),
                (anon_67_D_PREBUILT_W as i32),
                (anon_67_D_PREBUILT_H as i32)
            );
        let mut reinforcebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut reinforcebtn,
                (anon_68_BUTTON_REINFORCE as i32),
                c"Reinforce".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_REINFORCE_X as i32),
                (anon_67_D_REINFORCE_Y as i32),
                (anon_67_D_REINFORCE_W as i32),
                (anon_67_D_REINFORCE_H as i32)
            );
        let mut missionlist1: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut missionlist1,
                (anon_68_BUTTON_MISSION1 as i32),
                (anon_67_D_MISSION1_X as i32),
                (anon_67_D_MISSION1_Y as i32),
                (anon_67_D_MISSION1_W as i32),
                (anon_67_D_MISSION1_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut missionlist2: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut missionlist2,
                (anon_68_BUTTON_MISSION2 as i32),
                (anon_67_D_MISSION2_X as i32),
                (anon_67_D_MISSION2_Y as i32),
                (anon_67_D_MISSION2_W as i32),
                (anon_67_D_MISSION2_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut addbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut addbtn,
                (anon_68_BUTTON_ADD as i32),
                c"Add >>".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_ADD_X as i32),
                (anon_67_D_ADD_Y as i32),
                (anon_67_D_ADD_W as i32),
                (anon_67_D_ADD_H as i32)
            );
        let mut insertbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut insertbtn,
                (anon_68_BUTTON_INSERT as i32),
                c"Insert".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_INSERT_X as i32),
                (anon_67_D_INSERT_Y as i32),
                (anon_67_D_INSERT_W as i32),
                (anon_67_D_INSERT_H as i32)
            );
        let mut delbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut delbtn,
                (anon_68_BUTTON_DEL as i32),
                c"Delete".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_DEL_X as i32),
                (anon_67_D_DEL_Y as i32),
                (anon_67_D_DEL_W as i32),
                (anon_67_D_DEL_H as i32)
            );
        let mut arg_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut arg_edt,
                (anon_68_BUTTON_ARG as i32),
                arg_buf.as_mut_ptr(),
                4,
                (((4) | (8)) | (16)),
                (anon_67_D_ARG_X as i32),
                (anon_67_D_ARG_Y as i32),
                (anon_67_D_ARG_W as i32),
                (anon_67_D_ARG_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            );
        let mut membersbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut membersbtn,
                (anon_68_BUTTON_MEMBERS as i32),
                c"Members".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_MEMBERS_X as i32),
                (anon_67_D_MEMBERS_Y as i32),
                (anon_67_D_MEMBERS_W as i32),
                (anon_67_D_MEMBERS_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn,
                (anon_68_BUTTON_OK as i32),
                100,
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_OK_X as i32),
                (anon_67_D_OK_Y as i32),
                (anon_67_D_OK_W as i32),
                (anon_67_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn,
                (anon_68_BUTTON_CANCEL as i32),
                101,
                ((((1) | (4)) | (8)) | (16)),
                (anon_67_D_CANCEL_X as i32),
                (anon_67_D_CANCEL_Y as i32),
                (anon_67_D_CANCEL_W as i32),
                (anon_67_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_8_get_mut()))
        });
        (unsafe {
            cnc_strcpy(
                name_buf.as_mut_ptr(),
                ((*(*this).CurTeam).IniName.as_mut_ptr()).cast_const(),
            )
        });
        (unsafe {
            cnc_sprintf(
                recr_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).RecruitPriority).into()]),
            )
        });
        (unsafe {
            cnc_sprintf(
                maxnum_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).MaxAllowed).into()]),
            )
        });
        (unsafe {
            cnc_sprintf(
                initnum_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([((*(*this).CurTeam).InitNum).into()]),
            )
        });
        (unsafe {
            cnc_sprintf(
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
                    cnc_sprintf(
                        arg_buf.as_mut_ptr(),
                        c"%c".as_ptr(),
                        Box::new([((missions[(curmission) as usize].Argument)
                            + (('A' as c_char) as i32))
                            .into()]),
                    )
                });
            } else {
                (unsafe {
                    cnc_sprintf(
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
                (*tabs_69_get_mut()).as_mut_ptr(),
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
            (unsafe { GadgetClass::Turn_On(&raw mut roundbtn as *mut GadgetClass) });
        }
        if (learning != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut learnbtn as *mut GadgetClass) });
        }
        if (suicide != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut suicidebtn as *mut GadgetClass) });
        }
        if (autocreate != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut autocreatebtn as *mut GadgetClass) });
        }
        if (mercenary != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut mercbtn as *mut GadgetClass) });
        }
        if (reinforce != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut reinforcebtn as *mut GadgetClass) });
        }
        if (prebuilt != 0) {
            (unsafe { GadgetClass::Turn_On(&raw mut prebuiltbtn as *mut GadgetClass) });
        }
        commands = (&raw mut okbtn as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut membersbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut name_edt as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut recr_edt as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut maxnum_edt as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut initnum_edt as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut fear_edt as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut neubtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut roundbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut learnbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut suicidebtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut autocreatebtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut mercbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut prebuiltbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut reinforcebtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut missionlist1 as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut missionlist2 as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut addbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut insertbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut delbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut arg_edt as *mut GadgetClass, &mut (*commands)) });
        (unsafe {
            MapEditClass::Set_House_Buttons(this, house, commands, (anon_68_BUTTON_GDI as i32))
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_11_get_mut()).SurfacesRestored {
                (*AllSurfaces_11_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_67_D_DIALOG_X as i32),
                            (anon_67_D_DIALOG_Y as i32),
                            (anon_67_D_DIALOG_W as i32),
                            (anon_67_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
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
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((1) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Name".as_ptr(),
                            ((anon_67_D_NAME_X as i32) - (5)),
                            (anon_67_D_NAME_Y as i32),
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Priority".as_ptr(),
                            ((anon_67_D_PRIORITY_X as i32) - (5)),
                            (anon_67_D_PRIORITY_Y as i32),
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Max Num".as_ptr(),
                            ((anon_67_D_MAXNUM_X as i32) - (5)),
                            (anon_67_D_MAXNUM_Y as i32),
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Init Num".as_ptr(),
                            ((anon_67_D_INITNUM_X as i32) - (5)),
                            (anon_67_D_INITNUM_Y as i32),
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_31(
                            c"Fear".as_ptr(),
                            ((anon_67_D_FEAR_X as i32) - (5)),
                            (anon_67_D_FEAR_Y as i32),
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((2) | (4)) | (8)) | (16)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse() });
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
                            (unsafe { GadgetClass::Turn_Off(&raw mut roundbtn as *mut GadgetClass) });
                        } else {
                            roundabout = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut roundbtn as *mut GadgetClass) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_LEARNING as i32) | (32768)) => {
                        if (learning != 0) {
                            learning = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut learnbtn as *mut GadgetClass) });
                        } else {
                            learning = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut learnbtn as *mut GadgetClass) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_SUICIDE as i32) | (32768)) => {
                        if (suicide != 0) {
                            suicide = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut suicidebtn as *mut GadgetClass) });
                        } else {
                            suicide = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut suicidebtn as *mut GadgetClass) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_AUTO as i32) | (32768)) => {
                        if (autocreate != 0) {
                            autocreate = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut autocreatebtn as *mut GadgetClass) });
                        } else {
                            autocreate = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut autocreatebtn as *mut GadgetClass) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_MERCENARY as i32) | (32768)) => {
                        if (mercenary != 0) {
                            mercenary = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut mercbtn as *mut GadgetClass) });
                        } else {
                            mercenary = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut mercbtn as *mut GadgetClass) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_PREBUILT as i32) | (32768)) => {
                        if (prebuilt != 0) {
                            prebuilt = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut prebuiltbtn as *mut GadgetClass) });
                        } else {
                            prebuilt = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut prebuiltbtn as *mut GadgetClass) });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_68_BUTTON_REINFORCE as i32) | (32768)) => {
                        if (reinforce != 0) {
                            reinforce = 0;
                            (unsafe { GadgetClass::Turn_Off(&raw mut reinforcebtn as *mut GadgetClass) });
                        } else {
                            reinforce = 1;
                            (unsafe { GadgetClass::Turn_On(&raw mut reinforcebtn as *mut GadgetClass) });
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
                                    cnc_sprintf(
                                        arg_buf.as_mut_ptr(),
                                        c"%c".as_ptr(),
                                        Box::new([((missions[(curmission) as usize].Argument)
                                            + (('A' as c_char) as i32))
                                            .into()]),
                                    )
                                });
                            } else {
                                (unsafe {
                                    cnc_sprintf(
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
                            'loop__5: while ((j) > (i)) {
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
                                }) - (('A' as c_char)
                                    as i32));
                            } else {
                                missions[(i) as usize].Argument =
                                    (unsafe { cnc_atoi((arg_buf.as_mut_ptr()).cast_const()) });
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
                            'loop__6: while ((j) < ((missioncount) - (1))) {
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
                        (unsafe { GadgetClass::Turn_Off(&raw mut membersbtn as *mut GadgetClass) });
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
                &raw mut (*HiddenPage_6_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
            (unsafe { cnc_atoi((recr_buf.as_mut_ptr()).cast_const()) });
        (*(*this).CurTeam).MaxAllowed =
            (unsafe { cnc_atoi((maxnum_buf.as_mut_ptr()).cast_const()) });
        (*(*this).CurTeam).InitNum = (unsafe { cnc_atoi((initnum_buf.as_mut_ptr()).cast_const()) });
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
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn,
                (anon_72_BUTTON_OK as i32),
                100,
                ((((1) | (4)) | (8)) | (16)),
                (anon_71_D_OK_X as i32),
                (anon_71_D_OK_Y as i32),
                (anon_71_D_OK_W as i32),
                (anon_71_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn,
                (anon_72_BUTTON_CANCEL as i32),
                101,
                ((((1) | (4)) | (8)) | (16)),
                (anon_71_D_CANCEL_X as i32),
                (anon_71_D_CANCEL_Y as i32),
                (anon_71_D_CANCEL_W as i32),
                (anon_71_D_CANCEL_H as i32)
            );
        teamclass = Box::leak(
            (0..((((20) + (5)) + (22)) as usize))
                .map(|_| std::ptr::null::<TechnoTypeClass>())
                .collect::<Box<[*const TechnoTypeClass]>>(),
        ).as_mut_ptr();
        teamcount = ({ let mut __v: ::std::vec::Vec<i32> = ::std::vec::from_elem(0_i32, (0..((((20) + (5)) + (22)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        i = 0;
        i_id = 0;
        'loop_: while ((i_id) < (20)) {
            'for_body: {
                if (unsafe {
                    MapEditClass::Verify_House(
                        this,
                        house,
                        (unsafe { InfantryTypeClass::As_Reference(i_id) }) as *const ObjectTypeClass,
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
                        (unsafe { AircraftTypeClass::As_Reference(a_id) }) as *const ObjectTypeClass,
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
                        (unsafe { UnitTypeClass::As_Reference(u_id) }) as *const ObjectTypeClass,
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
                'loop__7: while ((j) < (maxclasses)) {
                    'for_body_5: {
                        if (((*(*this).CurTeam).Class[(i) as usize])
                            == (*teamclass.offset((j) as isize)))
                        {
                            (*teamcount.offset((j) as isize)) =
                                (*(*this).CurTeam).DesiredNum[(i) as usize];
                            break 'loop__7;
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
            Set_Logic_Page((*SeenBuff_8_get_mut()))
        });
        if ((((((house as i32) != (HousesType_HOUSE_GOOD as i32))
            && ((house as i32) != (HousesType_HOUSE_BAD as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI1 as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI2 as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI3 as i32)))
            && ((house as i32) != (HousesType_HOUSE_MULTI4 as i32))
        {
            if (((*ScenPlayer_0_get_mut()) as i32)
                == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
            {
                house = HousesType_HOUSE_MULTI1;
            } else {
                house = HousesType_HOUSE_GOOD;
            }
        }
        commands = (&raw mut okbtn as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*commands)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_11_get_mut()).SurfacesRestored {
                (*AllSurfaces_11_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_71_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_71_D_DIALOG_W as i32),
                            dlg_h,
                        )
                    });
                    (unsafe {
                        Draw_Caption(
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
                            (*CC_GREEN_1_get_mut()),
                            0,
                            ((((1) | (4)) | (8)) | (16)),
                        )
                    });
                    i = 0;
                    'loop__8: while ((i) < (maxclasses)) {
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
                                        (&raw const (*(*teamclass.offset((curclass) as isize))) as *const ObjectTypeClass),
                                    )
                                }),
                                ((anon_71_D_DIALOG_X as i32) + ((anon_71_D_DIALOG_W as i32) / (2))),
                                msg_y,
                                (*CC_TAN_2_get_mut()),
                                0,
                                ((((1) | (4)) | (8)) | (16)),
                            )
                        });
                    }
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse() });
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
                        i = (((((unsafe { Get_Mouse_X() }) - (16))
                            - (anon_71_D_DIALOG_X as i32))
                            / (anon_71_D_PICTURE_W as i32))
                            + ((((unsafe { Get_Mouse_Y() }) - (dlg_picture_top))
                                / (anon_71_D_ROW_H as i32))
                                * (numcols)));
                        if ((i) != (curclass)) {
                            curclass = i;
                            (unsafe { Hide_Mouse() });
                            (unsafe {
                                let _y1: i32 = msg_y;
                                let _y2: i32 = ((msg_y) + (anon_71_D_TXT6_H as i32));
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*LogicPage_7_get_mut())),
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
                                                (&raw const (*(*teamclass
                                                    .offset((curclass) as isize))) as *const ObjectTypeClass),
                                            )
                                        }),
                                        ((anon_71_D_DIALOG_X as i32)
                                            + ((anon_71_D_DIALOG_W as i32) / (2))),
                                        msg_y,
                                        (*CC_GREEN_1_get_mut()),
                                        0,
                                        ((((1) | (4)) | (8)) | (16)),
                                    )
                                });
                            }
                            lheld = 0;
                            rheld = 0;
                            (unsafe { Show_Mouse() });
                        }
                        break 'switch;
                    }
                }
            };
            if (lheld != 0) {
                if (((unsafe {
                    TickCountClass::Time(
                        &raw mut (*TickCount_10_get_mut()),
                    )
                }) - (heldtime))
                    > (tdelay[(tindex) as usize]))
                {
                    heldtime = (unsafe {
                        TickCountClass::Time(
                            &raw mut (*TickCount_10_get_mut()),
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
                            &raw mut (*TickCount_10_get_mut()),
                        )
                    }) - (heldtime))
                        > (tdelay[(tindex) as usize]))
                    {
                        if (tindex != 0) {
                            tindex.postfix_dec();
                        }
                        heldtime = (unsafe {
                            TickCountClass::Time(
                                &raw mut (*TickCount_10_get_mut()),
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
                &raw mut (*HiddenPage_6_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        {
            let mut __p = teamclass;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<*const TechnoTypeClass>(),
                )))
            }
        };
        {
            let mut __p = teamcount;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<i32>(),
                )))
            }
        };
        if cancel {
            return (-1_i32);
        }
        return (0);
    }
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
        (*WindowList_12_get_mut())[(7) as usize]
            [(0) as usize] = 0;
        (*WindowList_12_get_mut())[(7) as usize]
            [(1) as usize] = 0;
        (*WindowList_12_get_mut())[(7) as usize]
            [(2) as usize] = ((640) / (8));
        (*WindowList_12_get_mut())[(7) as usize]
            [(3) as usize] = 400;
        (unsafe { Change_Window(7) });
        (unsafe { Hide_Mouse() });
        (unsafe {
            Draw_Box(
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
                    (*CC_GREEN_1_get_mut()),
                    0,
                    (((4) | (8)) | (32)),
                    quant,
                )
            });
        }
        (unsafe { Show_Mouse() });
    }
pub unsafe fn Build_Mission_List(
        this: *mut Self,
        mut missioncount: i32,
        mut missions: *mut TeamMissionTag,
        mut missionbuf: *mut [c_char; 20],
        mut list: *mut ListClass,
    ) {
        'loop_: while ((unsafe { ListClass::Count(&raw mut (*list)) }) != 0) {
            (unsafe {
                let _item: *const c_char =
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
                            cnc_sprintf(
                                (*missionbuf.offset((i) as isize)).as_mut_ptr(),
                                c"%s\t%c".as_ptr(),
                                Box::new([
                                    CrtArg::Str((unsafe { TeamTypeClass::Name_From_Mission(
                                            (*missions.offset((i) as isize)).Mission,
                                        ) })),
                                    (((*missions.offset((i) as isize)).Argument)
                                        + (('A' as c_char) as i32))
                                        .into(),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                (*missionbuf.offset((i) as isize)).as_mut_ptr(),
                                c"%s\t%d".as_ptr(),
                                Box::new([
                                    CrtArg::Str((unsafe { TeamTypeClass::Name_From_Mission(
                                            (*missions.offset((i) as isize)).Mission,
                                        ) })),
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

pub unsafe fn CNC_MAPEDTM_TD_Record_Get() -> *mut MapedtmTdStubRecord {
    return (&raw mut (*record_4_get_mut())
        as *mut MapedtmTdStubRecord);
}
pub unsafe fn CNC_MAPEDTM_TD_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_4_get_mut())
            as *mut MapedtmTdStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedtmTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_4_get_mut())
            as *mut MapedtmTdStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*TeamTable_15_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TeamTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TeamTable_15_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TypeTable_16_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TypeTable_16_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_17_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_17_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_18_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_18_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*WindowList_12_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_12_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*TeamTable_15_get_mut())[(i) as usize]
                    .IsActive = true;
                (*TeamTable_15_get_mut())[(i) as usize]
                    .RecruitPriority = 7;
                (*TeamTable_15_get_mut())[(i) as usize]
                    .IsPrebuilt = true;
                (*TeamTable_15_get_mut())[(i) as usize]
                    .IsReinforcable = true;
                (*TeamTable_15_get_mut())[(i) as usize]
                    .House = HousesType_HOUSE_NONE;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*TypeTable_16_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut suffixes: [*const c_char; 12] = [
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
                        cnc_sprintf((*HouseTable_17_get_mut())
                                [(i) as usize]
                                .Suffix
                                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((suffixes[(i) as usize]))]))
                    });
                }
                i.postfix_inc();
            }
        }
    }
    (*TeamTypes_3_get_mut()).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*TeamTypes_3_get_mut()).Items[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*WinW_13_get_mut()) = 640;
    (*WinH_14_get_mut()) = 400;
    (*record_4_get_mut()).TickValue = 0_i64;
    (*record_4_get_mut()).VerifyHouseResult = 1;
    (*record_4_get_mut()).TeamListIndex = -1_i32;
    (*record_4_get_mut()).Mission1Index = -1_i32;
    (*record_4_get_mut()).Mission2Index = -1_i32;
    (*record_4_get_mut()).LastRemoveIdx = -1_i32;
    (*AllSurfaces_11_get_mut()).SurfacesRestored = false;
    (*ScenPlayer_0_get_mut()) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
}
pub unsafe fn CNC_MAPEDTM_TD_NewFails_Set(mut value: i32) {
    (*record_4_get_mut()).NewTeamFails = value;
}
pub unsafe fn CNC_MAPEDTM_TD_Input_Set(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (32)) {
        (*record_4_get_mut()).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*record_4_get_mut()).InputSeqLen))
        {
            (*record_4_get_mut()).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Input_Clear() {
    (*record_4_get_mut()).InputSeqLen = 0;
    (*record_4_get_mut()).InputPos = 0;
}
pub unsafe fn CNC_MAPEDTM_TD_Tick_Set(mut value: i32) {
    (*record_4_get_mut()).TickValue = (value as i64);
}
pub unsafe fn CNC_MAPEDTM_TD_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_18_get_mut()).MouseQX = x;
    (*KeyboardInstance_18_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDTM_TD_Win_Set(mut w: i32, mut h: i32) {
    (*WinW_13_get_mut()) = w;
    (*WinH_14_get_mut()) = h;
}
pub unsafe fn CNC_MAPEDTM_TD_VerifyHouse_Set(mut result: i32) {
    (*record_4_get_mut()).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDTM_TD_ListIndex_Set(mut which: i32, mut idx: i32) {
    if ((which) == (0)) {
        (*record_4_get_mut()).TeamListIndex = idx;
    } else if ((which) == (1)) {
        (*record_4_get_mut()).Mission1Index = idx;
    } else if ((which) == (2)) {
        (*record_4_get_mut()).Mission2Index = idx;
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Surfaces_Set(mut value: i32) {
    (*AllSurfaces_11_get_mut()).SurfacesRestored =
        ((value) != (0));
}
pub unsafe fn CNC_MAPEDTM_TD_ScenPlayer_Set(mut value: i32) {
    (*ScenPlayer_0_get_mut()) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn team_register(mut idx: i32) {
    if (((idx) + (1)) > ((*TeamTypes_3_get_mut()).Count_)) {
        (*TeamTypes_3_get_mut()).Count_ = ((idx) + (1));
        (*TeamTypes_3_get_mut()).Items[(idx) as usize] =
            (&mut (*TeamTable_15_get_mut())[(idx) as usize]
                as *mut TeamTypeClass);
    }
}
pub unsafe fn CNC_MAPEDTM_TD_Team_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TeamTypeClass =
        (&mut (*TeamTable_15_get_mut())[(idx) as usize]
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
                    (&mut (*TypeTable_16_get_mut())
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
                    (&mut (*TypeTable_16_get_mut())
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
                    (&mut (*TypeTable_16_get_mut())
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
                    (&mut (*TypeTable_16_get_mut())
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
                    (&mut (*TypeTable_16_get_mut())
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
    (unsafe { team_register(idx) });
}
pub unsafe fn CNC_MAPEDTM_TD_TeamName_Set(mut idx: i32, mut name: *const c_char) {
    if !(name).is_null() {
        (unsafe {
            cnc_sprintf((*TeamTable_15_get_mut())[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
    (unsafe { team_register(idx) });
}
pub unsafe fn CNC_MAPEDTM_TD_Team_Get(mut idx: i32, mut field: i32) -> i64 {
    let mut t: *mut TeamTypeClass =
        (&mut (*TeamTable_15_get_mut())[(idx) as usize]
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
pub unsafe fn CNC_MAPEDTM_TD_Team_Ptr(mut idx: i32) -> *mut TeamTypeClass {
    return (&mut (*TeamTable_15_get_mut())[(idx) as usize]
        as *mut TeamTypeClass);
}
pub unsafe fn CNC_MAPEDTM_TD_TypeName_Set(mut global_idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((global_idx) >= (0))) && ((global_idx) < (64)) {
        (unsafe {
            cnc_sprintf((*TypeTable_16_get_mut())
                    [(global_idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
        (*TypeTable_16_get_mut())[(global_idx) as usize]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tabs_63_SyncCell<T>(T);
impl<T> std::ops::Deref for tabs_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tabs_63_SyncCell<T> {}
unsafe impl<T> Send for tabs_63_SyncCell<T> {}

unsafe fn __static_init_tabs_63() -> tabs_63_SyncCell<[i32; 2]> {
    tabs_63_SyncCell(unsafe {  [120, 180]
    })
}

/// The static, initialised exactly once.
pub static tabs_63: std::sync::OnceLock<tabs_63_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tabs_63_get() -> &'static [i32; 2] {
    &tabs_63.get_or_init(|| unsafe { __static_init_tabs_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tabs_63_get_mut() -> &'static mut [i32; 2] {
    let cell = tabs_63.get_or_init(|| unsafe { __static_init_tabs_63() });
    &mut (*(cell as *const tabs_63_SyncCell<[i32; 2]> as *mut tabs_63_SyncCell<[i32; 2]>)).0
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tabs_69_SyncCell<T>(T);
impl<T> std::ops::Deref for tabs_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tabs_69_SyncCell<T> {}
unsafe impl<T> Send for tabs_69_SyncCell<T> {}

unsafe fn __static_init_tabs_69() -> tabs_69_SyncCell<[i32; 2]> {
    tabs_69_SyncCell(unsafe {  [130, 180]
    })
}

/// The static, initialised exactly once.
pub static tabs_69: std::sync::OnceLock<tabs_69_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tabs_69_get() -> &'static [i32; 2] {
    &tabs_69.get_or_init(|| unsafe { __static_init_tabs_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tabs_69_get_mut() -> &'static mut [i32; 2] {
    let cell = tabs_69.get_or_init(|| unsafe { __static_init_tabs_69() });
    &mut (*(cell as *const tabs_69_SyncCell<[i32; 2]> as *mut tabs_69_SyncCell<[i32; 2]>)).0
}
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

pub type anon_72 = u32;
pub const anon_72_BUTTON_OK: anon_72 = 100;
pub const anon_72_BUTTON_CANCEL: anon_72 = 101;

pub unsafe fn __cpp2rust_init_globals() {
    *record_4_get();
    *TeamTable_15_get();
    *TypeTable_16_get();
    *HouseTable_17_get();
    *KeyboardInstance_18_get();
    *LogicPageInstance_19_get();
    *messageBox_20_get();
    *GreenInstance_21_get();
    *TanInstance_22_get();
    *SeenBuffStorage_23_get();
    *TeamTypes_3_get();
    *HiddenPage_6_get();
    *LogicPage_7_get();
    *SeenBuff_8_get();
    *Keyboard_9_get();
    *CC_GREEN_1_get();
    *CC_TAN_2_get();
    *TickCount_10_get();
    *AllSurfaces_11_get();
    *ScenPlayer_0_get();
    *WindowList_12_get();
    *WinW_13_get();
    *WinH_14_get();
}
