//! `InfantryClass` — `REDALERT/INFANTRY.CPP`, translated.
//!
//! The RA infantry unit: choreographed animation (Do_Action/Doing_AI),
//! movement/firing/fear AI, per-cell process (C4/bridge/mine handling),
//! responses, scatter, paradrop and INI persistence.
//!
//! The closure is carried by `cpp/extracted/infantry/infantrystub.h`: the
//! shipped object model de-virtualised as recorders (fixed answers on
//! both sides of the differential harness), with `infantrystub.cpp`
//! defining the map, the collections, the type tables and the
//! recorders; the same recorders are mirrored below on the Rust side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;
use std::os::raw::c_char;

#[macro_export]
macro_rules! switch {
    ($e:expr) => {{
        loop {
            $e;
            break;
        }
    }};
}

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
    use crate::fx::*;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Foreign collaborators: same recorders as `unitstub.cpp`.
// ---------------------------------------------------------------------------

impl fixed {
    pub unsafe fn construct_4(this: *mut Self, numerator: i32, denominator: i32) {
        if denominator == 0 {
            *Self::Data_Raw_mut(this) = 0;
        } else {
            *Self::Data_Raw_mut(this) =
                (((numerator as i64) * 65536) / (denominator as i64)) as u32;
        }
    }
    pub unsafe fn Data_Raw(this: *const Self) -> u32 {
        std::mem::transmute::<*const Self, *const u32>(this).read()
    }
    pub unsafe fn Data_Raw_mut(this: *mut Self) -> *mut u32 {
        std::mem::transmute::<*mut Self, *mut u32>(this)
    }
}
impl PartialEq for fixed {
    fn eq(&self, other: &Self) -> bool {
        unsafe { Self::Data_Raw(self) == Self::Data_Raw(other) }
    }
}
impl PartialOrd for fixed {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Eq for fixed {}
impl Ord for fixed {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { Self::Data_Raw(self).cmp(&Self::Data_Raw(other)) }
    }
}

macro_rules! owner_none {
    ($t:ty) => {
        impl $t {
            pub unsafe fn Owner(&self) -> HousesType {
                HousesType_HOUSE_NONE
            }
        }
    };
}
owner_none!(AbstractClass);
owner_none!(ObjectClass);
owner_none!(StageClass);
owner_none!(MissionClass);
owner_none!(CargoClass);
owner_none!(FlasherClass);
owner_none!(DoorClass);
owner_none!(RadioClass);
owner_none!(TechnoClass);
owner_none!(FootClass);
owner_none!(DriveClass);
owner_none!(UnitClass);
owner_none!(InfantryClass);
owner_none!(BuildingClass);
owner_none!(AnimClass);
owner_none!(BulletClass);
owner_none!(TeamClass);
owner_none!(OverlayClass);

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_77((*this).Coord) as u16 as u32)) as u16
    }
    pub unsafe fn Class_Of(_this: *const Self) -> *const ObjectTypeClass {
        static mut DUMMY: std::mem::MaybeUninit<ObjectTypeClass> = std::mem::MaybeUninit::zeroed();
        &raw const (*(*std::ptr::addr_of_mut!(DUMMY)).assume_init_ref()) as *const ObjectTypeClass
    }
    pub unsafe fn Health_Ratio(_this: *const Self, __return: *mut fixed) {
        std::ptr::write(__return, std::mem::zeroed());
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        (*this).get_IsSelected() != 0
    }
    pub unsafe fn Mark(_this: *const Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16) -> i32 {
        0
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).set_IsInLimbo(1);
        true
    }
    pub unsafe fn Distance_1(_this: *const Self, _other: *const AbstractClass) -> i32 {
        0
    }
    pub unsafe fn Distance_25(_this: *const Self, _other: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Distance_27(_this: *const Self, _coord: u32) -> i32 {
        0
    }
    pub unsafe fn Record_The_Kill(_this: *mut Self, _source: *mut TechnoClass) {}
    pub unsafe fn Scatter_31(_this: *mut Self, _where: u32, _force: bool) {}
}

impl ObjectClass {
    pub unsafe fn Can_Capture(_this: *const Self) -> bool {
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
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Mission_Name(_mission: MissionType) -> *const c_char {
        c"".as_ptr()
    }
    pub unsafe fn Mission_From_Name(_name: *const c_char) -> MissionType {
        MissionType_MISSION_NONE
    }
}

impl RadioClass {
    pub unsafe fn Transmit_Message_15(
        _this: *mut Self,
        _message: RadioMessageType,
        _param: *mut i32,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_ROGER
    }
    pub unsafe fn Transmit_Message_16(
        _this: *mut Self,
        _message: RadioMessageType,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_ROGER
    }
    pub unsafe fn Transmit_Message_17(
        _this: *mut Self,
        _message: RadioMessageType,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_ROGER
    }
}

impl RadioClass {
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        ObjectClass::Limbo(this as *mut ObjectClass)
    }
}

impl TechnoClass {
    pub unsafe fn As_Techno_2(_target: u16, _check_active: bool) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn As_Building(_target: u16, _check_active: bool) -> *mut BuildingClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Assign_Target(_this: *mut Self, _target: u16) {}
    pub unsafe fn Base_Is_Attacked(_this: *mut Self, _source: *const TechnoClass) -> bool {
        false
    }
    pub unsafe fn Can_Fire(_this: *const Self, _target: u16, _which: i32) -> FireErrorType {
        FireErrorType_FIRE_ILLEGAL
    }
    pub unsafe fn Can_Player_Fire(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Crew_Type(_this: *const Self) -> InfantryType {
        0
    }
    pub unsafe fn Do_Shimmer(_this: *mut Self) {}
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn Draw_It(_this: *const Self, _x: i32, _y: i32, _window: WindowNumberType) {}
    pub unsafe fn Find_Docking_Bay(
        _this: *const Self,
        _b: StructType,
        _friendly: bool,
    ) -> *mut BuildingClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Fire_At(_this: *mut Self, _target: u16, _which: i32) -> *mut BulletClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Fire_Direction(_this: *const Self) -> DirType {
        0
    }
    pub unsafe fn Is_Cloaked_76(
        _this: *const Self,
        _other: *const TechnoClass,
        _flag: bool,
    ) -> bool {
        false
    }
    pub unsafe fn Is_Owned_By_Player(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Weapon_Equipped(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Look(_this: *mut Self, _incremental: bool) {}
    pub unsafe fn Nearby_Location(
        this: *const Self,
        _techno: *const TechnoClass,
        _flag: i32,
    ) -> i16 {
        (*this).Coord as i16
    }
    pub unsafe fn Player_Assign_Mission(
        _this: *mut Self,
        _mission: MissionType,
        _target: u16,
        _destination: u16,
    ) -> bool {
        false
    }
    pub unsafe fn Rearm_Delay(_this: *const Self, _second: bool, _which: i32) -> i32 {
        0
    }
    pub unsafe fn Record_The_Kill(_this: *mut Self, _source: *mut TechnoClass) {}
    pub unsafe fn Revealed(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Select(_this: *mut Self, _allow_mixed: bool) -> bool {
        false
    }
    pub unsafe fn Techno_Draw_Object(
        _this: *const Self,
        _shapefile: *const std::ffi::c_void,
        _shapenum: i32,
        _x: i32,
        _y: i32,
        _window: WindowNumberType,
        _rotation: DirType,
        _scale: i32,
    ) {
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        (*this).StoredType as *const TechnoTypeClass
    }
    pub unsafe fn Unselect(_this: *mut Self) {}
    pub unsafe fn Visual_Character(_this: *const Self, _raw: bool) -> VisualType {
        0
    }
    pub unsafe fn What_Action_22(_this: *const Self, _cell: i16) -> ActionType {
        0
    }
    pub unsafe fn What_Action_23(_this: *const Self, _object: *const ObjectClass) -> ActionType {
        0
    }
    pub unsafe fn What_Weapon_Should_I_Use(_this: *const Self, _target: u16) -> i32 {
        0
    }
}

impl TechnoClass {
    pub unsafe fn Combat_Damage(_this: *const Self, _which: i32) -> i32 {
        0
    }
    pub unsafe fn Fire_Coord(_this: *const Self, _which: i32) -> u32 {
        0
    }
    pub unsafe fn Get_Image_Data(_this: *const Self) -> *const std::ffi::c_void {
        std::ptr::null()
    }
    pub unsafe fn Is_Ready_To_Random_Animate(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Renovate(_this: *mut Self) {}
    pub unsafe fn Captured(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Clicked_As_Target(_this: *mut Self, _house: HousesType, _count: i32) {}
    pub unsafe fn Take_Damage(
        _this: *mut Self,
        _damage: *mut i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut TechnoClass,
        _forced: bool,
    ) -> ResultType {
        0
    }
}

impl FootClass {
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Receive_Message(
        this: *mut Self,
        _from: *mut RadioClass,
        message: RadioMessageType,
        _param: *mut i32,
    ) -> RadioMessageType {
        (*this).LastMessage = message;
        RadioMessageType_RADIO_ROGER
    }
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        (*this).Coord = coord;
        (*this).set_IsInLimbo(0);
        true
    }
    pub unsafe fn Assign_Destination(_this: *mut Self, _destination: u16) {}
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_NO
    }
    pub unsafe fn Stun(_this: *mut Self) {}
    pub unsafe fn Take_Damage(
        _this: *mut Self,
        _damage: *mut i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut TechnoClass,
        _forced: bool,
    ) -> ResultType {
        0
    }
    pub unsafe fn Death_Announcement(_this: *mut Self, _source: *const TechnoClass) {}
    pub unsafe fn Approach_Target(_this: *mut Self) -> u16 {
        0
    }
    pub unsafe fn Greatest_Threat(_this: *const Self, _threat: ThreatType) -> u16 {
        0
    }
    pub unsafe fn Handle_Navigation_List(_this: *mut Self) {}
    pub unsafe fn Is_Allowed_To_Leave_Map(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Start_Driver(_this: *mut Self, _coord: *mut u32) -> bool {
        false
    }
    pub unsafe fn Active_Click_With_18(_this: *mut Self, _action: ActionType, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Active_Click_With_19(
        _this: *mut Self,
        _action: ActionType,
        _object: *mut ObjectClass,
    ) -> bool {
        false
    }
    pub unsafe fn Mission_Enter(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Guard(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Guard_Area(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Hunt(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Move(_this: *mut Self) -> i32 {
        0
    }
}

impl FootClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn Basic_Path(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Detach(_this: *mut Self, _target: u16, _all: bool) {}
    pub unsafe fn Mission_Attack(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Override_Mission(
        _this: *mut Self,
        _mission: MissionType,
        _tarcom: u16,
        _navcom: u16,
    ) {
    }
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _why: PCPType) {}
    pub unsafe fn Set_Speed(_this: *mut Self, _speed: i32) {}
    pub unsafe fn Stop_Driver(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Paradrop(_this: *mut Self, _coord: u32) -> bool {
        false
    }
    pub unsafe fn Active_Click_With_20(_this: *mut Self, _action: ActionType, _cell: i16) {}
}

impl DriveClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn Assign_Destination(_this: *mut Self, _destination: u16) {}
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Do_Turn(_this: *mut Self, _dir: DirType) {}
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).set_IsInLimbo(1);
        true
    }
    pub unsafe fn Mark_Track(_this: *mut Self, _coord: u32, _mark: MarkType) {}
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _center: PCPType) {}
    pub unsafe fn Scatter(_this: *mut Self, _threat: u32, _forced: bool, _nokidding: bool) {}
}

impl CargoClass {
    pub unsafe fn Attach(this: *mut Self, object: *mut FootClass) {
        (*this).CargoHold = object;
        (*this).Quantity = if object.is_null() { 0 } else { 1 };
    }
    pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass {
        let obj = (*this).CargoHold;
        (*this).CargoHold = std::ptr::null_mut();
        (*this).Quantity = 0;
        obj
    }
}

impl DoorClass {
    pub unsafe fn Open_Door(this: *mut Self, _rate: i32, _stages: i32) -> bool {
        (*this).State = anon_62_IS_OPEN;
        true
    }
    pub unsafe fn Close_Door(this: *mut Self, _rate: i32, _stages: i32) -> bool {
        (*this).State = anon_62_IS_CLOSED;
        true
    }
    pub unsafe fn Door_Stage(_this: *const Self) -> i32 {
        0
    }
}

impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, _type: AnimType, coord: u32) {
        (*this).Object = std::ptr::null_mut();
        (*this).SortTarget = 0;
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).Loops = 0;
        (*this).VisibleFlags = 0;
        (*this).Class = std::ptr::null();
        (*this).Delay = 0;
        (*this).Accum = 0;
        (*this).VirtualAnim = std::ptr::null_mut();
        (*this).KillTime = 0;
        (*this).Coord = coord;
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn Attach_To(_this: *mut Self, _techno: *mut TechnoClass) {}
    pub unsafe fn Set_Owner(this: *mut Self, house: HousesType) {
        (*this).OwnerHouse = house;
    }
}

impl BuildingClass {
    pub unsafe fn construct_1(this: *mut Self, _type: StructType, _house: HousesType) {
        (*this).Class = std::ptr::null();
        (*this).Factory = std::ptr::null_mut();
        (*this).ActLike = HousesType_HOUSE_NONE;
        (*this).BState = 0;
        (*this).QueueBState = 0;
        (*this).WhoLastHurtMe = HousesType_HOUSE_NONE;
        (*this).WhomToRepay = 0;
        (*this).LastStrength = 0;
        (*this).RTTI = RTTIType_RTTI_BUILDING;
    }
    pub unsafe fn Unlimbo(_this: *mut Self, _coord: u32) -> bool {
        false
    }
    pub unsafe fn operator_eq(this: *const Self, type_: StructType) -> bool {
        !(*this).Class.is_null() && (*(*this).Class).Type == type_
    }
    pub unsafe fn operator_ne(this: *const Self, type_: StructType) -> bool {
        !Self::operator_eq(this, type_)
    }
    pub unsafe fn to_StructType(this: *const Self) -> StructType {
        if (*this).Class.is_null() {
            StructType_STRUCT_NONE
        } else {
            (*(*this).Class).Type
        }
    }
}

impl HouseClass {
    pub unsafe fn As_Pointer(_house: HousesType) -> *mut HouseClass {
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_132)
    }
    pub unsafe fn Check_Pertinent_Structures(_this: *mut Self) {}
    pub unsafe fn Flag_Attach_2(_this: *mut Self, _cell: i16, _set_home: bool) -> bool {
        false
    }
    pub unsafe fn Flag_Attach_3(
        _this: *mut Self,
        _object: *mut UnitClass,
        _set_home: bool,
    ) -> bool {
        false
    }
    pub unsafe fn Flag_Remove(_this: *mut Self, _target: u16, _set_home: bool) -> bool {
        false
    }
    pub unsafe fn Flag_To_Die(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Get_Quantity(_this: *const Self, _btype: StructType) -> i32 {
        0
    }
    pub unsafe fn Harvested(_this: *mut Self, _tiberium: u32) {}
    pub unsafe fn Is_Ally_10(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_11(_this: *const Self, _techno: *const TechnoClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_12(_this: *const Self, _object: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_13(_this: *const Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Remap_Table_19(
        _this: *const Self,
        _blushing: bool,
        _remap: RemapType,
    ) -> *const std::ffi::c_void {
        std::ptr::null()
    }
    pub unsafe fn Tracking_Add(_this: *mut Self, _techno: *mut TechnoClass) {}
    pub unsafe fn Which_Zone(_this: *const Self, _techno: *const TechnoClass) -> ZoneType {
        ZoneType_ZONE_NONE
    }
}

impl HouseClass {
    pub unsafe fn Available_Money(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Spend_Money(_this: *mut Self, _money: u32) {}
    pub unsafe fn Refund_Money(_this: *mut Self, _money: u32) {}
}

impl HouseTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> HousesType {
        HousesType_HOUSE_NONE
    }
}

impl UnitTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> UnitType {
        -1
    }
    pub unsafe fn Max_Pips(&self) -> i32 {
        0
    }
    pub unsafe fn Turret_Adjust(_this: *const Self, _dir: DirType, _x: *mut i32, _y: *mut i32) {}
}

impl TriggerTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> *mut TriggerTypeClass {
        std::ptr::null_mut()
    }
}

impl BuildingTypeClass {
    pub unsafe fn Flush_For_Placement(
        _this: *const Self,
        _cell: i16,
        _house: *mut HouseClass,
    ) -> bool {
        false
    }
}

impl TechnoTypeClass {
    pub unsafe fn Legal_Placement(_this: *const Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Is_Two_Shooter(_this: *const Self) -> bool {
        false
    }
}

impl WeaponTypeClass {
    pub unsafe fn Allowed_Threats(_this: *const Self) -> ThreatType {
        ThreatType_THREAT_NORMAL
    }
}

impl SmudgeTypeClass {
    pub unsafe fn As_Reference(_type: SmudgeType) -> *const SmudgeTypeClass {
        static mut DUMMY: std::mem::MaybeUninit<SmudgeTypeClass> = std::mem::MaybeUninit::zeroed();
        &raw const (*(*std::ptr::addr_of_mut!(DUMMY)).assume_init_ref()) as *const SmudgeTypeClass
    }
}

impl MFCD {
    pub unsafe fn Retrieve(_name: *const c_char) -> *const std::ffi::c_void {
        std::ptr::null()
    }
}

impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _rate: i32) -> i32 {
        0
    }
}

impl MonoClass {
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Print(_this: *mut Self, _fmt: *const c_char, _args: Box<[libcshim::CrtArg]>) {}
    pub unsafe fn Printf(_this: *mut Self, _fmt: *const c_char, _args: Box<[libcshim::CrtArg]>) {}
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

impl GameOptionsClass {
    pub unsafe fn Normalize_Delay(_this: *mut Self, delay: i32) -> i32 {
        delay
    }
}

impl CellClass {
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (*this).OccupierPtr as *mut BuildingClass
    }
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
    pub unsafe fn Cell_Unit(_this: *const Self) -> *mut UnitClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
    pub unsafe fn Incoming(_this: *mut Self, _threat: u32, _forced: bool, _nokidding: bool) {}
    pub unsafe fn Is_Mapped(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Reduce_Tiberium(_this: *mut Self, _levels: i32) -> i32 {
        0
    }
    pub unsafe fn Reduce_Wall(_this: *mut Self, _damage: i32) -> i32 {
        0
    }
}

impl CellClass {
    pub unsafe fn Spot_Index(coord: u32) -> i32 {
        let rel = coord & 0x00FF00FF;
        if 0 < 60 {
            return 0;
        }
        let mut index = 0;
        if ((rel >> 16) & 0xFFFF) > 0x80 {
            index |= 0x01;
        }
        if (rel & 0xFFFF) > 0x80 {
            index |= 0x02;
        }
        index + 1
    }
    pub unsafe fn Closest_Free_Spot(_this: *const Self, coord: u32, _any: bool) -> u32 {
        coord
    }
    pub unsafe fn Cell_Object(_this: *const Self, _x: i32, _y: i32) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Is_Bridge_Here(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Clear_To_Move_17(
        _this: *const Self,
        _speed: SpeedType,
        _zone_check: bool,
        _vehicle_check: bool,
    ) -> bool {
        false
    }
}

impl MapClass {
    pub unsafe fn Constrained_Look(
        _this: *mut Self,
        _coord: u32,
        _distance: u16,
        _house: *mut HouseClass,
    ) {
    }
    pub unsafe fn In_Radar_21(_this: *const Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Jam_Cell(_this: *mut Self, _cell: i16, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Map_Cell(_this: *mut Self, _cell: i16, _house: *mut HouseClass) {}
    pub unsafe fn Nearby_Location_38(_this: *mut Self, coord: u32, _force: bool) -> u32 {
        coord
    }
    pub unsafe fn Sight_From(
        _this: *mut Self,
        _cell: i16,
        _range: i32,
        _house: *mut HouseClass,
        _friendly: bool,
    ) {
    }
    pub unsafe fn UnJam_Cell(_this: *mut Self, _cell: i16, _house: *mut HouseClass) -> bool {
        false
    }
}

impl MapClass {
    pub unsafe fn Add_26(_this: *mut Self, _type: RTTIType, _id: i32) {}
}

impl CCINIClass {
    pub unsafe fn Entry_Count(_this: *mut Self, _section: *const c_char) -> i32 {
        0
    }
    pub unsafe fn Get_Entry(
        _this: *mut Self,
        _section: *const c_char,
        _index: i32,
    ) -> *const c_char {
        c"".as_ptr()
    }
    pub unsafe fn Get_String_16(
        _this: *mut Self,
        _section: *const c_char,
        _key: *const c_char,
        def: *const c_char,
        buffer: *mut c_char,
        size: i32,
    ) -> *const c_char {
        if !buffer.is_null() && size > 0 {
            let src = if def.is_null() { c"".as_ptr() } else { def };
            let mut i = 0usize;
            while i + 1 < size as usize && *src.offset(i as isize) != 0 {
                *buffer.offset(i as isize) = *src.offset(i as isize);
                i += 1;
            }
            *buffer.offset(i as isize) = 0;
        }
        buffer
    }
    pub unsafe fn Put_String(
        _this: *mut Self,
        _section: *const c_char,
        _key: *const c_char,
        _value: *const c_char,
    ) {
    }
    pub unsafe fn Clear(_this: *mut Self, _section: *const c_char) {}
}

// Free functions (mirroring `unitstub.cpp`).

impl SuperClass {
    pub unsafe fn Enable(this: *mut Self, _onetime: bool, _player: bool, _quiet: bool) -> bool {
        (*this).set_IsPresent(1);
        true
    }
}
impl TriggerClass {
    pub unsafe fn Spring_3(
        _this: *mut Self,
        _event: TEventType,
        _object: *mut ObjectClass,
    ) -> bool {
        false
    }
}
impl WarheadTypeClass {
    pub unsafe fn As_Pointer(_warhead: WarheadType) -> *const Self {
        static mut DUMMY: std::mem::MaybeUninit<WarheadTypeClass> = std::mem::MaybeUninit::zeroed();
        &raw const (*(*std::ptr::addr_of_mut!(DUMMY)).assume_init_ref()) as *const Self
    }
}
impl WeaponTypeClass {
    pub unsafe fn Is_Wall_Destroyer(_this: *const Self) -> bool {
        false
    }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(_this: *const Self, _placement: bool) -> *const i16 {
        static EMPTY_LIST: [i16; 1] = [-1];
        EMPTY_LIST.as_ptr()
    }
}
impl InfantryTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> InfantryType {
        -1
    }
    pub unsafe fn Full_Name(_this: *const Self) -> i32 {
        0
    }
}
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, type_: UnitType) -> bool {
        let ptr = (*this).Class.Ptr;
        !ptr.is_null() && unsafe { (*ptr).Type } == type_
    }
}

pub unsafe fn Target_Legal_185(_target: u16) -> bool {
    false
}
pub unsafe fn As_Target_198(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Target_186(coord: u32) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_77(coord) as u16 as u32)) as u16
}
pub unsafe fn As_Techno_107(_target: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn Coord_Cell_105(cell: i16) -> u32 {
    let x = ((cell as u16) & 0x3F) as u32;
    let y = (((cell as u16) >> 6) & 0x3F) as u32;
    ((x & 0xFFFF) << 16) | (y & 0xFFFF)
}
pub unsafe fn Sound_Effect_199(_sound: i32, _coord: u32) {}
pub unsafe fn Facing_Dir_188(facing: i32) -> DirType {
    facing as DirType
}
pub unsafe fn Dir_Facing_189(dir: DirType) -> i32 {
    dir as i32
}
pub unsafe fn Shake_The_Screen_196(_amount: i32, _house: u32) {}
pub unsafe fn Percent_Chance_187(_percent: i32) -> bool {
    false
}
pub unsafe fn Speak_204(_vox: VoxType) {}
pub unsafe fn Text_String_205(_string: i32) -> *const c_char {
    c"".as_ptr()
}
pub unsafe fn Wide_Area_Damage_195(
    _coord: u32,
    _radius: i32,
    _damage: i32,
    _source: *mut TechnoClass,
    _warhead: WarheadType,
) {
}
pub unsafe fn Combat_Anim_206(_damage: i32, _warhead: WarheadType, _land: LandType) -> AnimType {
    AnimType_ANIM_NONE
}
pub unsafe fn Get_Image_Data_191() -> *mut std::ffi::c_void {
    std::ptr::null_mut()
}
pub unsafe fn Get_Build_Frame_Height_193(_shapefile: *const std::ffi::c_void) -> i32 {
    0
}
pub unsafe fn CC_Draw_Shape_194(
    _object: *const ObjectClass,
    _name: *const c_char,
    _shapefile: *const std::ffi::c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: i32,
    _remap: *const std::ffi::c_void,
    _shadow: *const std::ffi::c_void,
    _rotation: DirType,
    _scale: i32,
    _house: HousesType,
) {
}
pub unsafe fn Logic_Switch_Player_Context_200(_object: *mut ObjectClass) {}
pub unsafe fn Logic_Switch_Player_Context_203(_house: *mut HouseClass) {}
pub unsafe fn Unselect_All_201() {}
pub unsafe fn On_Special_Weapon_Targetting_202(_house: *mut HouseClass, _mode: bool) {}
pub unsafe fn Coord_Spillage_List_190(_coord: u32, _radius: i32) -> *const i16 {
    static EMPTY_LIST: [i16; 1] = [-1];
    EMPTY_LIST.as_ptr()
}
pub unsafe fn Find_Or_Make_216(_type: *mut TriggerTypeClass) -> *mut TriggerClass {
    std::ptr::null_mut()
}
pub unsafe fn Is_Legacy_Render_Enabled_218() -> bool {
    false
}
pub unsafe fn rand_212() -> i32 {
    0
}

static mut STRTOK_STATE_214: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_214(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    use cnc_support::libcshim::cnc_strchr;
    let mut current = if string.is_null() {
        STRTOK_STATE_214
    } else {
        string
    };
    if current.is_null() {
        return std::ptr::null_mut();
    }
    while *current != 0 && cnc_strchr(delimiters, *current as i32) != std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current == 0 {
        STRTOK_STATE_214 = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let start = current;
    while *current != 0 && cnc_strchr(delimiters, *current as i32) == std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current != 0 {
        *current = 0;
        STRTOK_STATE_214 = current.offset(1);
    } else {
        STRTOK_STATE_214 = std::ptr::null_mut();
    }
    start
}

pub unsafe fn Facing_Dir_244(facing: i32) -> DirType {
    facing as DirType
}
pub unsafe fn As_Cell_239(_target: u16) -> i16 {
    0
}
pub unsafe fn As_Coord_257(_target: u16) -> u32 {
    0
}
pub unsafe fn As_Object_240(_target: u16) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Target_248(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Techno_117(_target: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn Combat_Anim_250(_damage: i32, _warhead: WarheadType, _land: LandType) -> AnimType {
    AnimType_ANIM_NONE
}
pub unsafe fn Coord_Cell_115(cell: i16) -> u32 {
    let x = ((cell as u16) & 0x3F) as u32;
    let y = (((cell as u16) >> 6) & 0x3F) as u32;
    ((x & 0xFFFF) << 16) | (y & 0xFFFF)
}
pub unsafe fn Coord_Spillage_List_203(_coord: u32, _radius: i32) -> *const i16 {
    static EMPTY_LIST: [i16; 1] = [-1];
    EMPTY_LIST.as_ptr()
}
pub unsafe fn Coord_Spillage_List_205(
    _coord: u32,
    _rect: *const Rect,
    _nocenter: bool,
) -> *const i16 {
    static EMPTY_LIST: [i16; 1] = [-1];
    EMPTY_LIST.as_ptr()
}
pub unsafe fn Desired_Facing8_113(_x1: i32, _y1: i32, _x2: i32, _y2: i32) -> DirType {
    0
}
pub unsafe fn Dir_Facing_252(dir: DirType) -> FacingType {
    ((((dir as i32 + 0x10) as u8) >> 5) as u8) as FacingType
}
pub unsafe fn Distance_251(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Explosion_Damage_249(
    _coord: u32,
    _strength: i32,
    _source: *mut TechnoClass,
    _warhead: WarheadType,
) {
}
pub unsafe fn Find_Or_Make_255(_type: *mut TriggerTypeClass) -> *mut TriggerClass {
    std::ptr::null_mut()
}
pub unsafe fn Is_Target_Cell_241(_target: u16) -> bool {
    false
}
pub unsafe fn Is_Target_Unit_245(_target: u16) -> bool {
    false
}
pub unsafe fn Percent_Chance_242(_percent: i32) -> bool {
    false
}
pub unsafe fn Sidebar_Glyphx_Add_247(_type: RTTIType, _id: i32, _house: *mut HouseClass) {}
pub unsafe fn Speak_246(_vox: VoxType) {}
pub unsafe fn Target_Legal_202(_target: u16) -> bool {
    false
}
pub unsafe fn Text_String_243(_string: i32) -> *const c_char {
    c"".as_ptr()
}

static mut STRTOK_STATE_253: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_253(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    use cnc_support::libcshim::cnc_strchr;
    let mut current = if string.is_null() {
        STRTOK_STATE_253
    } else {
        string
    };
    if current.is_null() {
        return std::ptr::null_mut();
    }
    while *current != 0 && cnc_strchr(delimiters, *current as i32) != std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current == 0 {
        STRTOK_STATE_253 = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let start = current;
    while *current != 0 && cnc_strchr(delimiters, *current as i32) == std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current != 0 {
        *current = 0;
        STRTOK_STATE_253 = current.offset(1);
    } else {
        STRTOK_STATE_253 = std::ptr::null_mut();
    }
    start
}

pub mod fx {
    pub use super::{
        rand_212, strtok_214, strtok_253, As_Cell_239, As_Coord_257, As_Object_240, As_Target_186,
        As_Target_198, As_Target_248, As_Techno_107, As_Techno_117, CC_Draw_Shape_194,
        Combat_Anim_206, Combat_Anim_250, Coord_Cell_105, Coord_Cell_115, Coord_Spillage_List_190,
        Coord_Spillage_List_203, Coord_Spillage_List_205, Desired_Facing8_113, Dir_Facing_189,
        Dir_Facing_252, Distance_251, Explosion_Damage_249, Facing_Dir_188, Facing_Dir_244,
        Find_Or_Make_216, Find_Or_Make_255, Get_Build_Frame_Height_193, Get_Image_Data_191,
        Is_Legacy_Render_Enabled_218, Is_Target_Cell_241, Is_Target_Unit_245,
        Logic_Switch_Player_Context_200, Logic_Switch_Player_Context_203,
        On_Special_Weapon_Targetting_202, Percent_Chance_187, Percent_Chance_242,
        Shake_The_Screen_196, Sidebar_Glyphx_Add_247, Sound_Effect_199, Speak_204, Speak_246,
        Target_Legal_185, Target_Legal_202, Text_String_205, Text_String_243, Unselect_All_201,
        Wide_Area_Damage_195,
    };
}

// ---------------------------------------------------------------------------
// The typed wrapper and C ABI the differential harness drives. The C++ side
// is `cpp/harness/infantry_diff.cpp` over `infantry.cpp` + `infantrystub.cpp`;
// every entry below calls the same shipped body on both sides.
// ---------------------------------------------------------------------------

/// An infantry with the shipped constructor applied (`INFANTRY.CPP`); the
/// `House` pointer the base constructor sets is preset to a stub house
/// entry, as the shipped `TechnoClass` constructor does.
pub struct Infantry {
    pub raw: InfantryClass,
}

impl Infantry {
    pub unsafe fn new(type_: InfantryType, house: HousesType) -> Infantry {
        let mut infantry: Infantry = Infantry {
            raw: std::mem::zeroed(),
        };
        static mut STUB_HOUSES: std::cell::LazyCell<[HouseClass; 20]> =
            std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
        if house >= 0 && house < 20 {
            let houses = std::cell::LazyCell::force_mut(&mut *&raw mut STUB_HOUSES);
            infantry.raw.House.Ptr = &mut houses[house as usize];
        }
        InfantryClass::construct_3(&mut infantry.raw, type_, house);
        infantry.raw.ID = -1;
        infantry.raw.set_IsActive(1);
        infantry
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_new(type_: i32, house: i32) -> *mut Infantry {
    Box::into_raw(Box::new(Infantry::new(
        type_ as InfantryType,
        house as HousesType,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_destroy(infantry: *mut Infantry) {
    drop(Box::from_raw(infantry));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_to_type(infantry: *const Infantry) -> i32 {
    InfantryClass::to_InfantryType(&raw const (*infantry).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_what_am_i(infantry: *const Infantry) -> i32 {
    AbstractClass::What_Am_I(&raw const (*infantry).raw as *const AbstractClass) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_as_target(infantry: *const Infantry) -> i32 {
    ObjectClass::As_Target(&raw const (*infantry).raw as *const ObjectClass) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_infantry_add(infantry: *mut Infantry) {
    let _ = infantry;
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142);
    DynamicVectorClass_InfantryClass_ptr_::Allocate(vec);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_infantry_clear() {
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142);
    DynamicVectorClass_InfantryClass_ptr_::Free_All(vec);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_infantry_count() -> i32 {
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_142);
    DynamicVectorClass_InfantryClass_ptr_::Count(&raw const *vec)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_coord(infantry: *mut Infantry, value: u32) {
    (*infantry).raw.Coord = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_coord(infantry: *const Infantry) -> u32 {
    (*infantry).raw.Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_is_active(infantry: *mut Infantry, value: u32) {
    (*infantry).raw.set_IsActive(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_is_in_limbo(infantry: *const Infantry) -> u32 {
    (*infantry).raw.get_IsInLimbo()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_shape_number(infantry: *const Infantry, window: i32) -> i32 {
    InfantryClass::Shape_Number(&raw const (*infantry).raw, window as WindowNumberType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_full_name(infantry: *const Infantry) -> i32 {
    (*infantry).raw.Full_Name()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_mission_attack(infantry: *mut Infantry) -> i32 {
    (*infantry).raw.Mission_Attack()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_limbo(infantry: *mut Infantry) -> bool {
    (*infantry).raw.Limbo()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_can_fire(
    infantry: *const Infantry,
    target: u16,
    which: i32,
) -> i32 {
    (*infantry).raw.Can_Fire(target, which) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_fire_coord(infantry: *const Infantry, which: i32) -> u32 {
    (*infantry).raw.Fire_Coord(which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_do_action(
    infantry: *mut Infantry,
    todo: i32,
    force: bool,
) -> bool {
    (*infantry).raw.Do_Action(todo as DoType, force)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_is_ready_to_random_animate(
    infantry: *const Infantry,
) -> bool {
    (*infantry).raw.Is_Ready_To_Random_Animate()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_ammo(infantry: *const Infantry) -> i32 {
    (*infantry).raw.Ammo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_strength(infantry: *const Infantry) -> i32 {
    (*infantry).raw.Strength as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_is_cloakable(infantry: *const Infantry) -> u32 {
    (*infantry).raw.get_IsCloakable()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_is_second_shot(infantry: *const Infantry) -> u32 {
    (*infantry).raw.get_IsSecondShot()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_doing(infantry: *const Infantry) -> i32 {
    (*infantry).raw.Doing as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_fear(infantry: *const Infantry) -> i32 {
    (*infantry).raw.Fear as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_fear(infantry: *mut Infantry, value: i32) {
    (*infantry).raw.Fear = value as FearType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_get_is_prone(infantry: *const Infantry) -> u32 {
    (*infantry).raw.get_IsProne()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_is_technician(infantry: *mut Infantry, value: u32) {
    (*infantry).raw.set_IsTechnician(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_read_ini() {
    let mut ini: Box<CCINIClass> = Box::new(std::mem::zeroed());
    InfantryClass::Read_INI(&mut *ini);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_infantrytype_type(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186);
    (*TFixedIHeapClass_InfantryTypeClass_::Ptr_10(types, index)).Type = value as InfantryType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_infantrytype_maxammo(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186);
    (*TFixedIHeapClass_InfantryTypeClass_::Ptr_10(types, index)).MaxAmmo = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_infantrytype_max_strength(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186);
    (*TFixedIHeapClass_InfantryTypeClass_::Ptr_10(types, index)).MaxStrength = value as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_infantrytype_is_cloakable(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186);
    (*TFixedIHeapClass_InfantryTypeClass_::Ptr_10(types, index)).set_IsCloakable(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_infantrytype_is_two_shooter(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186);
    (*TFixedIHeapClass_InfantryTypeClass_::Ptr_10(types, index)).set_IsTwoShooter(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_do_controls_count(index: i32, todo: i32, count: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_186);
    (*TFixedIHeapClass_InfantryTypeClass_::Ptr_10(types, index)).DoControls[todo as usize].Count =
        count as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_set_map_bounds(x: i32, y: i32, w: i32, h: i32) {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_130);
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}
