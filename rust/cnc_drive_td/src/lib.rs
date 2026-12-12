//! `DriveClass` (Tiberian Dawn) -- `TIBERIANDAWN/DRIVE.CPP`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: 1275 own live
//! lines reaching `BuildingClass`, `CellClass`, `DriveClass`, `FootClass`,
//! `ObjectClass`, `ObjectTypeClass`, `OverlayClass`, `OverlayTypeClass`,
//! `TechnoClass`, `TechnoTypeClass`, `UnitClass` and `UnitTypeClass`. The
//! shipped bodies are the two constructors, `Do_Turn`, `Force_Track`,
//! `Tiberium_Load`, `Approach_Target`, `Overrun_Square`, `Exit_Map`,
//! `Smooth_Turn`, `Assign_Destination`, `While_Moving`,
//! `Per_Cell_Process`, `Start_Of_Move`, `AI`, `Fixup_Path`, `Lay_Track`,
//! `Mark_Track`, `Offload_Tiberium_Bail`, `Ok_To_Move`, `Class_Of` and
//! the thirteen static track tables.
//!
//! This is a de-virtualised flattening over the closure in
//! `cpp/extracted/drive_td/drivestub.h` (the `foot_td` stub chain with
//! the shipped `DRIVE.H` in place of its narrowed stub `DriveClass`):
//! the reached `FootClass` drivers keep their shipped bodies in the
//! stub, and the foreign methods plus the `Target_Legal`/`As_*` hooks
//! are recorders with harness-configurable returns. The recorder layout
//! mirrors `drivestub.cpp` field for field.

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
    unused_macros,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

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
    pub CellObject_Calls: i32,
    pub Shimmer_Calls: i32,
    pub Incoming_Calls: i32,
    pub Incoming_LastThreat: u32,
    pub Incoming_LastForced: i32,
    pub RecordKill_Calls: i32,
    pub RecordKill_LastObjNonNull: i32,
    pub ObjLimbo_Calls: i32,
    pub OverlayCreate_Calls: i32,
    pub OverlayCreate_LastType: i32,
    pub OverlayCreate_LastCell: i32,
    pub FootApproach_Calls: i32,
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
        CellObject_Calls: 0,
        Shimmer_Calls: 0,
        Incoming_Calls: 0,
        Incoming_LastThreat: 0,
        Incoming_LastForced: 0,
        RecordKill_Calls: 0,
        RecordKill_LastObjNonNull: 0,
        ObjLimbo_Calls: 0,
        OverlayCreate_Calls: 0,
        OverlayCreate_LastType: 0,
        OverlayCreate_LastCell: 0,
        FootApproach_Calls: 0,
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
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Frame_17) = value as i32;
    }
}
pub fn rec_set_player_ptr(value: *mut HouseClass) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::PlayerPtr_56) = value;
    }
}
pub fn rec_player_ptr() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::PlayerPtr_56) }
}
pub fn rec_set_game_to_play(value: GameEnum) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::GameToPlay_51) = value;
    }
}
pub fn rec_set_special(value: u32, scatter: u32, three_point: u32) {
    unsafe {
        let s = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Special_57);
        (*s).IsSmartDefense = value;
        (*s).IsScatter = scatter;
        (*s).IsThreePoint = three_point;
    }
}
pub fn rec_set_scenario(value: u32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Scenario_58) = value;
    }
}
pub fn rec_set_ground_cost(land: usize, speed: usize, cost: u8) {
    unsafe {
        let g = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Ground_62);
        (*g)[land].Cost[speed] = cost;
    }
}

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        rec_build_target(KindType_KIND_CELL, Coord_Cell_60((*this).Coord) as i32)
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Distance_31(_this: *mut Self, _target: u16) -> i32 {
        0
    }
    pub unsafe fn Distance_32(_this: *mut Self, _coord: u32) -> i32 {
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
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Record_The_Kill(_this: *mut Self, source: *mut TechnoClass) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.RecordKill_Calls += 1;
            r.RecordKill_LastObjNonNull = (!source.is_null()) as i32;
        }
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        unsafe { (*(&raw mut RECORD)).ObjLimbo_Calls += 1 };
        (*this).IsInLimbo = 1;
        true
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
        _param: *mut i64,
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
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn AI(_this: *mut Self) {}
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
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
    pub unsafe fn Cell_Object(this: *const Self, _x: i32, _y: i32) -> *mut ObjectClass {
        unsafe { (*(&raw mut RECORD)).CellObject_Calls += 1 };
        (*this).OccupierPtr
    }
    pub unsafe fn Shimmer(_this: *mut Self) {
        unsafe { (*(&raw mut RECORD)).Shimmer_Calls += 1 }
    }
    pub unsafe fn Incoming(_this: *mut Self, threat: u32, forced: bool, _nokidding: bool) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.Incoming_Calls += 1;
            r.Incoming_LastThreat = threat;
            r.Incoming_LastForced = forced as i32;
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
    pub unsafe fn construct(this: *mut Self) {
        TechnoClass::construct(this as *mut TechnoClass);
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsNewNavCom).write(0_u32);
        (&raw mut (*this).IsPlanningToLook).write(0_u32);
        (&raw mut (*this).IsDeploying).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).IsUnloading).write(0_u32);
        (&raw mut (*this).Speed).write(0_u8);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0_i32);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0_i32);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (*this).IsDriving = false as u32;
        (*this).IsInitiated = false as u32;
        (*this).IsPlanningToLook = false as u32;
        (*this).IsDeploying = false as u32;
        (*this).IsNewNavCom = false as u32;
        (*this).IsFiring = false as u32;
        (*this).IsRotating = false as u32;
        (*this).IsUnloading = false as u32;
        (*this).NavCom = 0_u16;
        (*this).SuspendedNavCom = 0_u16;
        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
        (*this).HeadToCoord = 0_u32;
        (*this).Member = std::ptr::null_mut();
        (*this).Team = std::ptr::null_mut();
        (*this).PathDelay = {
            let mut t: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut t, 0_i32);
            t
        };
        (*this).TryTryAgain = 10;
        if !((*this).House).is_null() {
            (*(*this).House).CurUnits += 1;
        }
        (*this).Group = -1_i32 as u8;
    }

    pub unsafe fn construct_1(this: *mut Self, house: HousesType) {
        TechnoClass::construct_1(this as *mut TechnoClass, house);
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsNewNavCom).write(0_u32);
        (&raw mut (*this).IsPlanningToLook).write(0_u32);
        (&raw mut (*this).IsDeploying).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).IsUnloading).write(0_u32);
        (&raw mut (*this).Speed).write(0_u8);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).SuspendedNavCom).write(0_u16);
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0_u8);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Path).write([(0 as c_char); 9]);
        TCountDownTimerClass::construct(&raw mut (*this).PathDelay, 0_i32);
        (&raw mut (*this).TryTryAgain).write(0_i32);
        TCountDownTimerClass::construct(&raw mut (*this).BaseAttackTimer, 0_i32);
        (&raw mut (*this).HeadToCoord).write(0_u32);
        (*this).Member = std::ptr::null_mut();
        (*this).Team = std::ptr::null_mut();
        (*this).Path[(0) as usize] = FacingType_FACING_NONE;
        (*this).NavCom = 0_u16;
        (*this).SuspendedNavCom = 0_u16;
        (*this).IsUnloading = false as u32;
        (*this).IsDriving = false as u32;
        (*this).IsInitiated = false as u32;
        (*this).IsRotating = false as u32;
        (*this).IsFiring = false as u32;
        (*this).IsDeploying = false as u32;
        (*this).IsNewNavCom = false as u32;
        (*this).IsPlanningToLook = false as u32;
        (*this).HeadToCoord = 0_u32;
        (*this).PathDelay = {
            let mut t: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut t, 0_i32);
            t
        };
        (*this).Group = -1_i32 as u8;
        (*this).TryTryAgain = 10;
        (*(*this).House).CurUnits += 1;
    }

    pub unsafe fn destroy(this: *mut Self) {
        if rec_game_active() && !((*this).House).is_null() {
            (*(*this).House).CurUnits -= 1;
        }
    }

    pub unsafe fn Set_Speed(this: *mut Self, speed: i32) {
        (*this).Speed = (speed & 0xFF) as u8;
    }

    pub unsafe fn Stop_Driver(this: *mut Self) -> bool {
        if (*this).HeadToCoord != 0 {
            (*this).HeadToCoord = 0;
            Self::Set_Speed(this, 0);
            (*this).IsDriving = false as u32;
            return true;
        }
        false
    }

    pub unsafe fn Start_Driver(this: *mut Self, headto: *mut u32) -> bool {
        Self::Stop_Driver(this);
        if *headto != 0 {
            (*this).HeadToCoord = *headto;
            (*this).IsDriving = true as u32;
            let map = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_54);
            let cell = MapClass::operator_index_2(map, Coord_Cell_60(*headto));
            if CellClass::Goodie_Check(cell, this, false) {
                return true;
            }
            (*this).HeadToCoord = 0;
            (*this).IsDriving = false as u32;
        }
        false
    }

    pub unsafe fn Assign_Destination(this: *mut Self, target: u16) {
        (*this).NavCom = target;
    }

    pub unsafe fn Mark(this: *mut Self, mark: MarkType) -> bool {
        TechnoClass::Mark(this as *mut TechnoClass, mark)
    }

    pub unsafe fn Approach_Target(this: *mut Self) {
        let _ = this;
        unsafe { (*(&raw mut RECORD)).FootApproach_Calls += 1 }
    }

    pub unsafe fn Per_Cell_Process(this: *mut Self, center: bool) {
        let map = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_54);
        let cell = MapClass::operator_index_2(map, Coord_Cell_60((*this).Coord));
        let trigger = CellClass::Get_Trigger(cell);
        if ((*this).Cloak as i32) != (CloakType_CLOAKED as i32)
            && !trigger.is_null()
            && (*trigger).House == ObjectClass::Owner(this as *const ObjectClass)
        {
            TriggerClass::Spring_6(
                trigger,
                EventType_EVENT_PLAYER_ENTERED,
                Coord_Cell_60((*this).Coord),
            );
        }
        let map2 = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_54);
        let cell2 = MapClass::operator_index_2(map2, Coord_Cell_60((*this).Coord));
        CellClass::Goodie_Check(cell2, this, true);
        TechnoClass::Per_Cell_Process(this as *mut TechnoClass, center);
    }

    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}

    pub unsafe fn Basic_Path(_this: *mut Self) -> bool {
        false
    }

    pub unsafe fn Optimize_Moves(
        _this: *mut Self,
        _path: *mut PathType,
        _threshhold: MoveType,
    ) -> i32 {
        0
    }

    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }

    pub unsafe fn Override_Mission(
        this: *mut Self,
        mission: MissionType,
        tarcom: u16,
        navcom: u16,
    ) {
        (*this).SuspendedNavCom = (*this).NavCom;
        TechnoClass::Override_Mission(this as *mut TechnoClass, mission, tarcom, navcom);
        DriveClass::Assign_Destination(&mut *(this as *mut DriveClass), navcom);
    }
}

// Inherited FootClass drivers reached by method syntax on DriveClass.
impl DriveClass {
    pub unsafe fn Set_Speed(&mut self, speed: i32) {
        FootClass::Set_Speed((&raw mut *self) as *mut FootClass, speed);
    }
    pub unsafe fn Stop_Driver(&mut self) -> bool {
        FootClass::Stop_Driver((&raw mut *self) as *mut FootClass)
    }
    pub unsafe fn Start_Driver(&mut self, headto: *mut u32) -> bool {
        FootClass::Start_Driver((&raw mut *self) as *mut FootClass, headto)
    }
    pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        FootClass::Mark((&raw mut *self) as *mut FootClass, mark)
    }
    pub unsafe fn Can_Enter_Cell(&self, cell: i16, facing: FacingType) -> MoveType {
        FootClass::Can_Enter_Cell((&raw const *self) as *const FootClass, cell, facing)
    }
    pub unsafe fn Override_Mission(&mut self, mission: MissionType, tarcom: u16, navcom: u16) {
        FootClass::Override_Mission((&raw mut *self) as *mut FootClass, mission, tarcom, navcom);
    }
}

impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _rate: i32) -> i32 {
        0
    }
}

impl OverlayClass {
    pub unsafe fn construct(_this: *mut Self, type_: OverlayType, pos: i16, _house: HousesType) {
        unsafe {
            let r = &mut *(&raw mut RECORD);
            r.OverlayCreate_Calls += 1;
            r.OverlayCreate_LastType = type_ as i32;
            r.OverlayCreate_LastCell = pos as i32;
        }
    }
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
    unsafe {
        let table = std::cell::LazyCell::force_mut(&mut *&raw mut generated::UnitTypes_128);
        let u = &mut (*table)[index];
        u.Type = type_;
        u.IsTwoShooter = is_two_shooter;
        u.IsCrusher = is_crusher;
        u.IsTransporter = is_transporter;
        u.Speed = speed;
        u.MaxStrength = max_strength;
        u.ROT = rot;
        u.IsPieceOfEight = is_piece_of_eight;
        u.Primary = primary;
        u.MaxSpeed = max_speed;
    }
}

// Free-function recorders (generated names carry the TU suffixes).

pub fn rec_build_target(kind: KindType, value: i32) -> u16 {
    (((kind as u32) << 12) | (value as u32)) as u16
}

pub unsafe fn Target_Legal_52(target: u16) -> bool {
    let r = &mut *(&raw mut RECORD);
    r.TargetLegal_Calls += 1;
    r.TargetLegal_Last = target as i32;
    r.TargetLegal_Return != 0
}

pub unsafe fn As_Techno_53(target: u16) -> *mut TechnoClass {
    let r = &mut *(&raw mut RECORD);
    r.AsTechno_Calls += 1;
    r.AsTechno_Last = target as i32;
    std::ptr::null_mut()
}

pub unsafe fn As_Cell_63(target: u16) -> i16 {
    let r = &mut *(&raw mut RECORD);
    r.AsCell_Calls += 1;
    r.AsCell_Last = target as i32;
    0
}

pub unsafe fn As_Building_61(_target: u16) -> *mut BuildingClass {
    std::ptr::null_mut()
}

pub unsafe fn As_Target_159(cell: i16) -> u16 {
    let r = &mut *(&raw mut RECORD);
    r.AsTargetCell_Calls += 1;
    r.AsTargetCell_Last = cell as i32;
    rec_build_target(KindType_KIND_CELL, cell as i32)
}

pub unsafe fn Bound_158(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub unsafe fn Cardinal_To_Fixed_65(base: u32, cardinal: u32) -> u32 {
    if base == 0 {
        cardinal
    } else {
        (cardinal << 8) / base
    }
}

pub unsafe fn Dir_Facing_68(facing: DirType) -> FacingType {
    (((facing as u32 + 0x10) & 0xFF) >> 5) as FacingType
}

pub unsafe fn Distance_160(_from: i16, _to: i16) -> i32 {
    0
}

pub unsafe fn Facing_Dir_162(facing: i32) -> DirType {
    facing as DirType
}

pub unsafe fn Fixed_To_Cardinal_64(base: u32, _fixed: u32) -> u32 {
    base
}

pub unsafe fn Sound_Effect_161(_sound: i32) {}

pub unsafe fn Sound_Effect_59(_sound: i32, _coord: u32) {}

// ---------------------------------------------------------------------------
// Safe wrapper
// ---------------------------------------------------------------------------

pub struct Drive {
    inner: DriveClass,
}

impl Drive {
    pub fn new(classid: UnitType, house: HousesType) -> Self {
        let mut d = Drive {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { DriveClass::construct_1(&raw mut d.inner, classid, house) }
        d
    }

    pub fn new_default() -> Self {
        let mut d = Drive {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { DriveClass::construct(&raw mut d.inner) }
        d
    }

    pub fn destroy(&mut self) {
        unsafe { DriveClass::destroy(&raw mut self.inner) }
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
    pub fn set_speed_value(&mut self, speed: u8) {
        self.inner.Speed = speed;
    }
    pub fn speed_value(&self) -> u8 {
        self.inner.Speed
    }
    pub fn set_flag(&mut self, which: u32, value: u32) {
        match which {
            0 => self.inner.IsInitiated = value,
            1 => self.inner.IsNewNavCom = value,
            2 => self.inner.IsPlanningToLook = value,
            3 => self.inner.IsDeploying = value,
            4 => self.inner.IsFiring = value,
            5 => self.inner.IsRotating = value,
            6 => self.inner.IsDriving = value,
            _ => self.inner.IsUnloading = value,
        }
    }
    pub fn flag(&self, which: u32) -> u32 {
        match which {
            0 => self.inner.IsInitiated,
            1 => self.inner.IsNewNavCom,
            2 => self.inner.IsPlanningToLook,
            3 => self.inner.IsDeploying,
            4 => self.inner.IsFiring,
            5 => self.inner.IsRotating,
            6 => self.inner.IsDriving,
            _ => self.inner.IsUnloading,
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
    pub fn set_class(&mut self, class: *const UnitTypeClass) {
        self.inner.Class = class;
    }
    pub fn class_nonnull(&self) -> bool {
        !self.inner.Class.is_null()
    }
    pub fn set_sim_lepton(&mut self, x: i16, y: i16) {
        self.inner.SimLeptonX = x;
        self.inner.SimLeptonY = y;
    }
    pub fn sim_lepton_x(&self) -> i16 {
        self.inner.SimLeptonX
    }
    pub fn sim_lepton_y(&self) -> i16 {
        self.inner.SimLeptonY
    }
    pub fn set_tiberium(&mut self, tiberium: u8) {
        self.inner.Tiberium = tiberium;
    }
    pub fn tiberium(&self) -> u8 {
        self.inner.Tiberium
    }
    pub fn set_drive_flag(&mut self, which: u32, value: u32) {
        match which {
            0 => self.inner.IsHarvesting = value,
            1 => self.inner.IsReturning = value,
            2 => self.inner.IsTurretLockedDown = value,
            _ => self.inner.IsOnShortTrack = value,
        }
    }
    pub fn drive_flag(&self, which: u32) -> u32 {
        match which {
            0 => self.inner.IsHarvesting,
            1 => self.inner.IsReturning,
            2 => self.inner.IsTurretLockedDown,
            _ => self.inner.IsOnShortTrack,
        }
    }
    pub fn set_speed_accum(&mut self, value: u8) {
        self.inner.SpeedAccum = value;
    }
    pub fn speed_accum(&self) -> u8 {
        self.inner.SpeedAccum
    }
    pub fn set_track_number(&mut self, value: i8) {
        self.inner.TrackNumber = value;
    }
    pub fn track_number(&self) -> i8 {
        self.inner.TrackNumber
    }
    pub fn set_track_index(&mut self, value: i8) {
        self.inner.TrackIndex = value;
    }
    pub fn track_index(&self) -> i8 {
        self.inner.TrackIndex
    }
    pub fn set_is_second_shot(&mut self, value: u32) {
        self.inner.IsSecondShot = value;
    }
    pub fn is_second_shot(&self) -> u32 {
        self.inner.IsSecondShot
    }

    pub fn do_turn(&mut self, dir: DirType) {
        unsafe { DriveClass::Do_Turn(&raw mut self.inner, dir) }
    }
    pub fn force_track(&mut self, track: i32, coord: u32) {
        unsafe { DriveClass::Force_Track(&raw mut self.inner, track, coord) }
    }
    pub fn tiberium_load(&self) -> i32 {
        unsafe { DriveClass::Tiberium_Load(&self.inner) }
    }
    pub fn approach_target(&mut self) {
        unsafe { DriveClass::Approach_Target(&mut self.inner) }
    }
    pub fn overrun_square(&mut self, cell: i16, threaten: bool) {
        unsafe { DriveClass::Overrun_Square(&mut self.inner, cell, threaten) }
    }
    pub fn exit_map(&mut self) {
        unsafe { DriveClass::Exit_Map(&raw mut self.inner) }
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
        unsafe { DriveClass::Per_Cell_Process(&mut self.inner, center) }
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
    pub fn offload_tiberium_bail(&mut self) -> i32 {
        unsafe { DriveClass::Offload_Tiberium_Bail(&mut self.inner) }
    }
    pub fn ok_to_move(&self, dir: DirType) -> bool {
        unsafe { DriveClass::Ok_To_Move(&self.inner, dir) }
    }
    pub fn class_of(&self) -> *const ObjectTypeClass {
        unsafe { DriveClass::Class_Of(&self.inner) }
    }
    pub fn to_unit_type(&self) -> UnitType {
        unsafe { DriveClass::to_UnitType(&raw const self.inner) }
    }
    pub fn set_speed_method(&mut self, speed: i32) {
        unsafe { DriveClass::Set_Speed(&mut self.inner, speed) }
    }
    pub fn stop_driver(&mut self) -> bool {
        unsafe { DriveClass::Stop_Driver(&mut self.inner) }
    }
    pub fn start_driver(&mut self, headto: &mut u32) -> bool {
        unsafe { DriveClass::Start_Driver(&mut self.inner, headto) }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { DriveClass::Mark(&mut self.inner, mark) }
    }
    pub fn can_enter_cell(&self, cell: i16, facing: FacingType) -> MoveType {
        unsafe { DriveClass::Can_Enter_Cell(&self.inner, cell, facing) }
    }
    pub fn override_mission(&mut self, mission: MissionType, tarcom: u16, navcom: u16) {
        unsafe { DriveClass::Override_Mission(&mut self.inner, mission, tarcom, navcom) }
    }
}

pub type DriveHandle = Drive;

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_create(classid: i8, house: i8) -> *mut DriveHandle {
    Box::into_raw(Box::new(Drive::new(classid, house)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_create_default() -> *mut DriveHandle {
    Box::into_raw(Box::new(Drive::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_destroy(drive: *mut DriveHandle) {
    if drive.is_null() {
        return;
    }
    (*drive).destroy();
    drop(Box::from_raw(drive));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_record_reset() {
    rec_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_record_get(out: *mut Record) {
    if !out.is_null() {
        *out = rec_record();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_target_legal_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TargetLegal_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_goodie_check_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).GoodieCheck_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_irandom_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).IRandom_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_techno_limbo_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoLimbo_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_techno_can_demolish_return(value: i32) {
    unsafe { (*(&raw mut RECORD)).TechnoCanDemolish_Return = value }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_frame(value: i64) {
    rec_set_frame(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_game_active(value: i32) {
    rec_set_game_active(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_player_ptr(value: *mut c_void) {
    rec_set_player_ptr(value as *mut HouseClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_game_to_play(value: u8) {
    rec_set_game_to_play(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_special(
    smart_defense: u32,
    scatter: u32,
    three_point: u32,
) {
    rec_set_special(smart_defense, scatter, three_point);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_scenario(value: u32) {
    rec_set_scenario(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_ground_cost(land: usize, speed: usize, cost: u8) {
    rec_set_ground_cost(land, speed, cost);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_unit_type(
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
pub unsafe extern "C" fn cnc_drive_td_house_create() -> *mut HouseClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_destroy(house: *mut HouseClass) {
    if !house.is_null() {
        drop(Box::from_raw(house));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_set_cur_units(house: *mut HouseClass, value: u32) {
    (*house).CurUnits = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_get_cur_units(house: *const HouseClass) -> u32 {
    (*house).CurUnits
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_set_max_unit(house: *mut HouseClass, value: u32) {
    (*house).MaxUnit = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_set_is_human(house: *mut HouseClass, value: u32) {
    (*house).IsHuman = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_set_blitz_time(
    house: *mut HouseClass,
    started: i64,
    delay: i64,
) {
    (*house).BlitzTime.Started = started as i32;
    (*house).BlitzTime.DelayTime = delay as i32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_house_set_act_like(house: *mut HouseClass, value: i8) {
    (*house).ActLike = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_map_cell(cell: i16) -> *mut CellClass {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_54);
    MapClass::operator_index_2(map, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_cell_set_land(cell: *mut CellClass, value: u8) {
    (*cell).Land = LandType::from(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_cell_set_override_land(cell: *mut CellClass, value: u8) {
    (*cell).OverrideLand = LandType::from(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_cell_set_occupier(cell: *mut CellClass, value: *mut c_void) {
    (*cell).OccupierPtr = value as *mut ObjectClass;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_team_create() -> *mut TeamClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_team_destroy(team: *mut TeamClass) {
    if !team.is_null() {
        drop(Box::from_raw(team));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_coord(drive: *mut DriveHandle, coord: u32) {
    (*drive).set_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_coord(drive: *const DriveHandle) -> u32 {
    (*drive).coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_house(drive: *mut DriveHandle, house: *mut c_void) {
    (*drive).set_house(house as *mut HouseClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_tarcom(drive: *mut DriveHandle, target: u16) {
    (*drive).set_tarcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_tarcom(drive: *const DriveHandle) -> u16 {
    (*drive).tarcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_navcom(drive: *mut DriveHandle, target: u16) {
    (*drive).set_navcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_navcom(drive: *const DriveHandle) -> u16 {
    (*drive).navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_suspended_navcom(drive: *mut DriveHandle, target: u16) {
    (*drive).set_suspended_navcom(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_suspended_navcom(drive: *const DriveHandle) -> u16 {
    (*drive).suspended_navcom()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_archive_target(drive: *mut DriveHandle, target: u16) {
    (*drive).set_archive_target(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_archive_target(drive: *const DriveHandle) -> u16 {
    (*drive).archive_target()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_group(drive: *mut DriveHandle, group: u8) {
    (*drive).set_group(group);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_group(drive: *const DriveHandle) -> u8 {
    (*drive).group()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_team(drive: *mut DriveHandle, team: *mut c_void) {
    (*drive).set_team(team as *mut TeamClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_team_nonnull(drive: *const DriveHandle) -> i32 {
    (*drive).team_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_member(drive: *mut DriveHandle, member: *mut c_void) {
    (*drive).set_member(member as *mut FootClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_member_nonnull(drive: *const DriveHandle) -> i32 {
    (*drive).member_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_speed_value(drive: *mut DriveHandle, speed: u8) {
    (*drive).set_speed_value(speed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_speed_value(drive: *const DriveHandle) -> u8 {
    (*drive).speed_value()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_flag(drive: *mut DriveHandle, which: u32, value: u32) {
    (*drive).set_flag(which, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_flag(drive: *const DriveHandle, which: u32) -> u32 {
    (*drive).flag(which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_primary_facing(
    drive: *mut DriveHandle,
    current: u8,
    desired: u8,
) {
    (*drive).set_primary_facing(current, desired);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_primary_current(drive: *const DriveHandle) -> u8 {
    (*drive).primary_current()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_primary_desired(drive: *const DriveHandle) -> u8 {
    (*drive).primary_desired()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_mission_value(drive: *mut DriveHandle, mission: i8) {
    (*drive).set_mission(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_mission_value(drive: *const DriveHandle) -> i8 {
    (*drive).mission()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_suspended_mission_value(
    drive: *mut DriveHandle,
    mission: i8,
) {
    (*drive).set_suspended_mission(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_suspended_mission_value(drive: *const DriveHandle) -> i8 {
    (*drive).suspended_mission()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_mission_queue_value(
    drive: *mut DriveHandle,
    mission: i8,
) {
    (*drive).set_mission_queue(mission);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_mission_queue_value(drive: *const DriveHandle) -> i8 {
    (*drive).mission_queue()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_strength(drive: *mut DriveHandle, strength: i16) {
    (*drive).set_strength(strength);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_strength(drive: *const DriveHandle) -> i16 {
    (*drive).strength()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_path(drive: *mut DriveHandle, index: usize, facing: i8) {
    (*drive).set_path(index, FacingType::from(facing));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_path(drive: *const DriveHandle, index: usize) -> i8 {
    (*drive).path(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_head_to_coord(drive: *mut DriveHandle, coord: u32) {
    (*drive).set_head_to_coord(coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_head_to_coord(drive: *const DriveHandle) -> u32 {
    (*drive).head_to_coord()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_try_try_again(drive: *mut DriveHandle, value: i32) {
    (*drive).set_try_try_again(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_try_try_again(drive: *const DriveHandle) -> i32 {
    (*drive).try_try_again()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_cloak(drive: *mut DriveHandle, cloak: u8) {
    (*drive).set_cloak(CloakType::from(cloak));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_cloak(drive: *const DriveHandle) -> u8 {
    (*drive).cloak()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_speed(drive: *mut DriveHandle, speed: i32) {
    (*drive).set_speed_method(speed);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_mark(drive: *mut DriveHandle, mark: u8) -> i32 {
    (*drive).mark(MarkType::from(mark)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_stop_driver(drive: *mut DriveHandle) -> i32 {
    (*drive).stop_driver() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_start_driver(
    drive: *mut DriveHandle,
    headto: *mut u32,
) -> i32 {
    (*drive).start_driver(&mut *headto) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_approach_target(drive: *mut DriveHandle) {
    (*drive).approach_target();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_per_cell_process(drive: *mut DriveHandle, center: i32) {
    (*drive).per_cell_process(center != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_override_mission(
    drive: *mut DriveHandle,
    mission: i8,
    tarcom: u16,
    navcom: u16,
) {
    (*drive).override_mission(mission, tarcom, navcom);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_assign_destination(drive: *mut DriveHandle, target: u16) {
    (*drive).assign_destination(target);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_offload_tiberium_bail(drive: *mut DriveHandle) -> i32 {
    (*drive).offload_tiberium_bail()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_can_enter_cell(
    drive: *const DriveHandle,
    cell: i16,
    facing: i8,
) -> u8 {
    (*drive).can_enter_cell(cell, FacingType::from(facing))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_class_ptr(drive: *mut DriveHandle, class: *const c_void) {
    (*drive).set_class(class as *const UnitTypeClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_class_nonnull(drive: *const DriveHandle) -> i32 {
    (*drive).class_nonnull() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_sim_lepton(drive: *mut DriveHandle, x: i16, y: i16) {
    (*drive).set_sim_lepton(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_sim_lepton_x(drive: *const DriveHandle) -> i16 {
    (*drive).sim_lepton_x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_sim_lepton_y(drive: *const DriveHandle) -> i16 {
    (*drive).sim_lepton_y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_tiberium_value(drive: *mut DriveHandle, value: u8) {
    (*drive).set_tiberium(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_tiberium_value(drive: *const DriveHandle) -> u8 {
    (*drive).tiberium()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_drive_flag(
    drive: *mut DriveHandle,
    which: u32,
    value: u32,
) {
    (*drive).set_drive_flag(which, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_drive_flag(drive: *const DriveHandle, which: u32) -> u32 {
    (*drive).drive_flag(which)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_speed_accum(drive: *mut DriveHandle, value: u8) {
    (*drive).set_speed_accum(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_speed_accum(drive: *const DriveHandle) -> u8 {
    (*drive).speed_accum()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_track_number(drive: *mut DriveHandle, value: i8) {
    (*drive).set_track_number(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_track_number(drive: *const DriveHandle) -> i8 {
    (*drive).track_number()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_track_index(drive: *mut DriveHandle, value: i8) {
    (*drive).set_track_index(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_track_index(drive: *const DriveHandle) -> i8 {
    (*drive).track_index()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_set_is_second_shot(drive: *mut DriveHandle, value: u32) {
    (*drive).set_is_second_shot(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_get_is_second_shot(drive: *const DriveHandle) -> u32 {
    (*drive).is_second_shot()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_do_turn(drive: *mut DriveHandle, dir: u8) {
    (*drive).do_turn(dir);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_force_track(drive: *mut DriveHandle, track: i32, coord: u32) {
    (*drive).force_track(track, coord);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_tiberium_load(drive: *const DriveHandle) -> i32 {
    (*drive).tiberium_load()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_overrun_square(
    drive: *mut DriveHandle,
    cell: i16,
    threaten: i32,
) {
    (*drive).overrun_square(cell, threaten != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_exit_map(drive: *mut DriveHandle) {
    (*drive).exit_map();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_smooth_turn(
    drive: *mut DriveHandle,
    adj: u32,
    dir: *mut u8,
) -> u32 {
    (*drive).smooth_turn(adj, &mut *dir)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_while_moving(drive: *mut DriveHandle) -> i32 {
    (*drive).while_moving() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_start_of_move(drive: *mut DriveHandle) -> i32 {
    (*drive).start_of_move() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_ai(drive: *mut DriveHandle) {
    (*drive).ai();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_fixup_path(drive: *mut DriveHandle, path: *mut c_void) {
    (*drive).fixup_path(path as *mut PathType);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_lay_track(drive: *mut DriveHandle) {
    (*drive).lay_track();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_mark_track(drive: *mut DriveHandle, headto: u32, mark: u8) {
    (*drive).mark_track(headto, mark);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_ok_to_move(drive: *const DriveHandle, dir: u8) -> i32 {
    (*drive).ok_to_move(dir) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_to_unit_type(drive: *const DriveHandle) -> i8 {
    (*drive).to_unit_type()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_drive_td_map_cell_vehicle(cell: i16) -> i32 {
    let c = cnc_drive_td_map_cell(cell);
    (*c).Flag.Occupy.Vehicle as i32
}
