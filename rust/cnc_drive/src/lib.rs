//! `FootClass` (Red Alert) -- `REDALERT/FOOT.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: 997 own live
//! lines. The shipped bodies are the single `(rtti, id, house)`
//! constructor, `Mark`, `Basic_Path`, the mission handlers, driver
//! control, `Take_Damage`, radio/click handling, `Death_Announcement`,
//! `Greatest_Threat`, `Can_Enter_Cell`, `Can_Demolish`, `Sell_Back`,
//! `Likely_Coord`, navigation-list handling and `AI`.
//!
//! This is a de-virtualised flattening over the closure in
//! `cpp/extracted/foot/footstub.h` (the RA `techno` stub chain with the
//! shipped `TECHNO.H`/`FOOT.H` in place): the reached foreign methods
//! plus the `Target_Legal`/`As_*`/`Speak`/`IRandom` hooks are recorders
//! with harness-configurable returns. The recorder layout mirrors
//! `footstub.cpp` field for field.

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
    unused_macros,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    useless_ptr_null_checks,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// The closure recorder, layout-identical to the C++ `CNC_DriveTd_Record`.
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
    pub TriggerSpring_LastObjNonNull: i32,
    pub TriggerSpring_Return: i32,
    pub TeamRemove_Calls: i32,
    pub TeamRemove_LastObjNonNull: i32,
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
    pub OutListAdd_LastData: i64,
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
    pub Nearby_Calls: i32,
    pub Calculated_Calls: i32,
}

const fn default_record() -> Record {
    Record {
        GetTrigger_Calls: 0,
        TeamRemove_Calls: 0,
        TechnoCanDemolish_Calls: 0,
        TechnoDeleteThis_Calls: 0,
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
        GetTrigger_ReturnNonNull: 0,
        TriggerSpring_Calls: 0,
        TriggerSpring_LastEvent: 0,
        TriggerSpring_LastCell: 0,
        TriggerSpring_LastObjNonNull: 0,
        TriggerSpring_Return: 1,
        TeamRemove_LastObjNonNull: 0,
        TeamTookDamage_Calls: 0,
        TeamTookDamage_LastObjNonNull: 0,
        TeamTookDamage_LastResult: 0,
        TeamTookDamage_LastSourceNonNull: 0,
        TechnoLimbo_Calls: 0,
        TechnoLimbo_Return: 1,
        TechnoCanDemolish_Return: 1,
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
        Nearby_Calls: 0,
        Calculated_Calls: 0,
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

pub fn rec_set_frame(value: i64) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Frame_53) = value;
    }
}
pub fn rec_set_special_flag(value: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::SpecialFlag_92) = value;
    }
}
pub fn rec_set_player_ptr(value: *mut HouseClass) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::PlayerPtr_83) = value;
    }
}
pub fn rec_player_ptr() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::PlayerPtr_83) }
}
pub fn rec_set_game_to_play(value: GameEnum) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut generated::Session_88)).Type = value;
    }
}
pub fn rec_set_scenario_init(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::ScenarioInit_93) = value;
    }
}
pub fn rec_set_map_trigger_id(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::MapTriggerID_104) = value;
    }
}

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        rec_build_target(KindType_KIND_CELL, Coord_Cell_79((*this).Coord) as i32)
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Distance_22(_this: *const Self, _target: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Distance_24(_this: *mut Self, _coord: u32) -> i32 {
        0
    }
    pub unsafe fn Distance_24_unused(this: *const Self, coord: u32) -> i32 {
        Distance_109((*this).Coord, coord)
    }
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Owner(_this: *const Self) -> HousesType {
        HousesType_HOUSE_NONE
    }
    pub unsafe fn Detach_All(_this: *mut Self, _all: bool) {}
    pub unsafe fn Occupy_List(_this: *const Self, _standing: bool) -> *const i16 {
        static DUMMY: [i16; 1] = [0];
        &raw const DUMMY[0]
    }
    pub unsafe fn Overlap_List(_this: *const Self, _redraw: bool) -> *const i16 {
        unsafe { (*(&raw mut RECORD)).OverlapList_Calls += 1 };
        static DUMMY: [i16; 1] = [0];
        &raw const DUMMY[0]
    }
    pub unsafe fn Distance_23(_this: *const Self, _cell: i16) -> i32 {
        0
    }
    pub unsafe fn Distance_25(_this: *const Self, _object: *const AbstractClass) -> i32 {
        0
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        static mut DUMMY_OBJECT_TYPE: ObjectTypeClass = unsafe { std::mem::zeroed() };
        if (*this).StoredType.is_null() {
            &raw const DUMMY_OBJECT_TYPE
        } else {
            (*this).StoredType
        }
    }
    pub unsafe fn Scatter_27(_this: *mut Self, _where: u32, _force: bool, _follow: bool) {}
    pub unsafe fn Scatter_28(_this: *mut Self, _where: u32, _force: bool) {}
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn In_Which_Layer(_this: *const Self) -> LayerType {
        LayerType_LAYER_GROUND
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

    pub unsafe fn Restore_Mission(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }

    pub unsafe fn Is_Recruitable_Mission(mission: MissionType) -> bool {
        if mission == MissionType_MISSION_NONE {
            return true;
        }
        let mc = std::cell::LazyCell::force_mut(&mut *&raw mut generated::MissionControl_96);
        (*mc)[mission as usize].IsRecruitable
    }
}

impl RadioClass {
    pub unsafe fn Transmit_Message_16(
        _this: *mut Self,
        _message: RadioMessageType,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
    pub unsafe fn Transmit_Message_17(
        _this: *mut Self,
        _message: RadioMessageType,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
}

impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, _rtti: RTTIType, _id: i32, house: HousesType) {
        std::ptr::write_bytes(this as *mut u8, 0, std::mem::size_of::<TechnoClass>());
        (*this).RTTI = _rtti;
        (*this).Id = _id;
        unsafe {
            CCPtr_HouseClass_::operator_assign_12(
                &raw mut (*this).House,
                HouseClass::As_Pointer(house),
            )
        };
        (*this).Mission = MissionType_MISSION_NONE;
        (*this).SuspendedMission = MissionType_MISSION_NONE;
        (*this).MissionQueue = MissionType_MISSION_NONE;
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
    pub unsafe fn In_Range_58(_this: *const Self, _coord: u32, _which: i32) -> bool {
        false
    }
    pub unsafe fn In_Range_59(
        _this: *const Self,
        _target: u16,
        _which: i32,
        _reciprocal_check: bool,
    ) -> bool {
        false
    }
    pub unsafe fn In_Range_60(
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
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _why: PCPType) {}
    pub unsafe fn Override_Mission(
        _this: *mut Self,
        _mission: MissionType,
        _tarcom: u16,
        _navcom: u16,
    ) {
    }
    pub unsafe fn Restore_Mission(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Receive_Message(
        _this: *mut Self,
        _from: *mut RadioClass,
        _message: RadioMessageType,
        _param: *mut i64,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Unlimbo(_this: *mut Self, _coord: u32, _dir: DirType) -> bool {
        false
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
        _forced: bool,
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
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn Is_Allowed_To_Retaliate(_this: *const Self, _source: *const TechnoClass) -> bool {
        false
    }
    pub unsafe fn Is_Weapon_Equipped(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn What_Weapon_Should_I_Use(_this: *const Self, _target: u16) -> i32 {
        WeaponType_WEAPON_NONE as i32
    }
    pub unsafe fn What_Action_22(_this: *const Self, _cell: i16) -> ActionType {
        ActionType_ACTION_NONE
    }
    pub unsafe fn Threat_Range(_this: *const Self, _control: i32) -> i32 {
        0
    }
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
    pub unsafe fn Is_Ally_5(_this: *const Self, _other: *const FootClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_6(_this: *const Self, _object: *const ObjectClass) -> bool {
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
    pub unsafe fn Nearby_Location_38(
        _this: *mut Self,
        cell: i16,
        _speed: SpeedType,
        _zone: i32,
        _mzone: MZoneType,
    ) -> i16 {
        unsafe { (*(&raw mut RECORD)).Nearby_Calls += 1 };
        cell
    }
    pub unsafe fn Nearby_Location_39(_this: *mut Self, cell: i16, _speed: SpeedType) -> i16 {
        unsafe { (*(&raw mut RECORD)).Nearby_Calls += 1 };
        cell
    }
    pub unsafe fn Calculated_Cell(
        _this: *mut Self,
        _edge: SourceType,
        _origin: i32,
        src: i16,
        _speed: SpeedType,
    ) -> i16 {
        unsafe { (*(&raw mut RECORD)).Calculated_Calls += 1 };
        src
    }
    pub unsafe fn In_Radar_17(_this: *const Self, _cell: i16) -> bool {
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
    pub unsafe fn Is_Clear_To_Move_8(
        _this: *const Self,
        _speed: SpeedType,
        _zone_check: bool,
        _vehicle_check: bool,
        _passable: i32,
        _mzone: MZoneType,
    ) -> bool {
        false
    }
    pub unsafe fn Is_Visible(_this: *const Self, _player: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
}

impl TeamClass {
    pub unsafe fn Remove_5(_this: *mut Self, foot: *mut FootClass) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TeamRemove_Calls += 1;
            r.TeamRemove_LastObjNonNull = (!foot.is_null()) as i32;
        }
    }
    pub unsafe fn Is_Leaving_Map(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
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
    pub unsafe fn Spring_4(
        _this: *mut Self,
        event: TEventType,
        object: *mut ObjectClass,
        cell: i16,
    ) -> bool {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.TriggerSpring_Calls += 1;
            r.TriggerSpring_LastEvent = event as i32;
            r.TriggerSpring_LastCell = cell as i32;
            r.TriggerSpring_LastObjNonNull = (!object.is_null()) as i32;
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
    pub unsafe fn Fill_Attrib(
        _this: *mut Self,
        _x: i32,
        _y: i32,
        _width: i32,
        _height: i32,
        _attrib: i32,
    ) {
    }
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
            r.OutListAdd_LastData = (*event).Data as i64;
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

// `fixed` ordering (WWLIB fixed compares the composite whole/fraction).

impl PartialEq for fixed {
    fn eq(&self, other: &Self) -> bool {
        unsafe { *(self as *const Self as *const u32) == *(other as *const Self as *const u32) }
    }
}
impl Eq for fixed {}
impl PartialOrd for fixed {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let a = unsafe { *(self as *const Self as *const u32) };
        let b = unsafe { *(other as *const Self as *const u32) };
        Some(a.cmp(&b))
    }
}
impl Ord for fixed {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

// Free-function recorders (generated names carry the TU suffixes).

pub fn rec_build_target(kind: KindType, value: i32) -> u16 {
    (((kind as u32) << 12) | (value as u32)) as u16
}

pub unsafe fn Target_Legal_97(target: u16) -> bool {
    let r = &mut *(&raw mut RECORD);
    r.TargetLegal_Calls += 1;
    r.TargetLegal_Last = target as i32;
    r.TargetLegal_Return != 0
}

pub unsafe fn As_Target_103(cell: i16) -> u16 {
    let r = &mut *(&raw mut RECORD);
    r.AsTargetCell_Calls += 1;
    r.AsTargetCell_Last = cell as i32;
    rec_build_target(KindType_KIND_CELL, cell as i32)
}

pub unsafe fn As_Target_85(coord: u32) -> u16 {
    let r = &mut *(&raw mut RECORD);
    r.AsTargetCoord_Calls += 1;
    r.AsTargetCoord_Last = coord;
    rec_build_target(KindType_KIND_CELL, Coord_Cell_79(coord) as i32)
}

pub unsafe fn As_Techno_97(target: u16) -> *mut TechnoClass {
    let r = &mut *(&raw mut RECORD);
    r.AsTechno_Calls += 1;
    r.AsTechno_Last = target as i32;
    std::ptr::null_mut()
}

pub unsafe fn As_Cell_105(target: u16) -> i16 {
    let r = &mut *(&raw mut RECORD);
    r.AsCell_Calls += 1;
    r.AsCell_Last = target as i32;
    0
}

pub unsafe fn As_Coord_101(target: u16) -> u32 {
    let r = &mut *(&raw mut RECORD);
    r.AsCoord_Calls += 1;
    r.AsCoord_Last = target as i32;
    0
}

pub unsafe fn As_Building_104(_target: u16) -> *mut BuildingClass {
    std::ptr::null_mut()
}

pub unsafe fn Speak_80(vox: VoxType) {
    let r = &mut *(&raw mut RECORD);
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox as i32;
    r.Speak_LastHouseNonNull = 0;
    r.Speak_LastCoord = 0;
}

pub unsafe fn Speak_89(vox: VoxType, house: *mut HouseClass, coord: u32) {
    let r = &mut *(&raw mut RECORD);
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox as i32;
    r.Speak_LastHouseNonNull = (!house.is_null()) as i32;
    r.Speak_LastCoord = coord;
}

pub unsafe fn IRandom_55(min: i32, max: i32) -> i32 {
    let r = &mut *(&raw mut RECORD);
    r.IRandom_Calls += 1;
    r.IRandom_LastMin = min;
    r.IRandom_LastMax = max;
    r.IRandom_Return
}

pub unsafe fn Sound_Effect_93(_voc: i32, _volume: i32, _balance: i32) {}

pub unsafe fn Dir_Facing_99(facing: DirType) -> FacingType {
    (((facing as u32 + 0x10) & 0xFF) >> 5) as FacingType
}

pub unsafe fn Distance_109(_from: u32, _to: u32) -> i32 {
    0
}

pub unsafe fn Bound_191(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub unsafe fn Get_Mouse_X_81() -> i32 {
    let r = &mut *(&raw mut RECORD);
    r.MouseX_Calls += 1;
    r.MouseX_Return
}

pub unsafe fn Get_Mouse_Y_82() -> i32 {
    let r = &mut *(&raw mut RECORD);
    r.MouseY_Calls += 1;
    r.MouseY_Return
}

pub unsafe fn Is_Target_Cell_98(a: u16) -> bool {
    Target_Kind_0(a) == KindType_KIND_CELL
}

// ---------------------------------------------------------------------------
// Safe wrapper
// ---------------------------------------------------------------------------

pub struct Drive {
    inner: DriveClass,
}

impl Drive {
    pub fn new(rtti: RTTIType, id: i32, house: HousesType) -> Self {
        let mut d = Drive {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { DriveClass::construct_2(&raw mut d.inner, rtti, id, house) }
        d
    }

    pub fn new_default() -> Self {
        let mut d = Drive {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            let x = NoInitClass {};
            DriveClass::construct_1(&raw mut d.inner, &raw const x)
        }
        d
    }

    pub fn destroy(&mut self) {
        unsafe { DriveClass::destroy(&raw mut self.inner) }
    }

    pub fn set_is_active(&mut self, value: u32) {
        self.inner.set_IsActive(value);
    }
    pub fn set_coord(&mut self, coord: u32) {
        self.inner.Coord = coord;
    }
    pub fn coord(&self) -> u32 {
        self.inner.Coord
    }
    pub fn set_house(&mut self, house: *mut HouseClass) {
        unsafe { CCPtr_HouseClass_::operator_assign_12(&raw mut self.inner.House, house) };
    }
    pub fn house_nonnull(&self) -> bool {
        !self.inner.House.Ptr.is_null()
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
        self.inner.Team.Ptr = team;
    }
    pub fn team_nonnull(&self) -> bool {
        !self.inner.Team.Ptr.is_null()
    }
    pub fn set_member(&mut self, member: *mut FootClass) {
        self.inner.Member = member;
    }
    pub fn member_nonnull(&self) -> bool {
        !self.inner.Member.is_null()
    }
    pub fn set_speed_value(&mut self, speed: i32) {
        self.inner.Speed = speed;
    }
    pub fn speed_value(&self) -> i32 {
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
    pub fn mission_queue(&self) -> MissionType {
        self.inner.MissionQueue
    }
    pub fn set_mission_queue(&mut self, mission: MissionType) {
        self.inner.MissionQueue = mission;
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

    pub fn set_drive_flag(&mut self, which: u32, value: u32) {
        match which {
            0 => self.inner.set_IsHarvesting(value),
            1 => self.inner.set_IsMoebius(value),
            2 => self.inner.set_IsTurretLockedDown(value),
            _ => self.inner.set_IsOnShortTrack(value),
        }
    }
    pub fn drive_flag(&self, which: u32) -> u32 {
        match which {
            0 => self.inner.get_IsHarvesting(),
            1 => self.inner.get_IsMoebius(),
            2 => self.inner.get_IsTurretLockedDown(),
            _ => self.inner.get_IsOnShortTrack(),
        }
    }
    pub fn set_speed_accum(&mut self, value: i32) {
        self.inner.SpeedAccum = value;
    }
    pub fn speed_accum(&self) -> i32 {
        self.inner.SpeedAccum
    }
    pub fn set_track_number(&mut self, value: i32) {
        self.inner.TrackNumber = value;
    }
    pub fn track_number(&self) -> i32 {
        self.inner.TrackNumber
    }
    pub fn set_track_index(&mut self, value: i32) {
        self.inner.TrackIndex = value;
    }
    pub fn track_index(&self) -> i32 {
        self.inner.TrackIndex
    }
    pub fn set_is_second_shot(&mut self, value: u32) {
        self.inner.set_IsSecondShot(value);
    }
    pub fn is_second_shot(&self) -> u32 {
        self.inner.get_IsSecondShot()
    }

    pub fn do_turn(&mut self, dir: DirType) {
        unsafe { DriveClass::Do_Turn(&raw mut self.inner, dir) }
    }
    pub fn force_track(&mut self, track: i32, coord: u32) {
        unsafe { DriveClass::Force_Track(&raw mut self.inner, track, coord) }
    }

    pub fn overrun_square(&mut self, cell: i16, threaten: bool) {
        unsafe { DriveClass::Overrun_Square(&mut self.inner, cell, threaten) }
    }

    pub fn smooth_turn(&mut self, adj: u32, dir: &mut DirType) -> u32 {
        unsafe { DriveClass::Smooth_Turn(&raw mut self.inner, adj, dir) }
    }
    pub fn assign_destination(&mut self, target: u16) {
        unsafe { DriveClass::Assign_Destination(&mut self.inner, target) }
    }
    pub fn while_moving(&mut self) -> bool {
        unsafe { DriveClass::While_Moving(&raw mut self.inner) }
    }
    pub fn per_cell_process(&mut self, center: bool) {
        unsafe { DriveClass::Per_Cell_Process(&mut self.inner, center as u8) }
    }
    pub fn start_of_move(&mut self) -> bool {
        unsafe { DriveClass::Start_Of_Move(&raw mut self.inner) }
    }
    pub fn ai(&mut self) {
        unsafe { DriveClass::AI(&mut self.inner) }
    }
    pub fn fixup_path(&mut self, path: *mut PathType) {
        unsafe { DriveClass::Fixup_Path(&mut self.inner, path) }
    }
    pub fn lay_track(&mut self) {
        unsafe { DriveClass::Lay_Track(&raw mut self.inner) }
    }
    pub fn mark_track(&mut self, headto: u32, mark: MarkType) {
        unsafe { DriveClass::Mark_Track(&raw mut self.inner, headto, mark) }
    }

    pub fn ok_to_move(&self, dir: DirType) -> bool {
        unsafe { DriveClass::Ok_To_Move(&self.inner, dir) }
    }
    pub fn class_of(&self) -> *const ObjectTypeClass {
        unsafe { ObjectClass::Class_Of(&raw const self.inner as *const ObjectClass) }
    }

    pub fn set_speed_method(&mut self, speed: i32) {
        unsafe { FootClass::Set_Speed(&mut *(&raw mut self.inner as *mut FootClass), speed) }
    }
    pub fn stop_driver(&mut self) -> bool {
        unsafe { DriveClass::Stop_Driver(&mut self.inner) }
    }
    pub fn start_driver(&mut self, headto: &mut u32) -> bool {
        unsafe { FootClass::Start_Driver(&mut *(&raw mut self.inner as *mut FootClass), headto) }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { FootClass::Mark(&mut *(&raw mut self.inner as *mut FootClass), mark) }
    }
    pub fn can_enter_cell(&self, cell: i16, facing: FacingType) -> MoveType {
        unsafe {
            FootClass::Can_Enter_Cell(&*(&raw const self.inner as *const FootClass), cell, facing)
        }
    }
    pub fn override_mission(&mut self, mission: MissionType, tarcom: u16, navcom: u16) {
        unsafe {
            MissionClass::Override_Mission(
                &raw mut self.inner as *mut MissionClass,
                mission,
                tarcom,
                navcom,
            )
        }
    }
}

pub type DriveHandle = Drive;

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_create(rtti: u8, id: i32, house: i8) -> *mut DriveHandle {
    Box::into_raw(Box::new(Drive::new(rtti, id, house)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_create_default() -> *mut DriveHandle {
    Box::into_raw(Box::new(Drive::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_destroy(drive: *mut DriveHandle) {
    if drive.is_null() {
        return;
    }
    (*drive).destroy();
    drop(Box::from_raw(drive));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_record_reset() {
    rec_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_record_get(out: *mut Record) {
    if !out.is_null() {
        *out = rec_record();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_target_legal_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TargetLegal_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_goodie_check_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).GoodieCheck_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_irandom_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).IRandom_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_techno_limbo_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoLimbo_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_techno_can_demolish_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoCanDemolish_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_frame(value: i64) {
    rec_set_frame(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_game_active(value: i32) {
    rec_set_game_active(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_player_ptr(value: *mut c_void) {
    rec_set_player_ptr(value as *mut HouseClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_game_to_play(value: u8) {
    rec_set_game_to_play(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_special(smart_defense: u32, scatter: u32, three_point: u32) {
    rec_set_special(smart_defense, scatter, three_point);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_scenario(value: u32) {
    rec_set_scenario(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_ground_cost(land: usize, speed: usize, cost: u8) {
    rec_set_ground_cost(land, speed, cost);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_unit_type(
    index: usize,
    type_: i8,
    is_two_shooter: u32,
    is_crusher: u32,
    is_transporter: u32,
    speed: i8,
    max_strength: u16,
    rot: u8,
    is_piece_of_eight: u32,
    primary: i8,
    max_speed: u8,
) {
    set_unit_type(
        index,
        type_,
        is_two_shooter,
        is_crusher,
        is_transporter,
        speed,
        max_strength,
        rot,
        is_piece_of_eight,
        primary,
        max_speed,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_create() -> *mut HouseClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_destroy(house: *mut HouseClass) {
    if !house.is_null() {
        drop(Box::from_raw(house));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_set_cur_units(_house: *mut HouseClass, _value: u32) {}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_get_cur_units(_house: *const HouseClass) -> u32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_set_max_unit(_house: *mut HouseClass, _value: u32) {}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_set_is_human(house: *mut HouseClass, value: u32) {
    (*house).set_IsHuman(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_set_blitz_time(_house: *mut HouseClass, _value: i32) {}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_house_set_act_like(house: *mut HouseClass, value: i8) {
    (*house).ActLike = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_map_cell(cell: i16) -> *mut CellClass {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_74);
    MapClass::operator_index_2(map, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_cell_set_land(cell: *mut CellClass, value: u8) {
    (*cell).Land = LandType::from(value as i8);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_cell_set_override_land(cell: *mut CellClass, value: u8) {
    (*cell).OverrideLand = LandType::from(value as i8);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_cell_set_occupier(cell: *mut CellClass, value: *mut c_void) {
    (*cell).OccupierPtr = value as *mut ObjectClass;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_team_create() -> *mut TeamClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_team_destroy(team: *mut TeamClass) {
    if !team.is_null() {
        drop(Box::from_raw(team));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_coord(drive: *mut DriveHandle, coord: u32) {
    (*drive).set_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_coord(drive: *const DriveHandle) -> u32 {
    (*drive).coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_house(drive: *mut DriveHandle, house: *mut c_void) {
    (*drive).set_house(house as *mut HouseClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_tarcom(drive: *mut DriveHandle, target: u16) {
    (*drive).set_tarcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_tarcom(drive: *const DriveHandle) -> u16 {
    (*drive).tarcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_navcom(drive: *mut DriveHandle, target: u16) {
    (*drive).set_navcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_navcom(drive: *const DriveHandle) -> u16 {
    (*drive).navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_suspended_navcom(drive: *mut DriveHandle, target: u16) {
    (*drive).set_suspended_navcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_suspended_navcom(drive: *const DriveHandle) -> u16 {
    (*drive).suspended_navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_archive_target(drive: *mut DriveHandle, target: u16) {
    (*drive).set_archive_target(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_archive_target(drive: *const DriveHandle) -> u16 {
    (*drive).archive_target()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_group(drive: *mut DriveHandle, group: u8) {
    (*drive).set_group(group);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_group(drive: *const DriveHandle) -> u8 {
    (*drive).group()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_team(drive: *mut DriveHandle, team: *mut c_void) {
    (*drive).set_team(team as *mut TeamClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_team_nonnull(drive: *const DriveHandle) -> i32 {
    (*drive).team_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_member(drive: *mut DriveHandle, member: *mut c_void) {
    (*drive).set_member(member as *mut FootClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_member_nonnull(drive: *const DriveHandle) -> i32 {
    (*drive).member_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_speed_value(drive: *mut DriveHandle, speed: i32) {
    (*drive).set_speed_value(speed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_speed_value(drive: *const DriveHandle) -> i32 {
    (*drive).speed_value()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_flag(drive: *mut DriveHandle, which: u32, value: u32) {
    (*drive).set_flag(which, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_flag(drive: *const DriveHandle, which: u32) -> u32 {
    (*drive).flag(which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_primary_facing(
    drive: *mut DriveHandle,
    current: u8,
    desired: u8,
) {
    (*drive).set_primary_facing(current, desired);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_primary_current(drive: *const DriveHandle) -> u8 {
    (*drive).primary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_primary_desired(drive: *const DriveHandle) -> u8 {
    (*drive).primary_desired()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_mission_value(drive: *mut DriveHandle, mission: i8) {
    (*drive).set_mission(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_mission_value(drive: *const DriveHandle) -> i8 {
    (*drive).mission()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_suspended_mission_value(
    drive: *mut DriveHandle,
    mission: i8,
) {
    (*drive).set_suspended_mission(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_suspended_mission_value(drive: *const DriveHandle) -> i8 {
    (*drive).suspended_mission()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_mission_queue_value(drive: *mut DriveHandle, mission: i8) {
    (*drive).set_mission_queue(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_mission_queue_value(drive: *const DriveHandle) -> i8 {
    (*drive).mission_queue()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_strength(drive: *mut DriveHandle, strength: i16) {
    (*drive).set_strength(strength);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_strength(drive: *const DriveHandle) -> i16 {
    (*drive).strength()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_path(drive: *mut DriveHandle, index: usize, facing: i8) {
    (*drive).set_path(index, FacingType::from(facing));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_path(drive: *const DriveHandle, index: usize) -> i8 {
    (*drive).path(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_head_to_coord(drive: *mut DriveHandle, coord: u32) {
    (*drive).set_head_to_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_head_to_coord(drive: *const DriveHandle) -> u32 {
    (*drive).head_to_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_try_try_again(drive: *mut DriveHandle, value: i32) {
    (*drive).set_try_try_again(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_try_try_again(drive: *const DriveHandle) -> i32 {
    (*drive).try_try_again()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_cloak(drive: *mut DriveHandle, cloak: u8) {
    (*drive).set_cloak(CloakType::from(cloak));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_cloak(drive: *const DriveHandle) -> u8 {
    (*drive).cloak()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_speed(drive: *mut DriveHandle, speed: i32) {
    (*drive).set_speed_method(speed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_mark(drive: *mut DriveHandle, mark: u8) -> i32 {
    (*drive).mark(MarkType::from(mark)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_stop_driver(drive: *mut DriveHandle) -> i32 {
    (*drive).stop_driver() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_start_driver(drive: *mut DriveHandle, headto: *mut u32) -> i32 {
    (*drive).start_driver(&mut *headto) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_per_cell_process(drive: *mut DriveHandle, center: i32) {
    (*drive).per_cell_process(center != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_override_mission(
    drive: *mut DriveHandle,
    mission: i8,
    tarcom: u16,
    navcom: u16,
) {
    (*drive).override_mission(mission, tarcom, navcom);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_assign_destination(drive: *mut DriveHandle, target: u16) {
    (*drive).assign_destination(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_can_enter_cell(
    drive: *const DriveHandle,
    cell: i16,
    facing: i8,
) -> u8 {
    (*drive).can_enter_cell(cell, FacingType::from(facing))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_drive_flag(drive: *mut DriveHandle, which: u32, value: u32) {
    (*drive).set_drive_flag(which, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_drive_flag(drive: *const DriveHandle, which: u32) -> u32 {
    (*drive).drive_flag(which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_speed_accum(drive: *mut DriveHandle, value: i32) {
    (*drive).set_speed_accum(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_speed_accum(drive: *const DriveHandle) -> i32 {
    (*drive).speed_accum()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_track_number(drive: *mut DriveHandle, value: i32) {
    (*drive).set_track_number(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_track_number(drive: *const DriveHandle) -> i32 {
    (*drive).track_number()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_track_index(drive: *mut DriveHandle, value: i32) {
    (*drive).set_track_index(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_track_index(drive: *const DriveHandle) -> i32 {
    (*drive).track_index()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_is_second_shot(drive: *mut DriveHandle, value: u32) {
    (*drive).set_is_second_shot(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_get_is_second_shot(drive: *const DriveHandle) -> u32 {
    (*drive).is_second_shot()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_do_turn(drive: *mut DriveHandle, dir: u8) {
    (*drive).do_turn(dir);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_force_track(drive: *mut DriveHandle, track: i32, coord: u32) {
    (*drive).force_track(track, coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_overrun_square(
    drive: *mut DriveHandle,
    cell: i16,
    threaten: i32,
) {
    (*drive).overrun_square(cell, threaten != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_smooth_turn(
    drive: *mut DriveHandle,
    adj: u32,
    dir: *mut u8,
) -> u32 {
    (*drive).smooth_turn(adj, &mut *dir)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_while_moving(drive: *mut DriveHandle) -> i32 {
    (*drive).while_moving() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_start_of_move(drive: *mut DriveHandle) -> i32 {
    (*drive).start_of_move() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_ai(drive: *mut DriveHandle) {
    (*drive).ai();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_fixup_path(drive: *mut DriveHandle, path: *mut c_void) {
    (*drive).fixup_path(path as *mut PathType);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_lay_track(drive: *mut DriveHandle) {
    (*drive).lay_track();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_mark_track(drive: *mut DriveHandle, headto: u32, mark: u8) {
    (*drive).mark_track(headto, mark);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_ok_to_move(drive: *const DriveHandle, dir: u8) -> i32 {
    (*drive).ok_to_move(dir) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_map_cell_vehicle(cell: i16) -> i32 {
    let c = cnc_drive_map_cell(cell);
    (*c).Flag.Occupy.Vehicle as i32
}

impl CellClass {
    pub unsafe fn Cell_Object(_this: *const Self, _x: i32, _y: i32) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Incoming(_this: *mut Self, _threat: u32, _forced: bool, _nokidding: bool) {}
    pub unsafe fn Shimmer(_this: *mut Self) {}
}

pub unsafe fn Sim_Random_Pick_92(_min: i32, _max: i32) -> i32 {
    0
}
pub unsafe fn Sound_Effect_212(_voc: i32) {}
pub unsafe fn Coord_Cell_79(coord: u32) -> i16 {
    ((coord >> 8) & 0xFFFF) as i16
}

impl TeamClass {
    pub unsafe fn Scan_Limit(_this: *mut Self) {}
}
impl TechnoClass {
    pub unsafe fn Look(_this: *mut Self, _incremental: bool) {}
    pub unsafe fn Kill_Cargo(_this: *mut Self, _source: *mut Self) {}
}

pub fn set_unit_type(
    index: usize,
    type_: i8,
    is_two_shooter: u32,
    is_crusher: u32,
    is_transporter: u32,
    speed: i8,
    max_strength: u16,
    rot: u8,
    is_piece_of_eight: u32,
    primary: i8,
    max_speed: u8,
) {
    let _ = primary;
    unsafe {
        let table = std::cell::LazyCell::force_mut(&mut *&raw mut generated::UnitTypes_181);
        let u = &mut (*table)[index];
        u.Type = std::mem::transmute(type_);
        u.set_IsTwoShooter(is_two_shooter);
        u.set_IsCrusher(is_crusher);
        u.set_IsTransporter(is_transporter);
        u.Speed = std::mem::transmute(speed);
        u.MaxStrength = max_strength;
        u.ROT = rot as i32;
        u.set_IsPieceOfEight(is_piece_of_eight);
        u.MaxSpeed = std::mem::transmute(max_speed);
    }
}
pub fn rec_set_special(_smart_defense: u32, _scatter: u32, _three_point: u32) {}
pub fn rec_set_scenario(value: u32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::ScenarioInit_93) = value as i32;
    }
}
pub fn rec_set_ground_cost(land: usize, speed: usize, cost: u8) {
    unsafe {
        let g = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Ground_210);
        (*g)[land].Cost[speed] = cost;
    }
}
pub unsafe fn Facing_Dir_213(facing: i32) -> DirType {
    std::mem::transmute(((facing << 5) & 0xFF) as u8)
}
impl HouseClass {
    pub unsafe fn Flag_Attach_11(_this: *mut Self, _cell: i16, _set_home: bool) -> bool {
        false
    }
}
impl ObjectClass {
    pub unsafe fn Health_Ratio(_this: *const Self, out: *mut fixed) {
        fixed::construct_1(out, 0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_set_is_active(drive: *mut DriveHandle, value: u32) {
    (*drive).set_is_active(value);
}

impl FootClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn Assign_Destination(this: *mut Self, target: u16) {
        (*this).NavCom = target;
    }
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _why: PCPType) {}
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
}
