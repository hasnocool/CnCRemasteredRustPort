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
pub struct TechnoTypeClass {
    pub Idx: i32,
    pub NameBuf: [c_char; 64],
}
impl TechnoTypeClass {
pub unsafe fn Full_Name(this: *const Self) -> *const c_char {
        return (*this).NameBuf.as_ptr();
    }
pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*record_3_get_mut())
            .DisplayCalls
            .postfix_inc();
        (*record_3_get_mut()).LastDisplayIdx = (*this).Idx;
        (*record_3_get_mut()).LastDisplayX = x;
        (*record_3_get_mut()).LastDisplayY = y;
        (*record_3_get_mut()).LastDisplayWindow = window;
        (*record_3_get_mut()).LastDisplayHouse =
            (house as i32);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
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
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {}
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass_TeamMember {
    pub Class: *const TechnoTypeClass,
    pub Quantity: i32,
}
impl Default for TeamTypeClass_TeamMember {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass_TeamMember = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub Name: [c_char; 64],
    pub IsActive: bool,
    pub Idx: i32,
    pub ClassCount: i32,
    pub Members: [TeamTypeClass_TeamMember; 5],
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
pub struct CCPtr_TeamTypeClass_ {
    pub Ptr: *mut TeamTypeClass,
}
impl CCPtr_TeamTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut p: *mut TeamTypeClass) {
        (&raw mut (*this).Ptr).write(p);
    }
}
impl Default for CCPtr_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
            let mut __v: CCPtr_TeamTypeClass_ = std::mem::zeroed();
            CCPtr_TeamTypeClass_::construct_1(&raw mut __v, (*this).Items[(index) as usize]);
            __v
        };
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
        return (*SchemeDummy_1_get_mut());
    }
pub unsafe fn Draw_All(this: *mut Self) {
        (*record_3_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_3_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_3_get_mut()).InputPos)
            < ((*record_3_get_mut()).InputSeqLen))
        {
            return (*record_3_get_mut()).InputSeq
                [((*record_3_get_mut())
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*record_3_get_mut())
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
pub struct TListClass_CCPtr_TeamTypeClass__ {
    pub IsPressed: bool,
    pub OnOff: i32,
    pub Items: [CCPtr_TeamTypeClass_; 16],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub Tabs: [i32; 4],
}
impl TListClass_CCPtr_TeamTypeClass__ {
pub unsafe fn construct_1(this: *mut Self, mut _id: i32, mut _x: i32, mut _y: i32, mut _w: i32, mut _h: i32, mut _flags: i32, mut _up: *const c_void, mut _down: *const c_void) {
        (*record_3_get_mut()).ListCtorCalls.postfix_inc();
        (&raw mut (*this).Count_).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).Tabs).write([0_i32; 4]);
    }
    pub unsafe fn Add_Item(this: *mut Self, mut item: CCPtr_TeamTypeClass_) {
        (*record_3_get_mut())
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
        (*record_3_get_mut())
            .SetTabsCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    (*this).Tabs[(i) as usize] = (*tabs.offset((i) as isize));
                    (*record_3_get_mut()).LastTabs
                        [(i) as usize] = (*tabs.offset((i) as isize));
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TListClass_CCPtr_TeamTypeClass__ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TListClass_CCPtr_TeamTypeClass__ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub IsPressed: bool,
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
        (*record_3_get_mut())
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
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_4(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*record_3_get_mut())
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
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_4(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(0);
        (*record_3_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Data: [u8; 65536],
}
impl GraphicBufferClass {
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
pub unsafe fn Clear(this: *mut Self) {
        (*record_3_get_mut())
            .HidClearCalls
            .postfix_inc();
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
pub struct WWMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {}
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
    pub LastMessage: [c_char; 128],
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
    pub LastMFCDName: [c_char; 64],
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
                LastMessage: [(0 as c_char); 128],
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
                LastMFCDName: [(0 as c_char); 64],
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_3_SyncCell<T>(T);
impl<T> std::ops::Deref for record_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_3_SyncCell<T> {}
unsafe impl<T> Send for record_3_SyncCell<T> {}

unsafe fn __static_init_record_3() -> record_3_SyncCell<MapedtmStubRecord> {
    record_3_SyncCell(unsafe {  <MapedtmStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_3: std::sync::OnceLock<record_3_SyncCell<MapedtmStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_3_get() -> &'static MapedtmStubRecord {
    &record_3.get_or_init(|| unsafe { __static_init_record_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_3_get_mut() -> &'static mut MapedtmStubRecord {
    let cell = record_3.get_or_init(|| unsafe { __static_init_record_3() });
    &mut (*(cell as *const record_3_SyncCell<MapedtmStubRecord> as *mut record_3_SyncCell<MapedtmStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTable_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTable_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTable_14_SyncCell<T> {}
unsafe impl<T> Send for TeamTable_14_SyncCell<T> {}

unsafe fn __static_init_TeamTable_14() -> TeamTable_14_SyncCell<[TeamTypeClass; 16]> {
    TeamTable_14_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TeamTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TeamTable_14: std::sync::OnceLock<TeamTable_14_SyncCell<[TeamTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTable_14_get() -> &'static [TeamTypeClass; 16] {
    &TeamTable_14.get_or_init(|| unsafe { __static_init_TeamTable_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTable_14_get_mut() -> &'static mut [TeamTypeClass; 16] {
    let cell = TeamTable_14.get_or_init(|| unsafe { __static_init_TeamTable_14() });
    &mut (*(cell as *const TeamTable_14_SyncCell<[TeamTypeClass; 16]> as *mut TeamTable_14_SyncCell<[TeamTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeTable_15_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeTable_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeTable_15_SyncCell<T> {}
unsafe impl<T> Send for TypeTable_15_SyncCell<T> {}

unsafe fn __static_init_TypeTable_15() -> TypeTable_15_SyncCell<[TechnoTypeClass; 16]> {
    TypeTable_15_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TechnoTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TypeTable_15: std::sync::OnceLock<TypeTable_15_SyncCell<[TechnoTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_15_get() -> &'static [TechnoTypeClass; 16] {
    &TypeTable_15.get_or_init(|| unsafe { __static_init_TypeTable_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_15_get_mut() -> &'static mut [TechnoTypeClass; 16] {
    let cell = TypeTable_15.get_or_init(|| unsafe { __static_init_TypeTable_15() });
    &mut (*(cell as *const TypeTable_15_SyncCell<[TechnoTypeClass; 16]> as *mut TypeTable_15_SyncCell<[TechnoTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_16_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_16_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_16_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_16() -> KeyboardInstance_16_SyncCell<KeyboardClass> {
    KeyboardInstance_16_SyncCell(unsafe {
        {
            let mut __v: KeyboardClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_16: std::sync::OnceLock<KeyboardInstance_16_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_16_get() -> &'static KeyboardClass {
    &KeyboardInstance_16.get_or_init(|| unsafe { __static_init_KeyboardInstance_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_16_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_16.get_or_init(|| unsafe { __static_init_KeyboardInstance_16() });
    &mut (*(cell as *const KeyboardInstance_16_SyncCell<KeyboardClass> as *mut KeyboardInstance_16_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_17_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_17_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_17_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_17() -> LogicPageInstance_17_SyncCell<GraphicViewPortClass> {
    LogicPageInstance_17_SyncCell(unsafe {  <GraphicViewPortClass>::default()
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_17: std::sync::OnceLock<LogicPageInstance_17_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_17_get() -> &'static GraphicViewPortClass {
    &LogicPageInstance_17.get_or_init(|| unsafe { __static_init_LogicPageInstance_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_17_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = LogicPageInstance_17.get_or_init(|| unsafe { __static_init_LogicPageInstance_17() });
    &mut (*(cell as *const LogicPageInstance_17_SyncCell<GraphicViewPortClass> as *mut LogicPageInstance_17_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_18_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_18_SyncCell<T> {}
unsafe impl<T> Send for messageBox_18_SyncCell<T> {}

unsafe fn __static_init_messageBox_18() -> messageBox_18_SyncCell<WWMessageBoxClass> {
    messageBox_18_SyncCell(unsafe {  <WWMessageBoxClass>::default()
    })
}

/// The static, initialised exactly once.
pub static messageBox_18: std::sync::OnceLock<messageBox_18_SyncCell<WWMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_18_get() -> &'static WWMessageBoxClass {
    &messageBox_18.get_or_init(|| unsafe { __static_init_messageBox_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_18_get_mut() -> &'static mut WWMessageBoxClass {
    let cell = messageBox_18.get_or_init(|| unsafe { __static_init_messageBox_18() });
    &mut (*(cell as *const messageBox_18_SyncCell<WWMessageBoxClass> as *mut messageBox_18_SyncCell<WWMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_19_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_19_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_19() -> SchemeInstance_19_SyncCell<RemapControlType> {
    SchemeInstance_19_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_19: std::sync::OnceLock<SchemeInstance_19_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_19_get() -> &'static RemapControlType {
    &SchemeInstance_19.get_or_init(|| unsafe { __static_init_SchemeInstance_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_19_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_19.get_or_init(|| unsafe { __static_init_SchemeInstance_19() });
    &mut (*(cell as *const SchemeInstance_19_SyncCell<RemapControlType> as *mut SchemeInstance_19_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffStorage_20_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffStorage_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffStorage_20_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffStorage_20_SyncCell<T> {}

unsafe fn __static_init_SeenBuffStorage_20() -> SeenBuffStorage_20_SyncCell<[c_char; 8]> {
    SeenBuffStorage_20_SyncCell(unsafe {  [(0 as c_char); 8]
    })
}

/// The static, initialised exactly once.
pub static SeenBuffStorage_20: std::sync::OnceLock<SeenBuffStorage_20_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_20_get() -> &'static [c_char; 8] {
    &SeenBuffStorage_20.get_or_init(|| unsafe { __static_init_SeenBuffStorage_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_20_get_mut() -> &'static mut [c_char; 8] {
    let cell = SeenBuffStorage_20.get_or_init(|| unsafe { __static_init_SeenBuffStorage_20() });
    &mut (*(cell as *const SeenBuffStorage_20_SyncCell<[c_char; 8]> as *mut SeenBuffStorage_20_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_0_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_0_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_0_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_0() -> ColorRemaps_0_SyncCell<[RemapControlType; 16]> {
    ColorRemaps_0_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_0: std::sync::OnceLock<ColorRemaps_0_SyncCell<[RemapControlType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_0_get() -> &'static [RemapControlType; 16] {
    &ColorRemaps_0.get_or_init(|| unsafe { __static_init_ColorRemaps_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_0_get_mut() -> &'static mut [RemapControlType; 16] {
    let cell = ColorRemaps_0.get_or_init(|| unsafe { __static_init_ColorRemaps_0() });
    &mut (*(cell as *const ColorRemaps_0_SyncCell<[RemapControlType; 16]> as *mut ColorRemaps_0_SyncCell<[RemapControlType; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_2_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_2_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_2_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_2() -> TeamTypes_2_SyncCell<TeamTypesClass> {
    TeamTypes_2_SyncCell(unsafe {
        {
            let mut __v: TeamTypesClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static TeamTypes_2: std::sync::OnceLock<TeamTypes_2_SyncCell<TeamTypesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_2_get() -> &'static TeamTypesClass {
    &TeamTypes_2.get_or_init(|| unsafe { __static_init_TeamTypes_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_2_get_mut() -> &'static mut TeamTypesClass {
    let cell = TeamTypes_2.get_or_init(|| unsafe { __static_init_TeamTypes_2() });
    &mut (*(cell as *const TeamTypes_2_SyncCell<TeamTypesClass> as *mut TeamTypes_2_SyncCell<TeamTypesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeDummy_1_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeDummy_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeDummy_1_SyncCell<T> {}
unsafe impl<T> Send for SchemeDummy_1_SyncCell<T> {}

unsafe fn __static_init_SchemeDummy_1() -> SchemeDummy_1_SyncCell<*mut RemapControlType> {
    SchemeDummy_1_SyncCell(unsafe {
        (&raw mut (*SchemeInstance_19_get_mut())
            as *mut RemapControlType)

    })
}

/// The static, initialised exactly once.
pub static SchemeDummy_1: std::sync::OnceLock<SchemeDummy_1_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeDummy_1_get() -> &'static *mut RemapControlType {
    &SchemeDummy_1.get_or_init(|| unsafe { __static_init_SchemeDummy_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeDummy_1_get_mut() -> &'static mut *mut RemapControlType {
    let cell = SchemeDummy_1.get_or_init(|| unsafe { __static_init_SchemeDummy_1() });
    &mut (*(cell as *const SchemeDummy_1_SyncCell<*mut RemapControlType> as *mut SchemeDummy_1_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SysMemPage_5_SyncCell<T>(T);
impl<T> std::ops::Deref for SysMemPage_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SysMemPage_5_SyncCell<T> {}
unsafe impl<T> Send for SysMemPage_5_SyncCell<T> {}

unsafe fn __static_init_SysMemPage_5() -> SysMemPage_5_SyncCell<GraphicBufferClass> {
    SysMemPage_5_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SysMemPage_5: std::sync::OnceLock<SysMemPage_5_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_5_get() -> &'static GraphicBufferClass {
    &SysMemPage_5.get_or_init(|| unsafe { __static_init_SysMemPage_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_5_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SysMemPage_5.get_or_init(|| unsafe { __static_init_SysMemPage_5() });
    &mut (*(cell as *const SysMemPage_5_SyncCell<GraphicBufferClass> as *mut SysMemPage_5_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_6_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_6_SyncCell<T> {}
unsafe impl<T> Send for HidPage_6_SyncCell<T> {}

unsafe fn __static_init_HidPage_6() -> HidPage_6_SyncCell<GraphicBufferClass> {
    HidPage_6_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_6: std::sync::OnceLock<HidPage_6_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_6_get() -> &'static GraphicBufferClass {
    &HidPage_6.get_or_init(|| unsafe { __static_init_HidPage_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_6_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_6.get_or_init(|| unsafe { __static_init_HidPage_6() });
    &mut (*(cell as *const HidPage_6_SyncCell<GraphicBufferClass> as *mut HidPage_6_SyncCell<GraphicBufferClass>)).0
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
        (&raw mut (*LogicPageInstance_17_get_mut())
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
        ((*SeenBuffStorage_20_get_mut()).as_mut_ptr()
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
        (&raw mut (*KeyboardInstance_16_get_mut())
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
struct WindowList_10_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_10_SyncCell<T> {}
unsafe impl<T> Send for WindowList_10_SyncCell<T> {}

unsafe fn __static_init_WindowList_10() -> WindowList_10_SyncCell<[[i32; 4]; 16]> {
    WindowList_10_SyncCell(unsafe {  [[0_i32; 4]; 16]
    })
}

/// The static, initialised exactly once.
pub static WindowList_10: std::sync::OnceLock<WindowList_10_SyncCell<[[i32; 4]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_10_get() -> &'static [[i32; 4]; 16] {
    &WindowList_10.get_or_init(|| unsafe { __static_init_WindowList_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_10_get_mut() -> &'static mut [[i32; 4]; 16] {
    let cell = WindowList_10.get_or_init(|| unsafe { __static_init_WindowList_10() });
    &mut (*(cell as *const WindowList_10_SyncCell<[[i32; 4]; 16]> as *mut WindowList_10_SyncCell<[[i32; 4]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinW_11_SyncCell<T>(T);
impl<T> std::ops::Deref for WinW_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinW_11_SyncCell<T> {}
unsafe impl<T> Send for WinW_11_SyncCell<T> {}

unsafe fn __static_init_WinW_11() -> WinW_11_SyncCell<i32> {
    WinW_11_SyncCell(unsafe {  640
    })
}

/// The static, initialised exactly once.
pub static WinW_11: std::sync::OnceLock<WinW_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinW_11_get() -> &'static i32 {
    &WinW_11.get_or_init(|| unsafe { __static_init_WinW_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinW_11_get_mut() -> &'static mut i32 {
    let cell = WinW_11.get_or_init(|| unsafe { __static_init_WinW_11() });
    &mut (*(cell as *const WinW_11_SyncCell<i32> as *mut WinW_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinH_12_SyncCell<T>(T);
impl<T> std::ops::Deref for WinH_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinH_12_SyncCell<T> {}
unsafe impl<T> Send for WinH_12_SyncCell<T> {}

unsafe fn __static_init_WinH_12() -> WinH_12_SyncCell<i32> {
    WinH_12_SyncCell(unsafe {  400
    })
}

/// The static, initialised exactly once.
pub static WinH_12: std::sync::OnceLock<WinH_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinH_12_get() -> &'static i32 {
    &WinH_12.get_or_init(|| unsafe { __static_init_WinH_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinH_12_get_mut() -> &'static mut i32 {
    let cell = WinH_12.get_or_init(|| unsafe { __static_init_WinH_12() });
    &mut (*(cell as *const WinH_12_SyncCell<i32> as *mut WinH_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_13_SyncCell<T> {}
unsafe impl<T> Send for TickCount_13_SyncCell<T> {}

unsafe fn __static_init_TickCount_13() -> TickCount_13_SyncCell<i32> {
    TickCount_13_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TickCount_13: std::sync::OnceLock<TickCount_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_13_get() -> &'static i32 {
    &TickCount_13.get_or_init(|| unsafe { __static_init_TickCount_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_13_get_mut() -> &'static mut i32 {
    let cell = TickCount_13.get_or_init(|| unsafe { __static_init_TickCount_13() });
    &mut (*(cell as *const TickCount_13_SyncCell<i32> as *mut TickCount_13_SyncCell<i32>)).0
}
pub unsafe fn hash_cstr_4(mut s: *const c_char) -> i64 {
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
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (&raw mut (*this).IsActive).write(true);
        (&raw mut (*this).Idx).write(0_i32);
        (&raw mut (*this).ClassCount).write(0_i32);
        (&raw mut (*this).Members).write([TeamTypeClass_TeamMember::default(); 5]);
    }
pub unsafe fn operator_new(mut size: usize) -> *mut c_void {
        (*record_3_get_mut())
            .NewCalls
            .postfix_inc();
        if ((*record_3_get_mut()).NewTeamFails != 0) {
            return std::ptr::null_mut();
        }
        return cnc_malloc(size);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*record_3_get_mut())
            .DeleteCalls
            .postfix_inc();
        cnc_free(ptr);
    }
pub unsafe fn Edit(this: *mut Self) -> bool {
        (*record_3_get_mut())
            .EditCalls
            .postfix_inc();
        (*record_3_get_mut()).LastEditIdx = (*this).Idx;
        return (((*record_3_get_mut()).EditResult) != (0));
    }
pub unsafe fn As_Target(this: *mut Self) -> i32 {
        return ((1000) + ((*this).Idx));
    }
}

impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_15_get_mut())[(id) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_15_get_mut())
            [((3) + (id)) as usize];
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_15_get_mut())
            [(((3) + (2)) + (id)) as usize];
    }
}
impl VesselTypeClass {
    pub unsafe fn As_Reference(mut id: i32) -> *const TechnoTypeClass {
        return &(*TypeTable_15_get_mut())
            [((((3) + (2)) + (4)) + (id)) as usize];
    }
}
pub unsafe fn PNBubble_Sort(mut arr: *mut CCPtr_TeamTypeClass_, mut count: i32) {
    (*record_3_get_mut())
        .SortCalls
        .postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop__2: while (((j) + (1)) < ((count) - (i))) {
                        'for_body_2: {
                            let mut a: *const c_char = if !((*arr.offset((j) as isize)).Ptr)
                                .is_null()
                            {
                                ((*(*arr.offset((j) as isize)).Ptr).Name.as_mut_ptr()).cast_const()
                            } else {
                                c"".as_ptr()
                            };
                            let mut b: *const c_char =
                                if !((*arr.offset(((j) + (1)) as isize)).Ptr).is_null() {
                                    ((*(*arr.offset(((j) + (1)) as isize)).Ptr).Name.as_mut_ptr())
                                        .cast_const()
                                } else {
                                    c"".as_ptr()
                                };
                            if ((cnc_strcmp(a, b)) > (0)) {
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

impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {}
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*record_3_get_mut())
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
        (*record_3_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_3_get_mut()).LastFillX1 = x1;
        (*record_3_get_mut()).LastFillY1 = y1;
        (*record_3_get_mut()).LastFillX2 = x2;
        (*record_3_get_mut()).LastFillY2 = y2;
        (*record_3_get_mut()).LastFillColor = color;
    }
}
pub unsafe fn Get_Mouse_X() -> i32 {
    return (*(*Keyboard_9_get_mut())).MouseQX;
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    return (*(*Keyboard_9_get_mut())).MouseQY;
}
pub unsafe fn Set_Logic_Page(mut page: *mut c_void) -> *mut c_void {
    (*record_3_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
    return (*SeenBuff_8_get_mut());
}
pub unsafe fn fancy_record_25(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (*record_3_get_mut())
        .FancyCalls
        .postfix_inc();
    (*record_3_get_mut()).LastFancyTextHash = text_hash;
    (*record_3_get_mut()).LastFancyX = x;
    (*record_3_get_mut()).LastFancyY = y;
    (*record_3_get_mut()).LastFancyBack = back;
    (*record_3_get_mut()).LastFancyFlags = flags;
    (*record_3_get_mut()).LastFancyQuant = quant;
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
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_25((unsafe { hash_cstr_4(text) }), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_28(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe { fancy_record_25((unsafe { hash_cstr_4(text) }), x, y, back, flags, quant) });
}
pub unsafe fn Dialog_Box(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_3_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_3_get_mut()).LastBoxX = x;
    (*record_3_get_mut()).LastBoxY = y;
    (*record_3_get_mut()).LastBoxW = w;
    (*record_3_get_mut()).LastBoxH = h;
}
pub unsafe fn Draw_Caption(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_3_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_3_get_mut()).LastCaptionText = text;
}
pub unsafe fn Draw_Box(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*record_3_get_mut())
        .DrawBoxCalls
        .postfix_inc();
    (*record_3_get_mut()).LastDrawBoxX = x;
    (*record_3_get_mut()).LastDrawBoxY = y;
    (*record_3_get_mut()).LastDrawBoxW = w;
    (*record_3_get_mut()).LastDrawBoxH = h;
    (*record_3_get_mut()).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window(mut window: i32) {
    (*record_3_get_mut())
        .ChangeWindowCalls
        .postfix_inc();
    (*record_3_get_mut()).LastChangeWindow = window;
}
pub unsafe fn Hide_Mouse() {
    (*record_3_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse() {
    (*record_3_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back() {
    (*record_3_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw(mut redraw: bool) {
    (*record_3_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Detach_This_From_All(mut target: i32, mut all: bool) {
    (*record_3_get_mut())
        .DetachAllCalls
        .postfix_inc();
    (*record_3_get_mut()).LastDetachTarget = (target as i64);
}
impl WWMessageBoxClass {
pub unsafe fn Process_1(this: *mut Self, mut message: *const c_char) {
        (*record_3_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_3_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
pub unsafe fn Process_2(this: *mut Self, mut message: i32, mut button: i32) {
        (*record_3_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf(
                (*record_3_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char,
                c"MSG %d".as_ptr(),
                Box::new([CrtArg::Signed((message) as i64)]),
            )
        });
    }
}

pub unsafe fn WWMessageBox() -> *mut WWMessageBoxClass {
    return &mut (*messageBox_18_get_mut());
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*record_3_get_mut())
            .MFCDCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_3_get_mut())
                    .LastMFCDName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                }))]))
        });
        return ((*SeenBuffStorage_20_get_mut()).as_mut_ptr()
            as *const c_void);
    }
}
pub unsafe fn CNC_MAPEDTM_Record_Get() -> *mut MapedtmStubRecord {
    return (&raw mut (*record_3_get_mut())
        as *mut MapedtmStubRecord);
}
pub unsafe fn CNC_MAPEDTM_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_3_get_mut())
            as *mut MapedtmStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedtmStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_3_get_mut())
            as *mut MapedtmStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*TeamTable_14_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TeamTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TeamTable_14_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TypeTable_15_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TypeTable_15_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_16_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_16_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*WindowList_10_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_10_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TeamTable_14_get_mut())[(i) as usize].Idx =
                    i;
                (*TeamTable_14_get_mut())[(i) as usize]
                    .IsActive = true;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TypeTable_15_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    (*TeamTypes_2_get_mut()).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TeamTypes_2_get_mut()).Items[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*WinW_11_get_mut()) = 640;
    (*WinH_12_get_mut()) = 400;
    (*TickCount_13_get_mut()) = 0;
}
pub unsafe fn CNC_MAPEDTM_Edit_Set(mut result: i32) {
    (*record_3_get_mut()).EditResult = result;
}
pub unsafe fn CNC_MAPEDTM_NewFails_Set(mut value: i32) {
    (*record_3_get_mut()).NewTeamFails = value;
}
pub unsafe fn CNC_MAPEDTM_Input_Set(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*record_3_get_mut()).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*record_3_get_mut()).InputSeqLen))
        {
            (*record_3_get_mut()).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDTM_Input_Clear() {
    (*record_3_get_mut()).InputSeqLen = 0;
    (*record_3_get_mut()).InputPos = 0;
}
pub unsafe fn CNC_MAPEDTM_Tick_Set(mut value: i32) {
    (*record_3_get_mut()).TickValue = value;
    (*TickCount_13_get_mut()) = value;
}
pub unsafe fn CNC_MAPEDTM_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_16_get_mut()).MouseQX = x;
    (*KeyboardInstance_16_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDTM_Win_Set(mut w: i32, mut h: i32) {
    (*WinW_11_get_mut()) = w;
    (*WinH_12_get_mut()) = h;
}
pub unsafe fn CNC_MAPEDTM_Team_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TeamTypeClass =
        (&mut (*TeamTable_14_get_mut())[(idx) as usize]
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
                    (&mut (*TypeTable_15_get_mut())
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
                    (&mut (*TypeTable_15_get_mut())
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
                    (&mut (*TypeTable_15_get_mut())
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
                    (&mut (*TypeTable_15_get_mut())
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
                    (&mut (*TypeTable_15_get_mut())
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
    if (((idx) + (1)) > ((*TeamTypes_2_get_mut()).Count_)) {
        (*TeamTypes_2_get_mut()).Count_ = ((idx) + (1));
        (*TeamTypes_2_get_mut()).Items[(idx) as usize] = t;
    }
}
pub unsafe fn CNC_MAPEDTM_TeamName_Set(mut idx: i32, mut name: *const c_char) {
    if !(name).is_null() {
        (unsafe {
            cnc_sprintf((*TeamTable_14_get_mut())[(idx) as usize]
                    .Name
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
    if (((idx) + (1)) > ((*TeamTypes_2_get_mut()).Count_)) {
        (*TeamTypes_2_get_mut()).Count_ = ((idx) + (1));
        (*TeamTypes_2_get_mut()).Items[(idx) as usize] =
            (&mut (*TeamTable_14_get_mut())[(idx) as usize]
                as *mut TeamTypeClass);
    }
}
pub unsafe fn CNC_MAPEDTM_Team_Get(mut idx: i32, mut field: i32) -> i64 {
    let mut t: *mut TeamTypeClass =
        (&mut (*TeamTable_14_get_mut())[(idx) as usize]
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
pub unsafe fn CNC_MAPEDTM_Team_Ptr(mut idx: i32) -> *mut TeamTypeClass {
    return (&mut (*TeamTable_14_get_mut())[(idx) as usize]
        as *mut TeamTypeClass);
}
pub unsafe fn CNC_MAPEDTM_TypeName_Set(mut global_idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((global_idx) >= (0))) && ((global_idx) < (16)) {
        (unsafe {
            cnc_sprintf((*TypeTable_15_get_mut())
                    [(global_idx) as usize]
                    .NameBuf
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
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
pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const c_char) {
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
                            &raw mut (*HidPage_6_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
                            if !(unsafe { TeamTypeClass::Edit(&raw mut (*(*this).CurTeam)) }) {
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
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HidPage_6_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
                        } else {
                            (unsafe {
                                WWMessageBoxClass::Process_1(
                                    &raw mut (*(unsafe { WWMessageBox() })),
                                    c"No more teams available.".as_ptr(),
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HidPage_6_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
                        }
                    } else {
                        if ((rc) == (3)) {
                            if !((*this).CurTeam).is_null() {
                                (unsafe {
                                    Detach_This_From_All(
                                        (unsafe {
                                            TeamTypeClass::As_Target(&raw mut (*(*this).CurTeam))
                                        }),
                                        true,
                                    )
                                });
                                {
                                    let mut __p = (*this).CurTeam;
                                    if !__p.is_null() {
                                        TeamTypeClass::operator_delete(__p as *mut c_void)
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
pub unsafe fn Select_Team(this: *mut Self, mut _a0: *const c_char) -> i32 {
        let mut edit_team: bool = false;
        let mut new_team: bool = false;
        let mut del_team: bool = false;
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        let mut teamlist: TListClass_CCPtr_TeamTypeClass__ = std::mem::zeroed();
    TListClass_CCPtr_TeamTypeClass__::construct_1(&raw mut teamlist,
                (anon_54_TEAM_LIST as i32),
                (anon_53_D_LIST_X as i32),
                (anon_53_D_LIST_Y as i32),
                (anon_53_D_LIST_W as i32),
                (anon_53_D_LIST_H as i32),
                ((8) | (32)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        let mut editbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_3(&raw mut editbtn,
                (anon_54_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                16,
                (anon_53_D_EDIT_X as i32),
                (anon_53_D_EDIT_Y as i32),
                (anon_53_D_EDIT_W as i32)
            );
        let mut newbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_3(&raw mut newbtn,
                (anon_54_BUTTON_NEW as i32),
                c"New".as_ptr(),
                16,
                (anon_53_D_NEW_X as i32),
                (anon_53_D_NEW_Y as i32),
                (anon_53_D_NEW_W as i32)
            );
        let mut deletebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_3(&raw mut deletebtn,
                (anon_54_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                16,
                (anon_53_D_DELETE_X as i32),
                (anon_53_D_DELETE_Y as i32),
                (anon_53_D_DELETE_W as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_3(&raw mut okbtn,
                (anon_54_BUTTON_OK as i32),
                c"OK".as_ptr(),
                16,
                (anon_53_D_OK_X as i32),
                (anon_53_D_OK_Y as i32),
                (anon_53_D_OK_W as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_8_get_mut()))
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamTypesClass::Count(
                        &raw mut (*TeamTypes_2_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        TListClass_CCPtr_TeamTypeClass__::Add_Item(
                            &raw mut teamlist,
                            (unsafe {
                                TeamTypesClass::Ptr(
                                    &raw mut (*TeamTypes_2_get_mut()),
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
            PNBubble_Sort(_arr, _count)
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
                    &raw mut (*TeamTypes_2_get_mut()),
                )
            }) != 0)
            {
                (*this).CurTeam =
                    (unsafe { TListClass_CCPtr_TeamTypeClass__::Current_Item(&raw mut teamlist) });
            }
        }
        commands = (&raw mut teamlist as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*commands)) });
        (unsafe {
            TListClass_CCPtr_TeamTypeClass__::Set_Tabs(
                &raw mut teamlist,
                (*tabs_55_get_mut()).as_mut_ptr(),
            )
        });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            if display {
                (unsafe { Hide_Mouse() });
                (unsafe {
                    Dialog_Box(
                        (anon_53_D_DIALOG_X as i32),
                        (anon_53_D_DIALOG_Y as i32),
                        (anon_53_D_DIALOG_W as i32),
                        (anon_53_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption(
                        200,
                        (anon_53_D_DIALOG_X as i32),
                        (anon_53_D_DIALOG_Y as i32),
                        (anon_53_D_DIALOG_W as i32),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands)) });
                (unsafe { Show_Mouse() });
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
                &raw mut (*HidPage_6_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn,
                (anon_57_BUTTON_OK as i32),
                100,
                (((1) | (8)) | (32)),
                (anon_56_D_OK_X as i32),
                (anon_56_D_OK_Y as i32),
                (anon_56_D_OK_W as i32),
                (anon_56_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn,
                (anon_57_BUTTON_CANCEL as i32),
                101,
                (((1) | (8)) | (32)),
                (anon_56_D_CANCEL_X as i32),
                (anon_56_D_CANCEL_Y as i32),
                (anon_56_D_CANCEL_W as i32),
                (anon_56_D_CANCEL_H as i32)
            );
        teamclass = ((unsafe {
            GraphicBufferClass::Get_Buffer(
                &raw mut (*SysMemPage_5_get_mut()),
            )
        }) as *mut *const TechnoTypeClass);
        teamcount = ((unsafe {
            GraphicBufferClass::Get_Buffer(
                &raw mut (*SysMemPage_5_get_mut()),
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
                'loop__3: while ((j) < (maxclasses)) {
                    'for_body_3: {
                        if (((*(*this).CurTeam).Members[(i) as usize].Class)
                            == (*teamclass.offset((j) as isize)))
                        {
                            (*teamcount.offset((j) as isize)) =
                                (*(*this).CurTeam).Members[(i) as usize].Quantity;
                            break 'loop__3;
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
            Set_Logic_Page((*SeenBuff_8_get_mut()))
        });
        commands = (&raw mut okbtn as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*commands)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_56_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_56_D_DIALOG_W as i32),
                            dlg_h,
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            201,
                            (anon_56_D_DIALOG_X as i32),
                            dlg_y,
                            (anon_56_D_DIALOG_W as i32),
                        )
                    });
                    i = 0;
                    'loop__4: while ((i) < (maxclasses)) {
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
                                (&mut (*ColorRemaps_0_get_mut())[(7) as usize]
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
                        i = (((((unsafe { Get_Mouse_X() }) - (32))
                            - (anon_56_D_DIALOG_X as i32))
                            / (anon_56_D_PICTURE_W as i32))
                            + ((((unsafe { Get_Mouse_Y() }) - (((dlg_y) + (8)) + (11)))
                                / (anon_56_D_ROW_H as i32))
                                * (numcols)));
                        if ((i) != (curclass)) {
                            curclass = i;
                            (unsafe { Hide_Mouse() });
                            (unsafe {
                                let _y1: i32 = msg_y;
                                let _y2: i32 = ((msg_y) + (anon_56_D_TXT6_H as i32));
                                GraphicViewPortClass::Fill_Rect(
                                    &raw mut (*(*LogicPage_7_get_mut())),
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
                            (unsafe { Show_Mouse() });
                        }
                        break 'switch;
                    }
                }
            };
            if (lheld != 0) {
                if (((*TickCount_13_get_mut()) - (heldtime))
                    > (tdelay[(tindex) as usize]))
                {
                    heldtime = (*TickCount_13_get_mut());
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
                    if (((*TickCount_13_get_mut())
                        - (heldtime))
                        > (tdelay[(tindex) as usize]))
                    {
                        if (tindex != 0) {
                            tindex.postfix_dec();
                        }
                        heldtime = (*TickCount_13_get_mut());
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
                &raw mut (*HidPage_6_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
        (*WindowList_10_get_mut())[(7) as usize]
            [(0) as usize] = x;
        (*WindowList_10_get_mut())[(7) as usize]
            [(1) as usize] = y;
        (*WindowList_10_get_mut())[(7) as usize]
            [(2) as usize] = (anon_56_D_PICTURE_W as i32);
        (*WindowList_10_get_mut())[(7) as usize]
            [(3) as usize] = (anon_56_D_PICTURE_H as i32);
        (unsafe { Change_Window(7) });
        (unsafe { Hide_Mouse() });
        (unsafe {
            Draw_Box(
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
                ((*WinW_11_get_mut()) / (2)),
                ((*WinH_12_get_mut()) >> (1)),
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
        (unsafe { Show_Mouse() });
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tabs_55_SyncCell<T>(T);
impl<T> std::ops::Deref for tabs_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tabs_55_SyncCell<T> {}
unsafe impl<T> Send for tabs_55_SyncCell<T> {}

unsafe fn __static_init_tabs_55() -> tabs_55_SyncCell<[i32; 4]> {
    tabs_55_SyncCell(unsafe {  [35, 60, 80, 100]
    })
}

/// The static, initialised exactly once.
pub static tabs_55: std::sync::OnceLock<tabs_55_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tabs_55_get() -> &'static [i32; 4] {
    &tabs_55.get_or_init(|| unsafe { __static_init_tabs_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tabs_55_get_mut() -> &'static mut [i32; 4] {
    let cell = tabs_55.get_or_init(|| unsafe { __static_init_tabs_55() });
    &mut (*(cell as *const tabs_55_SyncCell<[i32; 4]> as *mut tabs_55_SyncCell<[i32; 4]>)).0
}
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

pub type anon_57 = u32;
pub const anon_57_BUTTON_OK: anon_57 = 100;
pub const anon_57_BUTTON_CANCEL: anon_57 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;

pub unsafe fn __cpp2rust_init_globals() {
    *record_3_get();
    *TeamTable_14_get();
    *TypeTable_15_get();
    *KeyboardInstance_16_get();
    *LogicPageInstance_17_get();
    *messageBox_18_get();
    *SchemeInstance_19_get();
    *SeenBuffStorage_20_get();
    *ColorRemaps_0_get();
    *TeamTypes_2_get();
    *SchemeDummy_1_get();
    *SysMemPage_5_get();
    *HidPage_6_get();
    *LogicPage_7_get();
    *SeenBuff_8_get();
    *Keyboard_9_get();
    *WindowList_10_get();
    *WinW_11_get();
    *WinH_12_get();
    *TickCount_13_get();
}
