use std::ffi::{c_char, c_void};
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
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_COUNT: HousesType = 16;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type PlayerColorType = c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_ADVANCED_TECH: StructType = 0;
pub const StructType_STRUCT_IRON_CURTAIN: StructType = 1;
pub const StructType_STRUCT_WEAP: StructType = 2;
pub const StructType_STRUCT_CHRONOSPHERE: StructType = 3;
pub const StructType_STRUCT_PILLBOX: StructType = 4;
pub const StructType_STRUCT_CAMOPILLBOX: StructType = 5;
pub const StructType_STRUCT_RADAR: StructType = 6;
pub const StructType_STRUCT_GAP: StructType = 7;
pub const StructType_STRUCT_TURRET: StructType = 8;
pub const StructType_STRUCT_AAGUN: StructType = 9;
pub const StructType_STRUCT_FLAME_TURRET: StructType = 10;
pub const StructType_STRUCT_CONST: StructType = 11;
pub const StructType_STRUCT_REFINERY: StructType = 12;
pub const StructType_STRUCT_STORAGE: StructType = 13;
pub const StructType_STRUCT_HELIPAD: StructType = 14;
pub const StructType_STRUCT_SAM: StructType = 15;
pub const StructType_STRUCT_AIRSTRIP: StructType = 16;
pub const StructType_STRUCT_POWER: StructType = 17;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 18;
pub const StructType_STRUCT_SOVIET_TECH: StructType = 19;
pub const StructType_STRUCT_HOSPITAL: StructType = 20;
pub const StructType_STRUCT_BARRACKS: StructType = 21;
pub const StructType_STRUCT_TENT: StructType = 22;
pub const StructType_STRUCT_COUNT: StructType = 23;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type NeedType = u8;
pub const NeedType_NEED_NONE: NeedType = 0;
pub const NeedType_NEED_THEME: NeedType = 1;
pub const NeedType_NEED_MOVIE: NeedType = 2;
pub const NeedType_NEED_SOUND: NeedType = 3;
pub const NeedType_NEED_SPEECH: NeedType = 4;
pub const NeedType_NEED_INFANTRY: NeedType = 5;
pub const NeedType_NEED_UNIT: NeedType = 6;
pub const NeedType_NEED_AIRCRAFT: NeedType = 7;
pub const NeedType_NEED_STRUCTURE: NeedType = 8;
pub const NeedType_NEED_WAYPOINT: NeedType = 9;
pub const NeedType_NEED_NUMBER: NeedType = 10;
pub const NeedType_NEED_TRIGGER: NeedType = 11;
pub const NeedType_NEED_TEAM: NeedType = 12;
pub const NeedType_NEED_HOUSE: NeedType = 13;
pub const NeedType_NEED_TIME: NeedType = 14;
pub const NeedType_NEED_QUARRY: NeedType = 15;
pub const NeedType_NEED_FORMATION: NeedType = 16;
pub const NeedType_NEED_BOOL: NeedType = 17;
pub const NeedType_NEED_SPECIAL: NeedType = 18;
pub const NeedType_NEED_MISSION: NeedType = 19;
pub const NeedType_NEED_HEX_NUMBER: NeedType = 20;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Value_: i32,
    pub Active_: bool,
}
impl CDTimerClass_FrameTimerClass_ {
pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Value_).write(value);
        (&raw mut (*this).Active_).write(((value) != (0)));
    }
pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Value_).write(0);
        (&raw mut (*this).Active_).write(false);
    }
pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut value: i32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).Value_ = value;
        (*this).Active_ = ((value) != (0));
        return &mut (*this);
    }
pub unsafe fn operator_ne(this: *const Self, mut value: i32) -> bool {
        return (((*this).Value_) != (value));
    }
pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (*this).Active_;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub Name: [c_char; 32],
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
pub struct TeamTypeListClass {
    pub Items: [*mut TeamTypeClass; 16],
    pub Count_: i32,
}
impl TeamTypeListClass {
    pub unsafe fn Logical_ID(this: *const Self, mut ptr: *mut TeamTypeClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (ptr)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut id: i32) -> *mut TeamTypeClass {
        if ((id) < (0)) || ((id) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(id) as usize];
    }
}
impl Default for TeamTypeListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TeamTypeClass_ {
    pub Ptr_: *mut TeamTypeClass,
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
pub struct ObjectClass {
    pub OwnerValue: HousesType,
}
impl ObjectClass {
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerValue;
    }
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
pub struct HouseClass {
    pub Money: i32,
    pub BScan: u64,
    pub ActiveBScan: u64,
    pub ActiveUScan: u64,
    pub ActiveIScan: u64,
    pub ActiveVScan: u64,
    pub IsCivEvacuated: bool,
    pub IsThieved: bool,
    pub IsDiscovered: bool,
    pub JustBuiltStructure: StructType,
    pub JustBuiltUnit: i32,
    pub JustBuiltInfantry: i32,
    pub JustBuiltAircraft: i32,
    pub BuildingsLost: u64,
    pub UnitsLost: u64,
    pub PowerFractionValue: f64,
}
impl HouseClass {
pub unsafe fn Available_Money(this: *const Self) -> i32 {
        return (*this).Money;
    }
pub unsafe fn Power_Fraction(this: *const Self) -> f64 {
        return (*this).PowerFractionValue;
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_7_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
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
pub struct TeamClass {
    pub Class: CCPtr_TeamTypeClass_,
    pub EmptyFlag: bool,
    pub IsLeaveMap: bool,
}
impl TeamClass {
    pub unsafe fn Is_Empty(this: *const Self) -> bool {
        return (*this).EmptyFlag;
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamListClass {
    pub Items: [*mut TeamClass; 16],
    pub Count_: i32,
}
impl TeamListClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TeamClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for TeamListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub GlobalFlags: [bool; 30],
    pub MissionTimer: CDTimerClass_FrameTimerClass_,
    pub BridgeCount: i32,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub Shadow: i32,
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
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeventStubRecord {
    pub FillRectCalls: i32,
    pub LastFillColor: i32,
    pub ClipTextCalls: i32,
    pub LastClipText: [c_char; 64],
    pub SchemeShadow: i32,
}
impl Default for TeventStubRecord {
    fn default() -> Self {
        unsafe {
            TeventStubRecord {
                FillRectCalls: 0_i32,
                LastFillColor: 0_i32,
                ClipTextCalls: 0_i32,
                LastClipText: [(0 as c_char); 64],
                SchemeShadow: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_6_SyncCell<T>(T);
impl<T> std::ops::Deref for record_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_6_SyncCell<T> {}
unsafe impl<T> Send for record_6_SyncCell<T> {}

unsafe fn __static_init_record_6() -> record_6_SyncCell<TeventStubRecord> {
    record_6_SyncCell(unsafe {  <TeventStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_6: std::sync::OnceLock<record_6_SyncCell<TeventStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_6_get() -> &'static TeventStubRecord {
    &record_6.get_or_init(|| unsafe { __static_init_record_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_6_get_mut() -> &'static mut TeventStubRecord {
    let cell = record_6.get_or_init(|| unsafe { __static_init_record_6() });
    &mut (*(cell as *const record_6_SyncCell<TeventStubRecord> as *mut record_6_SyncCell<TeventStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_7_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_7_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_7_SyncCell<T> {}

unsafe fn __static_init_HouseTable_7() -> HouseTable_7_SyncCell<[HouseClass; 32]> {
    HouseTable_7_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_7: std::sync::OnceLock<HouseTable_7_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_7_get() -> &'static [HouseClass; 32] {
    &HouseTable_7.get_or_init(|| unsafe { __static_init_HouseTable_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_7_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_7.get_or_init(|| unsafe { __static_init_HouseTable_7() });
    &mut (*(cell as *const HouseTable_7_SyncCell<[HouseClass; 32]> as *mut HouseTable_7_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_8_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_8_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_8_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_8() -> SchemeInstance_8_SyncCell<RemapControlType> {
    SchemeInstance_8_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_8: std::sync::OnceLock<SchemeInstance_8_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_8_get() -> &'static RemapControlType {
    &SchemeInstance_8.get_or_init(|| unsafe { __static_init_SchemeInstance_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_8_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_8.get_or_init(|| unsafe { __static_init_SchemeInstance_8() });
    &mut (*(cell as *const SchemeInstance_8_SyncCell<RemapControlType> as *mut SchemeInstance_8_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_0_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_0_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_0_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_0() -> TeamTypes_0_SyncCell<TeamTypeListClass> {
    TeamTypes_0_SyncCell(unsafe { 
        {
            let mut __v: TeamTypeListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TeamTypes_0: std::sync::OnceLock<TeamTypes_0_SyncCell<TeamTypeListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_0_get() -> &'static TeamTypeListClass {
    &TeamTypes_0.get_or_init(|| unsafe { __static_init_TeamTypes_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_0_get_mut() -> &'static mut TeamTypeListClass {
    let cell = TeamTypes_0.get_or_init(|| unsafe { __static_init_TeamTypes_0() });
    &mut (*(cell as *const TeamTypes_0_SyncCell<TeamTypeListClass> as *mut TeamTypes_0_SyncCell<TeamTypeListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_1_SyncCell<T> {}
unsafe impl<T> Send for Teams_1_SyncCell<T> {}

unsafe fn __static_init_Teams_1() -> Teams_1_SyncCell<TeamListClass> {
    Teams_1_SyncCell(unsafe { 
    {
        let mut __v: TeamListClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Teams_1: std::sync::OnceLock<Teams_1_SyncCell<TeamListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_1_get() -> &'static TeamListClass {
    &Teams_1.get_or_init(|| unsafe { __static_init_Teams_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_1_get_mut() -> &'static mut TeamListClass {
    let cell = Teams_1.get_or_init(|| unsafe { __static_init_Teams_1() });
    &mut (*(cell as *const Teams_1_SyncCell<TeamListClass> as *mut Teams_1_SyncCell<TeamListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_2_SyncCell<T> {}
unsafe impl<T> Send for Scen_2_SyncCell<T> {}

unsafe fn __static_init_Scen_2() -> Scen_2_SyncCell<ScenarioClass> {
    Scen_2_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_2: std::sync::OnceLock<Scen_2_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_2_get() -> &'static ScenarioClass {
    &Scen_2.get_or_init(|| unsafe { __static_init_Scen_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_2_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_2.get_or_init(|| unsafe { __static_init_Scen_2() });
    &mut (*(cell as *const Scen_2_SyncCell<ScenarioClass> as *mut Scen_2_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_3_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_3_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_3_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_3() -> ColorRemaps_3_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_3_SyncCell(unsafe { 
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_3: std::sync::OnceLock<ColorRemaps_3_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_3_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_3.get_or_init(|| unsafe { __static_init_ColorRemaps_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_3_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_3.get_or_init(|| unsafe { __static_init_ColorRemaps_3() });
    &mut (*(cell as *const ColorRemaps_3_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_3_SyncCell<[RemapControlType; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_4_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_4_SyncCell<T> {}

unsafe fn __static_init_LogicPage_4() -> LogicPage_4_SyncCell<*mut GraphicBufferClass> {
    LogicPage_4_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static LogicPage_4: std::sync::OnceLock<LogicPage_4_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_4_get() -> &'static *mut GraphicBufferClass {
    &LogicPage_4.get_or_init(|| unsafe { __static_init_LogicPage_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_4_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = LogicPage_4.get_or_init(|| unsafe { __static_init_LogicPage_4() });
    &mut (*(cell as *const LogicPage_4_SyncCell<*mut GraphicBufferClass> as *mut LogicPage_4_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewINIFormat_5_SyncCell<T>(T);
impl<T> std::ops::Deref for NewINIFormat_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewINIFormat_5_SyncCell<T> {}
unsafe impl<T> Send for NewINIFormat_5_SyncCell<T> {}

unsafe fn __static_init_NewINIFormat_5() -> NewINIFormat_5_SyncCell<i32> {
    NewINIFormat_5_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewINIFormat_5: std::sync::OnceLock<NewINIFormat_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_5_get() -> &'static i32 {
    &NewINIFormat_5.get_or_init(|| unsafe { __static_init_NewINIFormat_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_5_get_mut() -> &'static mut i32 {
    let cell = NewINIFormat_5.get_or_init(|| unsafe { __static_init_NewINIFormat_5() });
    &mut (*(cell as *const NewINIFormat_5_SyncCell<i32> as *mut NewINIFormat_5_SyncCell<i32>)).0
}

impl TeamTypeClass {
    pub unsafe fn From_Name(mut name: *const c_char) -> *mut TeamTypeClass {
        if !(!(name).is_null()) {
            return std::ptr::null_mut();
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*TeamTypes_0_get_mut()).Count_))
            {
                'for_body: {
                    if (!((*TeamTypes_0_get_mut()).Items
                        [(i) as usize])
                        .is_null())
                        && ((cnc_strcmp(
                            ((*(*TeamTypes_0_get_mut())
                                .Items[(i) as usize])
                                .Name
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )) == (0))
                    {
                        return (*TeamTypes_0_get_mut()).Items
                            [(i) as usize];
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*SchemeInstance_8_get_mut()).Shadow =
            (*record_6_get_mut()).SchemeShadow;
        return (&raw mut (*SchemeInstance_8_get_mut())
            as *mut RemapControlType);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_6_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_6_get_mut()).LastFillColor = color;
    }
}
pub unsafe fn Conquer_Clip_Text_Print_9(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: i32,
    mut width: i32,
    mut tabs: *mut i32,
) {
    (*record_6_get_mut())
        .ClipTextCalls
        .postfix_inc();
    if !(text).is_null() {
        (unsafe {
            cnc_sprintf(
                (*record_6_get_mut())
                    .LastClipText
                    .as_mut_ptr() as *mut c_char,
                c"%s".as_ptr(),
                Box::new([CrtArg::Str(text)]),
            )
        });
    }
}
pub unsafe fn CNC_TEVENT_Record_Get_10() -> *mut TeventStubRecord {
    return (&raw mut (*record_6_get_mut())
        as *mut TeventStubRecord);
}
pub unsafe fn CNC_TEVENT_Record_Reset_11() {
    {
        let mut byte_0 = ((&raw mut (*record_6_get_mut())
            as *mut TeventStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<TeventStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_6_get_mut())
            as *mut TeventStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_7_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_7_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*HouseTable_7_get_mut())[(i) as usize]
                    .JustBuiltStructure = StructType_STRUCT_NONE;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((&raw mut (*Scen_2_get_mut())
            as *mut ScenarioClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Scen_2_get_mut()) as *mut ScenarioClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TeamTypes_0_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TeamTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TeamTypes_0_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*TeamTypes_0_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*Teams_1_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TeamClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Teams_1_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*Teams_1_get_mut()).Count_ = 0;
    (*NewINIFormat_5_get_mut()) = 0;
    (*LogicPage_4_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_TEVENT_Scheme_Set_12(mut shadow: i32) {
    (*record_6_get_mut()).SchemeShadow = shadow;
}
pub unsafe fn stricmp_13(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if !(!(a).is_null()) {
        a = c"".as_ptr();
    }
    if !(!(b).is_null()) {
        b = c"".as_ptr();
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (((*a) as u8) as i32);
        let mut cb: i32 = (((*b) as u8) as i32);
        if ((ca) >= (('A' as c_char) as i32)) && ((ca) <= (('Z' as c_char) as i32)) {
            ca += 32;
        }
        if ((cb) >= (('A' as c_char) as i32)) && ((cb) <= (('Z' as c_char) as i32)) {
            cb += 32;
        }
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}

impl CCPtr_TeamTypeClass_ {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
    }
    pub unsafe fn Set_Raw(this: *mut Self, mut id: i32) {
        (*this).Ptr_ = (unsafe {
            TeamTypeListClass::Raw_Ptr(
                &raw const (*TeamTypes_0_get_mut()),
                id,
            )
        });
    }
    pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut ptr: *mut TeamTypeClass,
    ) -> *mut CCPtr_TeamTypeClass_ {
        (*this).Ptr_ = ptr;
        return &mut (*this);
    }
    pub unsafe fn to_pmutTeamTypeClass(this: *const Self) -> *mut TeamTypeClass {
        return (*this).Ptr_;
    }
}
pub type TEventType = u8;
pub const TEventType_TEVENT_NONE: TEventType = 0;
pub const TEventType_TEVENT_PLAYER_ENTERED: TEventType = 1;
pub const TEventType_TEVENT_SPIED: TEventType = 2;
pub const TEventType_TEVENT_THIEVED: TEventType = 3;
pub const TEventType_TEVENT_DISCOVERED: TEventType = 4;
pub const TEventType_TEVENT_HOUSE_DISCOVERED: TEventType = 5;
pub const TEventType_TEVENT_ATTACKED: TEventType = 6;
pub const TEventType_TEVENT_DESTROYED: TEventType = 7;
pub const TEventType_TEVENT_ANY: TEventType = 8;
pub const TEventType_TEVENT_UNITS_DESTROYED: TEventType = 9;
pub const TEventType_TEVENT_BUILDINGS_DESTROYED: TEventType = 10;
pub const TEventType_TEVENT_ALL_DESTROYED: TEventType = 11;
pub const TEventType_TEVENT_CREDITS: TEventType = 12;
pub const TEventType_TEVENT_TIME: TEventType = 13;
pub const TEventType_TEVENT_MISSION_TIMER_EXPIRED: TEventType = 14;
pub const TEventType_TEVENT_NBUILDINGS_DESTROYED: TEventType = 15;
pub const TEventType_TEVENT_NUNITS_DESTROYED: TEventType = 16;
pub const TEventType_TEVENT_NOFACTORIES: TEventType = 17;
pub const TEventType_TEVENT_EVAC_CIVILIAN: TEventType = 18;
pub const TEventType_TEVENT_BUILD: TEventType = 19;
pub const TEventType_TEVENT_BUILD_UNIT: TEventType = 20;
pub const TEventType_TEVENT_BUILD_INFANTRY: TEventType = 21;
pub const TEventType_TEVENT_BUILD_AIRCRAFT: TEventType = 22;
pub const TEventType_TEVENT_LEAVES_MAP: TEventType = 23;
pub const TEventType_TEVENT_ENTERS_ZONE: TEventType = 24;
pub const TEventType_TEVENT_CROSS_HORIZONTAL: TEventType = 25;
pub const TEventType_TEVENT_CROSS_VERTICAL: TEventType = 26;
pub const TEventType_TEVENT_GLOBAL_SET: TEventType = 27;
pub const TEventType_TEVENT_GLOBAL_CLEAR: TEventType = 28;
pub const TEventType_TEVENT_FAKES_DESTROYED: TEventType = 29;
pub const TEventType_TEVENT_LOW_POWER: TEventType = 30;
pub const TEventType_TEVENT_ALL_BRIDGES_DESTROYED: TEventType = 31;
pub const TEventType_TEVENT_BUILDING_EXISTS: TEventType = 32;
pub const TEventType_TEVENT_COUNT: TEventType = 33;
pub const TEventType_TEVENT_FIRST: TEventType = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TDEventClass {
    pub IsTripped: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
}
impl TDEventClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsTripped).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
    }
}
impl Default for TDEventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TDEventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct anon_14 {
    pub Structure: StructType,
    pub Unit: i32,
    pub Infantry: i32,
    pub Aircraft: i32,
    pub House: HousesType,
    pub Value: i64,
}
impl Default for anon_14 {
    fn default() -> Self {
        unsafe {
            anon_14 {
                Structure: StructType_STRUCT_NONE,
                Unit: 0,
                Infantry: 0,
                Aircraft: 0,
                House: HousesType_HOUSE_NONE,
                Value: 0_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TEventClass {
    pub Event: TEventType,
    pub Team: CCPtr_TeamTypeClass_,
    pub Data: anon_14,
}
impl TEventClass {
pub unsafe fn construct_1(this: *mut Self, mut event: TEventType) {
        (&raw mut (*this).Event).write(event);
        
        
        (*this).Data.Value = 0_i64;
    }
pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Event).write(0_u8);
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Team, x);
        
    }
pub unsafe fn Reset(this: *const Self, td: *mut TDEventClass) {
        (*td).IsTripped = (false as u32);
        if (((*this).Event as i32) == (TEventType_TEVENT_TIME as i32)) {
            (unsafe {
                CDTimerClass_FrameTimerClass_::operator_assign_4(
                    &raw mut (*td).Timer,
                    ((((*this).Data.Value) * (((900) / (10)) as i64)) as i32),
                )
            });
        }
    }
pub unsafe fn operator_call(
        this: *mut Self,
        td: *mut TDEventClass,
        mut event: TEventType,
        mut house: HousesType,
        mut object: *const ObjectClass,
        mut forced: bool,
    ) -> bool {
        if forced {
            (*td).IsTripped = (true as u32);
        }
        if ((*td).IsTripped != 0) {
            return (true);
        }
        'switch: {
            match { ((*this).Event as i32) } {
                __v if __v == (TEventType_TEVENT_GLOBAL_SET as i32) => {
                    if !((*Scen_2_get_mut()).GlobalFlags
                        [((*this).Data.Value) as usize])
                    {
                        return (false);
                    }
                    return (true);
                }
                __v if __v == (TEventType_TEVENT_GLOBAL_CLEAR as i32) => {
                    if (*Scen_2_get_mut()).GlobalFlags
                        [((*this).Data.Value) as usize]
                    {
                        return (false);
                    }
                    return (true);
                }
                __v if __v == (TEventType_TEVENT_MISSION_TIMER_EXPIRED as i32) => {
                    if (!(unsafe {
                        CDTimerClass_FrameTimerClass_::Is_Active(
                            &raw const (*Scen_2_get_mut())
                                .MissionTimer,
                        )
                    })) || (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_ne(
                            &raw const (*Scen_2_get_mut())
                                .MissionTimer,
                            0,
                        )
                    }) {
                        return (false);
                    }
                    return (true);
                }
                __v if __v == (TEventType_TEVENT_TIME as i32) => {
                    if (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_ne(&raw const (*td).Timer, 0)
                    }) {
                        return (false);
                    }
                    return (true);
                }
                _ => {}
            }
        };
        if (((*this).Event as i32) == (TEventType_TEVENT_NONE as i32)) {
            return (false);
        }
        if ((((((((((*this).Event as i32) == (TEventType_TEVENT_ATTACKED as i32))
            || (((*this).Event as i32) == (TEventType_TEVENT_DESTROYED as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_DISCOVERED as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_SPIED as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_NONE as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_CROSS_HORIZONTAL as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_CROSS_VERTICAL as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_ENTERS_ZONE as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_PLAYER_ENTERED as i32))
        {
            if ((event as i32) != ((*this).Event as i32))
                && ((event as i32) != (TEventType_TEVENT_ANY as i32))
            {
                return (false);
            }
        }
        if (((((*this).Event as i32) == (TEventType_TEVENT_PLAYER_ENTERED as i32))
            || (((*this).Event as i32) == (TEventType_TEVENT_CROSS_HORIZONTAL as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_CROSS_VERTICAL as i32)))
            || (((*this).Event as i32) == (TEventType_TEVENT_ENTERS_ZONE as i32))
        {
            if (!(!(object).is_null()))
                || (((unsafe { ObjectClass::Owner(&raw const (*object)) }) as i32)
                    != ((*this).Data.House as i32))
            {
                return (false);
            }
            (*td).IsTripped = (true as u32);
            return (true);
        }
        if (((*this).Event as i32) == (TEventType_TEVENT_ALL_BRIDGES_DESTROYED as i32)) {
            if ((*Scen_2_get_mut()).BridgeCount != 0) {
                return (false);
            }
            (*td).IsTripped = (true as u32);
            return (true);
        }
        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
        let mut index: i32 = 0_i32;
        if !((hptr).is_null()) {
            'switch: {
                match { ((*this).Event as i32) } {
                    __v if __v == (TEventType_TEVENT_LEAVES_MAP as i32) => {
                        index = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                TeamListClass::Count(
                                    &raw const (*Teams_1_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut ptr: *mut TeamClass = (unsafe {
                                    TeamListClass::Ptr(
                                        &raw const (*Teams_1_get_mut()),
                                        index,
                                    )
                                });
                                if (((*ptr).Class.Ptr_) == ((*this).Team.Ptr_))
                                    && (unsafe {
                                        TeamClass::Is_Empty(&raw const (*(ptr).cast_const()))
                                    })
                                    && ((*ptr).IsLeaveMap)
                                {
                                    (*td).IsTripped = (true as u32);
                                    break 'loop_;
                                }
                            }
                            index.postfix_inc();
                        }
                        if ((index)
                            == (unsafe {
                                TeamListClass::Count(
                                    &raw const (*Teams_1_get_mut()),
                                )
                            }))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_CREDITS as i32) => {
                        if (((unsafe {
                            HouseClass::Available_Money(&raw const (*(hptr).cast_const()))
                        }) as i64)
                            < ((*this).Data.Value))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_NOFACTORIES as i32) => {
                        if ((((*hptr).BScan)
                            & (((((((1_i64) << (StructType_STRUCT_AIRSTRIP as i32))
                                | ((1_i64) << (StructType_STRUCT_TENT as i32)))
                                | ((1_i64) << (StructType_STRUCT_WEAP as i32)))
                                | ((1_i64) << (StructType_STRUCT_BARRACKS as i32)))
                                | ((1_i64) << (StructType_STRUCT_CONST as i32)))
                                as u64))
                            != 0)
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_FAKES_DESTROYED as i32) => {
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_EVAC_CIVILIAN as i32) => {
                        if !((*hptr).IsCivEvacuated) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_BUILDING_EXISTS as i32) => {
                        if ((((*hptr).ActiveBScan)
                            & (((1) << ((*this).Data.Structure as i32)) as u64))
                            == (0_u64))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_BUILD as i32) => {
                        if (((*hptr).JustBuiltStructure as i32) != ((*this).Data.Structure as i32))
                        {
                            return (false);
                        }
                        (*td).IsTripped = (true as u32);
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_BUILD_UNIT as i32) => {
                        if (((*hptr).JustBuiltUnit) != ((*this).Data.Unit)) {
                            return (false);
                        }
                        (*td).IsTripped = (true as u32);
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_BUILD_INFANTRY as i32) => {
                        if (((*hptr).JustBuiltInfantry) != ((*this).Data.Infantry)) {
                            return (false);
                        }
                        (*td).IsTripped = (true as u32);
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_BUILD_AIRCRAFT as i32) => {
                        if (((*hptr).JustBuiltAircraft) != ((*this).Data.Aircraft)) {
                            return (false);
                        }
                        (*td).IsTripped = (true as u32);
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_NBUILDINGS_DESTROYED as i32) => {
                        if ((((*hptr).BuildingsLost as i32) as i64) < ((*this).Data.Value)) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_NUNITS_DESTROYED as i32) => {
                        if ((((*hptr).UnitsLost as i32) as i64) < ((*this).Data.Value)) {
                            return (false);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        hptr = (unsafe { HouseClass::As_Pointer((*this).Data.House) });
        if !(hptr).is_null() {
            'switch: {
                match { ((*this).Event as i32) } {
                    __v if __v == (TEventType_TEVENT_LOW_POWER as i32) => {
                        if ((unsafe {
                            HouseClass::Power_Fraction(&raw const (*(hptr).cast_const()))
                        }) >= (1_f64))
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_THIEVED as i32) => {
                        if !((*hptr).IsThieved) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_HOUSE_DISCOVERED as i32) => {
                        if !((*hptr).IsDiscovered) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_BUILDINGS_DESTROYED as i32) => {
                        if ((*hptr).ActiveBScan != 0) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_UNITS_DESTROYED as i32) => {
                        if ((((*hptr).ActiveUScan) | ((*hptr).ActiveIScan)) != 0) {
                            return (false);
                        }
                        break 'switch;
                    }
                    __v if __v == (TEventType_TEVENT_ALL_DESTROYED as i32) => {
                        if ((((((*hptr).ActiveBScan) | ((*hptr).ActiveUScan))
                            | ((*hptr).ActiveIScan))
                            | ((*hptr).ActiveVScan))
                            != 0)
                        {
                            return (false);
                        }
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        return (true);
    }
pub unsafe fn Build_INI_Entry(this: *const Self, mut ptr: *mut c_char) {
        (unsafe {
            cnc_sprintf(
                ptr,
                c"%d,%d,%d".as_ptr(),
                Box::new([
                    ((*this).Event as i32).into(),
                    (unsafe {
                        TeamTypeListClass::Logical_ID(
                            &raw const (*TeamTypes_0_get_mut()),
                            (unsafe {
                                CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const (*this).Team)
                            }),
                        )
                    })
                    .into(),
                    ((*this).Data.Value).into(),
                ]),
            )
        });
    }
pub unsafe fn Read_INI(this: *mut Self) {
        let mut token: *const c_char = std::ptr::null();
        'switch: {
            match { (*NewINIFormat_5_get_mut()) } {
                __v if __v == 1 => {
                    token =
                        (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (*this).Event = TEventType_TEVENT_NONE;
                    if !(token).is_null() {
                        (*this).Event = ((unsafe { cnc_atoi(token) }) as TEventType);
                    }
                    token =
                        (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (unsafe {
                        CCPtr_TeamTypeClass_::operator_assign_4(
                            &raw mut (*this).Team,
                            std::ptr::null_mut(),
                        )
                    });
                    (*this).Data.Value = (-1_i32 as i64);
                    if !(token).is_null() {
                        if (((unsafe { Event_Needs_25((*this).Event) }) as i32)
                            == (NeedType_NEED_TEAM as i32))
                        {
                            (unsafe {
                                CCPtr_TeamTypeClass_::operator_assign_4(
                                    &raw mut (*this).Team,
                                    (unsafe {
                                        TeamTypeListClass::Raw_Ptr(
                                            &raw const (*TeamTypes_0_get_mut()),
                                            (unsafe { cnc_atoi(token) }),
                                        )
                                    }),
                                )
                            });
                        } else {
                            (*this).Data.Value = ((unsafe { cnc_atoi(token) }) as i64);
                        }
                    }
                    break 'switch;
                }
                __v if __v == 0 => {
                    (*this).Event = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TEventType);
                    (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) });
                    (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) });
                    (unsafe {
                        CCPtr_TeamTypeClass_::operator_assign_4(
                            &raw mut (*this).Team,
                            (unsafe {
                                TeamTypeClass::From_Name(
                                    (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) });
                    break 'switch;
                }
                _ => {
                    (*this).Event = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TEventType);
                    (unsafe {
                        CCPtr_TeamTypeClass_::Set_Raw(
                            &raw mut (*this).Team,
                            (unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_23(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
            }
        };
    }
}
impl Default for TEventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TEventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type AttachType = u8;
pub const AttachType_ATTACH_NONE: AttachType = 0;
pub const AttachType_ATTACH_CELL: AttachType = 1;
pub const AttachType_ATTACH_OBJECT: AttachType = 2;
pub const AttachType_ATTACH_MAP: AttachType = 4;
pub const AttachType_ATTACH_HOUSE: AttachType = 8;
pub const AttachType_ATTACH_GENERAL: AttachType = 16;
pub const AttachType_ATTACH_TEAM: AttachType = 32;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventChoiceClass {
    pub Event: TEventType,
}
impl EventChoiceClass {
pub unsafe fn construct(this: *mut Self, mut event: TEventType) {
        (&raw mut (*this).Event).write(event);
    }
pub unsafe fn to_TEventType(this: *const Self) -> TEventType {
        return ((*this).Event);
    }
pub unsafe fn Description(this: *const Self) -> *const c_char {
        return (unsafe { Name_From_Event_15((*this).Event) });
    }
pub unsafe fn Draw_It(
        this: *const Self,
        mut _a0: i32,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut selected: bool,
        mut flags: i32,
    ) {
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if (((flags) & (15)) == (6)) || (((flags) & (15)) == (9)) {
            if selected {
                flags = ((flags) | (8192));
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = (((x) + (width)) - (1));
                    let _y2: i32 = (((y) + (height)) - (1));
                    GraphicBufferClass::Fill_Rect(
                        &raw mut (*(*LogicPage_4_get_mut())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*scheme).Shadow,
                    )
                });
            } else {
                if !(((flags) & (16384)) != 0) {
                    flags = ((flags) | (4096));
                }
            }
            (unsafe {
                Conquer_Clip_Text_Print_9(
                    (unsafe { EventChoiceClass::Description(this) }),
                    x,
                    y,
                    scheme,
                    0,
                    flags,
                    width,
                    (*_tabs_21_get_mut()).as_mut_ptr(),
                )
            });
        } else {
            (unsafe {
                Conquer_Clip_Text_Print_9(
                    (unsafe { EventChoiceClass::Description(this) }),
                    x,
                    y,
                    (if selected {
                        (&mut (*ColorRemaps_3_get_mut())
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*ColorRemaps_3_get_mut())
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    }),
                    0,
                    flags,
                    width,
                    (*_tabs_21_get_mut()).as_mut_ptr(),
                )
            });
        }
    }
}
impl Default for EventChoiceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_NONE);
                __v
            }
        }
    }
}
pub unsafe fn operator_inc_17(n: *mut TEventType) -> *mut TEventType {
    (*n) = ((((*n) as i32) + (1)) as TEventType);
    return n;
}
pub unsafe fn operator_post_inc_18(n: *mut TEventType, mut _a1: i32) -> TEventType {
    let mut old: TEventType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TEventType);
    return old;
}
pub unsafe fn operator_bitor_19(mut a: AttachType, mut b: AttachType) -> AttachType {
    return (((a as i32) | (b as i32)) as AttachType);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EventText_20_SyncCell<T>(T);
impl<T> std::ops::Deref for EventText_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EventText_20_SyncCell<T> {}
unsafe impl<T> Send for EventText_20_SyncCell<T> {}

unsafe fn __static_init_EventText_20() -> EventText_20_SyncCell<[*const c_char; 33]> {
    EventText_20_SyncCell(unsafe { 
        [
            c"-No Event-".as_ptr(),
            c"Entered by...".as_ptr(),
            c"Spied by...".as_ptr(),
            c"Thieved by...".as_ptr(),
            c"Discovered by player".as_ptr(),
            c"House Discovered...".as_ptr(),
            c"Attacked by anybody".as_ptr(),
            c"Destroyed by anybody".as_ptr(),
            c"Any Event".as_ptr(),
            c"Destroyed, Units, All...".as_ptr(),
            c"Destroyed, Buildings, All...".as_ptr(),
            c"Destroyed, All...".as_ptr(),
            c"Credits exceed (x100)...".as_ptr(),
            c"Elapsed Time (1/10th min)...".as_ptr(),
            c"Mission Timer Expired".as_ptr(),
            c"Destroyed, Buildings, #...".as_ptr(),
            c"Destroyed, Units, #...".as_ptr(),
            c"No Factories left".as_ptr(),
            c"Civilians Evacuated".as_ptr(),
            c"Build Building Type...".as_ptr(),
            c"Build Unit Type...".as_ptr(),
            c"Build Infantry Type...".as_ptr(),
            c"Build Aircraft Type...".as_ptr(),
            c"Leaves map (team)...".as_ptr(),
            c"Zone Entry by...".as_ptr(),
            c"Crosses Horizontal Line...".as_ptr(),
            c"Crosses Vertical Line...".as_ptr(),
            c"Global is set...".as_ptr(),
            c"Global is clear...".as_ptr(),
            c"Destroyed, Fakes, All...".as_ptr(),
            c"Low Power...".as_ptr(),
            c"All bridges destroyed".as_ptr(),
            c"Building exists...".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static EventText_20: std::sync::OnceLock<EventText_20_SyncCell<[*const c_char; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EventText_20_get() -> &'static [*const c_char; 33] {
    &EventText_20.get_or_init(|| unsafe { __static_init_EventText_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EventText_20_get_mut() -> &'static mut [*const c_char; 33] {
    let cell = EventText_20.get_or_init(|| unsafe { __static_init_EventText_20() });
    &mut (*(cell as *const EventText_20_SyncCell<[*const c_char; 33]> as *mut EventText_20_SyncCell<[*const c_char; 33]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EventChoices_16_SyncCell<T>(T);
impl<T> std::ops::Deref for EventChoices_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EventChoices_16_SyncCell<T> {}
unsafe impl<T> Send for EventChoices_16_SyncCell<T> {}

unsafe fn __static_init_EventChoices_16() -> EventChoices_16_SyncCell<[EventChoiceClass; 33]> {
    EventChoices_16_SyncCell(unsafe { 
        [
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_NONE);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_PLAYER_ENTERED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_SPIED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_THIEVED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_DISCOVERED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_HOUSE_DISCOVERED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_ATTACKED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_ANY);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_UNITS_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_BUILDINGS_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_ALL_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_CREDITS);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_TIME);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_MISSION_TIMER_EXPIRED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_NBUILDINGS_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_NUNITS_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_NOFACTORIES);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_EVAC_CIVILIAN);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_BUILD);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_BUILD_UNIT);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_BUILD_INFANTRY);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_BUILD_AIRCRAFT);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_LEAVES_MAP);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_ENTERS_ZONE);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_CROSS_HORIZONTAL);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_CROSS_VERTICAL);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_GLOBAL_SET);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_GLOBAL_CLEAR);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_FAKES_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_LOW_POWER);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_ALL_BRIDGES_DESTROYED);
                __v
            },
            {
                let mut __v: EventChoiceClass = std::mem::zeroed();
                EventChoiceClass::construct(&raw mut __v, TEventType_TEVENT_BUILDING_EXISTS);
                __v
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static EventChoices_16: std::sync::OnceLock<EventChoices_16_SyncCell<[EventChoiceClass; 33]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EventChoices_16_get() -> &'static [EventChoiceClass; 33] {
    &EventChoices_16.get_or_init(|| unsafe { __static_init_EventChoices_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EventChoices_16_get_mut() -> &'static mut [EventChoiceClass; 33] {
    let cell = EventChoices_16.get_or_init(|| unsafe { __static_init_EventChoices_16() });
    &mut (*(cell as *const EventChoices_16_SyncCell<[EventChoiceClass; 33]> as *mut EventChoices_16_SyncCell<[EventChoiceClass; 33]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tabs_21_SyncCell<T>(T);
impl<T> std::ops::Deref for _tabs_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tabs_21_SyncCell<T> {}
unsafe impl<T> Send for _tabs_21_SyncCell<T> {}

unsafe fn __static_init__tabs_21() -> _tabs_21_SyncCell<[i32; 2]> {
    _tabs_21_SyncCell(unsafe {  [13, 40] 
    })
}

/// The static, initialised exactly once.
pub static _tabs_21: std::sync::OnceLock<_tabs_21_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tabs_21_get() -> &'static [i32; 2] {
    &_tabs_21.get_or_init(|| unsafe { __static_init__tabs_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tabs_21_get_mut() -> &'static mut [i32; 2] {
    let cell = _tabs_21.get_or_init(|| unsafe { __static_init__tabs_21() });
    &mut (*(cell as *const _tabs_21_SyncCell<[i32; 2]> as *mut _tabs_21_SyncCell<[i32; 2]>)).0
}

pub unsafe fn Event_Needs_25(mut event: TEventType) -> NeedType {
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_THIEVED as i32)
                || __v == (TEventType_TEVENT_PLAYER_ENTERED as i32)
                || __v == (TEventType_TEVENT_CROSS_HORIZONTAL as i32)
                || __v == (TEventType_TEVENT_CROSS_VERTICAL as i32)
                || __v == (TEventType_TEVENT_ENTERS_ZONE as i32)
                || __v == (TEventType_TEVENT_HOUSE_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_BUILDINGS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_UNITS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_ALL_DESTROYED as i32)
                || __v == (TEventType_TEVENT_LOW_POWER as i32) =>
            {
                return (NeedType_NEED_HOUSE);
            }
            __v if __v == (TEventType_TEVENT_NUNITS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_NBUILDINGS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_CREDITS as i32)
                || __v == (TEventType_TEVENT_TIME as i32)
                || __v == (TEventType_TEVENT_GLOBAL_SET as i32)
                || __v == (TEventType_TEVENT_GLOBAL_CLEAR as i32) =>
            {
                return (NeedType_NEED_NUMBER);
            }
            __v if __v == (TEventType_TEVENT_BUILDING_EXISTS as i32)
                || __v == (TEventType_TEVENT_BUILD as i32) =>
            {
                return (NeedType_NEED_STRUCTURE);
            }
            __v if __v == (TEventType_TEVENT_BUILD_UNIT as i32) => {
                return (NeedType_NEED_UNIT);
            }
            __v if __v == (TEventType_TEVENT_BUILD_INFANTRY as i32) => {
                return (NeedType_NEED_INFANTRY);
            }
            __v if __v == (TEventType_TEVENT_BUILD_AIRCRAFT as i32) => {
                return (NeedType_NEED_AIRCRAFT);
            }
            __v if __v == (TEventType_TEVENT_LEAVES_MAP as i32) => {
                return (NeedType_NEED_TEAM);
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (NeedType_NEED_NONE);
}
pub unsafe fn Event_From_Name_26(mut name: *const c_char) -> TEventType {
    if !(name).is_null() {
        {
            let mut i: TEventType = TEventType_TEVENT_NONE;
            'loop_: while ((i as i32) < (TEventType_TEVENT_COUNT as i32)) {
                'for_body: {
                    if !((unsafe {
                        stricmp_13(
                            name,
                            (*EventText_20_get_mut())
                                [(i) as usize],
                        )
                    }) != 0)
                    {
                        return (i);
                    }
                }
                (unsafe {
                    let _n: *mut TEventType = &mut i;
                    operator_post_inc_18(_n, 0)
                });
            }
        }
    }
    return (TEventType_TEVENT_NONE);
}
pub unsafe fn Name_From_Event_15(mut event: TEventType) -> *const c_char {
    return ((*EventText_20_get_mut())[(event) as usize]);
}
pub unsafe fn Attaches_To_27(mut event: TEventType) -> AttachType {
    let mut attach: AttachType = AttachType_ATTACH_NONE;
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_CROSS_HORIZONTAL as i32)
                || __v == (TEventType_TEVENT_CROSS_VERTICAL as i32)
                || __v == (TEventType_TEVENT_ENTERS_ZONE as i32)
                || __v == (TEventType_TEVENT_PLAYER_ENTERED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_NONE as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_19(_a, AttachType_ATTACH_CELL)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_SPIED as i32)
                || __v == (TEventType_TEVENT_PLAYER_ENTERED as i32)
                || __v == (TEventType_TEVENT_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_DESTROYED as i32)
                || __v == (TEventType_TEVENT_ATTACKED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_NONE as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_19(_a, AttachType_ATTACH_OBJECT)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_ENTERS_ZONE as i32)
                || __v == (TEventType_TEVENT_ANY as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_19(_a, AttachType_ATTACH_MAP)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_LOW_POWER as i32)
                || __v == (TEventType_TEVENT_EVAC_CIVILIAN as i32)
                || __v == (TEventType_TEVENT_BUILDING_EXISTS as i32)
                || __v == (TEventType_TEVENT_BUILD as i32)
                || __v == (TEventType_TEVENT_BUILD_UNIT as i32)
                || __v == (TEventType_TEVENT_BUILD_INFANTRY as i32)
                || __v == (TEventType_TEVENT_BUILD_AIRCRAFT as i32)
                || __v == (TEventType_TEVENT_NOFACTORIES as i32)
                || __v == (TEventType_TEVENT_BUILDINGS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_NBUILDINGS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_UNITS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_NUNITS_DESTROYED as i32)
                || __v == (TEventType_TEVENT_ALL_DESTROYED as i32)
                || __v == (TEventType_TEVENT_HOUSE_DISCOVERED as i32)
                || __v == (TEventType_TEVENT_CREDITS as i32)
                || __v == (TEventType_TEVENT_THIEVED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_FAKES_DESTROYED as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_19(_a, AttachType_ATTACH_HOUSE)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'switch: {
        match { (event as i32) } {
            __v if __v == (TEventType_TEVENT_TIME as i32)
                || __v == (TEventType_TEVENT_GLOBAL_SET as i32)
                || __v == (TEventType_TEVENT_GLOBAL_CLEAR as i32)
                || __v == (TEventType_TEVENT_MISSION_TIMER_EXPIRED as i32)
                || __v == (TEventType_TEVENT_ANY as i32)
                || __v == (TEventType_TEVENT_ALL_BRIDGES_DESTROYED as i32)
                || __v == (TEventType_TEVENT_LEAVES_MAP as i32) =>
            {
                attach = (unsafe {
                    let _a: AttachType = attach;
                    operator_bitor_19(_a, AttachType_ATTACH_GENERAL)
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (attach);
}
pub unsafe fn __cpp2rust_init_globals() {
    *record_6_get();
    *HouseTable_7_get();
    *SchemeInstance_8_get();
    *TeamTypes_0_get();
    *Teams_1_get();
    *Scen_2_get();
    *ColorRemaps_3_get();
    *LogicPage_4_get();
    *NewINIFormat_5_get();
    *EventText_20_get();
    *EventChoices_16_get();
}

/// `strtok` with the C library's saved-cursor semantics.
static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();

/// # Safety
/// `s` must be writable NUL-terminated on the first call; `delim` NUL-terminated.
pub unsafe fn strtok_23(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    unsafe {
        let mut cursor = if s.is_null() { CNC_STRTOK_SAVE } else { s };
        if cursor.is_null() || delim.is_null() {
            return std::ptr::null_mut();
        }
        let delimiters = std::ffi::CStr::from_ptr(delim).to_bytes();
        let is_delim = |c: u8| delimiters.contains(&c);
        while *cursor != 0 && is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
            return std::ptr::null_mut();
        }
        let token = cursor;
        while *cursor != 0 && !is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
        } else {
            *cursor = 0;
            CNC_STRTOK_SAVE = cursor.add(1);
        }
        token
    }
}
