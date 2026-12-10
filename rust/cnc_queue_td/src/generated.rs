use std::ffi::{c_char, c_void};
pub unsafe fn MAX_0(mut a: u64, mut b: u64) -> u64 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn MAX_1(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn MIN_2(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn max_3(mut a: u64, mut b: u64) -> u64 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn max_4(mut a: u64, mut b: i32) -> u64 {
    return if ((a) > (b as u64)) { a } else { (b as u64) };
}
pub unsafe fn max_5(mut a: i32, mut b: i32) -> i32 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn max_6(mut a: i64, mut b: i64) -> i64 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn min_7(mut a: u64, mut b: u64) -> u64 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn min_8(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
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
pub unsafe fn operator_inc_9(h: *mut HousesType) -> HousesType {
    (*h) = ((((*h) as i32) + (1)) as HousesType);
    return (*h);
}
pub unsafe fn operator_post_inc_10(h: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*h);
    (*h) = ((((*h) as i32) + (1)) as HousesType);
    return o;
}
pub type MissionType = c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type CommProtocolType = u8;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolType = 1;
pub const CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolType = 2;
pub const CommProtocolType_COMM_PROTOCOL_COUNT: CommProtocolType = 3;
pub type SpecialDialogType = u8;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsEasy: u32,
    pub IsGross: u32,
    pub IsSpeedBuild: u32,
    pub IsDefenderAdvantage: u32,
    pub IsVisibleTarget: u32,
    pub IsVariation: u32,
    pub IsJurassic: u32,
    pub IsJuvenile: u32,
    pub IsSmartDefense: u32,
    pub IsTreeTarget: u32,
    pub IsMCVDeploy: u32,
    pub IsVisceroids: u32,
    pub IsMonoEnabled: u32,
    pub IsInert: u32,
    pub IsShowPath: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsTFast: u32,
    pub IsRoad: u32,
    pub IsScatter: u32,
    pub IsCaptureTheFlag: u32,
    pub IsNamed: u32,
    pub IsFromInstall: u32,
    pub IsSeparate: u32,
    pub IsFromWChat: u32,
    pub IsEarlyWin: u32,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 128],
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsEasy: 0_u32,
                IsGross: 0_u32,
                IsSpeedBuild: 0_u32,
                IsDefenderAdvantage: 0_u32,
                IsVisibleTarget: 0_u32,
                IsVariation: 0_u32,
                IsJurassic: 0_u32,
                IsJuvenile: 0_u32,
                IsSmartDefense: 0_u32,
                IsTreeTarget: 0_u32,
                IsMCVDeploy: 0_u32,
                IsVisceroids: 0_u32,
                IsMonoEnabled: 0_u32,
                IsInert: 0_u32,
                IsShowPath: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsTFast: 0_u32,
                IsRoad: 0_u32,
                IsScatter: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsNamed: 0_u32,
                IsFromInstall: 0_u32,
                IsSeparate: 0_u32,
                IsFromWChat: 0_u32,
                IsEarlyWin: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 128],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    pub DelayTime: i64,
    pub Started: bool,
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TCountDownTimerClass {
    pub Started: i64,
    pub DelayTime: i64,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i64) {
        (&raw mut (*this).Started).write(0_i64);
        (&raw mut (*this).DelayTime).write(0_i64);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i64) {
        (*this).Started = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as i64);
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = (-1_i32 as i64);
        (*this).DelayTime = 0_i64;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i64 {
        return (*this).Started;
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i64 {
        return (*this).DelayTime;
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32 as i64));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0_i64)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i64 {
        let mut remain: i64 = (((*this).DelayTime)
            - (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as i64)
                - ((*this).Started)));
        if ((remain) < (0_i64)) {
            remain = 0_i64;
        }
        return remain;
    }
}
impl Default for TCountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct(&raw mut __v, 0_i64);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: [c_char; 32],
    pub Type: i32,
}
impl HouseTypeClass {
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return (*this).IniName.as_ptr();
    }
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
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub IniName: [c_char; 32],
    pub IsHuman: bool,
    pub IGaveUp: bool,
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
pub struct ObjectClass {
    pub Coord: u32,
    pub IRTTI: RTTIType,
    pub IOwner: HousesType,
    pub IType: i32,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).IOwner;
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
pub struct InfantryTypeClass {
    pub Type: i32,
    pub IniName: [c_char; 9],
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub Type: i32,
    pub IniName: [c_char; 9],
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub Type: i32,
    pub IniName: [c_char; 9],
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub Coord: u32,
    pub IRTTI: RTTIType,
    pub IOwner: HousesType,
    pub IType: i32,

    pub PrimaryFacing: FacingType,
    pub Mission: MissionType,
    pub Class: *mut InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (*this).Mission;
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub Coord: u32,
    pub IRTTI: RTTIType,
    pub IOwner: HousesType,
    pub IType: i32,

    pub PrimaryFacing: FacingType,
    pub SecondaryFacing: FacingType,
    pub Mission: MissionType,
    pub Class: *mut UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (*this).Mission;
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub Coord: u32,
    pub IRTTI: RTTIType,
    pub IOwner: HousesType,
    pub IType: i32,

    pub PrimaryFacing: FacingType,
    pub Mission: MissionType,
    pub Class: *mut BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (*this).Mission;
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
#[derive(Copy, Clone)]
pub struct StubHeapClass_InfantryClass_ {
    pub Items: [*mut InfantryClass; 64],
    pub Num: i32,
}
impl StubHeapClass_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_InfantryClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StubHeapClass_UnitClass_ {
    pub Items: [*mut UnitClass; 64],
    pub Num: i32,
}
impl StubHeapClass_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_UnitClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StubHeapClass_BuildingClass_ {
    pub Items: [*mut BuildingClass; 64],
    pub Num: i32,
}
impl StubHeapClass_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Num;
    }
    pub unsafe fn Active_Ptr(this: *const Self, mut index: i32) -> *mut c_void {
        return if (((index) >= (0)) && ((index) < ((*this).Num))) {
            ((*this).Items[(index) as usize] as *mut c_void)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl Default for StubHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            StubHeapClass_BuildingClass_ {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseHeapClass {
    pub Items: [*mut HouseClass; 64],
    pub Num: i32,
}
impl Default for HouseHeapClass {
    fn default() -> Self {
        unsafe {
            HouseHeapClass {
                Items: [std::ptr::null_mut(); 64],
                Num: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCFileClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub GameSpeed: i32,
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CommHeaderType {
    pub Pad: [u8; 16],
}
pub type ConnManClass_ConnManTag = i32;
pub const ConnManClass_ConnManTag_CONNECTION_NONE: ConnManClass_ConnManTag = -1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ConnManClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMouseClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
impl Default for SurfaceMonitorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SurfaceMonitorClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MonoClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCMessageBox {
    pub Caption: i32,
}
impl CCMessageBox {
    pub unsafe fn construct(this: *mut Self, mut caption: i32) {
        (&raw mut (*this).Caption).write(caption);
    }
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = std::mem::zeroed();
                CCMessageBox::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_IDLE: EventClass_EventType = 3;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 4;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 5;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 6;
pub const EventClass_EventType_PLACE: EventClass_EventType = 7;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 8;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 9;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 10;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 11;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 12;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 13;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 14;
pub const EventClass_EventType_EXIT: EventClass_EventType = 15;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 16;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 17;
pub const EventClass_EventType_SELL: EventClass_EventType = 18;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
pub const EventClass_EventType_FRAMESYNC: EventClass_EventType = 20;
pub const EventClass_EventType_MESSAGE: EventClass_EventType = 21;
pub const EventClass_EventType_RESPONSE_TIME: EventClass_EventType = 22;
pub const EventClass_EventType_FRAMEINFO: EventClass_EventType = 23;
pub const EventClass_EventType_ARCHIVE: EventClass_EventType = 24;
pub const EventClass_EventType_TIMING: EventClass_EventType = 25;
pub const EventClass_EventType_PROCESS_TIME: EventClass_EventType = 26;
pub const EventClass_EventType_LAST_EVENT: EventClass_EventType = 27;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_53 {
    pub Data: SpecialClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_54 {
    pub Whom: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_55 {
    pub What: i32,
    pub Owner: HousesType,
    pub Where: u32,
    pub Visible: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_56 {
    pub Value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_57 {
    pub Whom: u16,
    pub Mission: MissionType,
    pub Target: u16,
    pub Destination: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_58 {
    pub Whom: u16,
    pub Mission: MissionType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_59 {
    pub Whom: u16,
    pub Where: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_60 {
    pub Whom: u16,
    pub Target: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_61 {
    pub Type: RTTIType,
    pub ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_62 {
    pub Type: RTTIType,
    pub Cell: i16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_63 {
    pub ID: i32,
    pub Cell: i16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_64 {
    pub CRC: u64,
    pub CommandCount: u16,
    pub Delay: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_65 {
    pub DesiredFrameRate: u16,
    pub MaxAhead: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_66 {
    pub AverageTicks: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_52 {
    pub Options: anon_53,
    pub Target: anon_54,
    pub Anim: anon_55,
    pub General: anon_56,
    pub MegaMission: anon_57,
    pub Mission: anon_58,
    pub NavCom: anon_59,
    pub TarCom: anon_60,
    pub Specific: anon_61,
    pub Place: anon_62,
    pub Special: anon_63,
    pub FrameInfo: anon_64,
    pub Timing: anon_65,
    pub ProcessTime: anon_66,
}
impl Default for anon_52 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Frame: u32,
    pub ID: u32,
    pub IsExecuted: u32,
    pub MPlayerID: u8,
    pub Data: anon_52,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__256_ {
    pub Count: i32,
    Head: i32,
    Tail: i32,
    Array: [EventClass; 256],
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            QueueClass_EventClass__256_ {
                Count: 0_i32,
                Head: 0_i32,
                Tail: 0_i32,
                Array: [<EventClass>::default(); 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__2048_ {
    pub Count: i32,
    Head: i32,
    Tail: i32,
    Array: [EventClass; 2048],
}
impl Default for QueueClass_EventClass__2048_ {
    fn default() -> Self {
        unsafe {
            QueueClass_EventClass__2048_ {
                Count: 0_i32,
                Head: 0_i32,
                Tail: 0_i32,
                Array: [<EventClass>::default(); 2048],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tmp_flag_71_SyncCell<T>(T);
impl<T> std::ops::Deref for tmp_flag_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tmp_flag_71_SyncCell<T> {}
unsafe impl<T> Send for tmp_flag_71_SyncCell<T> {}

unsafe fn __static_init_tmp_flag_71() -> tmp_flag_71_SyncCell<i32> {
    tmp_flag_71_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static tmp_flag_71: std::sync::OnceLock<tmp_flag_71_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tmp_flag_71_get() -> &'static i32 {
    &tmp_flag_71.get_or_init(|| unsafe { __static_init_tmp_flag_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tmp_flag_71_get_mut() -> &'static mut i32 {
    let cell = tmp_flag_71.get_or_init(|| unsafe { __static_init_tmp_flag_71() });
    &mut (*(cell as *const tmp_flag_71_SyncCell<i32> as *mut tmp_flag_71_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameCRC_72_SyncCell<T>(T);
impl<T> std::ops::Deref for GameCRC_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameCRC_72_SyncCell<T> {}
unsafe impl<T> Send for GameCRC_72_SyncCell<T> {}

unsafe fn __static_init_GameCRC_72() -> GameCRC_72_SyncCell<u64> {
    GameCRC_72_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static GameCRC_72: std::sync::OnceLock<GameCRC_72_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameCRC_72_get() -> &'static u64 {
    &GameCRC_72.get_or_init(|| unsafe { __static_init_GameCRC_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameCRC_72_get_mut() -> &'static mut u64 {
    let cell = GameCRC_72.get_or_init(|| unsafe { __static_init_GameCRC_72() });
    &mut (*(cell as *const GameCRC_72_SyncCell<u64> as *mut GameCRC_72_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CRC_73_SyncCell<T>(T);
impl<T> std::ops::Deref for CRC_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CRC_73_SyncCell<T> {}
unsafe impl<T> Send for CRC_73_SyncCell<T> {}

unsafe fn __static_init_CRC_73() -> CRC_73_SyncCell<[u64; 32]> {
    CRC_73_SyncCell(unsafe { 
    [
        0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64,
        0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64,
        0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64,
    ]

    })
}

/// The static, initialised exactly once.
pub static CRC_73: std::sync::OnceLock<CRC_73_SyncCell<[u64; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CRC_73_get() -> &'static [u64; 32] {
    &CRC_73.get_or_init(|| unsafe { __static_init_CRC_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CRC_73_get_mut() -> &'static mut [u64; 32] {
    let cell = CRC_73.get_or_init(|| unsafe { __static_init_CRC_73() });
    &mut (*(cell as *const CRC_73_SyncCell<[u64; 32]> as *mut CRC_73_SyncCell<[u64; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorNames_74_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorNames_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorNames_74_SyncCell<T> {}
unsafe impl<T> Send for ColorNames_74_SyncCell<T> {}

unsafe fn __static_init_ColorNames_74() -> ColorNames_74_SyncCell<[*mut c_char; 6]> {
    ColorNames_74_SyncCell(unsafe { 
        [
            (c"Yellow".as_ptr()).cast_mut(),
            (c"Red".as_ptr()).cast_mut(),
            (c"BlueGreen".as_ptr()).cast_mut(),
            (c"Orange".as_ptr()).cast_mut(),
            (c"Green".as_ptr()).cast_mut(),
            (c"Blue".as_ptr()).cast_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ColorNames_74: std::sync::OnceLock<ColorNames_74_SyncCell<[*mut c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorNames_74_get() -> &'static [*mut c_char; 6] {
    &ColorNames_74.get_or_init(|| unsafe { __static_init_ColorNames_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorNames_74_get_mut() -> &'static mut [*mut c_char; 6] {
    let cell = ColorNames_74.get_or_init(|| unsafe { __static_init_ColorNames_74() });
    &mut (*(cell as *const ColorNames_74_SyncCell<[*mut c_char; 6]> as *mut ColorNames_74_SyncCell<[*mut c_char; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetMonoMode_69_SyncCell<T>(T);
impl<T> std::ops::Deref for NetMonoMode_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetMonoMode_69_SyncCell<T> {}
unsafe impl<T> Send for NetMonoMode_69_SyncCell<T> {}

unsafe fn __static_init_NetMonoMode_69() -> NetMonoMode_69_SyncCell<i32> {
    NetMonoMode_69_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static NetMonoMode_69: std::sync::OnceLock<NetMonoMode_69_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetMonoMode_69_get() -> &'static i32 {
    &NetMonoMode_69.get_or_init(|| unsafe { __static_init_NetMonoMode_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetMonoMode_69_get_mut() -> &'static mut i32 {
    let cell = NetMonoMode_69.get_or_init(|| unsafe { __static_init_NetMonoMode_69() });
    &mut (*(cell as *const NetMonoMode_69_SyncCell<i32> as *mut NetMonoMode_69_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMonoMode_70_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMonoMode_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMonoMode_70_SyncCell<T> {}
unsafe impl<T> Send for NewMonoMode_70_SyncCell<T> {}

unsafe fn __static_init_NewMonoMode_70() -> NewMonoMode_70_SyncCell<i32> {
    NewMonoMode_70_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static NewMonoMode_70: std::sync::OnceLock<NewMonoMode_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMonoMode_70_get() -> &'static i32 {
    &NewMonoMode_70.get_or_init(|| unsafe { __static_init_NewMonoMode_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMonoMode_70_get_mut() -> &'static mut i32 {
    let cell = NewMonoMode_70.get_or_init(|| unsafe { __static_init_NewMonoMode_70() });
    &mut (*(cell as *const NewMonoMode_70_SyncCell<i32> as *mut NewMonoMode_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsMono_75_SyncCell<T>(T);
impl<T> std::ops::Deref for IsMono_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsMono_75_SyncCell<T> {}
unsafe impl<T> Send for IsMono_75_SyncCell<T> {}

unsafe fn __static_init_IsMono_75() -> IsMono_75_SyncCell<i32> {
    IsMono_75_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IsMono_75: std::sync::OnceLock<IsMono_75_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsMono_75_get() -> &'static i32 {
    &IsMono_75.get_or_init(|| unsafe { __static_init_IsMono_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsMono_75_get_mut() -> &'static mut i32 {
    let cell = IsMono_75.get_or_init(|| unsafe { __static_init_IsMono_75() });
    &mut (*(cell as *const IsMono_75_SyncCell<i32> as *mut IsMono_75_SyncCell<i32>)).0
}
pub type RetcodeEnum = u32;
pub const RetcodeEnum_RC_NORMAL: RetcodeEnum = 0;
pub const RetcodeEnum_RC_PLAYER_READY: RetcodeEnum = 1;
pub const RetcodeEnum_RC_SCENARIO_MISMATCH: RetcodeEnum = 2;
pub const RetcodeEnum_RC_DOLIST_FULL: RetcodeEnum = 3;
pub const RetcodeEnum_RC_SERIAL_PROCESSED: RetcodeEnum = 4;
pub const RetcodeEnum_RC_PLAYER_LEFT: RetcodeEnum = 5;
pub const RetcodeEnum_RC_HUNG_UP: RetcodeEnum = 6;
pub const RetcodeEnum_RC_NOT_RESPONDING: RetcodeEnum = 7;
pub const RetcodeEnum_RC_CANCEL: RetcodeEnum = 8;
pub unsafe fn Queue_Mission_76(
    mut whom: u16,
    mut mission: MissionType,
    mut target: u16,
    mut destination: u16,
) -> bool {
    if !((unsafe {
        let mut _q: EventClass = std::mem::zeroed();
        EventClass::construct_1(&raw mut _q, whom, mission, target, destination);
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_Options_77() -> bool {
    if !((unsafe {
        let mut _q: EventClass = std::mem::zeroed();
        EventClass::construct_2(&raw mut _q, EventClass_EventType_OPTIONS);
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_Exit_78() -> bool {
    if !((unsafe {
        let mut _q: EventClass = std::mem::zeroed();
        EventClass::construct_2(&raw mut _q, EventClass_EventType_EXIT);
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            &mut _q,
        )
    }) != 0)
    {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Queue_AI_79() {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_26)) != 0) {
        (unsafe { Queue_Playback_80() });
    } else {
        'switch: {
            match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32) } {
                __v if __v == (GameType_GAME_NORMAL as i32) => {
                    (unsafe { Queue_AI_Normal_81() });
                    break 'switch;
                }
                __v if __v == (GameType_GAME_MODEM as i32)
                    || __v == (GameType_GAME_NULL_MODEM as i32)
                    || __v == (GameType_GAME_IPX as i32)
                    || __v == (GameType_GAME_INTERNET as i32) =>
                {
                    (unsafe { Queue_AI_Multiplayer_82() });
                    break 'switch;
                }
                _ => {}
            }
        };
    }
}
pub unsafe fn Queue_AI_Normal_81() {
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count != 0) {
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .IsExecuted = (false as u32);
        if !((unsafe {
            QueueClass_EventClass__2048_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                (unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    )
                }),
            )
        }) != 0)
        {}
        (unsafe {
            QueueClass_EventClass__256_::Next(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_27)) != 0) {
        (unsafe { Queue_Record_83() });
    }
    if !((unsafe {
        Execute_DoList_84(
            1,
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12))).Class).House,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23)) = false;
        return;
    }
    (unsafe { Clean_DoList_85(std::ptr::null_mut()) });
}
pub unsafe fn Queue_AI_Multiplayer_82() {
    let mut timeout_factor: i32 =
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_INTERNET as i32))
        {
            6
        } else {
            1
        };
    let mut net: *mut ConnManClass = std::ptr::null_mut();
    let mut packet: EventClass = std::mem::zeroed();
    let mut multi_packet_buf: *mut c_char = std::ptr::null_mut();
    let mut multi_packet_max: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut rc: RetcodeEnum = 0_u32;
    let mut reconnect_dlg: i32 = 0;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_MODEM as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_NULL_MODEM as i32))
    {
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_IPX as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_INTERNET as i32))
    {
        multi_packet_buf = (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_42));
        multi_packet_max = (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaSize_43));
        net = (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_19))
            as *mut ConnManClass);
    }
    (unsafe { Init_Queue_Mono_91(net) });
    (unsafe { Update_Queue_Mono_92(net, 0) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) == (0)) {
        i = 0;
        'loop_: while ((i) < ((6) - (1))) {
            'for_body: {
                (*their_frame_87_get_mut())[(i) as usize] =
                    (-1_i32 as i64);
                (*their_sent_88_get_mut())[(i) as usize] =
                    0_u16;
                (*their_recv_89_get_mut())[(i) as usize] =
                    0_u16;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_38))
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
        (*my_sent_90_get_mut()) = 0_u16;
        i = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*CRC_73_get_mut())[(i) as usize] = 0_u64;
            }
            i.postfix_inc();
        }
        (unsafe {
            Send_FrameSync_93(
                net,
                ((*my_sent_90_get_mut()) as i32),
            )
        });
        rc = (unsafe {
            Wait_For_Players_94(
                1,
                net,
                (anon_86_MIXFILE_RESEND_DELTA as i32),
                ((anon_86_FRAMESYNC_DLG_TIME as i32) * (timeout_factor)),
                (anon_86_MIXFILE_TIMEOUT as i32),
                multi_packet_buf,
                ((*my_sent_90_get_mut()) as i32),
                (*their_frame_87_get_mut()).as_mut_ptr(),
                (*their_sent_88_get_mut()).as_mut_ptr(),
                (*their_recv_89_get_mut()).as_mut_ptr(),
            )
        });
        if ((rc as i32) != (RetcodeEnum_RC_NORMAL as i32)) {
            if ((rc as i32) == (RetcodeEnum_RC_NOT_RESPONDING as i32)) {
                {
                    let mut __tmp_0: CCMessageBox = std::mem::zeroed();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{
                                CCMessageBox::construct(&raw mut __tmp_0, 0);
                                &mut __tmp_0
                            }),
                            333,
                            0,
                            0,
                            0,
                            false,
                        )
                    })
                };
            } else if ((rc as i32) == (RetcodeEnum_RC_SCENARIO_MISMATCH as i32)) {
                {
                    let mut __tmp_1: CCMessageBox = std::mem::zeroed();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{
                                CCMessageBox::construct(&raw mut __tmp_1, 0);
                                &mut __tmp_1
                            }),
                            681,
                            0,
                            0,
                            0,
                            false,
                        )
                    })
                };
            } else if ((rc as i32) == (RetcodeEnum_RC_DOLIST_FULL as i32)) {
                {
                    let mut __tmp_2: CCMessageBox = std::mem::zeroed();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{
                                CCMessageBox::construct(&raw mut __tmp_2, 0);
                                &mut __tmp_2
                            }),
                            685,
                            0,
                            0,
                            0,
                            false,
                        )
                    })
                };
            }
            (unsafe { Stop_Game_95() });
            return;
        }
        i = 0;
        'loop_: while ((i) < ((6) - (1))) {
            'for_body: {
                (*their_frame_87_get_mut())[(i) as usize] =
                    0_i64;
            }
            i.postfix_inc();
        }
        (unsafe { ConnManClass::Reset_Response_Time(&raw mut (*net)) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
        {
            (unsafe { Process_Send_Period_96(net) });
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) & (127)) == (0)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
        {
            (unsafe { Generate_Process_Time_Event_97(net) });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34)) as i32)
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_35))[(0) as usize]
                    as i32))
            {
                (unsafe {
                    Generate_Real_Timing_Event_98(
                        net,
                        ((*my_sent_90_get_mut()) as i32),
                    )
                });
            }
        } else {
            (unsafe {
                Generate_Timing_Event_99(
                    net,
                    ((*my_sent_90_get_mut()) as i32),
                )
            });
        }
    }
    (unsafe { Compute_Game_CRC_100() });
    (*CRC_73_get_mut())
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) & (31)) as usize] =
        (*GameCRC_72_get_mut());
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
        == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        if !((unsafe { Process_Send_Period_96(net) }) != 0) {
            if ((*IsMono_75_get_mut()) != 0) {
                (unsafe { MonoClass::Disable() });
            };
            return;
        }
    }
    {
        let mut __tmp_3 = (unsafe {
            Send_Packets_101(
                net,
                multi_packet_buf,
                multi_packet_max,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) as i32),
                ((*my_sent_90_get_mut()) as i32),
            )
        });
        (*my_sent_90_get_mut()) =
            (((*my_sent_90_get_mut()) as i32) + __tmp_3) as u16
    };
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) == (0)) {
        if ((*IsMono_75_get_mut()) != 0) {
            (unsafe { MonoClass::Disable() });
        };
        return;
    }
    rc = (unsafe {
        let _net: *mut ConnManClass = net;
        let _dialog_time: i32 = ((unsafe {
            MAX_0(
                (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) })
                    .wrapping_mul(3_u64),
                ((anon_86_FRAMESYNC_DLG_TIME as u64) as u64).wrapping_mul((timeout_factor as u64)),
            )
        }) as i32);
        let _timeout: i32 = ((anon_86_FRAMESYNC_TIMEOUT as i32) * ((timeout_factor) * (2)));
        Wait_For_Players_94(
            0,
            _net,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) << (3)) as i32),
            _dialog_time,
            _timeout,
            multi_packet_buf,
            ((*my_sent_90_get_mut()) as i32),
            (*their_frame_87_get_mut()).as_mut_ptr(),
            (*their_sent_88_get_mut()).as_mut_ptr(),
            (*their_recv_89_get_mut()).as_mut_ptr(),
        )
    });
    if ((rc as i32) != (RetcodeEnum_RC_NORMAL as i32)) {
        if ((rc as i32) == (RetcodeEnum_RC_NOT_RESPONDING as i32)) {
            {
                let mut __tmp_4: CCMessageBox = std::mem::zeroed();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            CCMessageBox::construct(&raw mut __tmp_4, 0);
                            &mut __tmp_4
                        }),
                        333,
                        0,
                        0,
                        0,
                        false,
                    )
                })
            };
        } else if ((rc as i32) == (RetcodeEnum_RC_SCENARIO_MISMATCH as i32)) {
            {
                let mut __tmp_5: CCMessageBox = std::mem::zeroed();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            CCMessageBox::construct(&raw mut __tmp_5, 0);
                            &mut __tmp_5
                        }),
                        681,
                        0,
                        0,
                        0,
                        false,
                    )
                })
            };
        } else if ((rc as i32) == (RetcodeEnum_RC_DOLIST_FULL as i32)) {
            {
                let mut __tmp_6: CCMessageBox = std::mem::zeroed();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            CCMessageBox::construct(&raw mut __tmp_6, 0);
                            &mut __tmp_6
                        }),
                        685,
                        0,
                        0,
                        0,
                        false,
                    )
                })
            };
        }
        (unsafe { Stop_Game_95() });
        return;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_27)) != 0) {
        (unsafe { Queue_Record_83() });
    }
    if !((unsafe {
        Execute_DoList_84(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_32)),
            HousesType_HOUSE_MULTI1,
            net,
            std::ptr::null_mut(),
            (*their_frame_87_get_mut()).as_mut_ptr(),
            (*their_sent_88_get_mut()).as_mut_ptr(),
            (*their_recv_89_get_mut()).as_mut_ptr(),
        )
    }) != 0)
    {
        (unsafe { Stop_Game_95() });
        return;
    }
    (unsafe { Clean_DoList_85(net) });
    if ((*IsMono_75_get_mut()) != 0) {
        (unsafe { MonoClass::Disable() });
    }
}
pub type anon_86 = u32;
pub const anon_86_MIXFILE_RESEND_DELTA: anon_86 = 120;
pub const anon_86_MIXFILE_TIMEOUT: anon_86 = 3600;
pub const anon_86_FRAMESYNC_DLG_TIME: anon_86 = 180;
pub const anon_86_FRAMESYNC_TIMEOUT: anon_86 = 1500;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct their_frame_87_SyncCell<T>(T);
impl<T> std::ops::Deref for their_frame_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for their_frame_87_SyncCell<T> {}
unsafe impl<T> Send for their_frame_87_SyncCell<T> {}

unsafe fn __static_init_their_frame_87() -> their_frame_87_SyncCell<[i64; 5]> {
    their_frame_87_SyncCell(unsafe {  [0_i64; 5] 
    })
}

/// The static, initialised exactly once.
pub static their_frame_87: std::sync::OnceLock<their_frame_87_SyncCell<[i64; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn their_frame_87_get() -> &'static [i64; 5] {
    &their_frame_87.get_or_init(|| unsafe { __static_init_their_frame_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn their_frame_87_get_mut() -> &'static mut [i64; 5] {
    let cell = their_frame_87.get_or_init(|| unsafe { __static_init_their_frame_87() });
    &mut (*(cell as *const their_frame_87_SyncCell<[i64; 5]> as *mut their_frame_87_SyncCell<[i64; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct their_sent_88_SyncCell<T>(T);
impl<T> std::ops::Deref for their_sent_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for their_sent_88_SyncCell<T> {}
unsafe impl<T> Send for their_sent_88_SyncCell<T> {}

unsafe fn __static_init_their_sent_88() -> their_sent_88_SyncCell<[u16; 5]> {
    their_sent_88_SyncCell(unsafe {  [0_u16; 5] 
    })
}

/// The static, initialised exactly once.
pub static their_sent_88: std::sync::OnceLock<their_sent_88_SyncCell<[u16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn their_sent_88_get() -> &'static [u16; 5] {
    &their_sent_88.get_or_init(|| unsafe { __static_init_their_sent_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn their_sent_88_get_mut() -> &'static mut [u16; 5] {
    let cell = their_sent_88.get_or_init(|| unsafe { __static_init_their_sent_88() });
    &mut (*(cell as *const their_sent_88_SyncCell<[u16; 5]> as *mut their_sent_88_SyncCell<[u16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct their_recv_89_SyncCell<T>(T);
impl<T> std::ops::Deref for their_recv_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for their_recv_89_SyncCell<T> {}
unsafe impl<T> Send for their_recv_89_SyncCell<T> {}

unsafe fn __static_init_their_recv_89() -> their_recv_89_SyncCell<[u16; 5]> {
    their_recv_89_SyncCell(unsafe {  [0_u16; 5] 
    })
}

/// The static, initialised exactly once.
pub static their_recv_89: std::sync::OnceLock<their_recv_89_SyncCell<[u16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn their_recv_89_get() -> &'static [u16; 5] {
    &their_recv_89.get_or_init(|| unsafe { __static_init_their_recv_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn their_recv_89_get_mut() -> &'static mut [u16; 5] {
    let cell = their_recv_89.get_or_init(|| unsafe { __static_init_their_recv_89() });
    &mut (*(cell as *const their_recv_89_SyncCell<[u16; 5]> as *mut their_recv_89_SyncCell<[u16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct my_sent_90_SyncCell<T>(T);
impl<T> std::ops::Deref for my_sent_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for my_sent_90_SyncCell<T> {}
unsafe impl<T> Send for my_sent_90_SyncCell<T> {}

unsafe fn __static_init_my_sent_90() -> my_sent_90_SyncCell<u16> {
    my_sent_90_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static my_sent_90: std::sync::OnceLock<my_sent_90_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn my_sent_90_get() -> &'static u16 {
    &my_sent_90.get_or_init(|| unsafe { __static_init_my_sent_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn my_sent_90_get_mut() -> &'static mut u16 {
    let cell = my_sent_90.get_or_init(|| unsafe { __static_init_my_sent_90() });
    &mut (*(cell as *const my_sent_90_SyncCell<u16> as *mut my_sent_90_SyncCell<u16>)).0
}
pub unsafe fn Wait_For_Players_94(
    mut first_time: i32,
    mut net: *mut ConnManClass,
    mut resend_delta: i32,
    mut dialog_time: i32,
    mut timeout: i32,
    mut multi_packet_buf: *mut c_char,
    mut my_sent: i32,
    mut their_frame: *mut i64,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> RetcodeEnum {
    let mut event: *mut EventClass = std::ptr::null_mut();
    let mut packetlen: i32 = 0_i32;
    let mut id: i32 = 0_i32;
    let mut messages_this_loop: i32 = 0_i32;
    let mut num_ready: i32 = 0_i32;
    let mut retry_timer: CountDownTimerClass = std::mem::zeroed();
    let mut dialog_timer: CountDownTimerClass = std::mem::zeroed();
    let mut timeout_timer: CountDownTimerClass = std::mem::zeroed();
    let mut reconnect_dlg: i32 = 0;
    let mut input: u16 = 0_u16;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut rc: RetcodeEnum = 0_u32;
    num_ready = 0;
    (unsafe {
        CountDownTimerClass::Set(&raw mut retry_timer, (resend_delta as i64), (true as i32))
    });
    (unsafe {
        CountDownTimerClass::Set(&raw mut dialog_timer, (dialog_time as i64), (true as i32))
    });
    (unsafe { CountDownTimerClass::Set(&raw mut timeout_timer, (timeout as i64), (true as i32)) });
    'loop_: while true {
        (unsafe { Update_Queue_Mono_92(net, 2) });
        if !((unsafe { CountDownTimerClass::Time(&raw const retry_timer) }) != 0) {
            (unsafe {
                CountDownTimerClass::Set(&raw mut retry_timer, (resend_delta as i64), (true as i32))
            });
            (unsafe { Update_Queue_Mono_92(net, 3) });
            (unsafe { Send_FrameSync_93(net, my_sent) });
        }
        (unsafe { ConnManClass::Service(&raw mut (*net)) });
        if (!((unsafe { CountDownTimerClass::Time(&raw const dialog_timer) }) != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_45)) as i32)
                == (SpecialDialogType_SDLG_NONE as i32))
        {
            if ((unsafe {
                Process_Reconnect_Dialog_102(
                    (&mut timeout_timer as *mut CountDownTimerClass),
                    their_frame,
                    (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }),
                    (((first_time) == (0)) as i32),
                    (((reconnect_dlg) == (0)) as i32),
                )
            }) != 0)
            {
                return (RetcodeEnum_RC_CANCEL);
            }
            reconnect_dlg = 1;
        }
        if !((unsafe { CountDownTimerClass::Time(&raw const timeout_timer) }) != 0) {
            if (first_time != 0) {
                return (RetcodeEnum_RC_NOT_RESPONDING);
            } else {
                (unsafe { Update_Queue_Mono_92(net, 4) });
                if ((unsafe { Handle_Timeout_103(net, their_frame, their_sent, their_recv) }) != 0)
                {
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                            true,
                        )
                    });
                    (unsafe {
                        MapClass::Render(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                        )
                    });
                    (unsafe {
                        CountDownTimerClass::Set(
                            &raw mut retry_timer,
                            (resend_delta as i64),
                            (true as i32),
                        )
                    });
                    (unsafe {
                        CountDownTimerClass::Set(
                            &raw mut dialog_timer,
                            (dialog_time as i64),
                            (true as i32),
                        )
                    });
                    (unsafe {
                        CountDownTimerClass::Set(
                            &raw mut timeout_timer,
                            (timeout as i64),
                            (true as i32),
                        )
                    });
                } else {
                    return (RetcodeEnum_RC_NOT_RESPONDING);
                }
            }
        }
        messages_this_loop = 0;
        'loop__2: while ((messages_this_loop.postfix_inc()) < (5))
            && ((unsafe {
                ConnManClass::Get_Private_Message(
                    &raw mut (*net),
                    multi_packet_buf,
                    (&mut packetlen as *mut i32),
                    (&mut id as *mut i32),
                )
            }) != 0)
        {
            (unsafe { Update_Queue_Mono_92(net, 5) });
            event = (multi_packet_buf as *mut EventClass);
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                == (GameType_GAME_MODEM as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                    == (GameType_GAME_NULL_MODEM as i32))
            {
                rc = (unsafe { Process_Serial_Packet_104(multi_packet_buf, first_time) });
                if ((rc as i32) == (RetcodeEnum_RC_SERIAL_PROCESSED as i32)) {
                    (unsafe { ConnManClass::Service(&raw mut (*net)) });
                    (unsafe {
                        CountDownTimerClass::Set(
                            &raw mut retry_timer,
                            (resend_delta as i64),
                            (true as i32),
                        )
                    });
                    (unsafe {
                        CountDownTimerClass::Set(
                            &raw mut dialog_timer,
                            (dialog_time as i64),
                            (true as i32),
                        )
                    });
                    (unsafe {
                        CountDownTimerClass::Set(
                            &raw mut timeout_timer,
                            (timeout as i64),
                            (true as i32),
                        )
                    });
                    continue 'loop__2;
                } else if ((rc as i32) == (RetcodeEnum_RC_PLAYER_LEFT as i32)) {
                    if (first_time != 0) {
                        num_ready.postfix_inc();
                    }
                    break;
                } else if ((rc as i32) == (RetcodeEnum_RC_HUNG_UP as i32)) {
                    return (RetcodeEnum_RC_NOT_RESPONDING);
                } else if ((rc as i32) != (RetcodeEnum_RC_NORMAL as i32)) {
                    break;
                }
            }
            rc = (unsafe {
                Process_Receive_Packet_105(
                    net,
                    multi_packet_buf,
                    id,
                    packetlen,
                    their_frame,
                    their_sent,
                    their_recv,
                )
            });
            if ((rc as i32) == (RetcodeEnum_RC_PLAYER_READY as i32)) {
                num_ready.postfix_inc();
            } else if ((rc as i32) == (RetcodeEnum_RC_SCENARIO_MISMATCH as i32)) {
                return (RetcodeEnum_RC_SCENARIO_MISMATCH);
            } else if ((rc as i32) == (RetcodeEnum_RC_DOLIST_FULL as i32)) {
                return (RetcodeEnum_RC_DOLIST_FULL);
            }
            (unsafe { ConnManClass::Service(&raw mut (*net)) });
        }
        (unsafe {
            Print_Framesync_Values_106(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as i64),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)),
                (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }),
                their_recv,
                their_sent,
                (my_sent as u16),
            )
        });
        if (first_time != 0) {
            if ((num_ready)
                >= (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
            {
                break;
            }
        } else {
            if ((unsafe {
                Can_Advance_107(
                    net,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) as i32),
                    their_frame,
                    their_sent,
                    their_recv,
                )
            }) != 0)
            {
                break;
            }
        }
        (unsafe { Call_Back_108() });
        if ((!(first_time != 0))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_45)) as i32)
                == (SpecialDialogType_SDLG_NONE as i32)))
            && ((reconnect_dlg) == (0))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_20))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_21))
                        as *mut GraphicViewPortClass),
                    1,
                )
            });
            (unsafe {
                MapClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_109(&mut input) });
            }
            (unsafe {
                MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)))
            });
        }
    }
    if (reconnect_dlg != 0) {
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)),
                true,
            )
        });
        (unsafe {
            MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)))
        });
    }
    return (RetcodeEnum_RC_NORMAL);
}
pub unsafe fn Generate_Timing_Event_99(mut net: *mut ConnManClass, mut my_sent: i32) {
    let mut resp_time: u64 = 0_u64;
    let mut ev: EventClass = std::mem::zeroed();
    resp_time = (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) });
    if ((my_sent) > (5)) {
        (unsafe {
            let _retry: u64 = (resp_time).wrapping_add(10_u64);
            let _timeout: u64 = ((resp_time).wrapping_mul(4_u64)).wrapping_add(15_u64);
            ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34)) as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_35))[(0) as usize]
                as i32))
        {
            ev.Type = EventClass_EventType_RESPONSE_TIME;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
                == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
            {
                ev.Data.FrameInfo.Delay = ((unsafe {
                    let _a: u64 = (((((resp_time).wrapping_div(8_u64)).wrapping_add(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                            .wrapping_sub(1_u64)),
                    ))
                    .wrapping_div(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30)),
                    ))
                    .wrapping_mul(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30)),
                    ));
                    let _b: u64 =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                            .wrapping_mul(2_u64));
                    MAX_0(_a, _b)
                }) as u8);
                let mut flip: [c_char; 128] = [(0 as c_char); 128];
                (unsafe {
                    cnc_sprintf(
                        flip.as_mut_ptr(),
                        c"C&C95 - Generating timing packet - MaxAhead = %d frames\n".as_ptr(),
                        Box::new([(ev.Data.FrameInfo.Delay as i32).into()]),
                    )
                });
                (unsafe { CCDebugString_111((flip.as_mut_ptr()).cast_const()) });
            } else {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                    == (GameType_GAME_MODEM as i32))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                        == (GameType_GAME_NULL_MODEM as i32))
                {
                    ev.Data.FrameInfo.Delay =
                        ((unsafe { MAX_0(((resp_time).wrapping_div(8_u64)), 5_u64) }) as u8);
                } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                    == (GameType_GAME_IPX as i32))
                    || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                        == (GameType_GAME_INTERNET as i32))
                {
                    ev.Data.FrameInfo.Delay =
                        ((unsafe { MAX_0(((resp_time).wrapping_div(8_u64)), 2_u64) }) as u8);
                }
            }
            (unsafe {
                QueueClass_EventClass__256_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    &ev,
                )
            });
        }
    }
}
pub unsafe fn Generate_Real_Timing_Event_98(mut net: *mut ConnManClass, mut my_sent: i32) {
    let mut resp_time: u64 = 0_u64;
    let mut ev: EventClass = std::mem::zeroed();
    let mut highest_ticks: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut specified_frame_rate: i32 = 0_i32;
    let mut maxahead: i32 = 0_i32;
    if ((my_sent) < (5)) {
        return;
    }
    highest_ticks = 0;
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33))) {
        'for_body: {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_38))
                [(i) as usize])
                == (-1_i32))
            {
                return;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_38))
                [(i) as usize])
                > (highest_ticks))
            {
                highest_ticks =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_38))
                        [(i) as usize];
            }
        }
        i.postfix_inc();
    }
    if ((highest_ticks) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)) = 60;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)) =
            ((60) / (highest_ticks));
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_18)).GameSpeed) == (0)) {
        specified_frame_rate = 60;
    } else {
        specified_frame_rate =
            ((60) / ((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_18)).GameSpeed));
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)) = (unsafe {
        MIN_2(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)),
            specified_frame_rate,
        )
    });
    resp_time = (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) });
    maxahead = ((((resp_time).wrapping_mul(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)) as u64),
    ))
    .wrapping_div((((2) * (60)) as u64))) as i32);
    maxahead = ((((((maxahead as u64)
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
    .wrapping_sub(1_u64))
    .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
    .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
        as i32);
    maxahead = (unsafe {
        MAX_1(
            maxahead,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30)) as i32) * (3)),
        )
    });
    ev.Type = EventClass_EventType_TIMING;
    ev.Data.Timing.DesiredFrameRate =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)) as u16);
    ev.Data.Timing.MaxAhead = (maxahead as u16);
    (unsafe {
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            &ev,
        )
    });
    (unsafe {
        let _retry: u64 = (resp_time).wrapping_add(10_u64);
        let _timeout: u64 = ((resp_time).wrapping_mul(4_u64)).wrapping_add(15_u64);
        ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
    });
}
pub unsafe fn Generate_Process_Time_Event_97(mut net: *mut ConnManClass) {
    let mut ev: EventClass = std::mem::zeroed();
    let mut avgticks: i32 = 0_i32;
    let mut resp_time: u64 = 0_u64;
    resp_time = (unsafe { ConnManClass::Response_Time(&raw const (*(net).cast_const())) });
    (unsafe {
        let _retry: u64 = (resp_time).wrapping_add(10_u64);
        let _timeout: u64 = ((resp_time).wrapping_mul(4_u64)).wrapping_add(15_u64);
        ConnManClass::Set_Timing(&raw mut (*net), _retry, -1_i32, _timeout)
    });
    if ((*IsMono_75_get_mut()) != 0) {
        (unsafe { MonoClass::Enable() });
        (unsafe { Mono_Set_Cursor_112(0, 23) });
        (unsafe {
            Mono_Printf_113(
                c"Processing Ticks:%03d Frames:%03d\n".as_ptr(),
                Box::new([
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_40)).into(),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_41)).into(),
                ]),
            )
        });
        (unsafe { MonoClass::Disable() });
    }
    avgticks = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_40))
        / (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_41)));
    ev.Type = EventClass_EventType_PROCESS_TIME;
    ev.Data.ProcessTime.AverageTicks = (avgticks as u16);
    let mut flip: [c_char; 128] = [(0 as c_char); 128];
    (unsafe {
        cnc_sprintf(
            flip.as_mut_ptr(),
            c"C&C95 - Sending PROCESS_TIME packet of %04x ticks\n".as_ptr(),
            Box::new([(ev.Data.ProcessTime.AverageTicks as i32).into()]),
        )
    });
    (unsafe { CCDebugString_111((flip.as_mut_ptr()).cast_const()) });
    (unsafe {
        QueueClass_EventClass__256_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            &ev,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_40)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_41)) = 0;
}
pub unsafe fn Process_Send_Period_96(mut net: *mut ConnManClass) -> i32 {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u64)
        != (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u64).wrapping_add(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                .wrapping_sub(1_u64)),
        ))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30)))))
    {
        (unsafe { ConnManClass::Service(&raw mut (*net)) });
        if ((*IsMono_75_get_mut()) != 0) {
            (unsafe { MonoClass::Disable() });
        }
        return (0);
    }
    return (1);
}
pub unsafe fn Send_Packets_101(
    mut net: *mut ConnManClass,
    mut multi_packet_buf: *mut c_char,
    mut multi_packet_max: i32,
    mut max_ahead: i32,
    mut my_sent: i32,
) -> i32 {
    let mut cap: i32 = 0_i32;
    let mut do_once: i32 = 0_i32;
    let mut ack_req: i32 = 0_i32;
    let mut packetlen: i32 = 0_i32;
    if ((unsafe { ConnManClass::Private_Num_Send(&raw const (*(net).cast_const())) }) >= (4)) {
        cap = 0;
        do_once = 1;
    } else if ((unsafe { ConnManClass::Private_Num_Send(&raw const (*(net).cast_const())) }) >= (2))
    {
        cap = 5;
        do_once = 1;
    } else {
        cap = (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count;
        do_once = 0;
    }
    if ((cap) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count)) {
        cap = (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count;
    }
    if ((cap)
        > (((256) * (8)) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count)))
    {
        cap = (((256) * (8)) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count));
    }
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_INTERNET as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_MODEM as i32)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_NULL_MODEM as i32))
    {
        cap = (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count;
        do_once = 0;
    }
    'loop_: while true {
        (unsafe { Update_Queue_Mono_92(net, 1) });
        if (((cap) == (0))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count) == (0)))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33)) == (1))
        {
            ack_req = 0;
        } else {
            ack_req = 1;
        }
        packetlen = (unsafe {
            Build_Send_Packet_114(
                (multi_packet_buf as *mut c_void),
                multi_packet_max,
                max_ahead,
                my_sent,
                cap,
            )
        });
        (unsafe {
            ConnManClass::Send_Private_Message(
                &raw mut (*net),
                (multi_packet_buf as *mut c_void),
                packetlen,
                ack_req,
            )
        });
        (unsafe { ConnManClass::Service(&raw mut (*net)) });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count) == (0))
            || (do_once != 0)
        {
            break;
        }
    }
    return (cap);
}
pub unsafe fn Send_FrameSync_93(mut net: *mut ConnManClass, mut cmd_count: i32) {
    let mut packet: EventClass = std::mem::zeroed();
    {
        let mut __tmp_7 = { ((&mut packet as *mut EventClass) as *mut c_void) };
        let mut byte_0 = __tmp_7 as *mut u8;
        for offset in 0..::std::mem::size_of::<EventClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_7
    };
    packet.Type = EventClass_EventType_FRAMESYNC;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
        == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        packet.Frame = (((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u64)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31))))
        .wrapping_add(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                .wrapping_sub(1_u64)),
        ))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
            as u32);
    } else {
        packet.Frame = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u64)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31))))
            as u32);
    }
    packet.ID = ((unsafe {
        HouseHeapClass::ID(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12)),
        )
    }) as u32);
    packet.MPlayerID = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34));
    packet.Data.FrameInfo.CRC = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_24));
    packet.Data.FrameInfo.CommandCount = (cmd_count as u16);
    packet.Data.FrameInfo.Delay =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31)) as u8);
    (unsafe {
        ConnManClass::Send_Private_Message(
            &raw mut (*net),
            ((&mut packet as *mut EventClass) as *mut c_void),
            (((::std::mem::offset_of!(EventClass, Data) as usize)
                .wrapping_add((::std::mem::size_of::<anon_64>() as usize))) as i32),
            0,
        )
    });
    return;
}
pub unsafe fn Process_Receive_Packet_105(
    mut net: *mut ConnManClass,
    mut multi_packet_buf: *mut c_char,
    mut id: i32,
    mut packetlen: i32,
    mut their_frame: *mut i64,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> RetcodeEnum {
    let mut event: *mut EventClass = std::ptr::null_mut();
    let mut index: i32 = 0_i32;
    let mut retcode: RetcodeEnum = RetcodeEnum_RC_NORMAL;
    let mut i: i32 = 0_i32;
    event = (multi_packet_buf as *mut EventClass);
    index = (unsafe { ConnManClass::Connection_Index(&raw const (*(net).cast_const()), id) });
    if ((*their_frame.offset((index) as isize))
        < ((((std::ptr::read_unaligned(event)).Frame as i32) - ((std::ptr::read_unaligned(event)).Data.FrameInfo.Delay as i32)) as i64))
    {
        if ((*their_frame.offset((index) as isize)) == (-1_i32 as i64)) {
            retcode = RetcodeEnum_RC_PLAYER_READY;
        }
        (*their_frame.offset((index) as isize)) =
            ((((std::ptr::read_unaligned(event)).Frame as i32) - ((std::ptr::read_unaligned(event)).Data.FrameInfo.Delay as i32)) as i64);
    }
    if (((std::ptr::read_unaligned(event)).Data.FrameInfo.CommandCount as i32)
        > ((*their_sent.offset((index) as isize)) as i32))
    {
        (*their_sent.offset((index) as isize)) = (std::ptr::read_unaligned(event)).Data.FrameInfo.CommandCount;
    }
    if (((std::ptr::read_unaligned(event)).Type as i32) != (EventClass_EventType_FRAMESYNC as i32)) {
        i = (unsafe {
            Breakup_Receive_Packet_115((multi_packet_buf as *mut c_void), packetlen)
        });
        if ((i) == (-1_i32)) {
            return (RetcodeEnum_RC_DOLIST_FULL);
        }
        if (((std::ptr::read_unaligned(event)).Type as i32) == (EventClass_EventType_FRAMEINFO as i32)) && ((i) > (0)) {
            i.postfix_dec();
        }
        (*their_recv.offset((index) as isize)) =
            (((*their_recv.offset((index) as isize)) as i32) + i) as u16;
    } else if (((std::ptr::read_unaligned(event)).Data.FrameInfo.CRC)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_24)))
    {
        return (RetcodeEnum_RC_SCENARIO_MISMATCH);
    }
    return (retcode);
}
pub unsafe fn Process_Serial_Packet_104(
    mut multi_packet_buf: *mut c_char,
    mut first_time: i32,
) -> RetcodeEnum {
    multi_packet_buf;
    first_time;
    return (RetcodeEnum_RC_NORMAL);
}
pub unsafe fn Can_Advance_107(
    mut net: *mut ConnManClass,
    mut max_ahead: i32,
    mut their_frame: *mut i64,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> i32 {
    let mut their_oldest_frame: i64 = 0_i64;
    let mut count_ok: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33)) == (1)) {
        return (1);
    }
    their_oldest_frame =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) + (1000)) as i64);
    i = 0;
    'loop_: while ((i)
        < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
    {
        'for_body: {
            if ((*their_frame.offset((i) as isize)) < (their_oldest_frame)) {
                their_oldest_frame = (*their_frame.offset((i) as isize));
            }
        }
        i.postfix_inc();
    }
    count_ok = 1;
    i = 0;
    'loop_: while ((i)
        < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
    {
        'for_body: {
            if (((*their_recv.offset((i) as isize)) as i32)
                < ((*their_sent.offset((i) as isize)) as i32))
            {
                count_ok = 0;
                break 'loop_;
            }
        }
        i.postfix_inc();
    }
    if (count_ok != 0)
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as i64)
            < ((their_oldest_frame) + (max_ahead as i64)))
    {
        return (1);
    }
    return (0);
}
pub unsafe fn Process_Reconnect_Dialog_102(
    mut timeout_timer: *mut CountDownTimerClass,
    mut their_frame: *mut i64,
    mut num_conn: i32,
    mut reconn: i32,
    mut fresh: i32,
) -> i32 {
    let mut new_time: i32 = 0_i32;
    let mut oldest_index: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    new_time = (((unsafe { CountDownTimerClass::Time(&raw const (*(timeout_timer).cast_const())) })
        / (60_i64)) as i32);
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_22)).SurfacesRestored != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_22)).SurfacesRestored = 0;
        fresh = (true as i32);
    }
    if (fresh != 0)
        || ((new_time) != (*displayed_time_116_get_mut()))
    {
        if (reconn != 0) {
            j = 2147483647;
            oldest_index = 0;
            i = 0;
            'loop_: while ((i) < (num_conn)) {
                'for_body: {
                    if ((*their_frame.offset((i) as isize)) < (j as i64)) {
                        j = ((*their_frame.offset((i) as isize)) as i32);
                        oldest_index = i;
                    }
                }
                i.postfix_inc();
            }
        }
        (unsafe { Net_Reconnect_Dialog_117(reconn, fresh, oldest_index, new_time) });
    }
    (*displayed_time_116_get_mut()) = new_time;
    if ((unsafe { Check_Key_118() }) != 0) {
        if ((unsafe { Get_Key_Num_119() }) == (27)) {
            return (1);
        }
    }
    return (0);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct displayed_time_116_SyncCell<T>(T);
impl<T> std::ops::Deref for displayed_time_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for displayed_time_116_SyncCell<T> {}
unsafe impl<T> Send for displayed_time_116_SyncCell<T> {}

unsafe fn __static_init_displayed_time_116() -> displayed_time_116_SyncCell<i32> {
    displayed_time_116_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static displayed_time_116: std::sync::OnceLock<displayed_time_116_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn displayed_time_116_get() -> &'static i32 {
    &displayed_time_116.get_or_init(|| unsafe { __static_init_displayed_time_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn displayed_time_116_get_mut() -> &'static mut i32 {
    let cell = displayed_time_116.get_or_init(|| unsafe { __static_init_displayed_time_116() });
    &mut (*(cell as *const displayed_time_116_SyncCell<i32> as *mut displayed_time_116_SyncCell<i32>)).0
}
pub unsafe fn Handle_Timeout_103(
    mut net: *mut ConnManClass,
    mut their_frame: *mut i64,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> i32 {
    let mut oldest_index: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut id: i32 = 0_i32;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_MODEM as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_NULL_MODEM as i32))
    {
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_IPX as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            == (GameType_GAME_INTERNET as i32))
    {
        j = 2147483647;
        oldest_index = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }))
        {
            'for_body: {
                if ((*their_frame.offset((i) as isize)) < (j as i64)) {
                    j = ((*their_frame.offset((i) as isize)) as i32);
                    oldest_index = i;
                }
            }
            i.postfix_inc();
        }
        id = (unsafe {
            ConnManClass::Connection_ID(&raw const (*(net).cast_const()), oldest_index)
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33)) == (2))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
                == (GameType_GAME_INTERNET as i32)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_48)))
        {
            (unsafe { Register_Game_End_Time_120() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionLost_49)) = true;
            (unsafe { Send_Statistics_Packet_121() });
        }
        if ((id) != (ConnManClass_ConnManTag_CONNECTION_NONE as i32)) {
            i = oldest_index;
            'loop_: while ((i)
                < ((unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) })
                    - (1)))
            {
                'for_body: {
                    (*their_frame.offset((i) as isize)) =
                        (*their_frame.offset(((i) + (1)) as isize));
                    (*their_sent.offset((i) as isize)) = (*their_sent.offset(((i) + (1)) as isize));
                    (*their_recv.offset((i) as isize)) = (*their_recv.offset(((i) + (1)) as isize));
                }
                i.postfix_inc();
            }
            (unsafe {
                CCDebugString_111(c"C&C95 = Destroying connection due to time out\n".as_ptr())
            });
            (unsafe { Destroy_Connection_122(id, 1) });
        }
    }
    return (1);
}
pub unsafe fn Stop_Game_95() {
    (unsafe { CCDebugString_111(c"C&C95 - In Stop_Game.\n".as_ptr()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23)) = false;
    if ((*IsMono_75_get_mut()) != 0) {
        (unsafe { MonoClass::Disable() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_INTERNET as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionLost_49)) = true;
        (unsafe { CCDebugString_111(c"C&C95 - About to send statistics packet.\n".as_ptr()) });
        (unsafe { Register_Game_End_Time_120() });
        (unsafe { Send_Statistics_Packet_121() });
        (unsafe { CCDebugString_111(c"C&C95 - Returned from sending stats packet.\n".as_ptr()) });
    };
    return;
}
pub unsafe fn Build_Send_Packet_114(
    mut buf: *mut c_void,
    mut bufsize: i32,
    mut frame_delay: i32,
    mut num_cmds: i32,
    mut cap: i32,
) -> i32 {
    let mut size: i32 = 0;
    let mut finfo: *mut EventClass = std::ptr::null_mut();
    finfo = (buf as *mut EventClass);
    (*finfo).Type = EventClass_EventType_FRAMEINFO;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
        == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        (*finfo).Frame = (((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11))
            + (frame_delay)) as u64)
            .wrapping_add(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                    .wrapping_sub(1_u64)),
            ))
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
            as u32);
    } else {
        (*finfo).Frame =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) + (frame_delay)) as u32);
    }
    (*finfo).ID = ((unsafe {
        HouseHeapClass::ID(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12)),
        )
    }) as u32);
    (*finfo).MPlayerID = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34));
    (*finfo).Data.FrameInfo.CRC = (*GameCRC_72_get_mut());
    (*finfo).Data.FrameInfo.CommandCount = (num_cmds as u16);
    (*finfo).Data.FrameInfo.Delay = (frame_delay as u8);
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
        == (CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP as i32))
    {
        size =
            ((size as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize))) as i32;
    } else {
        size = ((size as usize).wrapping_add(
            (((::std::mem::offset_of!(EventClass, Data) as usize)
                .wrapping_add((::std::mem::size_of::<anon_64>() as usize))) as usize),
        )) as i32;
    }
    'switch: {
        match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32) } {
            __v if __v == ((CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP) as i32) => {
                size =
                    (unsafe { Add_Uncompressed_Events_123(buf, bufsize, frame_delay, size, cap) });
                break 'switch;
            }
            __v if __v == ((CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP) as i32)
                || __v == ((CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP) as i32) =>
            {
                size = (unsafe { Add_Compressed_Events_124(buf, bufsize, frame_delay, size, cap) });
                break 'switch;
            }
            _ => {
                size = 0;
                break 'switch;
            }
        }
    };
    return (size);
}
pub unsafe fn Add_Uncompressed_Events_123(
    mut buf: *mut c_void,
    mut bufsize: i32,
    mut frame_delay: i32,
    mut size: i32,
    mut cap: i32,
) -> i32 {
    let mut num: i32 = 0;
    let mut ev_size: i32 = 0_i32;
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count != 0)
        && ((num) < (cap))
    {
        ev_size = (::std::mem::size_of::<EventClass>() as i32);
        if (((size) + (ev_size)) > (bufsize)) {
            return (size);
        }
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .Frame =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) + (frame_delay)) as u32);
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .ID = ((unsafe {
            HouseHeapClass::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12)),
            )
        }) as u32);
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .MPlayerID = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34));
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .IsExecuted = 0_u32;
        if !((unsafe {
            QueueClass_EventClass__2048_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                (unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    )
                }),
            )
        }) != 0)
        {
            return (size);
        }
        {
            let mut __tmp_8 =
                { ((buf as *mut c_char).offset((size) as isize) as *mut c_void) };
            let mut __tmp_9 = {
                ((unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    )
                }) as *const c_void)
            };
            if ::std::mem::size_of::<EventClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_9,
                    __tmp_8,
                    ::std::mem::size_of::<EventClass>(),
                )
            }
            __tmp_8
        };
        size =
            ((size as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize))) as i32;
        num.postfix_inc();
        (unsafe {
            QueueClass_EventClass__256_::Next(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        });
    }
    return (size);
}
pub unsafe fn Add_Compressed_Events_124(
    mut buf: *mut c_void,
    mut bufsize: i32,
    mut frame_delay: i32,
    mut size: i32,
    mut cap: i32,
) -> i32 {
    let mut num: i32 = 0;
    let mut eventtype: EventClass_EventType = 0_u8;
    let mut prevevent: EventClass = std::mem::zeroed();
    let mut datasize: i32 = 0_i32;
    let mut storedsize: i32 = 0_i32;
    let mut unitsptr: *mut u8 = std::ptr::null_mut();
    let mut numunits: u8 = 0_u8;
    let mut missiondup: bool = false;
    {
        let mut __tmp_10 = { ((&mut prevevent as *mut EventClass) as *mut c_void) };
        let mut byte_0 = __tmp_10 as *mut u8;
        for offset in 0..::std::mem::size_of::<EventClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_10
    };
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)).Count != 0)
        && ((num) < (cap))
    {
        eventtype = (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .Type;
        datasize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_50))
            [(eventtype) as usize] as i32);
        storedsize = (((datasize as usize)
            .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize)))
            as i32);
        if ((prevevent.Type as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
            if ((eventtype as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
                if ((((*(unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    )
                }))
                .Data
                .MegaMission
                .Mission as i32)
                    == (prevevent.Data.MegaMission.Mission as i32))
                    && (((*(unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                        )
                    }))
                    .Data
                    .MegaMission
                    .Target as i32)
                        == (prevevent.Data.MegaMission.Target as i32)))
                    && (((*(unsafe {
                        QueueClass_EventClass__256_::First(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                        )
                    }))
                    .Data
                    .MegaMission
                    .Destination as i32)
                        == (prevevent.Data.MegaMission.Destination as i32))
                {
                    datasize = (::std::mem::size_of::<u16>() as i32);
                    storedsize = datasize;
                    numunits.postfix_inc();
                    missiondup = true;
                } else {
                    (*unitsptr) = numunits;
                    unitsptr = (buf as *mut u8)
                        .offset((size) as isize)
                        .offset((::std::mem::size_of::<EventClass_EventType>()) as isize);
                    storedsize = ((storedsize as usize)
                        .wrapping_add((::std::mem::size_of::<u8>() as usize)))
                        as i32;
                    numunits = 1_u8;
                    missiondup = false;
                }
            } else {
                (*unitsptr) = numunits;
                unitsptr = std::ptr::null_mut();
                numunits = 0_u8;
                missiondup = false;
            }
        } else if ((eventtype as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
            unitsptr = (buf as *mut u8)
                .offset((size) as isize)
                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize);
            storedsize =
                ((storedsize as usize).wrapping_add((::std::mem::size_of::<u8>() as usize))) as i32;
            numunits = 1_u8;
            missiondup = false;
        }
        if (((size) + (storedsize)) > (bufsize)) {
            break;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
        {
            (*(unsafe {
                QueueClass_EventClass__256_::First(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                )
            }))
            .Frame = (((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11))
                + (frame_delay)) as u64)
                .wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                        .wrapping_sub(1_u64)),
                ))
            .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
            .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
                as u32);
        } else {
            (*(unsafe {
                QueueClass_EventClass__256_::First(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                )
            }))
            .Frame = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) + (frame_delay))
                as u32);
        }
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .ID = ((unsafe {
            HouseHeapClass::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12)),
            )
        }) as u32);
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .MPlayerID = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_34));
        (*(unsafe {
            QueueClass_EventClass__256_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        }))
        .IsExecuted = 0_u32;
        if !((unsafe {
            QueueClass_EventClass__2048_::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                (unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    )
                }),
            )
        }) != 0)
        {
            break;
        }
        'switch: {
            match { (eventtype as i32) } {
                __v if __v == ((EventClass_EventType_RESPONSE_TIME) as i32) => {
                    (*(((buf as *mut c_char).offset((size) as isize))
                        as *mut EventClass_EventType)) = eventtype;
                    {
                        let mut __tmp_11 = {
                            ((buf as *mut c_char)
                                .offset((size) as isize)
                                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)
                                as *mut c_void)
                        };
                        let mut __tmp_12 = {
                            ((&mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_67,
                                    )),
                                )
                            }))
                            .Data
                            .FrameInfo
                            .Delay as *mut u8)
                                as *const c_void)
                        };
                        let mut __tmp_13 = { (datasize as usize) };
                        if __tmp_13 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_12, __tmp_11, __tmp_13)
                        }
                        __tmp_11
                    };
                    size = ((size as usize).wrapping_add(
                        ((datasize as usize).wrapping_add(
                            (::std::mem::size_of::<EventClass_EventType>() as usize),
                        )),
                    )) as i32;
                    break 'switch;
                }
                __v if __v == ((EventClass_EventType_MEGAMISSION) as i32) => {
                    if missiondup {
                        (*unitsptr) = numunits;
                        {
                            let mut __tmp_14 = {
                                ((buf as *mut c_char).offset((size) as isize)
                                    as *mut c_void)
                            };
                            let mut __tmp_15 = {
                                ((&mut (*(unsafe {
                                    QueueClass_EventClass__256_::First(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_67,
                                        )),
                                    )
                                }))
                                .Data
                                .MegaMission
                                .Whom as *mut u16)
                                    as *const c_void)
                            };
                            let mut __tmp_16 = { (datasize as usize) };
                            if __tmp_16 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_15, __tmp_14, __tmp_16)
                            }
                            __tmp_14
                        };
                        size += datasize;
                    } else {
                        (*unitsptr) = numunits;
                        (*(((buf as *mut c_char).offset((size) as isize))
                            as *mut EventClass_EventType)) = eventtype;
                        {
                            let mut __tmp_17 = {
                                ((buf as *mut c_char)
                                    .offset((size) as isize)
                                    .offset(
                                        (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                    )
                                    .offset((::std::mem::size_of::<u8>()) as isize)
                                    as *mut c_void)
                            };
                            let mut __tmp_18 = {
                                ((&mut (*(unsafe {
                                    QueueClass_EventClass__256_::First(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_67,
                                        )),
                                    )
                                }))
                                .Data
                                .MegaMission as *mut anon_57)
                                    as *const c_void)
                            };
                            let mut __tmp_19 = { (datasize as usize) };
                            if __tmp_19 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_18, __tmp_17, __tmp_19)
                            }
                            __tmp_17
                        };
                        size = ((size as usize).wrapping_add(
                            (((datasize as usize).wrapping_add(
                                (::std::mem::size_of::<EventClass_EventType>() as usize),
                            ))
                            .wrapping_add((::std::mem::size_of::<u8>() as usize))),
                        )) as i32;
                    }
                    break 'switch;
                }
                _ => {
                    (*(((buf as *mut c_char).offset((size) as isize))
                        as *mut EventClass_EventType)) = eventtype;
                    {
                        let mut __tmp_20 = {
                            ((buf as *mut c_char)
                                .offset((size) as isize)
                                .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)
                                as *mut c_void)
                        };
                        let mut __tmp_21 = {
                            ((&mut (*(unsafe {
                                QueueClass_EventClass__256_::First(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_67,
                                    )),
                                )
                            }))
                            .Data as *mut anon_52)
                                as *const c_void)
                        };
                        let mut __tmp_22 = { (datasize as usize) };
                        if __tmp_22 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, __tmp_22)
                        }
                        __tmp_20
                    };
                    size = ((size as usize).wrapping_add(
                        ((datasize as usize).wrapping_add(
                            (::std::mem::size_of::<EventClass_EventType>() as usize),
                        )),
                    )) as i32;
                    break 'switch;
                }
            }
        };
        num.postfix_inc();
        {
            let mut __tmp_23 = { ((&mut prevevent as *mut EventClass) as *mut c_void) };
            let mut __tmp_24 = {
                ((unsafe {
                    QueueClass_EventClass__256_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
                    )
                }) as *const c_void)
            };
            if ::std::mem::size_of::<EventClass>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_24,
                    __tmp_23,
                    ::std::mem::size_of::<EventClass>(),
                )
            }
            __tmp_23
        };
        (unsafe {
            QueueClass_EventClass__256_::Next(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_67)),
            )
        });
    }
    return (size);
}
pub unsafe fn Breakup_Receive_Packet_115(mut buf: *mut c_void, mut bufsize: i32) -> i32 {
    let mut count: i32 = 0;
    'switch: {
        match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32) } {
            __v if __v == ((CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP) as i32) => {
                count = (unsafe { Extract_Uncompressed_Events_125(buf, bufsize) });
                break 'switch;
            }
            _ => {
                count = (unsafe { Extract_Compressed_Events_126(buf, bufsize) });
                break 'switch;
            }
        }
    };
    return (count);
}
pub unsafe fn Extract_Uncompressed_Events_125(
    mut buf: *mut c_void,
    mut bufsize: i32,
) -> i32 {
    let mut count: i32 = 0;
    let mut pos: i32 = 0;
    let mut leftover: i32 = bufsize;
    let mut event: *mut EventClass = std::ptr::null_mut();
    'loop_: while ((leftover as usize) >= (::std::mem::size_of::<EventClass>())) {
        event = (((buf as *mut c_char).offset((pos) as isize)) as *mut EventClass);
        if (((std::ptr::read_unaligned(event)).Type as i32) != (EventClass_EventType_FRAMESYNC as i32)) {
            (*event).IsExecuted = 0_u32;
            if !((unsafe {
                QueueClass_EventClass__2048_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                    &(*event),
                )
            }) != 0)
            {
                return (-1_i32);
            }
            count.postfix_inc();
        }
        pos = ((pos as usize).wrapping_add((::std::mem::size_of::<EventClass>() as usize))) as i32;
        leftover = ((leftover as usize)
            .wrapping_sub((::std::mem::size_of::<EventClass>() as usize)))
            as i32;
    }
    return (count);
}
pub unsafe fn Extract_Compressed_Events_126(mut buf: *mut c_void, mut bufsize: i32) -> i32 {
    let mut pos: i32 = 0;
    let mut leftover: i32 = bufsize;
    let mut event: *mut EventClass = std::ptr::null_mut();
    let mut count: i32 = 0;
    let mut datasize: i32 = 0;
    let mut eventdata: EventClass = std::mem::zeroed();
    let mut numunits: u8 = 0_u8;
    {
        let mut __tmp_25 = { ((&mut eventdata as *mut EventClass) as *mut c_void) };
        let mut byte_0 = __tmp_25 as *mut u8;
        for offset in 0..::std::mem::size_of::<EventClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_25
    };
    datasize = (((((::std::mem::offset_of!(EventClass, Data) as usize)
        .wrapping_add((::std::mem::size_of::<anon_64>() as usize))) as usize)
        .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
        as i32);
    event = (((buf as *mut c_char).offset((pos) as isize)) as *mut EventClass);
    'loop_: while (((leftover as u32) as usize)
        >= ((datasize as usize)
            .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))))
    {
        if (((std::ptr::read_unaligned(event)).Type as i32) != (EventClass_EventType_FRAMESYNC as i32)) {
            if (((std::ptr::read_unaligned(event)).Type as i32) == (EventClass_EventType_FRAMEINFO as i32)) {
                eventdata.Frame = (std::ptr::read_unaligned(event)).Frame;
                eventdata.ID = (std::ptr::read_unaligned(event)).ID;
                eventdata.MPlayerID = (*event).MPlayerID;
                pos = ((pos as usize).wrapping_add(
                    (((::std::mem::offset_of!(EventClass, Data) as usize)
                        .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
                        as usize),
                )) as i32;
                leftover = ((leftover as usize).wrapping_sub(
                    (((::std::mem::offset_of!(EventClass, Data) as usize)
                        .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
                        as usize),
                )) as i32;
            } else if (((std::ptr::read_unaligned(event)).Type as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
                numunits = (*((buf as *mut u8)
                    .offset((pos) as isize)
                    .offset((::std::mem::size_of::<EventClass_EventType>()) as isize)));
                pos = ((pos as usize).wrapping_add((::std::mem::size_of::<u8>() as usize))) as i32;
                leftover = ((leftover as usize)
                    .wrapping_sub((::std::mem::size_of::<u8>() as usize)))
                    as i32;
            }
            {
                let mut __tmp_26 =
                    { ((&mut eventdata.Data as *mut anon_52) as *mut c_void) };
                let mut byte_0 = __tmp_26 as *mut u8;
                for offset in 0..::std::mem::size_of::<anon_52>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_26
            };
            eventdata.Type = (std::ptr::read_unaligned(event)).Type;
            datasize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_50))
                [(eventdata.Type) as usize] as i32);
            'switch: {
                match { (eventdata.Type as i32) } {
                    __v if __v == ((EventClass_EventType_RESPONSE_TIME) as i32) => {
                        {
                            let mut __tmp_27 = {
                                ((&mut eventdata.Data.FrameInfo.Delay as *mut u8)
                                    as *mut c_void)
                            };
                            let mut __tmp_28 = {
                                ((buf as *mut c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const c_void)
                            };
                            let mut __tmp_29 = { (datasize as usize) };
                            if __tmp_29 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_28, __tmp_27, __tmp_29)
                            }
                            __tmp_27
                        };
                        break 'switch;
                    }
                    __v if __v == ((EventClass_EventType_MEGAMISSION) as i32) => {
                        {
                            let mut __tmp_30 = {
                                ((&mut eventdata.Data.MegaMission as *mut anon_57)
                                    as *mut c_void)
                            };
                            let mut __tmp_31 = {
                                ((buf as *mut c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const c_void)
                            };
                            let mut __tmp_32 = { (datasize as usize) };
                            if __tmp_32 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_31, __tmp_30, __tmp_32)
                            }
                            __tmp_30
                        };
                        if ((numunits as i32) > (1)) {
                            pos = ((pos as usize).wrapping_add(
                                ((datasize as usize).wrapping_add(
                                    (::std::mem::size_of::<EventClass_EventType>() as usize),
                                )),
                            )) as i32;
                            leftover = ((leftover as usize).wrapping_sub(
                                ((datasize as usize).wrapping_add(
                                    (::std::mem::size_of::<EventClass_EventType>() as usize),
                                )),
                            )) as i32;
                            datasize = (::std::mem::size_of::<u16>() as i32);
                            'loop__3: while (numunits != 0) {
                                if !((unsafe {
                                    QueueClass_EventClass__2048_::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_68,
                                        )),
                                        &eventdata,
                                    )
                                }) != 0)
                                {
                                    return (-1_i32);
                                }
                                count.postfix_inc();
                                numunits.postfix_dec();
                                {
                                    let mut __tmp_33 = {
                                        ((&mut eventdata.Data.MegaMission.Whom as *mut u16)
                                            as *mut c_void)
                                    };
                                    let mut __tmp_34 = {
                                        ((buf as *mut c_char).offset((pos) as isize)
                                            as *const c_void)
                                    };
                                    let mut __tmp_35 = { (datasize as usize) };
                                    if __tmp_35 != 0 {
                                        ::std::ptr::copy_nonoverlapping(
                                            __tmp_34, __tmp_33, __tmp_35,
                                        )
                                    }
                                    __tmp_33
                                };
                                if ((numunits as i32) == (1)) {
                                    datasize = ((datasize as usize).wrapping_sub(
                                        (::std::mem::size_of::<EventClass_EventType>() as usize),
                                    )) as i32;
                                    break;
                                } else {
                                    pos += datasize;
                                    leftover -= datasize;
                                }
                            }
                        }
                        break 'switch;
                    }
                    _ => {
                        {
                            let mut __tmp_36 =
                                { ((&mut eventdata.Data as *mut anon_52) as *mut c_void) };
                            let mut __tmp_37 = {
                                ((buf as *mut c_char).offset((pos) as isize).offset(
                                    (::std::mem::size_of::<EventClass_EventType>()) as isize,
                                ) as *const c_void)
                            };
                            let mut __tmp_38 = { (datasize as usize) };
                            if __tmp_38 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_37, __tmp_36, __tmp_38)
                            }
                            __tmp_36
                        };
                        break 'switch;
                    }
                }
            };
            let mut flip: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    flip.as_mut_ptr(),
                    c"C&C95 - Adding event type %d to queue\n".as_ptr(),
                    Box::new([(eventdata.Type as i32).into()]),
                )
            });
            (unsafe { CCDebugString_111((flip.as_mut_ptr()).cast_const()) });
            if !((unsafe {
                QueueClass_EventClass__2048_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                    &eventdata,
                )
            }) != 0)
            {
                return (-1_i32);
            }
            count.postfix_inc();
            pos = ((pos as usize).wrapping_add(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            leftover = ((leftover as usize).wrapping_sub(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            if (leftover != 0) {
                event = (((buf as *mut c_char).offset((pos) as isize)) as *mut EventClass);
                datasize = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EventLength_50))
                    [((std::ptr::read_unaligned(event)).Type) as usize] as i32);
                if (((std::ptr::read_unaligned(event)).Type as i32) == (EventClass_EventType_MEGAMISSION as i32)) {
                    datasize = ((datasize as usize)
                        .wrapping_add((::std::mem::size_of::<u8>() as usize)))
                        as i32;
                }
            }
        } else {
            pos = ((pos as usize).wrapping_add(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            leftover = ((leftover as usize).wrapping_sub(
                ((datasize as usize)
                    .wrapping_add((::std::mem::size_of::<EventClass_EventType>() as usize))),
            )) as i32;
            event = (((buf as *mut c_char).offset((pos) as isize)) as *mut EventClass);
            datasize = (((((::std::mem::offset_of!(EventClass, Data) as usize)
                .wrapping_add((::std::mem::size_of::<anon_64>() as usize)))
                as usize)
                .wrapping_sub((::std::mem::size_of::<EventClass_EventType>() as usize)))
                as i32);
        }
    }
    return (count);
}
pub unsafe fn Execute_DoList_84(
    mut _a0: i32,
    mut _a1: HousesType,
    mut net: *mut ConnManClass,
    mut _a3: *mut TCountDownTimerClass,
    mut their_frame: *mut i64,
    mut their_sent: *mut u16,
    mut their_recv: *mut u16,
) -> i32 {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut wibble: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        i = 0;
        'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count)) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u32)
                    >= ((*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            i,
                        )
                    }))
                    .Frame))
                    && (!((*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            i,
                        )
                    }))
                    .IsExecuted
                        != 0))
                {
                    (unsafe {
                        EventClass::Execute(
                            &raw mut (*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    i,
                                )
                            })),
                        )
                    });
                    (*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            i,
                        )
                    }))
                    .IsExecuted = (true as u32);
                }
            }
            i.postfix_inc();
        }
        return (1);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
        == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        j = 0;
        'loop_: while ((j) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count)) {
            'for_body: {
                if ((((*(unsafe {
                    QueueClass_EventClass__2048_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                        j,
                    )
                }))
                .Type as i32)
                    != (EventClass_EventType_FRAMEINFO as i32))
                    && (((*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            j,
                        )
                    }))
                    .Frame)
                        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_46))
                            as u32)))
                    && (((*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            j,
                        )
                    }))
                    .Frame)
                        < ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_47))
                            as u32))
                {
                    (*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            j,
                        )
                    }))
                    .Frame = ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_47))
                        as u32);
                }
            }
            j.postfix_inc();
        }
    }
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33))) {
        'for_body: {
            let mut house: HousesType = (0 as c_char);
            let mut housep: *mut HouseClass = std::ptr::null_mut();
            house =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_36))[(i) as usize];
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(!(housep).is_null()) {
                break 'for_body;
            }
            if !((*housep).IsHuman) {
                break 'for_body;
            }
            j = 0;
            'loop__4: while ((j)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count))
            {
                'for_body_2: {
                    if !(net).is_null() {
                        (unsafe { Update_Queue_Mono_92(net, 6) });
                    }
                    if ((((*(unsafe {
                        QueueClass_EventClass__2048_::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            j,
                        )
                    }))
                    .MPlayerID as i32)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_35))
                            [(i) as usize] as i32))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u32)
                            >= ((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Frame)))
                        && (!((*(unsafe {
                            QueueClass_EventClass__2048_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_68,
                                )),
                                j,
                            )
                        }))
                        .IsExecuted
                            != 0))
                    {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u32)
                            > ((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Frame))
                            && (((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                != (EventClass_EventType_FRAMEINFO as i32))
                        {
                            (unsafe {
                                Dump_Packet_Too_Late_Stuff_127(
                                    (&mut (*(unsafe {
                                        QueueClass_EventClass__2048_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_68,
                                            )),
                                            j,
                                        )
                                    })) as *mut EventClass),
                                )
                            });
                            {
                                let mut __tmp_39: CCMessageBox = std::mem::zeroed();
                                (unsafe {
                                    CCMessageBox::Process_2(
                                        &mut (*{
                                            CCMessageBox::construct(&raw mut __tmp_39, 0);
                                            &mut __tmp_39
                                        }),
                                        335,
                                        0,
                                        0,
                                        0,
                                        false,
                                    )
                                })
                            };
                            return (0);
                        }
                        if (((*(unsafe {
                            QueueClass_EventClass__2048_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_68,
                                )),
                                j,
                            )
                        }))
                        .Type as i32)
                            == (EventClass_EventType_EXIT as i32))
                            || (((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                == (EventClass_EventType_OPTIONS as i32))
                        {
                            if (((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                == (EventClass_EventType_EXIT as i32))
                            {
                                (unsafe {
                                    CCDebugString_111(c"C&C95 -  Received EXIT packet\n".as_ptr())
                                });
                                wibble = 0;
                                'loop__5: while ((wibble)
                                    < (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerCount_33,
                                    )))
                                {
                                    'for_body_3: {
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerID_35,
                                        ))[(wibble) as usize]
                                            as i32)
                                            == ((*(unsafe {
                                                QueueClass_EventClass__2048_::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut DoList_68,
                                                    )),
                                                    j,
                                                )
                                            }))
                                            .MPlayerID
                                                as i32))
                                        {
                                            house = (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut MPlayerHouses_36,
                                            ))[(wibble) as usize];
                                            housep = (unsafe { HouseClass::As_Pointer(house) });
                                            (*housep).IGaveUp = true;
                                            break 'loop__5;
                                        }
                                    }
                                    wibble.postfix_inc();
                                }
                                if (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCount_33,
                                )) == (2))
                                    && (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_25,
                                    )) as i32)
                                        == (GameType_GAME_INTERNET as i32)))
                                    && (!(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameStatisticsPacketSent_48,
                                    )))
                                {
                                    (unsafe { Register_Game_End_Time_120() });
                                    (unsafe { Send_Statistics_Packet_121() });
                                }
                            }
                            if (((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .ID as i32)
                                == (unsafe {
                                    HouseHeapClass::ID(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Houses_16,
                                        )),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_12,
                                        )),
                                    )
                                }))
                            {
                                (unsafe {
                                    EventClass::Execute(
                                        &raw mut (*(unsafe {
                                            QueueClass_EventClass__2048_::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut DoList_68,
                                                )),
                                                j,
                                            )
                                        })),
                                    )
                                });
                            } else if (((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Type as i32)
                                == (EventClass_EventType_EXIT as i32))
                            {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25))
                                    as i32)
                                    == (GameType_GAME_MODEM as i32))
                                    || (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_25,
                                    )) as i32)
                                        == (GameType_GAME_NULL_MODEM as i32))
                                {
                                } else if ((((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GameToPlay_25,
                                )) as i32)
                                    == (GameType_GAME_IPX as i32))
                                    || (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameToPlay_25,
                                    )) as i32)
                                        == (GameType_GAME_INTERNET as i32)))
                                    && (!(net).is_null())
                                {
                                    index = (unsafe {
                                        ConnManClass::Connection_Index(
                                            &raw const (*(net).cast_const()),
                                            ((*(unsafe {
                                                QueueClass_EventClass__2048_::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut DoList_68,
                                                    )),
                                                    j,
                                                )
                                            }))
                                            .MPlayerID
                                                as i32),
                                        )
                                    });
                                    if ((index) != (-1_i32)) {
                                        k = index;
                                        'loop__6: while ((k)
                                            < ((unsafe {
                                                ConnManClass::Num_Connections(
                                                    &raw const (*(net).cast_const()),
                                                )
                                            }) - (1)))
                                        {
                                            'for_body_4: {
                                                (*their_frame.offset((k) as isize)) =
                                                    (*their_frame.offset(((k) + (1)) as isize));
                                                (*their_sent.offset((k) as isize)) =
                                                    (*their_sent.offset(((k) + (1)) as isize));
                                                (*their_recv.offset((k) as isize)) =
                                                    (*their_recv.offset(((k) + (1)) as isize));
                                            }
                                            k.postfix_inc();
                                        }
                                        (unsafe {
                                            CCDebugString_111 ( c"C&C95 = Destroying connection due to exit event\n" .as_ptr() , )
                                        });
                                        (unsafe {
                                            Destroy_Connection_122(
                                                ((*(unsafe {
                                                    QueueClass_EventClass__2048_::operator_index(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut DoList_68,
                                                        )),
                                                        j,
                                                    )
                                                }))
                                                .MPlayerID
                                                    as i32),
                                                0,
                                            )
                                        });
                                    }
                                }
                            }
                        } else if (((*(unsafe {
                            QueueClass_EventClass__2048_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_68,
                                )),
                                j,
                            )
                        }))
                        .Type as i32)
                            == (EventClass_EventType_FRAMEINFO as i32))
                        {
                            if (((*(unsafe {
                                QueueClass_EventClass__2048_::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut DoList_68,
                                    )),
                                    j,
                                )
                            }))
                            .Frame as i32)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)))
                                && (((*(unsafe {
                                    QueueClass_EventClass__2048_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_68,
                                        )),
                                        j,
                                    )
                                }))
                                .Data
                                .FrameInfo
                                .Delay as i32)
                                    < (32))
                            {
                                index = ((((*(unsafe {
                                    QueueClass_EventClass__2048_::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut DoList_68,
                                        )),
                                        j,
                                    )
                                }))
                                .Frame as i32)
                                    - ((*(unsafe {
                                        QueueClass_EventClass__2048_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_68,
                                            )),
                                            j,
                                        )
                                    }))
                                    .Data
                                    .FrameInfo
                                    .Delay as i32))
                                    & (31));
                                if (((*CRC_73_get_mut())
                                    [(index) as usize])
                                    != ((*(unsafe {
                                        QueueClass_EventClass__2048_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_68,
                                            )),
                                            j,
                                        )
                                    }))
                                    .Data
                                    .FrameInfo
                                    .CRC))
                                {
                                    (unsafe {
                                        Print_CRCs_128(
                                            (&mut (*(unsafe {
                                                QueueClass_EventClass__2048_::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut DoList_68,
                                                    )),
                                                    j,
                                                )
                                            }))
                                                as *mut EventClass),
                                        )
                                    });
                                    if {
                                        let mut __tmp_40: CCMessageBox =
                                            std::mem::zeroed();
                                        ((unsafe {
                                            CCMessageBox::Process_2(
                                                &mut (*{
                                                    CCMessageBox::construct(&raw mut __tmp_40, 0);
                                                    &mut __tmp_40
                                                }),
                                                334,
                                                684,
                                                183,
                                                0,
                                                false,
                                            )
                                        }) == (0))
                                    } {
                                        if (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GameToPlay_25,
                                        )) as i32)
                                            == (GameType_GAME_MODEM as i32))
                                            || (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GameToPlay_25,
                                            ))
                                                as i32)
                                                == (GameType_GAME_NULL_MODEM as i32))
                                        {
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GameToPlay_25,
                                            )) = GameType_GAME_NORMAL;
                                        } else if ((((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GameToPlay_25,
                                        ))
                                            as i32)
                                            == (GameType_GAME_IPX as i32))
                                            || (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GameToPlay_25,
                                            ))
                                                as i32)
                                                == (GameType_GAME_INTERNET as i32)))
                                            && (!(net).is_null())
                                        {
                                            (unsafe {
                                                CCDebugString_111 ( c"C&C95 = Destroying connections due to bad frame info packet\n" .as_ptr() , )
                                            });
                                            'loop__7: while ((unsafe {
                                                ConnManClass::Num_Connections(
                                                    &raw const (*(net).cast_const()),
                                                )
                                            }) != 0)
                                            {
                                                (unsafe {
                                                    Destroy_Connection_122(
                                                        (unsafe {
                                                            ConnManClass::Connection_ID(
                                                                &raw const (*(net).cast_const()),
                                                                0,
                                                            )
                                                        }),
                                                        -1_i32,
                                                    )
                                                });
                                            }
                                        }
                                        (unsafe {
                                            MapClass::Flag_To_Redraw(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Map_17,
                                                )),
                                                true,
                                            )
                                        });
                                    } else {
                                        return (0);
                                    }
                                    return (1);
                                }
                            }
                        } else {
                            (unsafe {
                                EventClass::Execute(
                                    &raw mut (*(unsafe {
                                        QueueClass_EventClass__2048_::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut DoList_68,
                                            )),
                                            j,
                                        )
                                    })),
                                )
                            });
                        }
                        (*(unsafe {
                            QueueClass_EventClass__2048_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_68,
                                )),
                                j,
                            )
                        }))
                        .IsExecuted = 1_u32;
                    }
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    return (1);
}
pub unsafe fn Clean_DoList_85(mut net: *mut ConnManClass) {
    'loop_: while ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count != 0) {
        if !(net).is_null() {
            (unsafe { Update_Queue_Mono_92(net, 7) });
        }
        if (((*(unsafe {
            QueueClass_EventClass__2048_::First(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
            )
        }))
        .IsExecuted)
            != 0)
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u32)
                > ((*(unsafe {
                    QueueClass_EventClass__2048_::First(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                    )
                }))
                .Frame))
        {
            (unsafe {
                QueueClass_EventClass__2048_::Next(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                )
            });
        } else {
            break;
        }
    }
}
pub unsafe fn Queue_Record_83() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    j = 0;
    i = 0;
    'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count)) {
        'for_body: {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11))
                == ((*(unsafe {
                    QueueClass_EventClass__2048_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                        i,
                    )
                }))
                .Frame as i32))
                && (!((*(unsafe {
                    QueueClass_EventClass__2048_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                        i,
                    )
                }))
                .IsExecuted
                    != 0))
            {
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        let _buf: *const c_void = ((&mut j as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Write(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_44)),
            _buf,
            _size,
        )
    });
    i = 0;
    'loop_: while ((i) < ((*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)).Count)) {
        'for_body: {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11))
                == ((*(unsafe {
                    QueueClass_EventClass__2048_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                        i,
                    )
                }))
                .Frame as i32))
                && (!((*(unsafe {
                    QueueClass_EventClass__2048_::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                        i,
                    )
                }))
                .IsExecuted
                    != 0))
            {
                (unsafe {
                    CCFileClass::Write(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_44)),
                        ((&mut (*(unsafe {
                            QueueClass_EventClass__2048_::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut DoList_68,
                                )),
                                i,
                            )
                        })) as *mut EventClass) as *const c_void),
                        (::std::mem::size_of::<EventClass>() as i32),
                    )
                });
                j.postfix_dec();
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn Queue_Playback_80() {
    let mut numevents: i32 = 0_i32;
    let mut event: EventClass = std::mem::zeroed();
    let mut i: i32 = 0_i32;
    let mut ok: i32 = 0_i32;
    let mut max_houses: i32 = 0_i32;
    let mut base_house: HousesType = (0 as c_char);
    let mut key: i32 = 0_i32;
    let mut testframe: i32 = 0_i32;
    if ((unsafe { Check_Key_Num_131() }) != 0) {
        key = (unsafe { Get_Key_132() });
        if ((key) == (27))
            || ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllowAttract_28)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23)) = false;
            return;
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut AllowAttract_28)) != 0)
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) > (0)))
        && (((*mx_129_get_mut())
            != (unsafe { Get_Mouse_X_133() }))
            || ((*my_130_get_mut())
                != (unsafe { Get_Mouse_Y_134() })))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23)) = false;
        return;
    }
    (*mx_129_get_mut()) = (unsafe { Get_Mouse_X_133() });
    (*my_130_get_mut()) = (unsafe { Get_Mouse_Y_134() });
    (unsafe { Compute_Game_CRC_100() });
    (*CRC_73_get_mut())
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) & (31)) as usize] =
        (*GameCRC_72_get_mut());
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) == (0))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
            != (GameType_GAME_NORMAL as i32))
    {
        return;
    }
    testframe = ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u64)
        .wrapping_add(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))
                .wrapping_sub(1_u64)),
        ))
    .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
    .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut FrameSendRate_30))))
        as i32);
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        != (GameType_GAME_NORMAL as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_29)) as i32)
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) != (testframe)) {
            return;
        }
    }
    ok = 1;
    if (((unsafe {
        let _buf: *mut c_void = ((&mut numevents as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        CCFileClass::Read(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_44)),
            _buf,
            _size,
        )
    }) as usize)
        == (::std::mem::size_of::<i32>()))
    {
        i = 0;
        'loop_: while ((i) < (numevents)) {
            'for_body: {
                if (((unsafe {
                    CCFileClass::Read(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_44)),
                        ((&mut event as *mut EventClass) as *mut c_void),
                        (::std::mem::size_of::<EventClass>() as i32),
                    )
                }) as usize)
                    == (::std::mem::size_of::<EventClass>()))
                {
                    event.IsExecuted = 0_u32;
                    (unsafe {
                        QueueClass_EventClass__2048_::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DoList_68)),
                            &event,
                        )
                    });
                } else {
                    ok = 0;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    } else {
        ok = 0;
    }
    if !(ok != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23)) = false;
        return;
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_25)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        max_houses = 1;
        base_house =
            (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12))).Class).House;
    } else {
        max_houses = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_32));
        base_house = HousesType_HOUSE_MULTI1;
    }
    if !((unsafe {
        Execute_DoList_84(
            max_houses,
            base_house,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    }) != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_23)) = false;
        return;
    }
    (unsafe { Clean_DoList_85(std::ptr::null_mut()) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct mx_129_SyncCell<T>(T);
impl<T> std::ops::Deref for mx_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for mx_129_SyncCell<T> {}
unsafe impl<T> Send for mx_129_SyncCell<T> {}

unsafe fn __static_init_mx_129() -> mx_129_SyncCell<i32> {
    mx_129_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static mx_129: std::sync::OnceLock<mx_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn mx_129_get() -> &'static i32 {
    &mx_129.get_or_init(|| unsafe { __static_init_mx_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn mx_129_get_mut() -> &'static mut i32 {
    let cell = mx_129.get_or_init(|| unsafe { __static_init_mx_129() });
    &mut (*(cell as *const mx_129_SyncCell<i32> as *mut mx_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct my_130_SyncCell<T>(T);
impl<T> std::ops::Deref for my_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for my_130_SyncCell<T> {}
unsafe impl<T> Send for my_130_SyncCell<T> {}

unsafe fn __static_init_my_130() -> my_130_SyncCell<i32> {
    my_130_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static my_130: std::sync::OnceLock<my_130_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn my_130_get() -> &'static i32 {
    &my_130.get_or_init(|| unsafe { __static_init_my_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn my_130_get_mut() -> &'static mut i32 {
    let cell = my_130.get_or_init(|| unsafe { __static_init_my_130() });
    &mut (*(cell as *const my_130_SyncCell<i32> as *mut my_130_SyncCell<i32>)).0
}
pub unsafe fn Compute_Game_CRC_100() {
    let mut i: i32 = 0_i32;
    let mut infp: *mut InfantryClass = std::ptr::null_mut();
    let mut unitp: *mut UnitClass = std::ptr::null_mut();
    let mut bldgp: *mut BuildingClass = std::ptr::null_mut();
    (*GameCRC_72_get_mut()) = 0_u64;
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_InfantryClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
            )
        }))
    {
        'for_body: {
            infp = ((unsafe {
                StubHeapClass_InfantryClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                    i,
                )
            }) as *mut InfantryClass);
            (unsafe {
                Add_CRC_135(
                    (&raw mut (*GameCRC_72_get_mut())
                        as *mut u64),
                    ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_UnitClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
            )
        }))
    {
        'for_body: {
            unitp = ((unsafe {
                StubHeapClass_UnitClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                    i,
                )
            }) as *mut UnitClass);
            (unsafe {
                Add_CRC_135(
                    (&raw mut (*GameCRC_72_get_mut())
                        as *mut u64),
                    (((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32))
                        + ((*unitp).SecondaryFacing as i32)) as u64),
                )
            });
        }
        i.postfix_inc();
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            StubHeapClass_BuildingClass_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
            )
        }))
    {
        'for_body: {
            bldgp = ((unsafe {
                StubHeapClass_BuildingClass_::Active_Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                    i,
                )
            }) as *mut BuildingClass);
            (unsafe {
                Add_CRC_135(
                    (&raw mut (*GameCRC_72_get_mut())
                        as *mut u64),
                    ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        Add_CRC_135(
            (&raw mut (*GameCRC_72_get_mut()) as *mut u64),
            ((unsafe { rand_136() }) as u64),
        )
    });
}
pub unsafe fn Add_CRC_135(mut crc: *mut u64, mut val: u64) {
    let mut hibit: i32 = 0_i32;
    if (((*crc) & (2147483648_u64)) != 0) {
        hibit = 1;
    } else {
        hibit = 0;
    }
    (*crc) <<= 1;
    (*crc) = (*crc).wrapping_add(val);
    (*crc) = (*crc).wrapping_add((hibit as u64));
}
pub unsafe fn Print_CRCs_128(mut ev: *mut EventClass) {
    ev = ev;
    let mut i: i32 = 0_i32;
    let mut infp: *mut InfantryClass = std::ptr::null_mut();
    let mut unitp: *mut UnitClass = std::ptr::null_mut();
    let mut bldgp: *mut BuildingClass = std::ptr::null_mut();
    let mut fp: *mut c_void = std::ptr::null_mut();
    let mut rnd: i32 = 0_i32;
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut color: i32 = 0_i32;
    (unsafe { Mono_Clear_Screen_137() });
    (unsafe { Mono_Set_Cursor_112(0, 0) });
    let mut filename: [c_char; 80] = [(0 as c_char); 80];
    (unsafe {
        cnc_sprintf(
            filename.as_mut_ptr(),
            c"CRC%02d.TXT".as_ptr(),
            Box::new([((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) & (31)).into()]),
        )
    });
    fp = cnc_fopen((filename.as_mut_ptr()).cast_const(), c"wt".as_ptr());
    if (fp).is_null() {
        return;
    }
    i = 0;
    'loop_: while ((i) < (32)) {
        'for_body: {
            (unsafe {
                cnc_queue_fprintf(fp as *mut c_void, c"CRC[%d]=%x\n".as_ptr() as *const c_char, Box::new([((i)).into(), (((*CRC_73_get_mut())[(i) as usize])).into()]))
            });
        }
        i.postfix_inc();
    }
    housep = (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI1) });
    if !(housep).is_null() {
        color = (*housep).RemapColor;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"Multi1: IsHuman:%d  Color:%s\n".as_ptr() as *const c_char, Box::new([(((*housep).IsHuman as i32)).into(), CrtArg::Str((((*ColorNames_74_get_mut())[(color) as usize])) as *const c_char)]))
        });
    }
    housep = (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI2) });
    if !(housep).is_null() {
        color = (*housep).RemapColor;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"Multi2: IsHuman:%d  Color:%s\n".as_ptr() as *const c_char, Box::new([(((*housep).IsHuman as i32)).into(), CrtArg::Str((((*ColorNames_74_get_mut())[(color) as usize])) as *const c_char)]))
        });
    }
    housep = (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI3) });
    if !(housep).is_null() {
        color = (*housep).RemapColor;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"Multi3: IsHuman:%d  Color:%s\n".as_ptr() as *const c_char, Box::new([(((*housep).IsHuman as i32)).into(), CrtArg::Str((((*ColorNames_74_get_mut())[(color) as usize])) as *const c_char)]))
        });
    }
    housep = (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI4) });
    if !(housep).is_null() {
        color = (*housep).RemapColor;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"Multi4: IsHuman:%d  Color:%s\n".as_ptr() as *const c_char, Box::new([(((*housep).IsHuman as i32)).into(), CrtArg::Str((((*ColorNames_74_get_mut())[(color) as usize])) as *const c_char)]))
        });
    }
    housep = (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI5) });
    if !(housep).is_null() {
        color = (*housep).RemapColor;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"Multi5: IsHuman:%d  Color:%s\n".as_ptr() as *const c_char, Box::new([(((*housep).IsHuman as i32)).into(), CrtArg::Str((((*ColorNames_74_get_mut())[(color) as usize])) as *const c_char)]))
        });
    }
    housep = (unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI6) });
    if !(housep).is_null() {
        color = (*housep).RemapColor;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"Multi6: IsHuman:%d  Color:%s\n".as_ptr() as *const c_char, Box::new([(((*housep).IsHuman as i32)).into(), CrtArg::Str((((*ColorNames_74_get_mut())[(color) as usize])) as *const c_char)]))
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI1) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI1 INFANTRY -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                )
            }))
        {
            'for_body: {
                infp = ((unsafe {
                    StubHeapClass_InfantryClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                        i,
                    )
                }) as *mut InfantryClass);
                if (((unsafe { (*infp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI1 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*infp).Coord)).into(), (((*infp).PrimaryFacing as i32)).into(), (((unsafe {
                                InfantryClass::Get_Mission(&raw const (*(infp).cast_const()))
                            }) as i32)).into(), (((*(*infp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi1 Infantry:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI2) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI2 INFANTRY -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                )
            }))
        {
            'for_body: {
                infp = ((unsafe {
                    StubHeapClass_InfantryClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                        i,
                    )
                }) as *mut InfantryClass);
                if (((unsafe { (*infp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI2 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*infp).Coord)).into(), (((*infp).PrimaryFacing as i32)).into(), (((unsafe {
                                InfantryClass::Get_Mission(&raw const (*(infp).cast_const()))
                            }) as i32)).into(), (((*(*infp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi2 Infantry:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI3) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI3 INFANTRY -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                )
            }))
        {
            'for_body: {
                infp = ((unsafe {
                    StubHeapClass_InfantryClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                        i,
                    )
                }) as *mut InfantryClass);
                if (((unsafe { (*infp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI3 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*infp).Coord)).into(), (((*infp).PrimaryFacing as i32)).into(), (((unsafe {
                                InfantryClass::Get_Mission(&raw const (*(infp).cast_const()))
                            }) as i32)).into(), (((*(*infp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi3 Infantry:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI4) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI4 INFANTRY -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                )
            }))
        {
            'for_body: {
                infp = ((unsafe {
                    StubHeapClass_InfantryClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                        i,
                    )
                }) as *mut InfantryClass);
                if (((unsafe { (*infp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI4 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*infp).Coord)).into(), (((*infp).PrimaryFacing as i32)).into(), (((unsafe {
                                InfantryClass::Get_Mission(&raw const (*(infp).cast_const()))
                            }) as i32)).into(), (((*(*infp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi4 Infantry:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI5) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI5 INFANTRY -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                )
            }))
        {
            'for_body: {
                infp = ((unsafe {
                    StubHeapClass_InfantryClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                        i,
                    )
                }) as *mut InfantryClass);
                if (((unsafe { (*infp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI5 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*infp).Coord)).into(), (((*infp).PrimaryFacing as i32)).into(), (((unsafe {
                                InfantryClass::Get_Mission(&raw const (*(infp).cast_const()))
                            }) as i32)).into(), (((*(*infp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi5 Infantry:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI6) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI6 INFANTRY -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_InfantryClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                )
            }))
        {
            'for_body: {
                infp = ((unsafe {
                    StubHeapClass_InfantryClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_13)),
                        i,
                    )
                }) as *mut InfantryClass);
                if (((unsafe { (*infp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI6 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*infp).Coord as i32) + ((*infp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*infp).Coord)).into(), (((*infp).PrimaryFacing as i32)).into(), (((unsafe {
                                InfantryClass::Get_Mission(&raw const (*(infp).cast_const()))
                            }) as i32)).into(), (((*(*infp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi6 Infantry:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI1) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI1 UNITS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                )
            }))
        {
            'for_body: {
                unitp = ((unsafe {
                    StubHeapClass_UnitClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                        i,
                    )
                }) as *mut UnitClass);
                if (((unsafe { (*unitp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI1 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*unitp).Coord)).into(), (((*unitp).PrimaryFacing as i32)).into(), (((*unitp).SecondaryFacing as i32)).into(), (((unsafe { UnitClass::Get_Mission(&raw const (*(unitp).cast_const())) })
                                as i32)).into(), (((*(*unitp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi1 Units:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI2) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI2 UNITS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                )
            }))
        {
            'for_body: {
                unitp = ((unsafe {
                    StubHeapClass_UnitClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                        i,
                    )
                }) as *mut UnitClass);
                if (((unsafe { (*unitp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI2 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*unitp).Coord)).into(), (((*unitp).PrimaryFacing as i32)).into(), (((*unitp).SecondaryFacing as i32)).into(), (((unsafe { UnitClass::Get_Mission(&raw const (*(unitp).cast_const())) })
                                as i32)).into(), (((*(*unitp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi2 Units:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI3) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI3 UNITS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                )
            }))
        {
            'for_body: {
                unitp = ((unsafe {
                    StubHeapClass_UnitClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                        i,
                    )
                }) as *mut UnitClass);
                if (((unsafe { (*unitp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI3 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*unitp).Coord)).into(), (((*unitp).PrimaryFacing as i32)).into(), (((*unitp).SecondaryFacing as i32)).into(), (((unsafe { UnitClass::Get_Mission(&raw const (*(unitp).cast_const())) })
                                as i32)).into(), (((*(*unitp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi3 Units:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI4) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI4 UNITS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                )
            }))
        {
            'for_body: {
                unitp = ((unsafe {
                    StubHeapClass_UnitClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                        i,
                    )
                }) as *mut UnitClass);
                if (((unsafe { (*unitp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI4 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*unitp).Coord)).into(), (((*unitp).PrimaryFacing as i32)).into(), (((*unitp).SecondaryFacing as i32)).into(), (((unsafe { UnitClass::Get_Mission(&raw const (*(unitp).cast_const())) })
                                as i32)).into(), (((*(*unitp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi4 Units:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI5) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI5 UNITS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                )
            }))
        {
            'for_body: {
                unitp = ((unsafe {
                    StubHeapClass_UnitClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                        i,
                    )
                }) as *mut UnitClass);
                if (((unsafe { (*unitp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI5 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*unitp).Coord)).into(), (((*unitp).PrimaryFacing as i32)).into(), (((*unitp).SecondaryFacing as i32)).into(), (((unsafe { UnitClass::Get_Mission(&raw const (*(unitp).cast_const())) })
                                as i32)).into(), (((*(*unitp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi5 Units:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI6) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI6 UNITS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_UnitClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                )
            }))
        {
            'for_body: {
                unitp = ((unsafe {
                    StubHeapClass_UnitClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_14)),
                        i,
                    )
                }) as *mut UnitClass);
                if (((unsafe { (*unitp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI6 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*unitp).Coord as i32) + ((*unitp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Facing2:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*unitp).Coord)).into(), (((*unitp).PrimaryFacing as i32)).into(), (((*unitp).SecondaryFacing as i32)).into(), (((unsafe { UnitClass::Get_Mission(&raw const (*(unitp).cast_const())) })
                                as i32)).into(), (((*(*unitp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi6 Units:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI1) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI1 BUILDINGS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                )
            }))
        {
            'for_body: {
                bldgp = ((unsafe {
                    StubHeapClass_BuildingClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                        i,
                    )
                }) as *mut BuildingClass);
                if (((unsafe { (*bldgp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI1 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*bldgp).Coord)).into(), (((*bldgp).PrimaryFacing as i32)).into(), (((unsafe {
                                BuildingClass::Get_Mission(&raw const (*(bldgp).cast_const()))
                            }) as i32)).into(), (((*(*bldgp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi1 Buildings:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI2) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI2 BUILDINGS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                )
            }))
        {
            'for_body: {
                bldgp = ((unsafe {
                    StubHeapClass_BuildingClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                        i,
                    )
                }) as *mut BuildingClass);
                if (((unsafe { (*bldgp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI2 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*bldgp).Coord)).into(), (((*bldgp).PrimaryFacing as i32)).into(), (((unsafe {
                                BuildingClass::Get_Mission(&raw const (*(bldgp).cast_const()))
                            }) as i32)).into(), (((*(*bldgp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi2 Buildings:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI3) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI3 BUILDINGS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                )
            }))
        {
            'for_body: {
                bldgp = ((unsafe {
                    StubHeapClass_BuildingClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                        i,
                    )
                }) as *mut BuildingClass);
                if (((unsafe { (*bldgp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI3 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*bldgp).Coord)).into(), (((*bldgp).PrimaryFacing as i32)).into(), (((unsafe {
                                BuildingClass::Get_Mission(&raw const (*(bldgp).cast_const()))
                            }) as i32)).into(), (((*(*bldgp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi3 Buildings:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI4) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI4 BUILDINGS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                )
            }))
        {
            'for_body: {
                bldgp = ((unsafe {
                    StubHeapClass_BuildingClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                        i,
                    )
                }) as *mut BuildingClass);
                if (((unsafe { (*bldgp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI4 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*bldgp).Coord)).into(), (((*bldgp).PrimaryFacing as i32)).into(), (((unsafe {
                                BuildingClass::Get_Mission(&raw const (*(bldgp).cast_const()))
                            }) as i32)).into(), (((*(*bldgp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi4 Buildings:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI5) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI5 BUILDINGS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                )
            }))
        {
            'for_body: {
                bldgp = ((unsafe {
                    StubHeapClass_BuildingClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                        i,
                    )
                }) as *mut BuildingClass);
                if (((unsafe { (*bldgp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI5 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*bldgp).Coord)).into(), (((*bldgp).PrimaryFacing as i32)).into(), (((unsafe {
                                BuildingClass::Get_Mission(&raw const (*(bldgp).cast_const()))
                            }) as i32)).into(), (((*(*bldgp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi5 Buildings:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    if !(unsafe { HouseClass::As_Pointer(HousesType_HOUSE_MULTI6) }).is_null() {
        (*GameCRC_72_get_mut()) = 0_u64;
        (unsafe {
            cnc_queue_fprintf(fp as *mut c_void, c"-------------------- MULTI6 BUILDINGS -------------------\n".as_ptr()
                    as *const c_char, Box::new([] as [CrtArg; 0]))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                StubHeapClass_BuildingClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                )
            }))
        {
            'for_body: {
                bldgp = ((unsafe {
                    StubHeapClass_BuildingClass_::Active_Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_15)),
                        i,
                    )
                }) as *mut BuildingClass);
                if (((unsafe { (*bldgp).IOwner }) as i32)
                    == (HousesType_HOUSE_MULTI6 as i32))
                {
                    (unsafe {
                        Add_CRC_135(
                            (&raw mut (*GameCRC_72_get_mut())
                                as *mut u64),
                            ((((*bldgp).Coord as i32) + ((*bldgp).PrimaryFacing as i32)) as u64),
                        )
                    });
                    (unsafe {
                        cnc_queue_fprintf(fp as *mut c_void, c"COORD:%x   Facing:%d   Mission:%d   Type:%d\n".as_ptr()
                                as *const c_char, Box::new([(((*bldgp).Coord)).into(), (((*bldgp).PrimaryFacing as i32)).into(), (((unsafe {
                                BuildingClass::Get_Mission(&raw const (*(bldgp).cast_const()))
                            }) as i32)).into(), (((*(*bldgp).Class).Type)).into()]))
                    });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            Mono_Printf_113(
                c"Multi6 Buildings:%d\n".as_ptr(),
                Box::new([(*GameCRC_72_get_mut()).into()]),
            )
        });
    }
    rnd = (unsafe { rand_136() });
    (unsafe { Mono_Printf_113(c"Random Number:%d\n".as_ptr(), Box::new([(rnd).into()])) });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"\nRandom Number:%d\n".as_ptr() as *const c_char, Box::new([((rnd)).into()]))
    });
    (unsafe {
        Mono_Printf_113(
            c"My Frame:%d\n".as_ptr(),
            Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)).into()]),
        )
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"My Frame:%d\n".as_ptr() as *const c_char, Box::new([((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11))).into()]))
    });
    cnc_fclose(fp);
}
pub unsafe fn Init_Queue_Mono_91(mut net: *mut ConnManClass) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) == (0))
        && (unsafe { MonoClass::Is_Enabled() })
    {
        (*IsMono_75_get_mut()) = (true as i32);
    }
    if ((*IsMono_75_get_mut()) != 0) {
        (unsafe { MonoClass::Enable() });
    }
    if ((unsafe { ConnManClass::Num_Connections(&raw const (*(net).cast_const())) }) > (0)) {
        if ((*NetMonoMode_69_get_mut()) == (0)) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) == (0))
                || ((*NewMonoMode_70_get_mut()) != 0)
            {
                (unsafe {
                    ConnManClass::Configure_Debug(
                        &raw mut (*net),
                        0,
                        (::std::mem::size_of::<CommHeaderType>() as i32),
                        (::std::mem::size_of::<EventClass_EventType>() as i32),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut EventNames_51))
                            .as_mut_ptr(),
                        0,
                    )
                });
                (unsafe { ConnManClass::Mono_Debug_Print(&raw mut (*net), 0, 1) });
                (*NewMonoMode_70_get_mut()) = 0;
            } else {
                (unsafe { ConnManClass::Mono_Debug_Print(&raw mut (*net), 0, 0) });
            }
        } else {
            if ((*NewMonoMode_70_get_mut()) != 0) {
                (unsafe { Mono_Clear_Screen_137() });
                (unsafe {
                    Mono_Printf_113(
                        c"                         Queue AI:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                Build Packet Loop:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                       Frame Sync:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                Frame Sync Resend:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"               Frame Sync Timeout:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"           Frame Sync New Message:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                 DoList Execution:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                  DoList Cleaning:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe { Mono_Printf_113(c"\n".as_ptr(), Box::new([])) });
                (unsafe {
                    Mono_Printf_113(
                        c"                            Frame:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                  MPlayerMaxAhead:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                       their_recv:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                       their_sent:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                          my_sent:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (unsafe {
                    Mono_Printf_113(
                        c"                 DesiredFrameRate:\n".as_ptr(),
                        Box::new([]),
                    )
                });
                (*NewMonoMode_70_get_mut()) = 0;
            }
        }
    }
}
pub unsafe fn Update_Queue_Mono_92(mut net: *mut ConnManClass, mut flow_index: i32) {
    if ((*NetMonoMode_69_get_mut()) == (1)) {
        if ((flow_index) >= (0)) && ((flow_index) < (20)) {
            (unsafe { Mono_Set_Cursor_112(35, flow_index) });
            (*flowcount_138_get_mut())[(flow_index) as usize]
                .postfix_inc();
            (unsafe {
                Mono_Printf_113(
                    c"%d".as_ptr(),
                    Box::new([
                        ((*flowcount_138_get_mut())
                            [(flow_index) as usize])
                            .into(),
                    ]),
                )
            });
        }
    } else {
        (unsafe { ConnManClass::Mono_Debug_Print(&raw mut (*net), 0, 0) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct flowcount_138_SyncCell<T>(T);
impl<T> std::ops::Deref for flowcount_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for flowcount_138_SyncCell<T> {}
unsafe impl<T> Send for flowcount_138_SyncCell<T> {}

unsafe fn __static_init_flowcount_138() -> flowcount_138_SyncCell<[i32; 20]> {
    flowcount_138_SyncCell(unsafe { 
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

    })
}

/// The static, initialised exactly once.
pub static flowcount_138: std::sync::OnceLock<flowcount_138_SyncCell<[i32; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn flowcount_138_get() -> &'static [i32; 20] {
    &flowcount_138.get_or_init(|| unsafe { __static_init_flowcount_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn flowcount_138_get_mut() -> &'static mut [i32; 20] {
    let cell = flowcount_138.get_or_init(|| unsafe { __static_init_flowcount_138() });
    &mut (*(cell as *const flowcount_138_SyncCell<[i32; 20]> as *mut flowcount_138_SyncCell<[i32; 20]>)).0
}
pub unsafe fn Print_Framesync_Values_106(
    mut curframe: i64,
    mut max_ahead: u64,
    mut num_connections: i32,
    mut their_recv: *mut u16,
    mut their_sent: *mut u16,
    mut my_sent: u16,
) {
    let mut i: i32 = 0_i32;
    if ((*NetMonoMode_69_get_mut()) == (1)) {
        (unsafe { Mono_Set_Cursor_112(35, 9) });
        (unsafe { Mono_Printf_113(c"%d".as_ptr(), Box::new([(curframe).into()])) });
        (unsafe { Mono_Set_Cursor_112(35, 10) });
        (unsafe { Mono_Printf_113(c"%d".as_ptr(), Box::new([(max_ahead).into()])) });
        i = 0;
        'loop_: while ((i) < (num_connections)) {
            'for_body: {
                (unsafe { Mono_Set_Cursor_112(((35) + ((i) * (5))), 11) });
                (unsafe {
                    Mono_Printf_113(
                        c"%4d".as_ptr(),
                        Box::new([((*their_recv.offset((i) as isize)) as i32).into()]),
                    )
                });
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (num_connections)) {
            'for_body: {
                (unsafe { Mono_Set_Cursor_112(((35) + ((i) * (5))), 12) });
                (unsafe {
                    Mono_Printf_113(
                        c"%4d".as_ptr(),
                        Box::new([((*their_sent.offset((i) as isize)) as i32).into()]),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe { Mono_Set_Cursor_112(35, 13) });
        (unsafe { Mono_Printf_113(c"%4d".as_ptr(), Box::new([(my_sent as i32).into()])) });
        (unsafe { Mono_Set_Cursor_112(35, 14) });
        (unsafe {
            Mono_Printf_113(
                c"%2d".as_ptr(),
                Box::new([
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_39)).into(),
                ]),
            )
        });
    }
}
pub unsafe fn Dump_Packet_Too_Late_Stuff_127(mut event: *mut EventClass) {
    let mut fp: *mut c_void = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    fp = cnc_fopen(c"toolate.txt".as_ptr(), c"wt".as_ptr());
    if !(!(fp).is_null()) {
        return;
    }
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"--------- Event data: -------------------\n".as_ptr() as *const c_char, Box::new([] as [CrtArg; 0]))
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"Type:       %s\n".as_ptr() as *const c_char, Box::new([CrtArg::Str((((*std::cell::LazyCell::force_mut(&mut *&raw mut EventNames_51))
                [((std::ptr::read_unaligned(event)).Type) as usize])) as *const c_char)]))
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"Frame:      %d\n".as_ptr() as *const c_char, Box::new([(((std::ptr::read_unaligned(event)).Frame as i32)).into()]))
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"ID:         %d\n".as_ptr() as *const c_char, Box::new([(((std::ptr::read_unaligned(event)).ID as i32)).into()]))
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"MPlayerID:  %04x\n".as_ptr() as *const c_char, Box::new([(((*event).MPlayerID as i32)).into()]))
    });
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_33))) {
        'for_body: {
            if (((*event).MPlayerID as i32)
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_35))[(i) as usize]
                    as i32))
            {
                (unsafe {
                    cnc_queue_fprintf(fp as *mut c_void, c"Player\'s Name: %s".as_ptr() as *const c_char, Box::new([CrtArg::Str((((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_37))
                            [(i) as usize]
                            .as_mut_ptr())) as *const c_char)]))
                });
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"----------- My data: ------------------\n".as_ptr() as *const c_char, Box::new([] as [CrtArg; 0]))
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"Frame:%d\n".as_ptr() as *const c_char, Box::new([((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11))).into()]))
    });
    (unsafe {
        cnc_queue_fprintf(fp as *mut c_void, c"MaxAhead:%d\n".as_ptr() as *const c_char, Box::new([CrtArg::Signed(((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31))) as i64)]))
    });
    cnc_fclose(fp);
}
pub unsafe fn __cpp2rust_init_globals() {
    *tmp_flag_71_get();
    *GameCRC_72_get();
    *CRC_73_get();
    *ColorNames_74_get();
    *NetMonoMode_69_get();
    *NewMonoMode_70_get();
    *IsMono_75_get();
}

// ---- recorder closure + globals (patch-restored; mirrors queuestub.cpp) ----
pub static mut CNC_CONN_IDS: [i32; 8] = [0; 8];
pub static mut CNC_CONN_NUM: i32 = 0;
pub static mut CNC_CONN_SERVICE: i32 = 0;
pub static mut CNC_CONN_SENDN: i32 = 0;
pub static mut CNC_CONN_LASTLEN: i32 = 0;
pub static mut CNC_CONN_LASTACK: i32 = 0;
pub static mut CNC_CONN_SENT: [u8; 65536] = [0; 65536];
pub static mut CNC_CONN_SENTLEN: i32 = 0;
pub static mut CNC_RESP_TIME: u64 = 0;
pub static mut CNC_PRIV_SEND: i32 = 0;
pub static mut CNC_TIMING_RETRY: u64 = 0;
pub static mut CNC_TIMING_RETRIES: i32 = 0;
pub static mut CNC_TIMING_TIMEOUT: u64 = 0;
pub static mut CNC_IN_DATA: [[u8; 4096]; 16] = [[0; 4096]; 16];
pub static mut CNC_IN_LEN: [i32; 16] = [0; 16];
pub static mut CNC_IN_ID: [i32; 16] = [0; 16];
pub static mut CNC_IN_HEAD: i32 = 0;
pub static mut CNC_IN_TAIL: i32 = 0;
pub static mut CNC_KBD_CHECKKEYNUM: i32 = 0;
pub static mut CNC_KBD_GETKEY: i32 = 0;
pub static mut CNC_KBD_CHECKKEY: i32 = 0;
pub static mut CNC_KBD_GETKEYNUM: i32 = 0;
pub static mut CNC_MOUSE_X: i32 = 0;
pub static mut CNC_MOUSE_Y: i32 = 0;
pub static mut CNC_ERASEMOUSE_N: i32 = 0;
pub static mut CNC_MONO_EN: i32 = 0;
pub static mut CNC_MONO_DIS: i32 = 0;
pub static mut CNC_MONO_ENABLED: bool = false;
pub static mut CNC_MONO_PRINTN: i32 = 0;
pub static mut CNC_MONO_LAST: [c_char; 512] = [0; 512];
pub static mut CNC_MSGBOX_N: i32 = 0;
pub static mut CNC_MSGBOX_LAST: i32 = 0;
pub static mut CNC_DEBUGSTR_N: i32 = 0;
pub static mut CNC_DEBUGSTR_LAST: [c_char; 512] = [0; 512];
pub static mut CNC_CALLBACK_N: i32 = 0;
pub static mut CNC_RD_N: i32 = 0;
pub static mut CNC_RD_RECONN: i32 = 0;
pub static mut CNC_RD_FRESH: i32 = 0;
pub static mut CNC_RD_OLDEST: i32 = 0;
pub static mut CNC_RD_TIME: i32 = 0;
pub static mut CNC_DESTROYCONN_N: i32 = 0;
pub static mut CNC_KBDPROC_N: i32 = 0;
pub static mut CNC_KBDPROC_LAST: i32 = 0;
pub static mut CNC_STATS_N: i32 = 0;
pub static mut CNC_REC_BUF: [u8; 1048576] = [0; 1048576];
pub static mut CNC_REC_LEN: i32 = 0;
pub static mut CNC_REC_WPOS: i32 = 0;
pub static mut CNC_REC_RPOS: i32 = 0;
pub static mut CNC_MAP_INPUTN: i32 = 0;
pub static mut CNC_MAP_RENDERN: i32 = 0;
pub static mut CNC_MAP_REDRAWN: i32 = 0;
pub static mut CNC_MAP_KEY: i32 = 0;
pub static mut CNC_MAP_X: i32 = 0;
pub static mut CNC_MAP_Y: i32 = 0;
pub static mut CNC_EXEC_TYPE: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_FRAME: [u32; 512] = [0; 512];
pub static mut CNC_EXEC_ID: [u32; 512] = [0; 512];
pub static mut CNC_EXEC_WHOM: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_MISSION: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_MPLAYER: [i32; 512] = [0; 512];
pub static mut CNC_EXEC_N: i32 = 0;
pub static mut CNC_TD_HOUSETYPES: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<HouseTypeClass>() }));
fn cnc_td_houses_init() -> [HouseClass; 10] {
    let mut arr: [HouseClass; 10] = unsafe { std::mem::zeroed() };
    let names: [&str; 10] = ["GoodGuy","BadGuy","Neutral","JP","Multi1","Multi2","Multi3","Multi4","Multi5","Multi6"];
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSETYPES);
        for i in 0..10 {
            types[i].House = i as HousesType;
            let nb = names[i].as_bytes();
            for (j, b) in nb.iter().enumerate() { if j < 31 { types[i].IniName[j] = *b as c_char; } }
            types[i].IniName[31] = 0;
            arr[i].Class = &raw mut types[i];
            for (j, b) in nb.iter().enumerate() { if j < 31 { arr[i].IniName[j] = *b as c_char; } }
            arr[i].IniName[31] = 0;
        }
    }
    arr
}
pub static mut CNC_TD_HOUSES: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| cnc_td_houses_init());
fn cnc_td_houses_heap_init() -> HouseHeapClass {
    unsafe {
        let mut h: HouseHeapClass = std::mem::zeroed();
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        for i in 0..10 { h.Items[i] = &raw mut houses[i]; }
        h.Num = 10;
        h
    }
}
pub static mut CNC_TD_WWMOUSE: std::cell::LazyCell<WWMouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<WWMouseClass>() });
fn cnc_td_event_length_init() -> [u8; 27] {
    [
        0,
        ::std::mem::size_of::<anon_56>() as u8,
        ::std::mem::size_of::<anon_57>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        0, 0,
        ::std::mem::size_of::<anon_62>() as u8,
        0,
        ::std::mem::size_of::<anon_56>() as u8,
        ::std::mem::size_of::<anon_61>() as u8,
        ::std::mem::size_of::<RTTIType>() as u8,
        ::std::mem::size_of::<RTTIType>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_63>() as u8,
        0,
        ::std::mem::size_of::<anon_55>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_54>() as u8,
        ::std::mem::size_of::<anon_53>() as u8,
        0, 0,
        ::std::mem::size_of::<u8>() as u8,
        ::std::mem::size_of::<anon_64>() as u8,
        ::std::mem::size_of::<anon_59>() as u8,
        ::std::mem::size_of::<anon_65>() as u8,
        ::std::mem::size_of::<anon_66>() as u8,
    ]
}
fn cnc_td_event_names_init() -> [*mut c_char; 27] {
    [
        c"EMPTY".as_ptr() as *mut c_char, c"ALLY".as_ptr() as *mut c_char,
        c"MEGAMISSION".as_ptr() as *mut c_char, c"IDLE".as_ptr() as *mut c_char,
        c"SCATTER".as_ptr() as *mut c_char, c"DESTRUCT".as_ptr() as *mut c_char,
        c"DEPLOY".as_ptr() as *mut c_char, c"PLACE".as_ptr() as *mut c_char,
        c"OPTIONS".as_ptr() as *mut c_char, c"GAMESPEED".as_ptr() as *mut c_char,
        c"PRODUCE".as_ptr() as *mut c_char, c"SUSPEND".as_ptr() as *mut c_char,
        c"ABANDON".as_ptr() as *mut c_char, c"PRIMARY".as_ptr() as *mut c_char,
        c"SPECIAL_PLACE".as_ptr() as *mut c_char, c"EXIT".as_ptr() as *mut c_char,
        c"ANIMATION".as_ptr() as *mut c_char, c"REPAIR".as_ptr() as *mut c_char,
        c"SELL".as_ptr() as *mut c_char, c"SPECIAL".as_ptr() as *mut c_char,
        c"FRAMESYNC".as_ptr() as *mut c_char, c"MESSAGE".as_ptr() as *mut c_char,
        c"RESPONSE_TIME".as_ptr() as *mut c_char, c"FRAMEINFO".as_ptr() as *mut c_char,
        c"ARCHIVE".as_ptr() as *mut c_char, c"TIMING".as_ptr() as *mut c_char,
        c"PROCESS_TIME".as_ptr() as *mut c_char,
    ]
}
pub static mut Frame_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut PlayerPtr_12: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| unsafe {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
    &raw mut houses[0]
});
pub static mut Infantry_13: std::cell::LazyCell<StubHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_InfantryClass_::default());
pub static mut Units_14: std::cell::LazyCell<StubHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_UnitClass_::default());
pub static mut Buildings_15: std::cell::LazyCell<StubHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| StubHeapClass_BuildingClass_::default());
pub static mut Houses_16: std::cell::LazyCell<HouseHeapClass> =
    std::cell::LazyCell::new(|| cnc_td_houses_heap_init());
pub static mut Map_17: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
pub static mut Options_18: std::cell::LazyCell<OptionsClass> =
    std::cell::LazyCell::new(|| OptionsClass::default());
pub static mut Ipx_19: std::cell::LazyCell<ConnManClass> =
    std::cell::LazyCell::new(|| ConnManClass::default());
pub static mut WWMouse_20: std::cell::LazyCell<*mut WWMouseClass> = std::cell::LazyCell::new(|| unsafe {
    &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_WWMOUSE)
});
pub static mut HidPage_21: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed::<GraphicViewPortClass>() });
pub static mut AllSurfaces_22: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| SurfaceMonitorClass::default());
pub static mut GameActive_23: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut ScenarioCRC_24: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_25: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| GameType_GAME_NORMAL);
pub static mut PlaybackGame_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut RecordGame_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut AllowAttract_28: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CommProtocol_29: std::cell::LazyCell<CommProtocolType> =
    std::cell::LazyCell::new(|| CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP);
pub static mut FrameSendRate_30: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 1);
pub static mut MPlayerMaxAhead_31: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerMax_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerCount_33: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerLocalID_34: std::cell::LazyCell<u8> = std::cell::LazyCell::new(|| 0);
pub static mut MPlayerID_35: std::cell::LazyCell<[u8; 6]> = std::cell::LazyCell::new(|| [0; 6]);
pub static mut MPlayerHouses_36: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| [-1, -1, -1, -1, -1, -1]);
pub static mut MPlayerNames_37: std::cell::LazyCell<[[c_char; 12]; 6]> =
    std::cell::LazyCell::new(|| [[0; 12]; 6]);
pub static mut TheirProcessTime_38: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| [0; 5]);
pub static mut DesiredFrameRate_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ProcessTicks_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ProcessFrames_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut MetaPacket_42: std::cell::LazyCell<*mut c_char> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MetaSize_43: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut RecordFile_44: std::cell::LazyCell<CCFileClass> =
    std::cell::LazyCell::new(|| CCFileClass::default());
pub static mut SpecialDialog_45: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| SpecialDialogType_SDLG_NONE);
pub static mut NewMaxAheadFrame1_46: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut NewMaxAheadFrame2_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameStatisticsPacketSent_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ConnectionLost_49: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut EventLength_50: std::cell::LazyCell<[u8; 27]> =
    std::cell::LazyCell::new(|| cnc_td_event_length_init());
pub static mut EventNames_51: std::cell::LazyCell<[*mut c_char; 27]> =
    std::cell::LazyCell::new(|| cnc_td_event_names_init());
pub static mut OutList_67: std::cell::LazyCell<QueueClass_EventClass__256_> =
    std::cell::LazyCell::new(|| QueueClass_EventClass__256_::default());
pub static mut DoList_68: std::cell::LazyCell<QueueClass_EventClass__2048_> =
    std::cell::LazyCell::new(|| QueueClass_EventClass__2048_::default());

unsafe fn cnc_td_player_house_id() -> u32 {
    let pp = *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_12);
    let heap = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16);
    let id = HouseHeapClass::ID(heap as *const HouseHeapClass, pp);
    (id as u32) & 15
}
unsafe fn cnc_td_frame_val() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_11)) as u32
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut src: u16, mut mission: MissionType, mut target: u16, mut destination: u16) {
        (*this) = std::mem::zeroed();
        (*this).ID = cnc_td_player_house_id();
        (*this).Type = EventClass_EventType_MEGAMISSION;
        (*this).Frame = cnc_td_frame_val() & 0x07FF_FFFF;
        (*this).Data.MegaMission.Whom = src;
        (*this).Data.MegaMission.Mission = mission;
        (*this).Data.MegaMission.Target = target;
        (*this).Data.MegaMission.Destination = destination;
    }
    pub unsafe fn construct_2(this: *mut Self, mut type_: EventClass_EventType) {
        (*this) = std::mem::zeroed();
        (*this).ID = cnc_td_player_house_id();
        (*this).Type = type_;
        (*this).Frame = cnc_td_frame_val() & 0x07FF_FFFF;
    }
    pub unsafe fn Execute(this: *mut Self) {
        if CNC_EXEC_N < 512 {
            CNC_EXEC_TYPE[CNC_EXEC_N as usize] = (*this).Type as i32;
            CNC_EXEC_FRAME[CNC_EXEC_N as usize] = (*this).Frame;
            CNC_EXEC_ID[CNC_EXEC_N as usize] = (*this).ID;
            CNC_EXEC_WHOM[CNC_EXEC_N as usize] = (*this).Data.MegaMission.Whom as i32;
            CNC_EXEC_MISSION[CNC_EXEC_N as usize] = (*this).Data.MegaMission.Mission as i32;
            CNC_EXEC_MPLAYER[CNC_EXEC_N as usize] = (*this).MPlayerID as i32;
            CNC_EXEC_N += 1;
        }
    }
}
macro_rules! cnc_queue_td_impl {
    ($T:ty, $N:expr) => {
        impl $T {
            pub unsafe fn Add(this: *mut Self, q: *const EventClass) -> i32 {
                if (*this).Count < $N {
                    (*this).Array[(*this).Tail as usize] = *q;
                    (*this).Tail = ((*this).Tail + 1) & ($N - 1);
                    (*this).Count += 1;
                    1
                } else {
                    // TIBERIANDAWN/QUEUE.H:187 Add() Mono_Printf on full.
                    Mono_Printf_113(c"Queue Add failed Count %d size %d tail %d head %d \n".as_ptr(), Box::new([(*this).Count.into(), ($N).into(), (*this).Tail.into(), (*this).Head.into()]));
                    0
                }
            }
            pub unsafe fn First(this: *mut Self) -> *mut EventClass {
                &raw mut (*this).Array[(*this).Head as usize]
            }
            pub unsafe fn Next(this: *mut Self) -> i32 {
                if (*this).Count != 0 {
                    (*this).Head = ((*this).Head + 1) & ($N - 1);
                    (*this).Count -= 1;
                }
                (*this).Count
            }
            pub unsafe fn operator_index(this: *mut Self, index: i32) -> *mut EventClass {
                &raw mut (*this).Array[(((*this).Head + index) & ($N - 1)) as usize]
            }
            pub unsafe fn Init(this: *mut Self) {
                (*this).Count = 0; (*this).Head = 0; (*this).Tail = 0;
            }
            pub unsafe fn Get_Head(this: *const Self) -> i32 { (*this).Head }
            pub unsafe fn Get_Tail(this: *const Self) -> i32 { (*this).Tail }
            pub unsafe fn Get_Array(this: *mut Self) -> *mut EventClass {
                (*this).Array.as_mut_ptr()
            }
        }
    };
}
cnc_queue_td_impl!(QueueClass_EventClass__256_, 256);
cnc_queue_td_impl!(QueueClass_EventClass__2048_, 2048);
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        let houses = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TD_HOUSES);
        &raw mut houses[(h as usize)]
    }
}
impl HouseHeapClass {
    pub unsafe fn ID(this: *const Self, p: *mut HouseClass) -> i32 {
        for i in 0..(*this).Num {
            if (*this).Items[i as usize] == p { return i; }
        }
        -1
    }
}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, set: i64, start: i32) -> i64 {
        (*this).DelayTime = set;
        (*this).Started = start != 0;
        set
    }
    pub unsafe fn Time(this: *const Self) -> i64 { (*this).DelayTime }
    pub unsafe fn Reset(this: *mut Self, start: i32) -> i64 {
        (*this).DelayTime = 0;
        (*this).Started = start != 0;
        0
    }
    pub unsafe fn Stop(this: *mut Self) -> i64 { (*this).Started = false; (*this).DelayTime }
    pub unsafe fn Start(this: *mut Self) -> i64 { (*this).Started = true; (*this).DelayTime }
}
impl ConnManClass {
    pub unsafe fn Num_Connections(this: *const Self) -> i32 { CNC_CONN_NUM }
    pub unsafe fn Connection_ID(this: *const Self, index: i32) -> i32 {
        if index >= 0 && index < CNC_CONN_NUM { CNC_CONN_IDS[index as usize] } else { -1 }
    }
    pub unsafe fn Connection_Index(this: *const Self, id: i32) -> i32 {
        for i in 0..CNC_CONN_NUM { if CNC_CONN_IDS[i as usize] == id { return i; } }
        -1
    }
    pub unsafe fn Service(this: *mut Self) { CNC_CONN_SERVICE += 1; }
    pub unsafe fn Get_Private_Message(this: *mut Self, buf: *mut c_char, len: *mut i32, id: *mut i32) -> i32 {
        if CNC_IN_HEAD >= CNC_IN_TAIL { return 0; }
        let i = CNC_IN_HEAD as usize;
        std::ptr::copy_nonoverlapping(CNC_IN_DATA[i].as_ptr(), buf as *mut u8, CNC_IN_LEN[i] as usize);
        *len = CNC_IN_LEN[i];
        *id = CNC_IN_ID[i];
        CNC_IN_HEAD += 1;
        1
    }
    pub unsafe fn Send_Private_Message(this: *mut Self, buf: *mut c_void, len: i32, ack_req: i32) {
        CNC_CONN_SENDN += 1;
        CNC_CONN_LASTLEN = len;
        CNC_CONN_LASTACK = ack_req;
        if len > 0 {
            let n = if len < 65536 { len } else { 65536 };
            std::ptr::copy_nonoverlapping(buf as *const u8, CNC_CONN_SENT.as_mut_ptr(), n as usize);
            CNC_CONN_SENTLEN = n;
        }
    }
    pub unsafe fn Private_Num_Send(this: *const Self) -> i32 { CNC_PRIV_SEND }
    pub unsafe fn Response_Time(this: *const Self) -> u64 { CNC_RESP_TIME }
    pub unsafe fn Set_Timing(this: *mut Self, retry: u64, maxretries: i32, timeout: u64) {
        CNC_TIMING_RETRY = retry;
        CNC_TIMING_RETRIES = maxretries;
        CNC_TIMING_TIMEOUT = timeout;
    }
    pub unsafe fn Reset_Response_Time(this: *mut Self) {}
    pub unsafe fn Configure_Debug(this: *mut Self, a: i32, b: i32, c: i32, names: *mut *mut c_char, d: i32) {}
    pub unsafe fn Mono_Debug_Print(this: *mut Self, a: i32, b: i32) {}
}
impl MonoClass {
    pub unsafe fn Enable() { CNC_MONO_EN += 1; CNC_MONO_ENABLED = true; }
    pub unsafe fn Disable() { CNC_MONO_DIS += 1; CNC_MONO_ENABLED = false; }
    pub unsafe fn Is_Enabled() -> bool { CNC_MONO_ENABLED }
}
impl CCMessageBox {
    pub unsafe fn Process_2(this: *mut Self, msg: i32, b1: i32, b2: i32, b3: i32, preserve: bool) -> i32 {
        CNC_MSGBOX_N += 1;
        CNC_MSGBOX_LAST = msg;
        0
    }
}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, buf: *const c_void, size: i32) -> i32 {
        if size <= 0 { return 0; }
        let mut n = size;
        if CNC_REC_WPOS + n > 1048576 { n = 1048576 - CNC_REC_WPOS; }
        if n < 0 { n = 0; }
        std::ptr::copy_nonoverlapping(buf as *const u8, CNC_REC_BUF.as_mut_ptr().add(CNC_REC_WPOS as usize), n as usize);
        CNC_REC_WPOS += n;
        if CNC_REC_WPOS > CNC_REC_LEN { CNC_REC_LEN = CNC_REC_WPOS; }
        n
    }
    pub unsafe fn Read(this: *mut Self, buf: *mut c_void, size: i32) -> i32 {
        if size <= 0 || CNC_REC_RPOS >= CNC_REC_LEN { return 0; }
        let mut n = size;
        if CNC_REC_RPOS + n > CNC_REC_LEN { n = CNC_REC_LEN - CNC_REC_RPOS; }
        std::ptr::copy_nonoverlapping(CNC_REC_BUF.as_ptr().add(CNC_REC_RPOS as usize), buf as *mut u8, n as usize);
        CNC_REC_RPOS += n;
        n
    }
}
impl MapClass {
    pub unsafe fn Input(this: *mut Self, input: *mut u16, x: *mut i32, y: *mut i32) {
        CNC_MAP_INPUTN += 1;
        *input = CNC_MAP_KEY as u16;
        *x = CNC_MAP_X;
        *y = CNC_MAP_Y;
    }
    pub unsafe fn Render(this: *mut Self) { CNC_MAP_RENDERN += 1; }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, redraw: bool) { CNC_MAP_REDRAWN += 1; }
}
impl WWMouseClass {
    pub unsafe fn Erase_Mouse(this: *mut Self, page: *mut GraphicViewPortClass, erase: i32) {
        CNC_ERASEMOUSE_N += 1;
    }
}
pub unsafe fn Call_Back_108() { CNC_CALLBACK_N += 1; }
pub unsafe fn Check_Key_118() -> i32 { CNC_KBD_CHECKKEY }
pub unsafe fn Check_Key_Num_131() -> i32 { CNC_KBD_CHECKKEYNUM }
pub unsafe fn Get_Key_132() -> i32 { CNC_KBD_GETKEY }
pub unsafe fn Get_Key_Num_119() -> i32 { CNC_KBD_GETKEYNUM }
pub unsafe fn CCDebugString_111(msg: *const c_char) {
    CNC_DEBUGSTR_N += 1;
    let mut i = 0;
    if !msg.is_null() {
        while i < 511 && *msg.add(i) != 0 { CNC_DEBUGSTR_LAST[i] = *msg.add(i); i += 1; }
    }
    CNC_DEBUGSTR_LAST[i] = 0;
}
pub unsafe fn Destroy_Connection_122(id: i32, error: i32) {
    CNC_DESTROYCONN_N += 1;
    for i in 0..CNC_CONN_NUM {
        if CNC_CONN_IDS[i as usize] == id {
            let mut j = i;
            while j < CNC_CONN_NUM - 1 {
                CNC_CONN_IDS[j as usize] = CNC_CONN_IDS[(j + 1) as usize];
                j += 1;
            }
            CNC_CONN_NUM -= 1;
            break;
        }
    }
}
pub unsafe fn Get_Mouse_X_133() -> i32 { CNC_MOUSE_X }
pub unsafe fn Get_Mouse_Y_134() -> i32 { CNC_MOUSE_Y }
pub unsafe fn Keyboard_Process_109(input: *mut u16) {
    CNC_KBDPROC_N += 1;
    CNC_KBDPROC_LAST = (*input) as i32;
}
pub unsafe fn Mono_Clear_Screen_137() {}
pub unsafe fn Mono_Set_Cursor_112(x: i32, y: i32) {}
pub unsafe fn Net_Reconnect_Dialog_117(reconn: i32, fresh: i32, oldest_index: i32, timeval: i32) {
    CNC_RD_N += 1;
    CNC_RD_RECONN = reconn;
    CNC_RD_FRESH = fresh;
    CNC_RD_OLDEST = oldest_index;
    CNC_RD_TIME = timeval;
}
pub unsafe fn Register_Game_End_Time_120() { CNC_STATS_N += 1; }
pub unsafe fn Send_Statistics_Packet_121() { CNC_STATS_N += 1; }
pub unsafe fn rand_136() -> i32 {
    unsafe extern "C" {
        #[link_name = "rand"]
        fn cnc_queue_td_rand() -> i32;
    }
    cnc_queue_td_rand()
}
pub unsafe fn Mono_Printf_113(string: *const c_char, args: Box<[VaArg]>) -> i32 {
    // cnc_sprintf renders CrtArg::Unsigned with %d/%i literally; shipped
    // Mono_Printf calls pass unsigned values to %d (e.g. GameCRC), so
    // widen those args to Signed by conversion kind.
    let mut convs: Vec<char> = Vec::new();
    unsafe {
        let mut p = string;
        while !p.is_null() && *p != 0 {
            if *p == ('%' as c_char) {
                p = p.add(1);
                if *p == ('%' as c_char) { p = p.add(1); continue; }
                while *p != 0 && (((*p as u8).is_ascii_digit()) || *p == ('-' as c_char) || *p == ('+' as c_char) || *p == ('.' as c_char) || *p == (' ' as c_char)) { p = p.add(1); }
                if *p != 0 { convs.push((*p as u8) as char); p = p.add(1); }
            } else { p = p.add(1); }
        }
    }
    let crt: Vec<CrtArg> = args.iter().enumerate().map(|(idx, a)| match a {
        VaArg::UInt(v) if convs.get(idx).map(|c| *c == 'd' || *c == 'i').unwrap_or(false) => CrtArg::Signed(*v as i64),
        VaArg::Int(v) => CrtArg::Signed(*v),
        VaArg::UInt(v) => CrtArg::Unsigned(*v),
        VaArg::Str(p) => CrtArg::Str(*p),
        VaArg::Ptr(p) => CrtArg::Str((*p) as *const c_char),
        VaArg::Float(v) => CrtArg::Signed(*v as i64),
    }).collect();
    let n = cnc_sprintf(CNC_MONO_LAST.as_mut_ptr(), string, crt.into_boxed_slice().into());
    CNC_MONO_PRINTN += 1;
    if n < 0 { 0 } else { n }
}
pub unsafe fn cnc_queue_fprintf(stream: *mut c_void, fmt: *const c_char, args: Box<[CrtArg]>) -> i32 {
    let mut buf = vec![0 as c_char; 8192];
    let n = cnc_sprintf(buf.as_mut_ptr(), fmt, args);
    unsafe extern "C" {
        #[link_name = "fputs"]
        fn cnc_queue_fputs(s: *const c_char, stream: *mut c_void) -> i32;
    }
    if n >= 0 { cnc_queue_fputs(buf.as_ptr(), stream); }
    n
}
pub unsafe fn cnc_queue_printf(fmt: *const c_char, args: Box<[CrtArg]>) -> i32 {
    let mut buf = vec![0 as c_char; 8192];
    let n = cnc_sprintf(buf.as_mut_ptr(), fmt, args);
    unsafe extern "C" {
        #[link_name = "printf"]
        fn cnc_queue_cprintf(fmt2: *const c_char, s: *const c_char) -> i32;
    }
    if n >= 0 { cnc_queue_cprintf(c"%s".as_ptr(), buf.as_ptr()); }
    n
}
