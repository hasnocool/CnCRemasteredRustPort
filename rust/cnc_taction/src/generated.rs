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
pub const StructType_STRUCT_KENNEL: StructType = 23;
pub const StructType_STRUCT_REPAIR: StructType = 24;
pub const StructType_STRUCT_BIO_LAB: StructType = 25;
pub const StructType_STRUCT_MISSION: StructType = 26;
pub const StructType_STRUCT_SHIP_YARD: StructType = 27;
pub const StructType_STRUCT_SUB_PEN: StructType = 28;
pub const StructType_STRUCT_MSLO: StructType = 29;
pub const StructType_STRUCT_COUNT: StructType = 30;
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
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_TEN: GameType = 5;
pub const GameType_GAME_MPATH: GameType = 6;
pub const GameType_GAME_SKIRMISH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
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
pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut value: i32,
    ) -> *mut CDTimerClass_FrameTimerClass_ {
        (*this).Value_ = value;
        (*this).Active_ = ((value) != (0));
        return &mut (*this);
    }
pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (*this).Active_;
    }
pub unsafe fn Start(this: *mut Self) {
        (*this).Active_ = true;
    }
pub unsafe fn Stop(this: *mut Self) {
        (*this).Active_ = false;
    }
pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).Value_;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_BuildingClass_ptr_ {
    pub Items: [*mut BuildingClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BuildingClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_UnitClass_ptr_ {
    pub Items: [*mut UnitClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_UnitClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_InfantryClass_ptr_ {
    pub Items: [*mut InfantryClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_InfantryClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_AircraftClass_ptr_ {
    pub Items: [*mut AircraftClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_AircraftClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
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
pub struct TriggerTypeClass {
    pub Name: [c_char; 32],
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();
                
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
pub struct TriggerTypeListClass {
    pub Items: [*mut TriggerTypeClass; 16],
    pub Count_: i32,
}
impl TriggerTypeListClass {
    pub unsafe fn Logical_ID(this: *const Self, mut ptr: *mut TriggerTypeClass) -> i32 {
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
    pub unsafe fn Raw_Ptr(this: *const Self, mut id: i32) -> *mut TriggerTypeClass {
        if ((id) < (0)) || ((id) >= ((*this).Count_)) {
            return std::ptr::null_mut();
        }
        return (*this).Items[(id) as usize];
    }
}
impl Default for TriggerTypeListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCPtr_TeamTypeClass_ {
    pub Ptr_: *mut TeamTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TriggerTypeClass_ {
    pub Ptr_: *mut TriggerTypeClass,
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl CCPtr_TeamTypeClass_ {
pub unsafe fn Set_Raw(this: *mut Self, mut id: i32) {
        (*this).Ptr_ = (unsafe {
            TeamTypeListClass::Raw_Ptr(
                &raw const (*TeamTypes_0_get_mut()),
                id,
            )
        });
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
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
pub unsafe fn operator_arrow(this: *const Self) -> *mut TeamTypeClass {
        return (*this).Ptr_;
    }
pub unsafe fn operator_deref(this: *const Self) -> *mut TeamTypeClass {
        return &mut (*(*this).Ptr_);
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr_).is_null());
    }
pub unsafe fn operator_eq_12(this: *const Self, mut other: *mut TeamTypeClass) -> bool {
        return (((*this).Ptr_) == (other));
    }
}
impl CCPtr_TriggerTypeClass_ {
pub unsafe fn Set_Raw(this: *mut Self, mut id: i32) {
        (*this).Ptr_ = (unsafe {
            TriggerTypeListClass::Raw_Ptr(
                &raw const (*TriggerTypes_1_get_mut()),
                id,
            )
        });
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Ptr_).write(std::ptr::null_mut());
    }
pub unsafe fn operator_assign_4(
        this: *mut Self,
        mut ptr: *mut TriggerTypeClass,
    ) -> *mut CCPtr_TriggerTypeClass_ {
        (*this).Ptr_ = ptr;
        return &mut (*this);
    }
pub unsafe fn to_pmutTriggerTypeClass(this: *const Self) -> *mut TriggerTypeClass {
        return (*this).Ptr_;
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return !(((*this).Ptr_).is_null());
    }
pub unsafe fn operator_eq_12(this: *const Self, mut other: *mut TriggerTypeClass) -> bool {
        return (((*this).Ptr_) == (other));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SuperWeaponClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub PreferredTarget: i32,
    pub IsBaseBuilding: bool,
    pub IsHuman: bool,
    pub IsVisionary: bool,
    pub State: i32,
    pub IsAlerted: bool,
    pub SuperWeapon: [SuperWeaponClass; 8],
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
pub struct TriggerClass {
    pub Class: CCPtr_TriggerTypeClass_,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Strength: i32,
    pub Trigger: *mut TriggerClass,
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub Strength: i32,
    pub Trigger: *mut TriggerClass,
    pub Type: StructType,
}
impl BuildingClass {
pub unsafe fn operator_eq(this: *const Self, mut type_: StructType) -> bool {
        return (((*this).Type as i32) == (type_ as i32));
    }
pub unsafe fn Assign_Mission(this: *mut Self, mut mission: i32) {
        (*record_15_get_mut())
            .AssignMissionCalls
            .postfix_inc();
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub Strength: i32,
    pub Trigger: *mut TriggerClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub Strength: i32,
    pub Trigger: *mut TriggerClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub Strength: i32,
    pub Trigger: *mut TriggerClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Zones: [i32; 2],
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarColumnStub {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
    pub Column: [SidebarColumnStub; 2],
}
impl MapClass {
pub unsafe fn operator_index_2(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*this).Cells[(cell) as usize];
    }
pub unsafe fn operator_index_3(this: *const Self, mut cell: i32) -> *const CellClass {
        return &(*this).Cells[(cell) as usize];
    }
pub unsafe fn Encroach_Shadow(this: *mut Self, mut house: *mut HouseClass) {
        (*record_15_get_mut())
            .EncroachCalls
            .postfix_inc();
    }
pub unsafe fn Sight_From(
        this: *mut Self,
        mut cell: i16,
        mut radius: i32,
        mut house: *mut HouseClass,
        mut show: bool,
    ) {
        (*record_15_get_mut())
            .SightCalls
            .postfix_inc();
        (*record_15_get_mut()).LastSightRadius = radius;
    }
pub unsafe fn Map_Cell(this: *mut Self, mut cell: i16, mut house: *mut HouseClass) {
        (*record_15_get_mut())
            .MapCellCalls
            .postfix_inc();
    }
pub unsafe fn Redraw_Tab(this: *mut Self) {
        (*record_15_get_mut())
            .RedrawTabCalls
            .postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*record_15_get_mut())
            .MapFlagRedrawCalls
            .postfix_inc();
    }
pub unsafe fn Destroy_Bridge_At(this: *mut Self, mut cell: i16) {
        (*record_15_get_mut())
            .DestroyBridgeCalls
            .postfix_inc();
        (*record_15_get_mut()).LastBridgeCell = (cell as i32);
    }
pub unsafe fn Add(this: *mut Self, mut rtti: i32, mut id: i32) {
        (*record_15_get_mut())
            .MapAddCalls
            .postfix_inc();
    }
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
pub struct ScenarioClass {
    pub Waypoint: [i16; 100],
    pub MissionTimer: CDTimerClass_FrameTimerClass_,
    pub GlobalFlags: [bool; 30],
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
pub struct RuleClass {
    pub MessageDelay: i32,
    pub GapShroudRadius: i32,
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessageListClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Messages: MessageListClass,
    pub Type: GameType,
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
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {
    pub Type: i32,
    pub Coord: i64,
}
impl AnimClass {
    pub unsafe fn construct(this: *mut Self, mut type_: i32, mut coord: i64) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
        (*record_15_get_mut())
            .AnimCalls
            .postfix_inc();
        (*record_15_get_mut()).LastAnimType = type_;
        (*record_15_get_mut()).LastAnimCoord = (coord as i64);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub IsActive: bool,
    pub Strength: i32,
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
pub struct GraphicBufferPage {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TactionStubRecord {
    pub CreateTeamCalls: i32,
    pub DestroyTeamCalls: i32,
    pub BeginProductionCalls: i32,
    pub DoAllHuntCalls: i32,
    pub FlagWinCalls: i32,
    pub FlagLoseCalls: i32,
    pub SetGlobalCalls: i32,
    pub LastGlobalIndex: i32,
    pub LastGlobalValue: i32,
    pub EncroachCalls: i32,
    pub SightCalls: i32,
    pub LastSightRadius: i32,
    pub MapCellCalls: i32,
    pub RedrawTabCalls: i32,
    pub MapFlagRedrawCalls: i32,
    pub DestroyBridgeCalls: i32,
    pub LastBridgeCell: i32,
    pub MapAddCalls: i32,
    pub ColumnRedrawCalls: i32,
    pub MissionStartCalls: i32,
    pub MissionStopCalls: i32,
    pub PlayMovieCalls: i32,
    pub LastMovie: i32,
    pub SoundCalls: i32,
    pub LastSound: i32,
    pub QueueSongCalls: i32,
    pub LastSong: i32,
    pub SpeakCalls: i32,
    pub LastSpeech: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub SeenClearCalls: i32,
    pub PaletteSetCalls: i32,
    pub AddMessageCalls: i32,
    pub LastMessageId: i32,
    pub LastMessageColor: i32,
    pub LastMessageDelay: i32,
    pub SidebarGlyphxCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub AssignMissionCalls: i32,
    pub AnimCalls: i32,
    pub LastAnimType: i32,
    pub LastAnimCoord: i64,
    pub SpringCalls: i32,
    pub DetachAllCalls: i32,
    pub DoReinforcementsCalls: i32,
    pub DoReinforcementsResult: i32,
    pub SuperEnableCalls: i32,
    pub SuperEnableOneTime: i32,
    pub FillRectCalls: i32,
    pub LastFillColor: i32,
    pub ClipTextCalls: i32,
    pub LastClipText: [c_char; 64],
    pub SchemeShadow: i32,
    pub IsTargetTeamResult: i32,
    pub IsTargetTriggerResult: i32,
}
impl Default for TactionStubRecord {
    fn default() -> Self {
        unsafe {
            TactionStubRecord {
                CreateTeamCalls: 0_i32,
                DestroyTeamCalls: 0_i32,
                BeginProductionCalls: 0_i32,
                DoAllHuntCalls: 0_i32,
                FlagWinCalls: 0_i32,
                FlagLoseCalls: 0_i32,
                SetGlobalCalls: 0_i32,
                LastGlobalIndex: 0_i32,
                LastGlobalValue: 0_i32,
                EncroachCalls: 0_i32,
                SightCalls: 0_i32,
                LastSightRadius: 0_i32,
                MapCellCalls: 0_i32,
                RedrawTabCalls: 0_i32,
                MapFlagRedrawCalls: 0_i32,
                DestroyBridgeCalls: 0_i32,
                LastBridgeCell: 0_i32,
                MapAddCalls: 0_i32,
                ColumnRedrawCalls: 0_i32,
                MissionStartCalls: 0_i32,
                MissionStopCalls: 0_i32,
                PlayMovieCalls: 0_i32,
                LastMovie: 0_i32,
                SoundCalls: 0_i32,
                LastSound: 0_i32,
                QueueSongCalls: 0_i32,
                LastSong: 0_i32,
                SpeakCalls: 0_i32,
                LastSpeech: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                SeenClearCalls: 0_i32,
                PaletteSetCalls: 0_i32,
                AddMessageCalls: 0_i32,
                LastMessageId: 0_i32,
                LastMessageColor: 0_i32,
                LastMessageDelay: 0_i32,
                SidebarGlyphxCalls: 0_i32,
                TakeDamageCalls: 0_i32,
                LastDamage: 0_i32,
                AssignMissionCalls: 0_i32,
                AnimCalls: 0_i32,
                LastAnimType: 0_i32,
                LastAnimCoord: 0_i64,
                SpringCalls: 0_i32,
                DetachAllCalls: 0_i32,
                DoReinforcementsCalls: 0_i32,
                DoReinforcementsResult: 0_i32,
                SuperEnableCalls: 0_i32,
                SuperEnableOneTime: 0_i32,
                FillRectCalls: 0_i32,
                LastFillColor: 0_i32,
                ClipTextCalls: 0_i32,
                LastClipText: [(0 as c_char); 64],
                SchemeShadow: 0_i32,
                IsTargetTeamResult: 0_i32,
                IsTargetTriggerResult: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_15_SyncCell<T>(T);
impl<T> std::ops::Deref for record_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_15_SyncCell<T> {}
unsafe impl<T> Send for record_15_SyncCell<T> {}

unsafe fn __static_init_record_15() -> record_15_SyncCell<TactionStubRecord> {
    record_15_SyncCell(unsafe {  <TactionStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_15: std::sync::OnceLock<record_15_SyncCell<TactionStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_15_get() -> &'static TactionStubRecord {
    &record_15.get_or_init(|| unsafe { __static_init_record_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_15_get_mut() -> &'static mut TactionStubRecord {
    let cell = record_15.get_or_init(|| unsafe { __static_init_record_15() });
    &mut (*(cell as *const record_15_SyncCell<TactionStubRecord> as *mut record_15_SyncCell<TactionStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_21_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_21_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_21_SyncCell<T> {}

unsafe fn __static_init_HouseTable_21() -> HouseTable_21_SyncCell<[HouseClass; 32]> {
    HouseTable_21_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_21: std::sync::OnceLock<HouseTable_21_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_21_get() -> &'static [HouseClass; 32] {
    &HouseTable_21.get_or_init(|| unsafe { __static_init_HouseTable_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_21_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_21.get_or_init(|| unsafe { __static_init_HouseTable_21() });
    &mut (*(cell as *const HouseTable_21_SyncCell<[HouseClass; 32]> as *mut HouseTable_21_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_22_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_22_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_22_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_22() -> HouseTypeTable_22_SyncCell<[HouseTypeClass; 32]> {
    HouseTypeTable_22_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_22: std::sync::OnceLock<HouseTypeTable_22_SyncCell<[HouseTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_22_get() -> &'static [HouseTypeClass; 32] {
    &HouseTypeTable_22.get_or_init(|| unsafe { __static_init_HouseTypeTable_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_22_get_mut() -> &'static mut [HouseTypeClass; 32] {
    let cell = HouseTypeTable_22.get_or_init(|| unsafe { __static_init_HouseTypeTable_22() });
    &mut (*(cell as *const HouseTypeTable_22_SyncCell<[HouseTypeClass; 32]> as *mut HouseTypeTable_22_SyncCell<[HouseTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_23_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_23_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_23_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_23() -> SchemeInstance_23_SyncCell<RemapControlType> {
    SchemeInstance_23_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_23: std::sync::OnceLock<SchemeInstance_23_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_23_get() -> &'static RemapControlType {
    &SchemeInstance_23.get_or_init(|| unsafe { __static_init_SchemeInstance_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_23_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_23.get_or_init(|| unsafe { __static_init_SchemeInstance_23() });
    &mut (*(cell as *const SchemeInstance_23_SyncCell<RemapControlType> as *mut SchemeInstance_23_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTable_24_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTable_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTable_24_SyncCell<T> {}
unsafe impl<T> Send for TriggerTable_24_SyncCell<T> {}

unsafe fn __static_init_TriggerTable_24() -> TriggerTable_24_SyncCell<[TriggerClass; 64]> {
    TriggerTable_24_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTable_24: std::sync::OnceLock<TriggerTable_24_SyncCell<[TriggerClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_24_get() -> &'static [TriggerClass; 64] {
    &TriggerTable_24.get_or_init(|| unsafe { __static_init_TriggerTable_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_24_get_mut() -> &'static mut [TriggerClass; 64] {
    let cell = TriggerTable_24.get_or_init(|| unsafe { __static_init_TriggerTable_24() });
    &mut (*(cell as *const TriggerTable_24_SyncCell<[TriggerClass; 64]> as *mut TriggerTable_24_SyncCell<[TriggerClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_25_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_25_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_25_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_25() -> LogicPageInstance_25_SyncCell<GraphicBufferPage> {
    LogicPageInstance_25_SyncCell(unsafe {  <GraphicBufferPage>::default() 
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_25: std::sync::OnceLock<LogicPageInstance_25_SyncCell<GraphicBufferPage>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_25_get() -> &'static GraphicBufferPage {
    &LogicPageInstance_25.get_or_init(|| unsafe { __static_init_LogicPageInstance_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_25_get_mut() -> &'static mut GraphicBufferPage {
    let cell = LogicPageInstance_25.get_or_init(|| unsafe { __static_init_LogicPageInstance_25() });
    &mut (*(cell as *const LogicPageInstance_25_SyncCell<GraphicBufferPage> as *mut LogicPageInstance_25_SyncCell<GraphicBufferPage>)).0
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
struct TriggerTypes_1_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTypes_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTypes_1_SyncCell<T> {}
unsafe impl<T> Send for TriggerTypes_1_SyncCell<T> {}

unsafe fn __static_init_TriggerTypes_1() -> TriggerTypes_1_SyncCell<TriggerTypeListClass> {
    TriggerTypes_1_SyncCell(unsafe { 
        {
            let mut __v: TriggerTypeListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTypes_1: std::sync::OnceLock<TriggerTypes_1_SyncCell<TriggerTypeListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_1_get() -> &'static TriggerTypeListClass {
    &TriggerTypes_1.get_or_init(|| unsafe { __static_init_TriggerTypes_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_1_get_mut() -> &'static mut TriggerTypeListClass {
    let cell = TriggerTypes_1.get_or_init(|| unsafe { __static_init_TriggerTypes_1() });
    &mut (*(cell as *const TriggerTypes_1_SyncCell<TriggerTypeListClass> as *mut TriggerTypes_1_SyncCell<TriggerTypeListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_3_SyncCell<T> {}
unsafe impl<T> Send for Triggers_3_SyncCell<T> {}

unsafe fn __static_init_Triggers_3() -> Triggers_3_SyncCell<DynamicVectorClass_TriggerClass_ptr_> {
    Triggers_3_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Triggers_3: std::sync::OnceLock<Triggers_3_SyncCell<DynamicVectorClass_TriggerClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_3_get() -> &'static DynamicVectorClass_TriggerClass_ptr_ {
    &Triggers_3.get_or_init(|| unsafe { __static_init_Triggers_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_3_get_mut() -> &'static mut DynamicVectorClass_TriggerClass_ptr_ {
    let cell = Triggers_3.get_or_init(|| unsafe { __static_init_Triggers_3() });
    &mut (*(cell as *const Triggers_3_SyncCell<DynamicVectorClass_TriggerClass_ptr_> as *mut Triggers_3_SyncCell<DynamicVectorClass_TriggerClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_4_SyncCell<T> {}
unsafe impl<T> Send for Buildings_4_SyncCell<T> {}

unsafe fn __static_init_Buildings_4() -> Buildings_4_SyncCell<DynamicVectorClass_BuildingClass_ptr_> {
    Buildings_4_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_BuildingClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_4: std::sync::OnceLock<Buildings_4_SyncCell<DynamicVectorClass_BuildingClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_4_get() -> &'static DynamicVectorClass_BuildingClass_ptr_ {
    &Buildings_4.get_or_init(|| unsafe { __static_init_Buildings_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_4_get_mut() -> &'static mut DynamicVectorClass_BuildingClass_ptr_ {
    let cell = Buildings_4.get_or_init(|| unsafe { __static_init_Buildings_4() });
    &mut (*(cell as *const Buildings_4_SyncCell<DynamicVectorClass_BuildingClass_ptr_> as *mut Buildings_4_SyncCell<DynamicVectorClass_BuildingClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_5_SyncCell<T> {}
unsafe impl<T> Send for Units_5_SyncCell<T> {}

unsafe fn __static_init_Units_5() -> Units_5_SyncCell<DynamicVectorClass_UnitClass_ptr_> {
    Units_5_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_UnitClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_5: std::sync::OnceLock<Units_5_SyncCell<DynamicVectorClass_UnitClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_5_get() -> &'static DynamicVectorClass_UnitClass_ptr_ {
    &Units_5.get_or_init(|| unsafe { __static_init_Units_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_5_get_mut() -> &'static mut DynamicVectorClass_UnitClass_ptr_ {
    let cell = Units_5.get_or_init(|| unsafe { __static_init_Units_5() });
    &mut (*(cell as *const Units_5_SyncCell<DynamicVectorClass_UnitClass_ptr_> as *mut Units_5_SyncCell<DynamicVectorClass_UnitClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_6_SyncCell<T> {}
unsafe impl<T> Send for Infantry_6_SyncCell<T> {}

unsafe fn __static_init_Infantry_6() -> Infantry_6_SyncCell<DynamicVectorClass_InfantryClass_ptr_> {
    Infantry_6_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_InfantryClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_6: std::sync::OnceLock<Infantry_6_SyncCell<DynamicVectorClass_InfantryClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_6_get() -> &'static DynamicVectorClass_InfantryClass_ptr_ {
    &Infantry_6.get_or_init(|| unsafe { __static_init_Infantry_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_6_get_mut() -> &'static mut DynamicVectorClass_InfantryClass_ptr_ {
    let cell = Infantry_6.get_or_init(|| unsafe { __static_init_Infantry_6() });
    &mut (*(cell as *const Infantry_6_SyncCell<DynamicVectorClass_InfantryClass_ptr_> as *mut Infantry_6_SyncCell<DynamicVectorClass_InfantryClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_7_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_7_SyncCell<T> {}

unsafe fn __static_init_Aircraft_7() -> Aircraft_7_SyncCell<DynamicVectorClass_AircraftClass_ptr_> {
    Aircraft_7_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_AircraftClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_7: std::sync::OnceLock<Aircraft_7_SyncCell<DynamicVectorClass_AircraftClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_7_get() -> &'static DynamicVectorClass_AircraftClass_ptr_ {
    &Aircraft_7.get_or_init(|| unsafe { __static_init_Aircraft_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_7_get_mut() -> &'static mut DynamicVectorClass_AircraftClass_ptr_ {
    let cell = Aircraft_7.get_or_init(|| unsafe { __static_init_Aircraft_7() });
    &mut (*(cell as *const Aircraft_7_SyncCell<DynamicVectorClass_AircraftClass_ptr_> as *mut Aircraft_7_SyncCell<DynamicVectorClass_AircraftClass_ptr_>)).0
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
struct Scen_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_9_SyncCell<T> {}
unsafe impl<T> Send for Scen_9_SyncCell<T> {}

unsafe fn __static_init_Scen_9() -> Scen_9_SyncCell<ScenarioClass> {
    Scen_9_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_9: std::sync::OnceLock<Scen_9_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_9_get() -> &'static ScenarioClass {
    &Scen_9.get_or_init(|| unsafe { __static_init_Scen_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_9_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_9.get_or_init(|| unsafe { __static_init_Scen_9() });
    &mut (*(cell as *const Scen_9_SyncCell<ScenarioClass> as *mut Scen_9_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_10_SyncCell<T> {}
unsafe impl<T> Send for Rule_10_SyncCell<T> {}

unsafe fn __static_init_Rule_10() -> Rule_10_SyncCell<RuleClass> {
    Rule_10_SyncCell(unsafe { 
    {
        let mut __v: RuleClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_10: std::sync::OnceLock<Rule_10_SyncCell<RuleClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_10_get() -> &'static RuleClass {
    &Rule_10.get_or_init(|| unsafe { __static_init_Rule_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_10_get_mut() -> &'static mut RuleClass {
    let cell = Rule_10.get_or_init(|| unsafe { __static_init_Rule_10() });
    &mut (*(cell as *const Rule_10_SyncCell<RuleClass> as *mut Rule_10_SyncCell<RuleClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_11_SyncCell<T> {}
unsafe impl<T> Send for Session_11_SyncCell<T> {}

unsafe fn __static_init_Session_11() -> Session_11_SyncCell<SessionClass> {
    Session_11_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_11: std::sync::OnceLock<Session_11_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_11_get() -> &'static SessionClass {
    &Session_11.get_or_init(|| unsafe { __static_init_Session_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_11_get_mut() -> &'static mut SessionClass {
    let cell = Session_11.get_or_init(|| unsafe { __static_init_Session_11() });
    &mut (*(cell as *const Session_11_SyncCell<SessionClass> as *mut Session_11_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_12_SyncCell<T> {}
unsafe impl<T> Send for Theme_12_SyncCell<T> {}

unsafe fn __static_init_Theme_12() -> Theme_12_SyncCell<ThemeClass> {
    Theme_12_SyncCell(unsafe {  <ThemeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Theme_12: std::sync::OnceLock<Theme_12_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_12_get() -> &'static ThemeClass {
    &Theme_12.get_or_init(|| unsafe { __static_init_Theme_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_12_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_12.get_or_init(|| unsafe { __static_init_Theme_12() });
    &mut (*(cell as *const Theme_12_SyncCell<ThemeClass> as *mut Theme_12_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_13_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_13_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_13_SyncCell<T> {}

unsafe fn __static_init_GamePalette_13() -> GamePalette_13_SyncCell<PaletteClass> {
    GamePalette_13_SyncCell(unsafe {  <PaletteClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static GamePalette_13: std::sync::OnceLock<GamePalette_13_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_13_get() -> &'static PaletteClass {
    &GamePalette_13.get_or_init(|| unsafe { __static_init_GamePalette_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_13_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_13.get_or_init(|| unsafe { __static_init_GamePalette_13() });
    &mut (*(cell as *const GamePalette_13_SyncCell<PaletteClass> as *mut GamePalette_13_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_14_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_14_SyncCell<T> {}

unsafe fn __static_init_SeenPage_14() -> SeenPage_14_SyncCell<GraphicBufferClass> {
    SeenPage_14_SyncCell(unsafe {  <GraphicBufferClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenPage_14: std::sync::OnceLock<SeenPage_14_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_14_get() -> &'static GraphicBufferClass {
    &SeenPage_14.get_or_init(|| unsafe { __static_init_SeenPage_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_14_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_14.get_or_init(|| unsafe { __static_init_SeenPage_14() });
    &mut (*(cell as *const SeenPage_14_SyncCell<GraphicBufferClass> as *mut SeenPage_14_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_20_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_20_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_20_SyncCell<T> {}

unsafe fn __static_init_LogicPage_20() -> LogicPage_20_SyncCell<*mut GraphicBufferPage> {
    LogicPage_20_SyncCell(unsafe { 
        (&raw mut (*LogicPageInstance_25_get_mut())
            as *mut GraphicBufferPage)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_20: std::sync::OnceLock<LogicPage_20_SyncCell<*mut GraphicBufferPage>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_20_get() -> &'static *mut GraphicBufferPage {
    &LogicPage_20.get_or_init(|| unsafe { __static_init_LogicPage_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_20_get_mut() -> &'static mut *mut GraphicBufferPage {
    let cell = LogicPage_20.get_or_init(|| unsafe { __static_init_LogicPage_20() });
    &mut (*(cell as *const LogicPage_20_SyncCell<*mut GraphicBufferPage> as *mut LogicPage_20_SyncCell<*mut GraphicBufferPage>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_2_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_2_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_2_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_2() -> PlayerPtr_2_SyncCell<*mut HouseClass> {
    PlayerPtr_2_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_2: std::sync::OnceLock<PlayerPtr_2_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_2_get() -> &'static *mut HouseClass {
    &PlayerPtr_2.get_or_init(|| unsafe { __static_init_PlayerPtr_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_2_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_2.get_or_init(|| unsafe { __static_init_PlayerPtr_2() });
    &mut (*(cell as *const PlayerPtr_2_SyncCell<*mut HouseClass> as *mut PlayerPtr_2_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_16_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_16_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_16_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_16() -> ScenarioInit_16_SyncCell<i32> {
    ScenarioInit_16_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_16: std::sync::OnceLock<ScenarioInit_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_16_get() -> &'static i32 {
    &ScenarioInit_16.get_or_init(|| unsafe { __static_init_ScenarioInit_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_16_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_16.get_or_init(|| unsafe { __static_init_ScenarioInit_16() });
    &mut (*(cell as *const ScenarioInit_16_SyncCell<i32> as *mut ScenarioInit_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewINIFormat_17_SyncCell<T>(T);
impl<T> std::ops::Deref for NewINIFormat_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewINIFormat_17_SyncCell<T> {}
unsafe impl<T> Send for NewINIFormat_17_SyncCell<T> {}

unsafe fn __static_init_NewINIFormat_17() -> NewINIFormat_17_SyncCell<i32> {
    NewINIFormat_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewINIFormat_17: std::sync::OnceLock<NewINIFormat_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_17_get() -> &'static i32 {
    &NewINIFormat_17.get_or_init(|| unsafe { __static_init_NewINIFormat_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_17_get_mut() -> &'static mut i32 {
    let cell = NewINIFormat_17.get_or_init(|| unsafe { __static_init_NewINIFormat_17() });
    &mut (*(cell as *const NewINIFormat_17_SyncCell<i32> as *mut NewINIFormat_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TutorialText_18_SyncCell<T>(T);
impl<T> std::ops::Deref for TutorialText_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TutorialText_18_SyncCell<T> {}
unsafe impl<T> Send for TutorialText_18_SyncCell<T> {}

unsafe fn __static_init_TutorialText_18() -> TutorialText_18_SyncCell<[*mut c_char; 1024]> {
    TutorialText_18_SyncCell(unsafe {  [std::ptr::null_mut(); 1024] 
    })
}

/// The static, initialised exactly once.
pub static TutorialText_18: std::sync::OnceLock<TutorialText_18_SyncCell<[*mut c_char; 1024]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_18_get() -> &'static [*mut c_char; 1024] {
    &TutorialText_18.get_or_init(|| unsafe { __static_init_TutorialText_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TutorialText_18_get_mut() -> &'static mut [*mut c_char; 1024] {
    let cell = TutorialText_18.get_or_init(|| unsafe { __static_init_TutorialText_18() });
    &mut (*(cell as *const TutorialText_18_SyncCell<[*mut c_char; 1024]> as *mut TutorialText_18_SyncCell<[*mut c_char; 1024]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_19_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_19_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_19_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_19() -> ColorRemaps_19_SyncCell<[RemapControlType; 11]> {
    ColorRemaps_19_SyncCell(unsafe { 
        std::array::from_fn::<_, 11, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_19: std::sync::OnceLock<ColorRemaps_19_SyncCell<[RemapControlType; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_19_get() -> &'static [RemapControlType; 11] {
    &ColorRemaps_19.get_or_init(|| unsafe { __static_init_ColorRemaps_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_19_get_mut() -> &'static mut [RemapControlType; 11] {
    let cell = ColorRemaps_19.get_or_init(|| unsafe { __static_init_ColorRemaps_19() });
    &mut (*(cell as *const ColorRemaps_19_SyncCell<[RemapControlType; 11]> as *mut ColorRemaps_19_SyncCell<[RemapControlType; 11]>)).0
}
impl HouseClass {
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_21_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
pub unsafe fn Begin_Production(this: *mut Self) {
        (*record_15_get_mut())
            .BeginProductionCalls
            .postfix_inc();
    }
pub unsafe fn Do_All_To_Hunt(this: *mut Self) {
        (*record_15_get_mut())
            .DoAllHuntCalls
            .postfix_inc();
    }
pub unsafe fn Flag_To_Win(this: *mut Self) {
        (*record_15_get_mut())
            .FlagWinCalls
            .postfix_inc();
    }
pub unsafe fn Flag_To_Lose(this: *mut Self) {
        (*record_15_get_mut())
            .FlagLoseCalls
            .postfix_inc();
    }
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
pub unsafe fn Create_One_Of(this: *mut Self) {
        (*record_15_get_mut())
            .CreateTeamCalls
            .postfix_inc();
    }
pub unsafe fn Destroy_All_Of(this: *mut Self) {
        (*record_15_get_mut())
            .DestroyTeamCalls
            .postfix_inc();
    }
}

impl SuperWeaponClass {
    pub unsafe fn Enable(this: *mut Self, mut one_time: bool, mut forced: bool) {
        (*record_15_get_mut())
            .SuperEnableCalls
            .postfix_inc();
        (*record_15_get_mut()).SuperEnableOneTime =
            if one_time { 1 } else { 0 };
    }
}
impl TriggerClass {
pub unsafe fn As_Target(this: *const Self) -> i64 {
        return ((this as usize) as i64);
    }
pub unsafe fn Spring(
        this: *mut Self,
        mut event: i32,
        mut house: i32,
        mut object: i32,
        mut forced: bool,
    ) {
        (*record_15_get_mut())
            .SpringCalls
            .postfix_inc();
    }
}

pub unsafe fn Find_Or_Make_26(mut ttype: *mut TriggerTypeClass) -> *mut TriggerClass {
    let mut id: i32 = (unsafe {
        TriggerTypeListClass::Logical_ID(
            &raw const (*TriggerTypes_1_get_mut()),
            ttype,
        )
    });
    if ((id) < (0)) {
        id = 0;
    }
    return (&mut (*TriggerTable_24_get_mut())
        [((id) & (63)) as usize] as *mut TriggerClass);
}
pub unsafe fn Detach_This_From_All_27(mut target: i64) {
    (*record_15_get_mut())
        .DetachAllCalls
        .postfix_inc();
}
impl TechnoClass {
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut attacker: i32,
        mut force: bool,
    ) {
        (*record_15_get_mut())
            .TakeDamageCalls
            .postfix_inc();
        (*record_15_get_mut()).LastDamage = damage;
    }
}
impl ObjectClass {
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut attacker: i32,
        mut force: bool,
    ) {
        (*record_15_get_mut())
            .TakeDamageCalls
            .postfix_inc();
        (*record_15_get_mut()).LastDamage = damage;
    }
}

impl SidebarColumnStub {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*record_15_get_mut())
            .ColumnRedrawCalls
            .postfix_inc();
    }
}

impl ScenarioClass {
    pub unsafe fn Set_Global_To(this: *mut Self, mut index: i32, mut value: bool) {
        (*record_15_get_mut())
            .SetGlobalCalls
            .postfix_inc();
        (*record_15_get_mut()).LastGlobalIndex = index;
        (*record_15_get_mut()).LastGlobalValue =
            if value { 1 } else { 0 };
        if ((index) >= (0)) && ((index) < (30)) {
            (*this).GlobalFlags[(index) as usize] = value;
        }
    }
}
impl MessageListClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut source: *mut c_void,
        mut id: i32,
        mut text: *mut c_char,
        mut color: i32,
        mut flags: i32,
        mut delay: i32,
    ) {
        (*record_15_get_mut())
            .AddMessageCalls
            .postfix_inc();
        (*record_15_get_mut()).LastMessageId = id;
        (*record_15_get_mut()).LastMessageColor = color;
        (*record_15_get_mut()).LastMessageDelay = delay;
    }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: i32) {
        (*record_15_get_mut())
            .QueueSongCalls
            .postfix_inc();
        (*record_15_get_mut()).LastSong = theme;
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*record_15_get_mut())
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_15_get_mut())
            .SeenClearCalls
            .postfix_inc();
    }
}
impl GraphicBufferPage {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_15_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_15_get_mut()).LastFillColor = color;
    }
}
pub unsafe fn Cell_Coord_28(mut cell: i16) -> i64 {
    return ((cell as i64) * (256_i64));
}
pub unsafe fn Do_Reinforcements_29(mut team: *mut TeamTypeClass) -> bool {
    (*record_15_get_mut())
        .DoReinforcementsCalls
        .postfix_inc();
    return (((*record_15_get_mut()).DoReinforcementsResult)
        != (0));
}
pub unsafe fn Is_Target_TeamType_30(mut target: i64) -> bool {
    return (((*record_15_get_mut()).IsTargetTeamResult)
        != (0));
}
pub unsafe fn As_TeamType_31(mut target: i64) -> *mut TeamTypeClass {
    let mut idx: i64 = (((target as usize) as i64) % (64_i64));
    if ((idx) < (0_i64)) {
        idx += 64_i64;
    }
    return (unsafe {
        TeamTypeListClass::Raw_Ptr(
            &raw const (*TeamTypes_0_get_mut()),
            (idx as i32),
        )
    });
}
pub unsafe fn Is_Target_TriggerType_32(mut target: i64) -> bool {
    return (((*record_15_get_mut()).IsTargetTriggerResult)
        != (0));
}
pub unsafe fn As_TriggerType_33(mut target: i64) -> *mut TriggerTypeClass {
    let mut idx: i64 = (((target as usize) as i64) % (64_i64));
    if ((idx) < (0_i64)) {
        idx += 64_i64;
    }
    return (unsafe {
        TriggerTypeListClass::Raw_Ptr(
            &raw const (*TriggerTypes_1_get_mut()),
            (idx as i32),
        )
    });
}
pub unsafe fn Sidebar_Glyphx_Add_34(mut rtti: i32, mut id: i32, mut house: *mut HouseClass) {
    (*record_15_get_mut())
        .SidebarGlyphxCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_35() {
    (*record_15_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_36() {
    (*record_15_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Play_Movie_37(
    mut movie: i32,
    mut theme: i32,
    mut clrscrn: bool,
    mut immediate: bool,
) {
    (*record_15_get_mut())
        .PlayMovieCalls
        .postfix_inc();
    (*record_15_get_mut()).LastMovie = movie;
}
pub unsafe fn Sound_Effect_38(mut sound: i32) {
    (*record_15_get_mut())
        .SoundCalls
        .postfix_inc();
    (*record_15_get_mut()).LastSound = sound;
}
pub unsafe fn Speak_39(mut speech: i32) {
    (*record_15_get_mut())
        .SpeakCalls
        .postfix_inc();
    (*record_15_get_mut()).LastSpeech = speech;
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*SchemeInstance_23_get_mut()).Shadow =
            (*record_15_get_mut()).SchemeShadow;
        return (&raw mut (*SchemeInstance_23_get_mut())
            as *mut RemapControlType);
    }
}
pub unsafe fn Conquer_Clip_Text_Print_40(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: i32,
    mut width: i32,
    mut tabs: *mut i32,
) {
    (*record_15_get_mut())
        .ClipTextCalls
        .postfix_inc();
    if !(text).is_null() {
        (unsafe {
            cnc_sprintf(
                (*record_15_get_mut())
                    .LastClipText
                    .as_mut_ptr() as *mut c_char,
                c"%s".as_ptr(),
                Box::new([CrtArg::Str(text)]),
            )
        });
    }
}
pub unsafe fn stricmp_41(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub unsafe fn CNC_TACTION_Record_Get_42() -> *mut TactionStubRecord {
    return (&raw mut (*record_15_get_mut())
        as *mut TactionStubRecord);
}
pub unsafe fn CNC_TACTION_Record_Reset_43() {
    {
        let mut byte_0 = ((&raw mut (*record_15_get_mut())
            as *mut TactionStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<TactionStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_15_get_mut())
            as *mut TactionStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_21_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_21_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*HouseTable_21_get_mut())[(i) as usize]
                    .Class =
                    (&mut (*HouseTypeTable_22_get_mut())
                        [(i) as usize] as *mut HouseTypeClass);
                (*HouseTypeTable_22_get_mut())[(i) as usize]
                    .House = ((i) as HousesType);
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((&raw mut (*Scen_9_get_mut())
            as *mut ScenarioClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Scen_9_get_mut()) as *mut ScenarioClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Map_8_get_mut())
            as *mut MapClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Map_8_get_mut()) as *mut MapClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Session_11_get_mut())
            as *mut SessionClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Session_11_get_mut())
            as *mut SessionClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Rule_10_get_mut())
            as *mut RuleClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<RuleClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Rule_10_get_mut()) as *mut RuleClass)
            as *mut c_void)
    };
    (*TeamTypes_0_get_mut()).Count_ = 0;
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
    (*TriggerTypes_1_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*TriggerTypes_1_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TriggerTypes_1_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*Triggers_3_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*Triggers_3_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Triggers_3_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*Buildings_4_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*Buildings_4_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut BuildingClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Buildings_4_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*Units_5_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*Units_5_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut UnitClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Units_5_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*Infantry_6_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*Infantry_6_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut InfantryClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Infantry_6_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*Aircraft_7_get_mut()).Count_ = 0;
    {
        let mut byte_0 = ((*Aircraft_7_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut AircraftClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Aircraft_7_get_mut())
            .Items
            .as_mut_ptr() as *mut c_void)
    };
    (*PlayerPtr_2_get_mut()) = std::ptr::null_mut();
    (*ScenarioInit_16_get_mut()) = 0;
    (*NewINIFormat_17_get_mut()) = 0;
    (*LogicPage_20_get_mut()) =
        (&raw mut (*LogicPageInstance_25_get_mut())
            as *mut GraphicBufferPage);
}
pub unsafe fn CNC_TACTION_Scheme_Set_44(mut shadow: i32) {
    (*record_15_get_mut()).SchemeShadow = shadow;
}
pub unsafe fn CNC_TACTION_Reinforcements_Set_45(mut result: i32) {
    (*record_15_get_mut()).DoReinforcementsResult = result;
}
pub unsafe fn CNC_TACTION_IsTarget_Set_46(mut team_result: i32, mut trigger_result: i32) {
    (*record_15_get_mut()).IsTargetTeamResult = team_result;
    (*record_15_get_mut()).IsTargetTriggerResult =
        trigger_result;
}

impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut id: i32) -> *mut TriggerClass {
        return if (((id) >= (0)) && ((id) < ((*this).Count_))) {
            (*this).Items[(id) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_BuildingClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_UnitClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}
impl DynamicVectorClass_AircraftClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return if (((index) >= (0)) && ((index) < ((*this).Count_))) {
            (*this).Items[(index) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
}

pub type TActionType = u8;
pub const TActionType_TACTION_NONE: TActionType = 0;
pub const TActionType_TACTION_WIN: TActionType = 1;
pub const TActionType_TACTION_LOSE: TActionType = 2;
pub const TActionType_TACTION_BEGIN_PRODUCTION: TActionType = 3;
pub const TActionType_TACTION_CREATE_TEAM: TActionType = 4;
pub const TActionType_TACTION_DESTROY_TEAM: TActionType = 5;
pub const TActionType_TACTION_ALL_HUNT: TActionType = 6;
pub const TActionType_TACTION_REINFORCEMENTS: TActionType = 7;
pub const TActionType_TACTION_DZ: TActionType = 8;
pub const TActionType_TACTION_FIRE_SALE: TActionType = 9;
pub const TActionType_TACTION_PLAY_MOVIE: TActionType = 10;
pub const TActionType_TACTION_TEXT_TRIGGER: TActionType = 11;
pub const TActionType_TACTION_DESTROY_TRIGGER: TActionType = 12;
pub const TActionType_TACTION_AUTOCREATE: TActionType = 13;
pub const TActionType_TACTION_WINLOSE: TActionType = 14;
pub const TActionType_TACTION_ALLOWWIN: TActionType = 15;
pub const TActionType_TACTION_REVEAL_ALL: TActionType = 16;
pub const TActionType_TACTION_REVEAL_SOME: TActionType = 17;
pub const TActionType_TACTION_REVEAL_ZONE: TActionType = 18;
pub const TActionType_TACTION_PLAY_SOUND: TActionType = 19;
pub const TActionType_TACTION_PLAY_MUSIC: TActionType = 20;
pub const TActionType_TACTION_PLAY_SPEECH: TActionType = 21;
pub const TActionType_TACTION_FORCE_TRIGGER: TActionType = 22;
pub const TActionType_TACTION_START_TIMER: TActionType = 23;
pub const TActionType_TACTION_STOP_TIMER: TActionType = 24;
pub const TActionType_TACTION_ADD_TIMER: TActionType = 25;
pub const TActionType_TACTION_SUB_TIMER: TActionType = 26;
pub const TActionType_TACTION_SET_TIMER: TActionType = 27;
pub const TActionType_TACTION_SET_GLOBAL: TActionType = 28;
pub const TActionType_TACTION_CLEAR_GLOBAL: TActionType = 29;
pub const TActionType_TACTION_BASE_BUILDING: TActionType = 30;
pub const TActionType_TACTION_CREEP_SHADOW: TActionType = 31;
pub const TActionType_TACTION_DESTROY_OBJECT: TActionType = 32;
pub const TActionType_TACTION_1_SPECIAL: TActionType = 33;
pub const TActionType_TACTION_FULL_SPECIAL: TActionType = 34;
pub const TActionType_TACTION_PREFERRED_TARGET: TActionType = 35;
pub const TActionType_TACTION_LAUNCH_NUKES: TActionType = 36;
pub const TActionType_TACTION_COUNT: TActionType = 37;
pub const TActionType_TACTION_FIRST: TActionType = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct anon_47 {
    pub Theme: i32,
    pub Sound: i32,
    pub Speech: i32,
    pub House: HousesType,
    pub Special: i32,
    pub Quarry: i32,
    pub Movie: i32,
    pub Bool: bool,
    pub Value: i64,
}
impl Default for anon_47 {
    fn default() -> Self {
        unsafe {
            anon_47 {
                Theme: (-1_i32),
                Sound: 0,
                Speech: 0,
                House: HousesType_HOUSE_NONE,
                Special: 0,
                Quarry: 0,
                Movie: 0,
                Bool: false,
                Value: (-1_i32 as i64),
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TActionClass {
    pub Action: TActionType,
    pub Team: CCPtr_TeamTypeClass_,
    pub Trigger: CCPtr_TriggerTypeClass_,
    pub Data: anon_47,
}
impl TActionClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Action).write(0_u8);
        CCPtr_TeamTypeClass_::construct_1(&raw mut (*this).Team, x);
        CCPtr_TriggerTypeClass_::construct_1(&raw mut (*this).Trigger, x);
        
    }
pub unsafe fn Detach(this: *mut Self, mut target: i64) {
        if (unsafe { Is_Target_TeamType_30(target) })
            && (unsafe {
                CCPtr_TeamTypeClass_::operator_eq_12(
                    &raw const (*this).Team,
                    (unsafe { As_TeamType_31(target) }),
                )
            })
        {
            (unsafe {
                CCPtr_TeamTypeClass_::operator_assign_4(&raw mut (*this).Team, std::ptr::null_mut())
            });
        }
        if (unsafe { Is_Target_TriggerType_32(target) })
            && (unsafe {
                CCPtr_TriggerTypeClass_::operator_eq_12(
                    &raw const (*this).Trigger,
                    (unsafe { As_TriggerType_33(target) }),
                )
            })
        {
            (unsafe {
                CCPtr_TriggerTypeClass_::operator_assign_4(
                    &raw mut (*this).Trigger,
                    std::ptr::null_mut(),
                )
            });
        }
    }
pub unsafe fn Build_INI_Entry(this: *const Self, mut ptr: *mut c_char) {
        (unsafe {
            cnc_sprintf(
                ptr,
                c"%d,%d,%d,%d".as_ptr(),
                Box::new([
                    ((*this).Action as i32).into(),
                    (unsafe {
                        TeamTypeListClass::Logical_ID(
                            &raw const (*TeamTypes_0_get_mut()),
                            (unsafe {
                                CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const (*this).Team)
                            }),
                        )
                    })
                    .into(),
                    (unsafe {
                        TriggerTypeListClass::Logical_ID(
                            &raw const (*TriggerTypes_1_get_mut()),
                            (unsafe {
                                CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                                    &raw const (*this).Trigger,
                                )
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
        'switch: {
            match { (*NewINIFormat_17_get_mut()) } {
                __v if __v == 1 || __v == 0 => {
                    (*this).Action = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TActionType);
                    let mut ptr: *const c_char =
                        (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) }).cast_const();
                    (unsafe {
                        CCPtr_TeamTypeClass_::operator_assign_4(
                            &raw mut (*this).Team,
                            (unsafe { TeamTypeClass::From_Name(ptr) }),
                        )
                    });
                    (&((((unsafe { Action_Needs_57((*this).Action) }) as i32)
                        != (NeedType_NEED_TEAM as i32))
                        || (unsafe { CCPtr_TeamTypeClass_::Is_Valid(&raw const (*this).Team) })));
                    (unsafe {
                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            (((cnc_strdup(
                                (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                    .cast_const(),
                            )) as i64) as i32),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
                _ => {
                    (*this).Action = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as TActionType);
                    (unsafe {
                        CCPtr_TeamTypeClass_::Set_Raw(
                            &raw mut (*this).Team,
                            (unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    (unsafe {
                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            (unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    (*this).Data.Value = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_56(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as i64);
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn operator_call(
        this: *mut Self,
        mut house: HousesType,
        mut object: *mut ObjectClass,
        mut id: i32,
        mut cell: i16,
    ) -> bool {
        let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
        let mut trig: *mut TriggerClass = std::ptr::null_mut();
        if ((id) != (-1_i32)) {
            trig = (unsafe {
                DynamicVectorClass_TriggerClass_ptr_::Raw_Ptr(
                    &raw const (*Triggers_3_get_mut()),
                    id,
                )
            });
        }
        let mut success: bool = true;
        if (!(object).is_null()) && (!((*object).IsActive)) {
            object = std::ptr::null_mut();
        }
        'switch: {
            match { ((*this).Action as i32) } {
                __v if __v == (TActionType_TACTION_TEXT_TRIGGER as i32) => {
                    (unsafe {
                        let _id: i32 = ((*this).Data.Value as i32);
                        let _text: *mut c_char =
                            (*TutorialText_18_get_mut())
                                [((*this).Data.Value) as usize];
                        MessageListClass::Add_Message(
                            &raw mut (*Session_11_get_mut())
                                .Messages,
                            std::ptr::null_mut(),
                            _id,
                            _text,
                            (PlayerColorType_PCOLOR_GREEN as i32),
                            (((6) | (16384)) | (64)),
                            (((*Rule_10_get_mut())
                                .MessageDelay)
                                * (900)),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_LAUNCH_NUKES as i32) => {
                    {
                        let mut index: i32 = 0;
                        'loop_: while ((index)
                            < (unsafe {
                                DynamicVectorClass_BuildingClass_ptr_::Count(
                                    &raw const (*Buildings_4_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                let mut bldg: *mut BuildingClass = (unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Ptr(
                                        &raw const (*Buildings_4_get_mut()),
                                        index,
                                    )
                                });
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*bldg),
                                        StructType_STRUCT_MSLO,
                                    )
                                }) {
                                    (unsafe {
                                        BuildingClass::Assign_Mission(&raw mut (*bldg), 42)
                                    });
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PREFERRED_TARGET as i32) => {
                    if !(hptr).is_null() {
                        (*hptr).PreferredTarget = (*this).Data.Quarry;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_BASE_BUILDING as i32) => {
                    if (*this).Data.Bool {
                        (*hptr).IsBaseBuilding = true;
                    } else {
                        (*hptr).IsBaseBuilding = false;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_CREEP_SHADOW as i32) => {
                    (unsafe {
                        MapClass::Encroach_Shadow(
                            &raw mut (*Map_8_get_mut()),
                            (*PlayerPtr_2_get_mut()),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_SET_GLOBAL as i32) => {
                    (unsafe {
                        ScenarioClass::Set_Global_To(
                            &raw mut (*Scen_9_get_mut()),
                            ((*this).Data.Value as i32),
                            true,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_CLEAR_GLOBAL as i32) => {
                    (unsafe {
                        ScenarioClass::Set_Global_To(
                            &raw mut (*Scen_9_get_mut()),
                            ((*this).Data.Value as i32),
                            false,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REVEAL_SOME as i32) => {
                    if !((*(*PlayerPtr_2_get_mut()))
                        .IsVisionary)
                    {
                        (unsafe {
                            MapClass::Sight_From(
                                &raw mut (*Map_8_get_mut()),
                                (*Scen_9_get_mut()).Waypoint
                                    [((*this).Data.Value) as usize],
                                (*Rule_10_get_mut())
                                    .GapShroudRadius,
                                (*PlayerPtr_2_get_mut()),
                                false,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REVEAL_ZONE as i32) => {
                    if !((*(*PlayerPtr_2_get_mut()))
                        .IsVisionary)
                    {
                        let mut zone: i32 = (*(unsafe {
                            MapClass::operator_index_2(
                                &raw mut (*Map_8_get_mut()),
                                ((*Scen_9_get_mut()).Waypoint
                                    [((*this).Data.Value) as usize]
                                    as i32),
                            )
                        }))
                        .Zones[(1) as usize];
                        {
                            let mut cell: i16 = 0_i16;
                            'loop_: while ((cell as i32) < ((128) * (128))) {
                                'for_body: {
                                    if (((*(unsafe {
                                        MapClass::operator_index_2(
                                            &raw mut (*Map_8_get_mut()),
                                            (cell as i32),
                                        )
                                    }))
                                    .Zones[(1) as usize])
                                        == (zone))
                                    {
                                        (unsafe {
                                            MapClass::Map_Cell(
                                                &raw mut (*Map_8_get_mut()),
                                                cell,
                                                (*PlayerPtr_2_get_mut()),
                                            )
                                        });
                                    }
                                }
                                cell.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REVEAL_ALL as i32) => {
                    if !((*(*PlayerPtr_2_get_mut()))
                        .IsVisionary)
                    {
                        (*(*PlayerPtr_2_get_mut()))
                            .IsVisionary = true;
                        {
                            let mut cell: i16 = 0_i16;
                            'loop_: while ((cell as i32) < ((128) * (128))) {
                                'for_body: {
                                    (unsafe {
                                        MapClass::Map_Cell(
                                            &raw mut (*Map_8_get_mut()),
                                            cell,
                                            (*PlayerPtr_2_get_mut()),
                                        )
                                    });
                                }
                                cell.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_START_TIMER as i32) => {
                    if !(unsafe {
                        CDTimerClass_FrameTimerClass_::Is_Active(
                            &raw const (*Scen_9_get_mut())
                                .MissionTimer,
                        )
                    }) {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::Start(
                                &raw mut (*Scen_9_get_mut())
                                    .MissionTimer,
                            )
                        });
                        (unsafe {
                            MapClass::Redraw_Tab(
                                &raw mut (*Map_8_get_mut()),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_STOP_TIMER as i32) => {
                    if (unsafe {
                        CDTimerClass_FrameTimerClass_::Is_Active(
                            &raw const (*Scen_9_get_mut())
                                .MissionTimer,
                        )
                    }) {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::Stop(
                                &raw mut (*Scen_9_get_mut())
                                    .MissionTimer,
                            )
                        });
                        (unsafe {
                            MapClass::Redraw_Tab(
                                &raw mut (*Map_8_get_mut()),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_ADD_TIMER as i32) => {
                    (unsafe {
                        let _value: i32 = ((((unsafe {
                            CDTimerClass_FrameTimerClass_::to_i32(
                                &raw const (*Scen_9_get_mut())
                                    .MissionTimer,
                            )
                        }) as i64)
                            + (((*this).Data.Value) * (((900) / (10)) as i64)))
                            as i32);
                        CDTimerClass_FrameTimerClass_::operator_assign_4(
                            &raw mut (*Scen_9_get_mut())
                                .MissionTimer,
                            _value,
                        )
                    });
                    (unsafe {
                        MapClass::Redraw_Tab(
                            &raw mut (*Map_8_get_mut()),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_SUB_TIMER as i32) => {
                    if (((unsafe {
                        CDTimerClass_FrameTimerClass_::to_i32(
                            &raw const (*Scen_9_get_mut())
                                .MissionTimer,
                        )
                    }) as i64)
                        <= (((*this).Data.Value) * (((900) / (10)) as i64)))
                    {
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::operator_assign_4(
                                &raw mut (*Scen_9_get_mut())
                                    .MissionTimer,
                                0,
                            )
                        });
                    } else {
                        (unsafe {
                            let _value: i32 = ((((unsafe {
                                CDTimerClass_FrameTimerClass_::to_i32(
                                    &raw const (*Scen_9_get_mut())
                                    .MissionTimer,
                                )
                            }) as i64)
                                - (((*this).Data.Value) * (((900) / (10)) as i64)))
                                as i32);
                            CDTimerClass_FrameTimerClass_::operator_assign_4(
                                &raw mut (*Scen_9_get_mut())
                                    .MissionTimer,
                                _value,
                            )
                        });
                    }
                    (unsafe {
                        MapClass::Redraw_Tab(
                            &raw mut (*Map_8_get_mut()),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_SET_TIMER as i32) => {
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::operator_assign_4(
                            &raw mut (*Scen_9_get_mut())
                                .MissionTimer,
                            ((((*this).Data.Value) * (((900) / (10)) as i64)) as i32),
                        )
                    });
                    (unsafe {
                        CDTimerClass_FrameTimerClass_::Start(
                            &raw mut (*Scen_9_get_mut())
                                .MissionTimer,
                        )
                    });
                    (unsafe {
                        MapClass::Redraw_Tab(
                            &raw mut (*Map_8_get_mut()),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_MOVIE as i32) => {
                    (unsafe { Hide_Mouse_35() });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*SeenPage_14_get_mut()),
                        )
                    });
                    (unsafe {
                        Play_Movie_37(
                            (((*this).Data.Movie as c_char) as i32),
                            (-1_i32),
                            true,
                            true,
                        )
                    });
                    (unsafe {
                        PaletteClass::Set(
                            &raw mut (*GamePalette_13_get_mut()),
                        )
                    });
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*Map_8_get_mut()),
                            true,
                        )
                    });
                    (unsafe { Show_Mouse_36() });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_SOUND as i32) => {
                    (unsafe { Sound_Effect_38((*this).Data.Sound) });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_MUSIC as i32) => {
                    (unsafe {
                        ThemeClass::Queue_Song(
                            &raw mut (*Theme_12_get_mut()),
                            (*this).Data.Theme,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_PLAY_SPEECH as i32) => {
                    (unsafe { Speak_39((*this).Data.Speech) });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_1_SPECIAL as i32)
                    || __v == (TActionType_TACTION_FULL_SPECIAL as i32) =>
                {
                    (unsafe {
                        let _one_time: bool =
                            (((*this).Action as i32) == (TActionType_TACTION_1_SPECIAL as i32));
                        SuperWeaponClass::Enable(
                            &raw mut (*hptr).SuperWeapon[((*this).Data.Special) as usize],
                            _one_time,
                            false,
                        )
                    });
                    if (((*Session_11_get_mut()).Type as i32)
                        == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
                    {
                        if (*hptr).IsHuman {
                            (unsafe { Sidebar_Glyphx_Add_34(20, (*this).Data.Special, hptr) });
                        }
                    } else {
                        if ((*PlayerPtr_2_get_mut()) == (hptr))
                        {
                            (unsafe {
                                MapClass::Add(
                                    &raw mut (*Map_8_get_mut()),
                                    20,
                                    (*this).Data.Special,
                                )
                            });
                            (unsafe {
                                SidebarColumnStub::Flag_To_Redraw(
                                    &raw mut (*Map_8_get_mut())
                                    .Column[(1) as usize],
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DESTROY_TRIGGER as i32) => {
                    if (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Trigger) }) {
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    DynamicVectorClass_TriggerClass_ptr_::Count(
                                        &raw const (*Triggers_3_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    if (((*((unsafe {
                                        DynamicVectorClass_TriggerClass_ptr_::Ptr(
                                            &raw const (*Triggers_3_get_mut()),
                                            index,
                                        )
                                    })))
                                        .Class
                                        .Ptr_)
                                        == ((*this).Trigger.Ptr_))
                                    {
                                        (unsafe {
                                            Detach_This_From_All_27(
                                                (unsafe {
                                                    TriggerClass :: As_Target ( &raw const ( * ( ( unsafe { DynamicVectorClass_TriggerClass_ptr_ :: Ptr ( &raw const (*Triggers_3_get_mut()) , index , ) } ) ) .cast_const() ) , )
                                                }),
                                            )
                                        });
                                        {
                                            let mut __p = (unsafe {
                                                DynamicVectorClass_TriggerClass_ptr_::Ptr(
                                                    &raw const (*Triggers_3_get_mut()),
                                                    index,
                                                )
                                            });
                                            if !__p.is_null() {
                                                ::std::mem::drop(Box::from_raw(__p))
                                            }
                                        };
                                        index.postfix_dec();
                                    }
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_FORCE_TRIGGER as i32) => {
                    if (unsafe { CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*this).Trigger) }) {
                        (unsafe {
                            TriggerClass::Spring(
                                &raw mut (*(unsafe {
                                    Find_Or_Make_26(
                                        (unsafe {
                                            CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                                                &raw const (*this).Trigger,
                                            )
                                        }),
                                    )
                                })),
                                8,
                                0,
                                0,
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DZ as i32) => {
                    {
                        let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                        AnimClass::construct(
                            __p,
                            9,
                            (unsafe {
                                Cell_Coord_28(
                                    (*Scen_9_get_mut())
                                        .Waypoint
                                        [((*this).Data.Value) as usize],
                                )
                            }),
                        );
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_WIN as i32) => {
                    if (((*this).Data.House as i32)
                        == ((*(*(*PlayerPtr_2_get_mut()))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            HouseClass::Flag_To_Win(
                                &raw mut (*(*PlayerPtr_2_get_mut())),
                            )
                        });
                    } else {
                        (unsafe {
                            HouseClass::Flag_To_Lose(
                                &raw mut (*(*PlayerPtr_2_get_mut())),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_LOSE as i32) => {
                    if (((*this).Data.House as i32)
                        != ((*(*(*PlayerPtr_2_get_mut()))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            HouseClass::Flag_To_Win(
                                &raw mut (*(*PlayerPtr_2_get_mut())),
                            )
                        });
                    } else {
                        (unsafe {
                            HouseClass::Flag_To_Lose(
                                &raw mut (*(*PlayerPtr_2_get_mut())),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_BEGIN_PRODUCTION as i32) => {
                    if (((*this).Data.House as i32) != (HousesType_HOUSE_NONE as i32)) {
                        let mut specified_house: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer((*this).Data.House) });
                        (unsafe { HouseClass::Begin_Production(&raw mut (*specified_house)) });
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_FIRE_SALE as i32) => {
                    if (((*this).Data.House as i32) != (HousesType_HOUSE_NONE as i32)) {
                        let mut specified_house: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer((*this).Data.House) });
                        (*specified_house).State = 7;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_AUTOCREATE as i32) => {
                    if (((*this).Data.House as i32) != (HousesType_HOUSE_NONE as i32)) {
                        let mut specified_house: *mut HouseClass =
                            (unsafe { HouseClass::As_Pointer((*this).Data.House) });
                        (*specified_house).IsAlerted = true;
                    }
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_CREATE_TEAM as i32) => {
                    (*ScenarioInit_16_get_mut()).postfix_inc();
                    (unsafe {
                        TeamTypeClass::Create_One_Of(
                            &raw mut (*(unsafe {
                                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Team)
                            })),
                        )
                    });
                    (*ScenarioInit_16_get_mut()).postfix_dec();
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DESTROY_TEAM as i32) => {
                    (unsafe {
                        TeamTypeClass::Destroy_All_Of(
                            &raw mut (*(unsafe {
                                CCPtr_TeamTypeClass_::operator_arrow(&raw const (*this).Team)
                            })),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_REINFORCEMENTS as i32) => {
                    success = (unsafe {
                        Do_Reinforcements_29(
                            (&mut (*(unsafe {
                                CCPtr_TeamTypeClass_::operator_deref(&raw const (*this).Team)
                            })) as *mut TeamTypeClass),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_ALL_HUNT as i32) => {
                    (unsafe {
                        HouseClass::Do_All_To_Hunt(
                            &raw mut (*(unsafe { HouseClass::As_Pointer((*this).Data.House) })),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (TActionType_TACTION_DESTROY_OBJECT as i32) => {
                    if !(object).is_null() {
                        let mut damage: i32 = (*object).Strength;
                        (unsafe {
                            ObjectClass::Take_Damage(&raw mut (*object), damage, 0, 1, 0, true)
                        });
                    } else {
                        success = false;
                    }
                    if ((cell as i32) != (0)) {
                        (unsafe {
                            MapClass::Destroy_Bridge_At(
                                &raw mut (*Map_8_get_mut()),
                                cell,
                            )
                        });
                    }
                    if !(trig).is_null() {
                        {
                            let mut u_index: i32 = 0;
                            'loop_: while ((u_index)
                                < (unsafe {
                                    DynamicVectorClass_UnitClass_ptr_::Count(
                                        &raw const (*Units_5_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut unit: *mut UnitClass = (unsafe {
                                        DynamicVectorClass_UnitClass_ptr_::Ptr(
                                            &raw const (*Units_5_get_mut()),
                                            u_index,
                                        )
                                    });
                                    if (!(unit).is_null()) && (((*unit).Trigger) == (trig)) {
                                        (*unit).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*unit).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*unit) as *mut TechnoClass,
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                u_index.postfix_inc();
                            }
                        }
                        {
                            let mut i_index: i32 = 0;
                            'loop_: while ((i_index)
                                < (unsafe {
                                    DynamicVectorClass_InfantryClass_ptr_::Count(
                                        &raw const (*Infantry_6_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut infantry: *mut InfantryClass = (unsafe {
                                        DynamicVectorClass_InfantryClass_ptr_::Ptr(
                                            &raw const (*Infantry_6_get_mut()),
                                            i_index,
                                        )
                                    });
                                    if (!(infantry).is_null()) && (((*infantry).Trigger) == (trig))
                                    {
                                        (*infantry).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*infantry).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*infantry) as *mut TechnoClass,
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                i_index.postfix_inc();
                            }
                        }
                        {
                            let mut a_index: i32 = 0;
                            'loop_: while ((a_index)
                                < (unsafe {
                                    DynamicVectorClass_AircraftClass_ptr_::Count(
                                        &raw const (*Aircraft_7_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut aircraft: *mut AircraftClass = (unsafe {
                                        DynamicVectorClass_AircraftClass_ptr_::Ptr(
                                            &raw const (*Aircraft_7_get_mut()),
                                            a_index,
                                        )
                                    });
                                    if (!(aircraft).is_null()) && (((*aircraft).Trigger) == (trig))
                                    {
                                        (*aircraft).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*aircraft).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*aircraft) as *mut TechnoClass,
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                a_index.postfix_inc();
                            }
                        }
                        {
                            let mut b_index: i32 = 0;
                            'loop_: while ((b_index)
                                < (unsafe {
                                    DynamicVectorClass_BuildingClass_ptr_::Count(
                                        &raw const (*Buildings_4_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    let mut building: *mut BuildingClass = (unsafe {
                                        DynamicVectorClass_BuildingClass_ptr_::Ptr(
                                            &raw const (*Buildings_4_get_mut()),
                                            b_index,
                                        )
                                    });
                                    if (!(building).is_null()) && (((*building).Trigger) == (trig))
                                    {
                                        (*building).Trigger = std::ptr::null_mut();
                                        let mut damage: i32 = (*building).Strength;
                                        (unsafe {
                                            TechnoClass::Take_Damage(
                                                &raw mut (*building) as *mut TechnoClass,
                                                damage,
                                                0,
                                                1,
                                                0,
                                                true,
                                            )
                                        });
                                    }
                                }
                                b_index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (success);
    }
}
impl Default for TActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TActionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ActionChoiceClass {
    pub Action: TActionType,
}
impl ActionChoiceClass {
pub unsafe fn construct(this: *mut Self, mut event: TActionType) {
        (&raw mut (*this).Action).write(event);
    }
pub unsafe fn to_TActionType(this: *const Self) -> TActionType {
        return ((*this).Action);
    }
pub unsafe fn Description(this: *const Self) -> *const c_char {
        return (unsafe { Name_From_Action_48((*this).Action) });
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
                    GraphicBufferPage::Fill_Rect(
                        &raw mut (*(*LogicPage_20_get_mut())),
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
                Conquer_Clip_Text_Print_40(
                    (unsafe { ActionChoiceClass::Description(this) }),
                    x,
                    y,
                    scheme,
                    0,
                    flags,
                    width,
                    (*_tabs_53_get_mut()).as_mut_ptr(),
                )
            });
        } else {
            (unsafe {
                Conquer_Clip_Text_Print_40(
                    (unsafe { ActionChoiceClass::Description(this) }),
                    x,
                    y,
                    (if selected {
                        (&mut (*ColorRemaps_19_get_mut())
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*ColorRemaps_19_get_mut())
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    }),
                    0,
                    flags,
                    width,
                    (*_tabs_53_get_mut()).as_mut_ptr(),
                )
            });
        }
    }
}
impl Default for ActionChoiceClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_NONE);
                __v
            }
        }
    }
}
pub unsafe fn operator_inc_50(n: *mut TActionType) -> *mut TActionType {
    (*n) = ((((*n) as i32) + (1)) as TActionType);
    return n;
}
pub unsafe fn operator_post_inc_51(n: *mut TActionType, mut _a1: i32) -> TActionType {
    let mut old: TActionType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TActionType);
    return old;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActionText_52_SyncCell<T>(T);
impl<T> std::ops::Deref for ActionText_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActionText_52_SyncCell<T> {}
unsafe impl<T> Send for ActionText_52_SyncCell<T> {}

unsafe fn __static_init_ActionText_52() -> ActionText_52_SyncCell<[*const c_char; 37]> {
    ActionText_52_SyncCell(unsafe { 
        [
            c"-No Action-".as_ptr(),
            c"Winner is...".as_ptr(),
            c"Loser is...".as_ptr(),
            c"Production Begins".as_ptr(),
            c"Create Team...".as_ptr(),
            c"Destroy All Teams".as_ptr(),
            c"All to Hunt...".as_ptr(),
            c"Reinforcement (team)...".as_ptr(),
            c"Drop Zone Flare (waypoint)...".as_ptr(),
            c"Fire Sale...".as_ptr(),
            c"Play Movie...".as_ptr(),
            c"Text Trigger (ID num)...".as_ptr(),
            c"Destroy Trigger...".as_ptr(),
            c"Autocreate Begins...".as_ptr(),
            c"~don\'t use~".as_ptr(),
            c"Allow Win".as_ptr(),
            c"Reveal all map".as_ptr(),
            c"Reveal around waypoint...".as_ptr(),
            c"Reveal zone of waypoint...".as_ptr(),
            c"Play sound effect...".as_ptr(),
            c"Play music theme...".as_ptr(),
            c"Play speech...".as_ptr(),
            c"Force Trigger...".as_ptr(),
            c"Timer Start".as_ptr(),
            c"Timer Stop".as_ptr(),
            c"Timer Extend (1/10th min)...".as_ptr(),
            c"Timer Shorten (1/10th min)...".as_ptr(),
            c"Timer Set (1/10th min)...".as_ptr(),
            c"Global Set...".as_ptr(),
            c"Global Clear...".as_ptr(),
            c"Auto Base Building...".as_ptr(),
            c"Grow shroud one \'step\'".as_ptr(),
            c"Destroy attached building".as_ptr(),
            c"Add 1-time special weapon...".as_ptr(),
            c"Add repeating special weapon...".as_ptr(),
            c"Preferred target...".as_ptr(),
            c"Launch Nukes".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ActionText_52: std::sync::OnceLock<ActionText_52_SyncCell<[*const c_char; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActionText_52_get() -> &'static [*const c_char; 37] {
    &ActionText_52.get_or_init(|| unsafe { __static_init_ActionText_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActionText_52_get_mut() -> &'static mut [*const c_char; 37] {
    let cell = ActionText_52.get_or_init(|| unsafe { __static_init_ActionText_52() });
    &mut (*(cell as *const ActionText_52_SyncCell<[*const c_char; 37]> as *mut ActionText_52_SyncCell<[*const c_char; 37]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActionChoices_49_SyncCell<T>(T);
impl<T> std::ops::Deref for ActionChoices_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActionChoices_49_SyncCell<T> {}
unsafe impl<T> Send for ActionChoices_49_SyncCell<T> {}

unsafe fn __static_init_ActionChoices_49() -> ActionChoices_49_SyncCell<[ActionChoiceClass; 37]> {
    ActionChoices_49_SyncCell(unsafe { 
        [
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_NONE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_WIN);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_LOSE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_BEGIN_PRODUCTION);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_CREATE_TEAM);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DESTROY_TEAM);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_ALL_HUNT);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REINFORCEMENTS);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DZ);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_FIRE_SALE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_MOVIE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_TEXT_TRIGGER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DESTROY_TRIGGER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_AUTOCREATE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_WINLOSE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_ALLOWWIN);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REVEAL_ALL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REVEAL_SOME);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_REVEAL_ZONE);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_SOUND);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_MUSIC);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PLAY_SPEECH);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_FORCE_TRIGGER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_START_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_STOP_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_ADD_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_SUB_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_SET_TIMER);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_SET_GLOBAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_CLEAR_GLOBAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_BASE_BUILDING);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_CREEP_SHADOW);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_DESTROY_OBJECT);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_1_SPECIAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_FULL_SPECIAL);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_PREFERRED_TARGET);
                __v
            },
            {
                let mut __v: ActionChoiceClass = std::mem::zeroed();
                ActionChoiceClass::construct(&raw mut __v, TActionType_TACTION_LAUNCH_NUKES);
                __v
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ActionChoices_49: std::sync::OnceLock<ActionChoices_49_SyncCell<[ActionChoiceClass; 37]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActionChoices_49_get() -> &'static [ActionChoiceClass; 37] {
    &ActionChoices_49.get_or_init(|| unsafe { __static_init_ActionChoices_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActionChoices_49_get_mut() -> &'static mut [ActionChoiceClass; 37] {
    let cell = ActionChoices_49.get_or_init(|| unsafe { __static_init_ActionChoices_49() });
    &mut (*(cell as *const ActionChoices_49_SyncCell<[ActionChoiceClass; 37]> as *mut ActionChoices_49_SyncCell<[ActionChoiceClass; 37]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tabs_53_SyncCell<T>(T);
impl<T> std::ops::Deref for _tabs_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tabs_53_SyncCell<T> {}
unsafe impl<T> Send for _tabs_53_SyncCell<T> {}

unsafe fn __static_init__tabs_53() -> _tabs_53_SyncCell<[i32; 2]> {
    _tabs_53_SyncCell(unsafe {  [13, 40] 
    })
}

/// The static, initialised exactly once.
pub static _tabs_53: std::sync::OnceLock<_tabs_53_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tabs_53_get() -> &'static [i32; 2] {
    &_tabs_53.get_or_init(|| unsafe { __static_init__tabs_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tabs_53_get_mut() -> &'static mut [i32; 2] {
    let cell = _tabs_53.get_or_init(|| unsafe { __static_init__tabs_53() });
    &mut (*(cell as *const _tabs_53_SyncCell<[i32; 2]> as *mut _tabs_53_SyncCell<[i32; 2]>)).0
}

pub unsafe fn Action_From_Name_58(mut name: *const c_char) -> TActionType {
    if (name).is_null() {
        return (TActionType_TACTION_NONE);
    }
    {
        let mut i: TActionType = TActionType_TACTION_NONE;
        'loop_: while ((i as i32) < (TActionType_TACTION_COUNT as i32)) {
            'for_body: {
                if !((unsafe {
                    stricmp_41(
                        name,
                        (*ActionText_52_get_mut())
                            [(i) as usize],
                    )
                }) != 0)
                {
                    return (i);
                }
            }
            (unsafe {
                let _n: *mut TActionType = &mut i;
                operator_post_inc_51(_n, 0)
            });
        }
    }
    return (TActionType_TACTION_NONE);
}
pub unsafe fn Name_From_Action_48(mut action: TActionType) -> *const c_char {
    return ((*ActionText_52_get_mut())[(action) as usize]);
}
pub unsafe fn Action_Needs_57(mut action: TActionType) -> NeedType {
    'switch: {
        match { (action as i32) } {
            __v if __v == (TActionType_TACTION_1_SPECIAL as i32)
                || __v == (TActionType_TACTION_FULL_SPECIAL as i32) =>
            {
                return (NeedType_NEED_SPECIAL);
            }
            __v if __v == (TActionType_TACTION_FIRE_SALE as i32)
                || __v == (TActionType_TACTION_WIN as i32)
                || __v == (TActionType_TACTION_LOSE as i32)
                || __v == (TActionType_TACTION_ALL_HUNT as i32)
                || __v == (TActionType_TACTION_BEGIN_PRODUCTION as i32)
                || __v == (TActionType_TACTION_AUTOCREATE as i32) =>
            {
                return (NeedType_NEED_HOUSE);
            }
            __v if __v == (TActionType_TACTION_BASE_BUILDING as i32) => {
                return (NeedType_NEED_BOOL);
            }
            __v if __v == (TActionType_TACTION_CREATE_TEAM as i32)
                || __v == (TActionType_TACTION_DESTROY_TEAM as i32)
                || __v == (TActionType_TACTION_REINFORCEMENTS as i32) =>
            {
                return (NeedType_NEED_TEAM);
            }
            __v if __v == (TActionType_TACTION_FORCE_TRIGGER as i32)
                || __v == (TActionType_TACTION_DESTROY_TRIGGER as i32) =>
            {
                return (NeedType_NEED_TRIGGER);
            }
            __v if __v == (TActionType_TACTION_DZ as i32) => {
                return (NeedType_NEED_WAYPOINT);
            }
            __v if __v == (TActionType_TACTION_REVEAL_SOME as i32)
                || __v == (TActionType_TACTION_REVEAL_ZONE as i32) =>
            {
                return (NeedType_NEED_WAYPOINT);
            }
            __v if __v == (TActionType_TACTION_PLAY_MUSIC as i32) => {
                return (NeedType_NEED_THEME);
            }
            __v if __v == (TActionType_TACTION_PLAY_MOVIE as i32) => {
                return (NeedType_NEED_MOVIE);
            }
            __v if __v == (TActionType_TACTION_PLAY_SOUND as i32) => {
                return (NeedType_NEED_SOUND);
            }
            __v if __v == (TActionType_TACTION_PLAY_SPEECH as i32) => {
                return (NeedType_NEED_SPEECH);
            }
            __v if __v == (TActionType_TACTION_TEXT_TRIGGER as i32)
                || __v == (TActionType_TACTION_ADD_TIMER as i32)
                || __v == (TActionType_TACTION_SUB_TIMER as i32)
                || __v == (TActionType_TACTION_SET_TIMER as i32)
                || __v == (TActionType_TACTION_SET_GLOBAL as i32)
                || __v == (TActionType_TACTION_CLEAR_GLOBAL as i32) =>
            {
                return (NeedType_NEED_NUMBER);
            }
            __v if __v == (TActionType_TACTION_PREFERRED_TARGET as i32) => {
                return (NeedType_NEED_QUARRY);
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (NeedType_NEED_NONE);
}
pub unsafe fn __cpp2rust_init_globals() {
    *record_15_get();
    *HouseTable_21_get();
    *HouseTypeTable_22_get();
    *SchemeInstance_23_get();
    *TriggerTable_24_get();
    *LogicPageInstance_25_get();
    *TeamTypes_0_get();
    *TriggerTypes_1_get();
    *Triggers_3_get();
    *Buildings_4_get();
    *Units_5_get();
    *Infantry_6_get();
    *Aircraft_7_get();
    *Map_8_get();
    *Scen_9_get();
    *Rule_10_get();
    *Session_11_get();
    *Theme_12_get();
    *GamePalette_13_get();
    *SeenPage_14_get();
    *LogicPage_20_get();
    *PlayerPtr_2_get();
    *ScenarioInit_16_get();
    *NewINIFormat_17_get();
    *TutorialText_18_get();
    *ColorRemaps_19_get();
    *ActionText_52_get();
    *ActionChoices_49_get();
}

/// `strtok` with the C library's saved-cursor semantics.
static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();

/// # Safety
/// `s` must be writable NUL-terminated on the first call; `delim` NUL-terminated.
pub unsafe fn strtok_56(s: *mut c_char, delim: *const c_char) -> *mut c_char {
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
