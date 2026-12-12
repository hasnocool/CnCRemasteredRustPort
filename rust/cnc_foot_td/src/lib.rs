//! `FootClass` (Tiberian Dawn) -- `TIBERIANDAWN/FOOT.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: 769 own live
//! lines reaching `AircraftClass`, `BuildingClass`, `BulletTypeClass`,
//! `EventClass`, `FootClass`, `InfantryClass`, `InfantryTypeClass`,
//! `ObjectClass`, `RadioClass`, `TechnoClass`, `TechnoTypeClass`,
//! `Techno_Type_Class`, `TriggerClass` and `UnitClass`. The 41 shipped
//! bodies are the default/normal constructors, the destructor, `Mark`,
//! `Basic_Path`, the mission handlers, driver control, `Take_Damage`,
//! radio/click handling, `Death_Announcement`, `Greatest_Threat`,
//! `Can_Enter_Cell`, `Can_Demolish`, `Sell_Back` and `Likely_Coord`.
//!
//! This is a de-virtualised flattening over the closure in
//! `cpp/extracted/foot_td/footstub.h` (the `techno_td` stub chain with the
//! shipped `FOOT.H` in place of its narrowed stub `FootClass`):
//! `TechnoClass` and below keep their shipped bodies where the logic is
//! theirs, and the reached foreign methods plus the `Target_Legal`/`As_*`/
//! `Speak`/`IRandom` hooks are recorders with harness-configurable returns
//! (the `Map`/`PlayerPtr`/`Options`/`Special` globals likewise). The
//! recorder layout mirrors `footstub.cpp` field for field.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;
use std::os::raw::{c_char, c_void};

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Recorder (layout-identical to the C++ `CNC_FootTd_Record`)
// ---------------------------------------------------------------------------

/// The closure recorder, layout-identical to the C++ `CNC_FootTd_Record`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub HouseRefund_Calls: i32,
    pub HouseRefund_LastMoney: i32,
    pub MapPickUp_Calls: i32,
    pub MapPickUp_LastCell: i32,
    pub MapPickUp_LastObjNonNull: i32,
    pub MapPlaceDown_Calls: i32,
    pub MapPlaceDown_LastCell: i32,
    pub MapPlaceDown_LastObjNonNull: i32,
    pub MapRefresh_Calls: i32,
    pub MapRefresh_LastCell: i32,
    pub MapRefresh_ListNonNull: i32,
    pub MapPixelCoord_Return: u32,
    pub MapPixelCoord_Calls: i32,
    pub MapPixelCoord_LastX: i32,
    pub MapPixelCoord_LastY: i32,
    pub GoodieCheck_Calls: i32,
    pub GoodieCheck_LastObjNonNull: i32,
    pub GoodieCheck_LastSteel: i32,
    pub GoodieCheck_Return: i32,
    pub GetTrigger_Calls: i32,
    pub GetTrigger_ReturnNonNull: i32,
    pub TriggerSpring_Calls: i32,
    pub TriggerSpring_LastEvent: i32,
    pub TriggerSpring_LastCell: i32,
    pub TriggerSpring_Return: i32,
    pub TeamRemove_Calls: i32,
    pub TeamRemove_LastObjNonNull: i32,
    pub TeamRemove_LastTypeIndex: i32,
    pub TeamTookDamage_Calls: i32,
    pub TeamTookDamage_LastObjNonNull: i32,
    pub TeamTookDamage_LastResult: i32,
    pub TeamTookDamage_LastSourceNonNull: i32,
    pub TechnoLimbo_Calls: i32,
    pub TechnoLimbo_Return: i32,
    pub TechnoCanDemolish_Calls: i32,
    pub TechnoCanDemolish_Return: i32,
    pub TechnoDeleteThis_Calls: i32,
    pub SetMission_Calls: i32,
    pub SetMission_Last: i32,
    pub IRandom_Calls: i32,
    pub IRandom_LastMin: i32,
    pub IRandom_LastMax: i32,
    pub IRandom_Return: i32,
    pub MouseX_Calls: i32,
    pub MouseX_Return: i32,
    pub MouseY_Calls: i32,
    pub MouseY_Return: i32,
    pub OutListAdd_Calls: i32,
    pub OutListAdd_LastType: i32,
    pub OutListAdd_LastHouse: i32,
    pub OutListAdd_LastCoord: u32,
    pub OutListAdd_LastData: i32,
    pub OverlapList_Calls: i32,
    pub TargetLegal_Calls: i32,
    pub TargetLegal_Last: i32,
    pub TargetLegal_Return: i32,
    pub Speak_Calls: i32,
    pub Speak_LastVox: i32,
    pub Speak_LastHouseNonNull: i32,
    pub Speak_LastCoord: u32,
    pub AsTargetCell_Calls: i32,
    pub AsTargetCell_Last: i32,
    pub AsTargetCoord_Calls: i32,
    pub AsTargetCoord_Last: u32,
    pub AsTechno_Calls: i32,
    pub AsTechno_Last: i32,
    pub AsCoord_Calls: i32,
    pub AsCoord_Last: i32,
    pub AsCell_Calls: i32,
    pub AsCell_Last: i32,
}

const fn default_record() -> Record {
    Record {
        HouseRefund_Calls: 0,
        HouseRefund_LastMoney: 0,
        MapPickUp_Calls: 0,
        MapPickUp_LastCell: 0,
        MapPickUp_LastObjNonNull: 0,
        MapPlaceDown_Calls: 0,
        MapPlaceDown_LastCell: 0,
        MapPlaceDown_LastObjNonNull: 0,
        MapRefresh_Calls: 0,
        MapRefresh_LastCell: 0,
        MapRefresh_ListNonNull: 0,
        MapPixelCoord_Return: 0,
        MapPixelCoord_Calls: 0,
        MapPixelCoord_LastX: 0,
        MapPixelCoord_LastY: 0,
        GoodieCheck_Calls: 0,
        GoodieCheck_LastObjNonNull: 0,
        GoodieCheck_LastSteel: 0,
        GoodieCheck_Return: 1,
        GetTrigger_Calls: 0,
        GetTrigger_ReturnNonNull: 0,
        TriggerSpring_Calls: 0,
        TriggerSpring_LastEvent: 0,
        TriggerSpring_LastCell: 0,
        TriggerSpring_Return: 1,
        TeamRemove_Calls: 0,
        TeamRemove_LastObjNonNull: 0,
        TeamRemove_LastTypeIndex: -1,
        TeamTookDamage_Calls: 0,
        TeamTookDamage_LastObjNonNull: 0,
        TeamTookDamage_LastResult: 0,
        TeamTookDamage_LastSourceNonNull: 0,
        TechnoLimbo_Calls: 0,
        TechnoLimbo_Return: 1,
        TechnoCanDemolish_Calls: 0,
        TechnoCanDemolish_Return: 1,
        TechnoDeleteThis_Calls: 0,
        SetMission_Calls: 0,
        SetMission_Last: 0,
        IRandom_Calls: 0,
        IRandom_LastMin: 0,
        IRandom_LastMax: 0,
        IRandom_Return: 0,
        MouseX_Calls: 0,
        MouseX_Return: 0,
        MouseY_Calls: 0,
        MouseY_Return: 0,
        OutListAdd_Calls: 0,
        OutListAdd_LastType: 0,
        OutListAdd_LastHouse: 0,
        OutListAdd_LastCoord: 0,
        OutListAdd_LastData: 0,
        OverlapList_Calls: 0,
        TargetLegal_Calls: 0,
        TargetLegal_Last: 0,
        TargetLegal_Return: 0,
        Speak_Calls: 0,
        Speak_LastVox: 0,
        Speak_LastHouseNonNull: 0,
        Speak_LastCoord: 0,
        AsTargetCell_Calls: 0,
        AsTargetCell_Last: 0,
        AsTargetCoord_Calls: 0,
        AsTargetCoord_Last: 0,
        AsTechno_Calls: 0,
        AsTechno_Last: 0,
        AsCoord_Calls: 0,
        AsCoord_Last: 0,
        AsCell_Calls: 0,
        AsCell_Last: 0,
    }
}

static mut RECORD: Record = default_record();
static mut GAME_ACTIVE: bool = false;
static mut DUMMY_TRIGGER: TriggerClass = unsafe { std::mem::zeroed() };
static mut DUMMY_BULLET_TYPE: BulletTypeClass = unsafe { std::mem::zeroed() };

pub fn rec_reset() {
    unsafe { (&raw mut RECORD).write(default_record()) }
}
pub fn rec_record() -> Record {
    unsafe { *(&raw const RECORD) }
}
pub fn rec_game_active() -> bool {
    unsafe { *(&raw const GAME_ACTIVE) }
}
pub fn rec_set_game_active(value: bool) {
    unsafe { *(&raw mut GAME_ACTIVE) = value }
}
pub fn set_record_target_legal_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TargetLegal_Return = value }
}
pub fn set_record_goodie_check_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).GoodieCheck_Return = value }
}
pub fn set_record_irandom_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).IRandom_Return = value }
}
pub fn set_record_techno_limbo_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoLimbo_Return = value }
}
pub fn set_record_techno_can_demolish_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoCanDemolish_Return = value }
}

pub fn rec_set_frame(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Frame_17) = value;
    }
}
pub fn rec_set_special_flag(value: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::SpecialFlag_30) = value;
    }
}
pub fn rec_set_mplayer_blitz(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::MPlayerBlitz_31) = value;
    }
}
pub fn rec_set_mplayer_bases(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::MPlayerBases_32) = value;
    }
}
pub fn rec_set_player_ptr(value: *mut HouseClass) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::PlayerPtr_44) = value;
    }
}
pub fn rec_player_ptr() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::PlayerPtr_44) }
}
pub fn rec_set_game_to_play(value: GameEnum) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::GameToPlay_45) = value;
    }
}
pub fn rec_set_options_death_announce(value: u32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut generated::Options_49)).IsDeathAnnounce =
            value;
    }
}
pub fn rec_set_special(value: u32, scatter: u32) {
    unsafe {
        let s = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Special_48);
        (*s).IsSmartDefense = value;
        (*s).IsScatter = scatter;
    }
}

// ---------------------------------------------------------------------------
// Foreign collaborators: the same recorders as `footstub.cpp`, method for
// method. Plain reaches keep the stub's fixed answers (false / 0 / null);
// configurable reaches record into `RECORD` above.
// ---------------------------------------------------------------------------

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        rec_build_target(KindType_KIND_CELL, Coord_Cell_37((*this).Coord) as i32)
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Distance_29(_this: *mut Self, _target: u16) -> i32 {
        0
    }
    pub unsafe fn Distance_30(this: *const Self, coord: u32) -> i32 {
        Distance_68((*this).Coord, coord)
    }
    pub unsafe fn Distance_31(_this: *const Self, _cell: i16) -> i32 {
        0
    }
    pub unsafe fn Distance_32(_this: *const Self, _object: *const AbstractClass) -> i32 {
        0
    }
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Is_Techno(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Owner(_this: *const Self) -> HousesType {
        HousesType_HOUSE_NONE
    }
    pub unsafe fn Detach_All(_this: *mut Self, _all: bool) {}
    pub unsafe fn Overlap_List(_this: *const Self) -> *const i16 {
        unsafe { (*(&raw mut RECORD)).OverlapList_Calls += 1 };
        static DUMMY: [i16; 1] = [0];
        &raw const DUMMY[0]
    }
}

impl MissionClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
    pub unsafe fn Set_Mission(this: *mut Self, mission: MissionType) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.SetMission_Calls += 1;
            r.SetMission_Last = mission as i32;
        }
        (*this).Mission = mission;
    }
    pub unsafe fn Override_Mission(
        this: *mut Self,
        mission: MissionType,
        _tarcom: u16,
        _navcom: u16,
    ) {
        (*this).Mission = mission;
        (*this).SuspendedMission = mission;
    }
    pub unsafe fn Restore_Mission(_this: *mut Self) -> bool {
        false
    }
}

impl RadioClass {
    pub unsafe fn Transmit_Message_4(
        _this: *mut Self,
        _message: RadioMessageType,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
    pub unsafe fn Transmit_Message_5(
        _this: *mut Self,
        _message: RadioMessageType,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
}

impl TechnoClass {
    pub unsafe fn construct(this: *mut Self) {
        std::ptr::write_bytes(this as *mut u8, 0, std::mem::size_of::<TechnoClass>());
        (*this).House = std::ptr::null_mut();
        (*this).ArchiveTarget = 0;
    }
    pub unsafe fn construct_1(this: *mut Self, house: HousesType) {
        std::ptr::write_bytes(this as *mut u8, 0, std::mem::size_of::<TechnoClass>());
        (*this).House = HouseClass::As_Pointer(house);
        (*this).ArchiveTarget = 0;
    }
    pub unsafe fn Weapon_Range(_this: *const Self, _which: i32) -> i32 {
        0
    }
    pub unsafe fn Player_Assign_Mission(
        _this: *mut Self,
        _order: MissionType,
        _target: u16,
        _destination: u16,
    ) {
    }
    pub unsafe fn Enter_Idle_Mode(_this: *mut Self, _initial: bool) {}
    pub unsafe fn Can_Player_Move(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Can_Player_Fire(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u16) {
        (*this).TarCom = target;
    }
    pub unsafe fn Target_Something_Nearby(_this: *mut Self, _threat: ThreatType) -> bool {
        false
    }
    pub unsafe fn Scatter(_this: *mut Self, _source: u32, _forced: bool, _nokidding: bool) {}
    pub unsafe fn Risk(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Random_Animate(_this: *mut Self) {}
    pub unsafe fn In_Range_38(_this: *const Self, _coord: u32, _which: i32) -> bool {
        false
    }
    pub unsafe fn In_Range_39(
        _this: *const Self,
        _target: u16,
        _which: i32,
        _reciprocal_check: bool,
    ) -> bool {
        false
    }
    pub unsafe fn In_Range_40(
        _this: *const Self,
        _target: *const ObjectClass,
        _which: i32,
        _reciprocal_check: bool,
    ) -> bool {
        false
    }
    pub unsafe fn Greatest_Threat(_this: *const Self, _threat: ThreatType) -> u16 {
        0
    }
    pub unsafe fn Refund_Amount(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Stun(_this: *mut Self) {}
    pub unsafe fn Revealed(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _center: bool) {}
    pub unsafe fn Override_Mission(
        this: *mut Self,
        mission: MissionType,
        _tarcom: u16,
        _navcom: u16,
    ) {
        (*this).Mission = mission;
        (*this).SuspendedMission = mission;
    }
    pub unsafe fn Restore_Mission(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Receive_Message(
        _this: *mut Self,
        _from: *mut RadioClass,
        _message: RadioMessageType,
        _param: *mut i32,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        (*this).Coord = coord;
        (*this).IsInLimbo = 0;
        true
    }
    pub unsafe fn Detach(_this: *mut Self, _target: u16, _all: bool) {}
    pub unsafe fn Is_Discovered_By_Player(_this: *const Self, _player: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Owned_By_Player(_this: *const Self, _player: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Take_Damage(
        _this: *mut Self,
        _damage: *mut i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut TechnoClass,
    ) -> ResultType {
        ResultType_RESULT_NONE
    }
    pub unsafe fn Limbo(_this: *mut Self) -> bool {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TechnoLimbo_Calls += 1;
            r.TechnoLimbo_Return != 0
        }
    }
    pub unsafe fn Can_Demolish(_this: *const Self) -> bool {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TechnoCanDemolish_Calls += 1;
            r.TechnoCanDemolish_Return != 0
        }
    }
    pub unsafe fn Delete_This(_this: *mut Self) {
        unsafe { (*(&raw mut RECORD)).TechnoDeleteThis_Calls += 1 }
    }
    pub unsafe fn Do_Shimmer(_this: *mut Self) {}
    pub unsafe fn Occupy_List(_this: *const Self, _standing: bool) -> *const i16 {
        static DUMMY: [i16; 1] = [0];
        &raw const DUMMY[0]
    }
}

impl HouseClass {
    pub unsafe fn As_Pointer(_house: HousesType) -> *mut HouseClass {
        rec_player_ptr()
    }
    pub unsafe fn Is_Ally_2(_this: *const Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Is_Ally_3(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_4(_this: *const Self, _object: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Refund_Money(_this: *mut Self, money: u32) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.HouseRefund_Calls += 1;
            r.HouseRefund_LastMoney = money as i32;
        }
    }
}

impl MapClass {
    pub unsafe fn Pick_Up(_this: *mut Self, cell: i16, object: *mut ObjectClass) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.MapPickUp_Calls += 1;
            r.MapPickUp_LastCell = cell as i32;
            r.MapPickUp_LastObjNonNull = (!object.is_null()) as i32;
        }
    }
    pub unsafe fn Place_Down(_this: *mut Self, cell: i16, object: *mut ObjectClass) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.MapPlaceDown_Calls += 1;
            r.MapPlaceDown_LastCell = cell as i32;
            r.MapPlaceDown_LastObjNonNull = (!object.is_null()) as i32;
        }
    }
    pub unsafe fn Refresh_Cells(_this: *mut Self, cell: i16, list: *const i16) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.MapRefresh_Calls += 1;
            r.MapRefresh_LastCell = cell as i32;
            r.MapRefresh_ListNonNull = (!list.is_null()) as i32;
        }
    }
    pub unsafe fn Pixel_To_Coord(_this: *mut Self, x: i32, y: i32) -> u32 {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.MapPixelCoord_Calls += 1;
            r.MapPixelCoord_LastX = x;
            r.MapPixelCoord_LastY = y;
            r.MapPixelCoord_Return
        }
    }
    pub unsafe fn In_Radar_9(_this: *const Self, _cell: i16) -> bool {
        false
    }
}

impl CellClass {
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (*this).OccupierPtr as *mut BuildingClass
    }
    pub unsafe fn Goodie_Check(
        _this: *mut Self,
        object: *mut FootClass,
        check_steel: bool,
    ) -> bool {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.GoodieCheck_Calls += 1;
            r.GoodieCheck_LastObjNonNull = (!object.is_null()) as i32;
            r.GoodieCheck_LastSteel = check_steel as i32;
            r.GoodieCheck_Return != 0
        }
    }
    pub unsafe fn Is_Visible_15(_this: *const Self, _player: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Get_Trigger(_this: *const Self) -> *mut TriggerClass {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.GetTrigger_Calls += 1;
            if r.GetTrigger_ReturnNonNull != 0 {
                &raw mut DUMMY_TRIGGER
            } else {
                std::ptr::null_mut()
            }
        }
    }
}

impl TeamClass {
    pub unsafe fn Remove_3(_this: *mut Self, foot: *mut FootClass, typeindex: i32) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TeamRemove_Calls += 1;
            r.TeamRemove_LastObjNonNull = (!foot.is_null()) as i32;
            r.TeamRemove_LastTypeIndex = typeindex;
        }
    }
    pub unsafe fn Took_Damage(
        _this: *mut Self,
        obj: *mut FootClass,
        result: ResultType,
        source: *mut TechnoClass,
    ) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TeamTookDamage_Calls += 1;
            r.TeamTookDamage_LastObjNonNull = (!obj.is_null()) as i32;
            r.TeamTookDamage_LastResult = result as i32;
            r.TeamTookDamage_LastSourceNonNull = (!source.is_null()) as i32;
        }
    }
}

impl TriggerClass {
    pub unsafe fn Spring_6(_this: *mut Self, event: EventType, cell: i16) -> bool {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TriggerSpring_Calls += 1;
            r.TriggerSpring_LastEvent = event as i32;
            r.TriggerSpring_LastCell = cell as i32;
            r.TriggerSpring_Return != 0
        }
    }
}

impl MonoClass {
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Printf<const N: usize>(
        _this: *mut Self,
        _fmt: *const c_char,
        _args: Box<[PrintfArg; N]>,
    ) {
    }
    pub unsafe fn Text_Print(_this: *mut Self, _text: *const c_char, _x: i32, _y: i32) {}
}

/// Argument carrier for `MonoClass::Printf` recorder calls.
pub enum PrintfArg {
    Ptr(*const c_char),
    Int(i64),
}
impl From<*const i8> for PrintfArg {
    fn from(v: *const i8) -> Self {
        PrintfArg::Ptr(v)
    }
}
impl From<*const u8> for PrintfArg {
    fn from(v: *const u8) -> Self {
        PrintfArg::Ptr(v as *const c_char)
    }
}
impl From<i32> for PrintfArg {
    fn from(v: i32) -> Self {
        PrintfArg::Int(v as i64)
    }
}
impl From<i64> for PrintfArg {
    fn from(v: i64) -> Self {
        PrintfArg::Int(v)
    }
}
impl From<u32> for PrintfArg {
    fn from(v: u32) -> Self {
        PrintfArg::Int(v as i64)
    }
}
impl From<usize> for PrintfArg {
    fn from(v: usize) -> Self {
        PrintfArg::Int(v as i64)
    }
}
impl From<i16> for PrintfArg {
    fn from(v: i16) -> Self {
        PrintfArg::Int(v as i64)
    }
}
impl From<u16> for PrintfArg {
    fn from(v: u16) -> Self {
        PrintfArg::Int(v as i64)
    }
}
impl From<i8> for PrintfArg {
    fn from(v: i8) -> Self {
        PrintfArg::Int(v as i64)
    }
}
impl From<u8> for PrintfArg {
    fn from(v: u8) -> Self {
        PrintfArg::Int(v as i64)
    }
}

impl FootOutList {
    pub unsafe fn Add(this: *mut Self, event: *const EventClass) {
        let _ = this;
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.OutListAdd_Calls += 1;
            r.OutListAdd_LastType = (*event).Type as i32;
            r.OutListAdd_LastHouse = (*event).House as i32;
            r.OutListAdd_LastCoord = (*event).Coord;
            r.OutListAdd_LastData = (*event).Data;
        }
    }
}

impl BulletTypeClass {
    pub unsafe fn As_Reference(_type: BulletType) -> *const BulletTypeClass {
        &raw const DUMMY_BULLET_TYPE
    }
}

impl BuildingTypeClass {
    pub unsafe fn Width(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Height(_this: *const Self) -> i32 {
        0
    }
}

impl FootClass {
    pub unsafe fn Find_Path(
        _this: *mut Self,
        _dest: i16,
        _final_moves: *mut FacingType,
        _maxlen: i32,
        _threshhold: MoveType,
    ) -> *mut PathType {
        std::ptr::null_mut()
    }
}

// Free-function recorders (generated names carry the TU suffixes).

pub fn rec_build_target(kind: KindType, value: i32) -> u16 {
    (((kind as u32) << 12) | (value as u32)) as u16
}

pub unsafe fn Target_Legal_38(target: u16) -> bool {
    let r = &mut *(&raw mut RECORD);
    r.TargetLegal_Calls += 1;
    r.TargetLegal_Last = target as i32;
    r.TargetLegal_Return != 0
}

pub unsafe fn As_Target_39(cell: i16) -> u16 {
    let r = &mut *(&raw mut RECORD);
    r.AsTargetCell_Calls += 1;
    r.AsTargetCell_Last = cell as i32;
    rec_build_target(KindType_KIND_CELL, cell as i32)
}

pub unsafe fn As_Techno_46(target: u16) -> *mut TechnoClass {
    let r = &mut *(&raw mut RECORD);
    r.AsTechno_Calls += 1;
    r.AsTechno_Last = target as i32;
    std::ptr::null_mut()
}

pub unsafe fn As_Coord_61(target: u16) -> u32 {
    let r = &mut *(&raw mut RECORD);
    r.AsCoord_Calls += 1;
    r.AsCoord_Last = target as i32;
    0
}

pub unsafe fn As_Cell_58(target: u16) -> i16 {
    let r = &mut *(&raw mut RECORD);
    r.AsCell_Calls += 1;
    r.AsCell_Last = target as i32;
    0
}

pub unsafe fn As_Building_64(_target: u16) -> *mut BuildingClass {
    std::ptr::null_mut()
}

pub unsafe fn Speak_40(vox: VoxType) {
    let r = &mut *(&raw mut RECORD);
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox as i32;
    r.Speak_LastHouseNonNull = 0;
    r.Speak_LastCoord = 0;
}

pub unsafe fn Speak_50(vox: VoxType, house: *mut HouseClass, coord: u32) {
    let r = &mut *(&raw mut RECORD);
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox as i32;
    r.Speak_LastHouseNonNull = (!house.is_null()) as i32;
    r.Speak_LastCoord = coord;
}

pub unsafe fn Speak_51(vox: VoxType, house: *mut HouseClass) {
    let r = &mut *(&raw mut RECORD);
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox as i32;
    r.Speak_LastHouseNonNull = (!house.is_null()) as i32;
    r.Speak_LastCoord = 0;
}

pub unsafe fn IRandom_55(min: i32, max: i32) -> i32 {
    let r = &mut *(&raw mut RECORD);
    r.IRandom_Calls += 1;
    r.IRandom_LastMin = min;
    r.IRandom_LastMax = max;
    r.IRandom_Return
}

pub unsafe fn Sound_Effect_52(_sound: i32) {}

pub unsafe fn Dir_Facing_139(facing: DirType) -> FacingType {
    (((facing as u32 + 0x10) & 0xFF) >> 5) as FacingType
}

pub unsafe fn Direction_141(_coord1: u32, _coord2: u32) -> DirType {
    0
}

pub unsafe fn Distance_68(_from: u32, _to: u32) -> i32 {
    0
}

pub unsafe fn Get_Mouse_X_42() -> i32 {
    let r = &mut *(&raw mut RECORD);
    r.MouseX_Calls += 1;
    r.MouseX_Return
}

pub unsafe fn Get_Mouse_Y_43() -> i32 {
    let r = &mut *(&raw mut RECORD);
    r.MouseY_Calls += 1;
    r.MouseY_Return
}

// ---------------------------------------------------------------------------
// Safe wrapper
// ---------------------------------------------------------------------------

pub struct Foot {
    inner: FootClass,
}

impl Foot {
    pub fn new(house: HousesType) -> Self {
        let mut foot = Foot {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { FootClass::construct_1(&raw mut foot.inner, house) }
        foot
    }

    pub fn new_default() -> Self {
        let mut foot = Foot {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { FootClass::construct(&raw mut foot.inner) }
        foot
    }

    pub fn destroy(&mut self) {
        unsafe { FootClass::destroy(&raw mut self.inner) }
    }

    pub fn set_coord(&mut self, coord: u32) {
        self.inner.Coord = coord;
    }
    pub fn coord(&self) -> u32 {
        self.inner.Coord
    }
    pub fn set_house(&mut self, house: *mut HouseClass) {
        self.inner.House = house;
    }
    pub fn house_nonnull(&self) -> bool {
        !self.inner.House.is_null()
    }
    pub fn set_tarcom(&mut self, target: u16) {
        self.inner.TarCom = target;
    }
    pub fn tarcom(&self) -> u16 {
        self.inner.TarCom
    }
    pub fn set_navcom(&mut self, target: u16) {
        self.inner.NavCom = target;
    }
    pub fn navcom(&self) -> u16 {
        self.inner.NavCom
    }
    pub fn set_suspended_navcom(&mut self, target: u16) {
        self.inner.SuspendedNavCom = target;
    }
    pub fn suspended_navcom(&self) -> u16 {
        self.inner.SuspendedNavCom
    }
    pub fn set_archive_target(&mut self, target: u16) {
        self.inner.ArchiveTarget = target;
    }
    pub fn archive_target(&self) -> u16 {
        self.inner.ArchiveTarget
    }
    pub fn set_group(&mut self, group: u8) {
        self.inner.Group = group;
    }
    pub fn group(&self) -> u8 {
        self.inner.Group
    }
    pub fn set_team(&mut self, team: *mut TeamClass) {
        self.inner.Team = team;
    }
    pub fn team_nonnull(&self) -> bool {
        !self.inner.Team.is_null()
    }
    pub fn set_member(&mut self, member: *mut FootClass) {
        self.inner.Member = member;
    }
    pub fn member_nonnull(&self) -> bool {
        !self.inner.Member.is_null()
    }
    pub fn set_speed(&mut self, speed: u8) {
        self.inner.Speed = speed;
    }
    pub fn speed(&self) -> u8 {
        self.inner.Speed
    }
    pub fn set_flag(&mut self, which: u32, value: u32) {
        match which {
            0 => self.inner.set_IsInitiated(value),
            1 => self.inner.set_IsNewNavCom(value),
            2 => self.inner.set_IsPlanningToLook(value),
            3 => self.inner.set_IsDeploying(value),
            4 => self.inner.set_IsFiring(value),
            5 => self.inner.set_IsRotating(value),
            6 => self.inner.set_IsDriving(value),
            _ => self.inner.set_IsUnloading(value),
        }
    }
    pub fn flag(&self, which: u32) -> u32 {
        match which {
            0 => self.inner.get_IsInitiated(),
            1 => self.inner.get_IsNewNavCom(),
            2 => self.inner.get_IsPlanningToLook(),
            3 => self.inner.get_IsDeploying(),
            4 => self.inner.get_IsFiring(),
            5 => self.inner.get_IsRotating(),
            6 => self.inner.get_IsDriving(),
            _ => self.inner.get_IsUnloading(),
        }
    }
    pub fn set_primary_facing(&mut self, current: DirType, desired: DirType) {
        self.inner.PrimaryFacing.CurrentFacing = current;
        self.inner.PrimaryFacing.DesiredFacing = desired;
    }
    pub fn primary_current(&self) -> DirType {
        self.inner.PrimaryFacing.CurrentFacing
    }
    pub fn primary_desired(&self) -> DirType {
        self.inner.PrimaryFacing.DesiredFacing
    }
    pub fn set_mission(&mut self, mission: MissionType) {
        self.inner.Mission = mission;
    }
    pub fn mission(&self) -> MissionType {
        self.inner.Mission
    }
    pub fn set_suspended_mission(&mut self, mission: MissionType) {
        self.inner.SuspendedMission = mission;
    }
    pub fn suspended_mission(&self) -> MissionType {
        self.inner.SuspendedMission
    }
    pub fn set_mission_queue(&mut self, mission: MissionType) {
        self.inner.MissionQueue = mission;
    }
    pub fn mission_queue(&self) -> MissionType {
        self.inner.MissionQueue
    }
    pub fn set_strength(&mut self, strength: i16) {
        self.inner.Strength = strength;
    }
    pub fn strength(&self) -> i16 {
        self.inner.Strength
    }
    pub fn set_path(&mut self, index: usize, facing: FacingType) {
        self.inner.Path[index] = facing;
    }
    pub fn path(&self, index: usize) -> FacingType {
        self.inner.Path[index]
    }
    pub fn set_head_to_coord(&mut self, coord: u32) {
        self.inner.HeadToCoord = coord;
    }
    pub fn head_to_coord(&self) -> u32 {
        self.inner.HeadToCoord
    }
    pub fn set_path_delay(&mut self, started: i32, delay: i32) {
        self.inner.PathDelay.Started = started;
        self.inner.PathDelay.DelayTime = delay;
    }
    pub fn path_delay_time(&self) -> i32 {
        unsafe { TCountDownTimerClass::Time(&raw const self.inner.PathDelay) }
    }
    pub fn path_delay_started(&self) -> i32 {
        self.inner.PathDelay.Started
    }
    pub fn path_delay_delay(&self) -> i32 {
        self.inner.PathDelay.DelayTime
    }
    pub fn set_try_try_again(&mut self, value: i32) {
        self.inner.TryTryAgain = value;
    }
    pub fn try_try_again(&self) -> i32 {
        self.inner.TryTryAgain
    }
    pub fn set_cloak(&mut self, cloak: CloakType) {
        self.inner.Cloak = cloak;
    }
    pub fn cloak(&self) -> CloakType {
        self.inner.Cloak
    }

    pub fn set_speed_method(&mut self, speed: i32) {
        unsafe { FootClass::Set_Speed(&mut self.inner, speed) }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { FootClass::Mark(&mut self.inner, mark) }
    }
    pub fn basic_path(&mut self) -> bool {
        unsafe { FootClass::Basic_Path(&raw mut self.inner) }
    }
    pub fn mission_move(&mut self) -> i32 {
        unsafe { FootClass::Mission_Move(&mut self.inner) }
    }
    pub fn mission_capture(&mut self) -> i32 {
        unsafe { FootClass::Mission_Capture(&mut self.inner) }
    }
    pub fn mission_attack(&mut self) -> i32 {
        unsafe { FootClass::Mission_Attack(&mut self.inner) }
    }
    pub fn mission_guard(&mut self) -> i32 {
        unsafe { FootClass::Mission_Guard(&mut self.inner) }
    }
    pub fn mission_hunt(&mut self) -> i32 {
        unsafe { FootClass::Mission_Hunt(&mut self.inner) }
    }
    pub fn mission_timed_hunt(&mut self) -> i32 {
        unsafe { FootClass::Mission_Timed_Hunt(&mut self.inner) }
    }
    pub fn mission_enter(&mut self) -> i32 {
        unsafe { FootClass::Mission_Enter(&mut self.inner) }
    }
    pub fn mission_guard_area(&mut self) -> i32 {
        unsafe { FootClass::Mission_Guard_Area(&mut self.inner) }
    }
    pub fn stop_driver(&mut self) -> bool {
        unsafe { FootClass::Stop_Driver(&mut self.inner) }
    }
    pub fn start_driver(&mut self, headto: &mut u32) -> bool {
        unsafe { FootClass::Start_Driver(&mut self.inner, headto) }
    }
    pub fn sort_y(&self) -> u32 {
        unsafe { FootClass::Sort_Y(&self.inner) }
    }
    pub fn stun(&mut self) {
        unsafe { FootClass::Stun(&mut self.inner) }
    }
    pub fn approach_target(&mut self) {
        unsafe { FootClass::Approach_Target(&mut self.inner) }
    }
    pub fn unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        unsafe { FootClass::Unlimbo(&mut self.inner, coord, dir) }
    }
    pub fn assign_mission(&mut self, order: MissionType) {
        unsafe { FootClass::Assign_Mission(&mut self.inner, order) }
    }
    pub fn limbo(&mut self) -> bool {
        unsafe { FootClass::Limbo(&mut self.inner) }
    }
    pub fn take_damage(
        &mut self,
        damage: &mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        unsafe { FootClass::Take_Damage(&mut self.inner, damage, distance, warhead, source) }
    }
    pub fn active_click_with_object(&mut self, action: ActionType, object: *mut ObjectClass) {
        unsafe { FootClass::Active_Click_With_16(&mut self.inner, action, object) }
    }
    pub fn active_click_with_cell(&mut self, action: ActionType, cell: i16) {
        unsafe { FootClass::Active_Click_With_17(&mut self.inner, action, cell) }
    }
    pub fn per_cell_process(&mut self, center: bool) {
        unsafe { FootClass::Per_Cell_Process(&mut self.inner, center) }
    }
    pub fn override_mission(&mut self, mission: MissionType, tarcom: u16, navcom: u16) {
        unsafe { FootClass::Override_Mission(&mut self.inner, mission, tarcom, navcom) }
    }
    pub fn restore_mission(&mut self) -> bool {
        unsafe { FootClass::Restore_Mission(&mut self.inner) }
    }
    pub fn receive_message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: &mut i32,
    ) -> RadioMessageType {
        unsafe { FootClass::Receive_Message(&mut self.inner, from, message, param) }
    }
    pub fn assign_destination(&mut self, target: u16) {
        unsafe { FootClass::Assign_Destination(&mut self.inner, target) }
    }
    pub fn detach_all(&mut self, all: bool) {
        unsafe { FootClass::Detach_All(&mut self.inner, all) }
    }
    pub fn detach(&mut self, target: u16, all: bool) {
        unsafe { FootClass::Detach(&mut self.inner, target, all) }
    }
    pub fn rescue_mission(&mut self, tarcom: u16) -> i32 {
        unsafe { FootClass::Rescue_Mission(&raw mut self.inner, tarcom) }
    }
    pub fn death_announcement(&self, source: *const TechnoClass) {
        unsafe { FootClass::Death_Announcement(&self.inner, source) }
    }
    pub fn greatest_threat(&self, method: ThreatType) -> u16 {
        unsafe { FootClass::Greatest_Threat(&self.inner, method) }
    }
    pub fn offload_tiberium_bail(&mut self) -> i32 {
        unsafe { FootClass::Offload_Tiberium_Bail(&mut self.inner) }
    }
    pub fn can_enter_cell(&self, cell: i16, facing: FacingType) -> MoveType {
        unsafe { FootClass::Can_Enter_Cell(&self.inner, cell, facing) }
    }
    pub fn can_demolish(&self) -> bool {
        unsafe { FootClass::Can_Demolish(&self.inner) }
    }
    pub fn sell_back(&mut self, control: i32) {
        unsafe { FootClass::Sell_Back(&mut self.inner, control) }
    }
    pub fn likely_coord(&self) -> u32 {
        unsafe { FootClass::Likely_Coord(&self.inner) }
    }
    pub fn head_to_coord_method(&self) -> u32 {
        unsafe { FootClass::Head_To_Coord(&raw const self.inner) }
    }
}

pub type FootHandle = Foot;

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_create(house: i8) -> *mut FootHandle {
    Box::into_raw(Box::new(Foot::new(house)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_create_default() -> *mut FootHandle {
    Box::into_raw(Box::new(Foot::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_destroy(foot: *mut FootHandle) {
    if foot.is_null() {
        return;
    }
    (*foot).destroy();
    drop(Box::from_raw(foot));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_record_reset() {
    rec_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_record_get(out: *mut Record) {
    if !out.is_null() {
        *out = rec_record();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_target_legal_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TargetLegal_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_goodie_check_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).GoodieCheck_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_irandom_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).IRandom_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_techno_limbo_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoLimbo_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_techno_can_demolish_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoCanDemolish_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_frame(value: i32) {
    rec_set_frame(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_game_active(value: i32) {
    rec_set_game_active(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_special_flag(value: i32) {
    rec_set_special_flag(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_mplayer_blitz(value: i32) {
    rec_set_mplayer_blitz(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_mplayer_bases(value: i32) {
    rec_set_mplayer_bases(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_player_ptr(value: *mut c_void) {
    rec_set_player_ptr(value as *mut HouseClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_game_to_play(value: u8) {
    rec_set_game_to_play(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_options_death_announce(value: u32) {
    rec_set_options_death_announce(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_special(smart_defense: u32, scatter: u32) {
    rec_set_special(smart_defense, scatter);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_create() -> *mut HouseClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_destroy(house: *mut HouseClass) {
    if !house.is_null() {
        drop(Box::from_raw(house));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_set_cur_units(house: *mut HouseClass, value: u32) {
    (*house).CurUnits = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_get_cur_units(house: *const HouseClass) -> u32 {
    (*house).CurUnits
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_set_max_unit(house: *mut HouseClass, value: u32) {
    (*house).MaxUnit = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_set_is_human(house: *mut HouseClass, value: u32) {
    (*house).IsHuman = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_set_blitz_time(
    house: *mut HouseClass,
    started: i32,
    delay: i32,
) {
    (*house).BlitzTime.Started = started;
    (*house).BlitzTime.DelayTime = delay;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_house_set_act_like(house: *mut HouseClass, value: i8) {
    (*house).ActLike = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_map_cell(cell: i16) -> *mut CellClass {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_35);
    MapClass::operator_index_2(map, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_cell_set_land(cell: *mut CellClass, value: u8) {
    (*cell).Land = LandType::from(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_cell_set_override_land(cell: *mut CellClass, value: u8) {
    (*cell).OverrideLand = LandType::from(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_cell_set_occupier(cell: *mut CellClass, value: *mut c_void) {
    (*cell).OccupierPtr = value as *mut ObjectClass;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_team_create() -> *mut TeamClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_team_destroy(team: *mut TeamClass) {
    if !team.is_null() {
        drop(Box::from_raw(team));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_coord(foot: *mut FootHandle, coord: u32) {
    (*foot).set_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_coord(foot: *const FootHandle) -> u32 {
    (*foot).coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_house(foot: *mut FootHandle, house: *mut c_void) {
    (*foot).set_house(house as *mut HouseClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_tarcom(foot: *mut FootHandle, target: u16) {
    (*foot).set_tarcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_tarcom(foot: *const FootHandle) -> u16 {
    (*foot).tarcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_navcom(foot: *mut FootHandle, target: u16) {
    (*foot).set_navcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_navcom(foot: *const FootHandle) -> u16 {
    (*foot).navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_suspended_navcom(foot: *mut FootHandle, target: u16) {
    (*foot).set_suspended_navcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_suspended_navcom(foot: *const FootHandle) -> u16 {
    (*foot).suspended_navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_archive_target(foot: *mut FootHandle, target: u16) {
    (*foot).set_archive_target(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_archive_target(foot: *const FootHandle) -> u16 {
    (*foot).archive_target()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_group(foot: *mut FootHandle, group: u8) {
    (*foot).set_group(group);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_group(foot: *const FootHandle) -> u8 {
    (*foot).group()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_team(foot: *mut FootHandle, team: *mut c_void) {
    (*foot).set_team(team as *mut TeamClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_team_nonnull(foot: *const FootHandle) -> i32 {
    (*foot).team_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_member(foot: *mut FootHandle, member: *mut c_void) {
    (*foot).set_member(member as *mut FootClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_member_nonnull(foot: *const FootHandle) -> i32 {
    (*foot).member_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_speed_value(foot: *mut FootHandle, speed: u8) {
    (*foot).set_speed(speed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_speed_value(foot: *const FootHandle) -> u8 {
    (*foot).speed()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_flag(foot: *mut FootHandle, which: u32, value: u32) {
    (*foot).set_flag(which, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_flag(foot: *const FootHandle, which: u32) -> u32 {
    (*foot).flag(which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_primary_facing(
    foot: *mut FootHandle,
    current: u8,
    desired: u8,
) {
    (*foot).set_primary_facing(current, desired);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_primary_current(foot: *const FootHandle) -> u8 {
    (*foot).primary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_primary_desired(foot: *const FootHandle) -> u8 {
    (*foot).primary_desired()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_mission_value(foot: *mut FootHandle, mission: i8) {
    (*foot).set_mission(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_mission_value(foot: *const FootHandle) -> i8 {
    (*foot).mission()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_suspended_mission_value(
    foot: *mut FootHandle,
    mission: i8,
) {
    (*foot).set_suspended_mission(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_suspended_mission_value(foot: *const FootHandle) -> i8 {
    (*foot).suspended_mission()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_mission_queue_value(foot: *mut FootHandle, mission: i8) {
    (*foot).set_mission_queue(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_mission_queue_value(foot: *const FootHandle) -> i8 {
    (*foot).mission_queue()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_strength(foot: *mut FootHandle, strength: i16) {
    (*foot).set_strength(strength);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_strength(foot: *const FootHandle) -> i16 {
    (*foot).strength()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_path(foot: *mut FootHandle, index: usize, facing: i8) {
    (*foot).set_path(index, FacingType::from(facing));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_path(foot: *const FootHandle, index: usize) -> i8 {
    (*foot).path(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_head_to_coord(foot: *mut FootHandle, coord: u32) {
    (*foot).set_head_to_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_head_to_coord(foot: *const FootHandle) -> u32 {
    (*foot).head_to_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_path_delay(
    foot: *mut FootHandle,
    started: i32,
    delay: i32,
) {
    (*foot).set_path_delay(started, delay);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_path_delay_time(foot: *const FootHandle) -> i32 {
    (*foot).path_delay_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_path_delay_started(foot: *const FootHandle) -> i32 {
    (*foot).path_delay_started()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_path_delay_delay(foot: *const FootHandle) -> i32 {
    (*foot).path_delay_delay()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_try_try_again(foot: *mut FootHandle, value: i32) {
    (*foot).set_try_try_again(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_try_try_again(foot: *const FootHandle) -> i32 {
    (*foot).try_try_again()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_cloak(foot: *mut FootHandle, cloak: u8) {
    (*foot).set_cloak(CloakType::from(cloak));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_get_cloak(foot: *const FootHandle) -> u8 {
    (*foot).cloak()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_set_speed(foot: *mut FootHandle, speed: i32) {
    (*foot).set_speed_method(speed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mark(foot: *mut FootHandle, mark: u8) -> i32 {
    (*foot).mark(MarkType::from(mark)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_basic_path(foot: *mut FootHandle) -> i32 {
    (*foot).basic_path() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_move(foot: *mut FootHandle) -> i32 {
    (*foot).mission_move()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_capture(foot: *mut FootHandle) -> i32 {
    (*foot).mission_capture()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_attack(foot: *mut FootHandle) -> i32 {
    (*foot).mission_attack()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_guard(foot: *mut FootHandle) -> i32 {
    (*foot).mission_guard()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_hunt(foot: *mut FootHandle) -> i32 {
    (*foot).mission_hunt()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_timed_hunt(foot: *mut FootHandle) -> i32 {
    (*foot).mission_timed_hunt()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_enter(foot: *mut FootHandle) -> i32 {
    (*foot).mission_enter()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_mission_guard_area(foot: *mut FootHandle) -> i32 {
    (*foot).mission_guard_area()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_stop_driver(foot: *mut FootHandle) -> i32 {
    (*foot).stop_driver() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_start_driver(foot: *mut FootHandle, headto: *mut u32) -> i32 {
    (*foot).start_driver(&mut *headto) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_sort_y(foot: *const FootHandle) -> u32 {
    (*foot).sort_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_stun(foot: *mut FootHandle) {
    (*foot).stun();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_approach_target(foot: *mut FootHandle) {
    (*foot).approach_target();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_unlimbo(foot: *mut FootHandle, coord: u32, dir: u8) -> i32 {
    (*foot).unlimbo(coord, dir) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_assign_mission(foot: *mut FootHandle, order: i8) {
    (*foot).assign_mission(order);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_limbo(foot: *mut FootHandle) -> i32 {
    (*foot).limbo() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_take_damage(
    foot: *mut FootHandle,
    damage: *mut i32,
    distance: i32,
    warhead: i8,
    source: *mut c_void,
) -> u8 {
    (*foot).take_damage(&mut *damage, distance, warhead, source as *mut TechnoClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_active_click_with_object(
    foot: *mut FootHandle,
    action: u8,
    object: *mut c_void,
) {
    (*foot).active_click_with_object(action, object as *mut ObjectClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_active_click_with_cell(
    foot: *mut FootHandle,
    action: u8,
    cell: i16,
) {
    (*foot).active_click_with_cell(action, cell);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_per_cell_process(foot: *mut FootHandle, center: i32) {
    (*foot).per_cell_process(center != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_override_mission(
    foot: *mut FootHandle,
    mission: i8,
    tarcom: u16,
    navcom: u16,
) {
    (*foot).override_mission(mission, tarcom, navcom);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_restore_mission(foot: *mut FootHandle) -> i32 {
    (*foot).restore_mission() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_receive_message(
    foot: *mut FootHandle,
    from: *mut c_void,
    message: u8,
    param: *mut i32,
) -> u8 {
    (*foot).receive_message(from as *mut RadioClass, message, &mut *param)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_assign_destination(foot: *mut FootHandle, target: u16) {
    (*foot).assign_destination(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_detach_all(foot: *mut FootHandle, all: i32) {
    (*foot).detach_all(all != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_detach(foot: *mut FootHandle, target: u16, all: i32) {
    (*foot).detach(target, all != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_rescue_mission(foot: *mut FootHandle, tarcom: u16) -> i32 {
    (*foot).rescue_mission(tarcom)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_death_announcement(
    foot: *const FootHandle,
    source: *const c_void,
) {
    (*foot).death_announcement(source as *const TechnoClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_greatest_threat(foot: *const FootHandle, method: u16) -> u16 {
    (*foot).greatest_threat(method)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_offload_tiberium_bail(foot: *mut FootHandle) -> i32 {
    (*foot).offload_tiberium_bail()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_can_enter_cell(
    foot: *const FootHandle,
    cell: i16,
    facing: i8,
) -> u8 {
    (*foot).can_enter_cell(cell, FacingType::from(facing))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_can_demolish(foot: *const FootHandle) -> i32 {
    (*foot).can_demolish() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_sell_back(foot: *mut FootHandle, control: i32) {
    (*foot).sell_back(control);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_likely_coord(foot: *const FootHandle) -> u32 {
    (*foot).likely_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_foot_td_head_to_coord(foot: *const FootHandle) -> u32 {
    (*foot).head_to_coord_method()
}
