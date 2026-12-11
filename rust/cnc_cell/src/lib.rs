//! `CellClass` -- `REDALERT/CELL.CPP`, translated.
//!
//! The RA map grid cell: occupier/overlapper lists, tiberium/wall
//! reduction, concrete/wall imagery, crate goodies, house-flag
//! placement, movement-zone checks, tiberium growth/spread and
//! per-player mapped/visible/jamming masks.
//!
//! The closure is carried by `cpp/extracted/cell/cellstub.h`: the
//! shipped object model de-virtualised as recorders (fixed answers on
//! both sides of the differential harness), with `cellstub.cpp`
//! defining the map, the collections, the type tables and the
//! recorders; the same recorders are mirrored below on the Rust side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::goto;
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
        (*this).IsSelected != 0
    }
    pub unsafe fn Mark(_this: *const Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16) -> i32 {
        0
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).IsInLimbo = 1;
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
    pub unsafe fn Sort_Y(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Revealed(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Draw_It(_this: *mut Self, _x: i32, _y: i32, _window: WindowNumberType) {}
    pub unsafe fn Do_Shimmer(_this: *mut Self) {}
    pub unsafe fn Scatter_33(_this: *mut Self, _threat: u32, _forced: bool, _nokidding: bool) {}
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
        _param: *mut i64,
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
        _param: *mut i64,
    ) -> RadioMessageType {
        (*this).LastMessage = message;
        RadioMessageType_RADIO_ROGER
    }
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        (*this).Coord = coord;
        (*this).IsInLimbo = 0;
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
        (*this).IsInLimbo = 1;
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
        (*this).State = anon_71_IS_OPEN;
        true
    }
    pub unsafe fn Close_Door(this: *mut Self, _rate: i32, _stages: i32) -> bool {
        (*this).State = anon_71_IS_CLOSED;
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
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_158)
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
    pub unsafe fn Available_Money(_this: *const Self) -> i64 {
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
    pub unsafe fn Create_One_Of(_this: *const Self, _house: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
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
    pub unsafe fn Draw_It(_this: *const Self, _x: i32, _y: i32, _frame: i32) {}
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

impl RadarClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
}

impl MapClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
    pub unsafe fn Add_27(_this: *mut Self, _type: RTTIType, _id: i32) {}
    pub unsafe fn Zone_Reset(_this: *mut Self, _flags: i32) {}
    pub unsafe fn Radar_Pixel(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Ensure_Cells(this: *mut Self) -> *mut CellClass {
        if (*this).Cells.is_null() {
            let cells: &mut [CellClass; 4096] = Box::leak(Box::new(std::array::from_fn(|_| {
                std::mem::zeroed::<CellClass>()
            })));
            for cell in cells.iter_mut() {
                CellClass::construct_1(cell, std::ptr::null());
                // Stub truth (`cellstub.cpp:618`): `new CellClass[4096]`
                // runs the default ctor while `Cells` is still null, so
                // `Map.ID(this)` yields -1 for every fresh map cell.
                cell.ID = -1;
            }
            (*this).Cells = cells.as_mut_ptr();
        }
        (*this).Cells
    }
    pub unsafe fn operator_index_7(this: *mut Self, cell: i16) -> *mut CellClass {
        Self::Ensure_Cells(this).add(cell as u16 as usize)
    }
    pub unsafe fn Shroud_The_Map(_this: *mut Self, _house: *mut HouseClass) {}
    pub unsafe fn In_View(_this: *mut Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn In_Radar_22(_this: *const Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Flag_Cell(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Is_Cell_Flagged(_this: *mut Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Coord_To_Pixel(
        _this: *const Self,
        _coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        *x = 0;
        *y = 0;
        false
    }
    pub unsafe fn Cell_Region(_this: *mut Self, _cell: i16) -> i32 {
        0
    }
    pub unsafe fn Remove_Crate(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Place_Random_Crate(_this: *mut Self) {}
    pub unsafe fn Nearby_Location_42(_this: *mut Self, cell: i16, _speed: SpeedType) -> i16 {
        cell
    }
}

impl GraphicBufferClass {
    pub unsafe fn Fill_Rect(_this: *mut Self, _x1: i32, _y1: i32, _x2: i32, _y2: i32, _color: i32) {
    }
    pub unsafe fn Draw_Stamp(
        _this: *mut Self,
        _shapefile: *const std::ffi::c_void,
        _shapenum: i32,
        _x: i32,
        _y: i32,
        _fadingdata: *const std::ffi::c_void,
        _window: WindowNumberType,
    ) {
    }
    pub unsafe fn Remap(
        _this: *mut Self,
        _x1: i32,
        _y1: i32,
        _x2: i32,
        _y2: i32,
        _remap: *const std::ffi::c_void,
    ) {
    }
}

/// `cellstub.h:4418`'s `TemplateTypes[TEMPLATE_COUNT]` array. The
/// generated translation has no such global (its `As_Reference` was a
/// zeroed dummy), so the recorder lives here, mirroring the stub.
pub static mut TemplateTypes_216: std::cell::LazyCell<[TemplateTypeClass; 401]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });

impl TemplateTypeClass {
    pub unsafe fn As_Reference(type_: TemplateType) -> *const TemplateTypeClass {
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_216);
        match types.get(type_ as usize) {
            Some(entry) => entry as *const TemplateTypeClass,
            None => {
                static mut DUMMY: std::mem::MaybeUninit<TemplateTypeClass> =
                    std::mem::MaybeUninit::zeroed();
                &raw const (*(*std::ptr::addr_of_mut!(DUMMY)).assume_init_ref())
                    as *const TemplateTypeClass
            }
        }
    }
    pub unsafe fn Land_Type(this: *const Self, _icon: i32) -> LandType {
        (*this).Land
    }
}

impl HouseClass {
    pub unsafe fn QuantityU(_this: *const Self, _index: i32) -> i32 {
        0
    }
    pub unsafe fn QuantityI(_this: *const Self, _index: i32) -> i32 {
        0
    }
    pub unsafe fn QuantityA(_this: *const Self, _index: i32) -> i32 {
        0
    }
    pub unsafe fn QuantityV(_this: *const Self, _index: i32) -> i32 {
        0
    }
    pub unsafe fn QuantityB(_this: *const Self, _index: i32) -> i32 {
        0
    }
    pub unsafe fn Adjust_Threat(_this: *mut Self, _region: i32, _threat_value: i32) {}
}

impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total_4(_this: *mut Self, _id: i32) {}
}

impl AnimClass {
    pub unsafe fn to_AnimType(this: *const Self) -> AnimType {
        if (*this).Class.is_null() {
            AnimType_ANIM_NONE
        } else {
            (*(*this).Class).Type
        }
    }
}

impl ChronalVortexClass {
    pub unsafe fn Appear(this: *mut Self, coordinate: u32) {
        (*this).Position = coordinate;
        (*this).Active = true;
    }
    pub unsafe fn Set_Target(_this: *mut Self, _target: *mut ObjectClass) {}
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
        (*this).IsPresent = 1;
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
    pub unsafe fn Create_And_Place(_this: *const Self, _cell: i16, _house: HousesType) -> bool {
        false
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

pub unsafe fn Coord_Cell_77(coord: u32) -> i16 {
    (((coord >> 8) & 255) | ((coord >> 26) & 63)) as i16
}
pub unsafe fn Coord_Cell_126(cell: i16) -> u32 {
    let x = ((cell as u16) & 0x3F) as u32;
    let y = (((cell as u16) >> 6) & 0x3F) as u32;
    ((x & 0xFFFF) << 16) | (y & 0xFFFF)
}
pub unsafe fn Adjacent_Cell_242(cell: i16, face: FacingType) -> i16 {
    // Stub truth (`cellstub.cpp:606-607`): `cell + AdjacentCell[dir & 7]`
    // with no bounds check; callers range-check the result.
    const ADJACENT_CELL: [i16; 8] = [-64, -63, 1, 65, 64, 63, -1, -65];
    cell.wrapping_add(ADJACENT_CELL[(face as i32 & 7) as usize])
}
pub unsafe fn As_Target_230(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Techno_128(_target: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn CC_Draw_Shape_236(
    _shapefile: *const std::ffi::c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: i32,
    _remap: *const std::ffi::c_void,
    _shadow: *const std::ffi::c_void,
) {
}
pub unsafe fn Coord_Scatter_247(coord: u32, _scatter: i32) -> u32 {
    coord
}
pub unsafe fn Desired_Facing8_124(_x1: i32, _y1: i32, _x2: i32, _y2: i32) -> DirType {
    0
}
pub unsafe fn Detach_This_From_All_239(_target: u16, _all: bool) {}
pub unsafe fn Distance_231(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Explosion_Damage_248(
    _coord: u32,
    _strength: i32,
    _source: *mut TechnoClass,
    _warhead: WarheadType,
) {
}
pub unsafe fn Fancy_Text_Print_235(
    _text: *const c_char,
    _x: u32,
    _y: u32,
    _fore: *mut RemapControlType,
    _back: u32,
    _flag: TextPrintType,
    _args: Box<[libcshim::CrtArg]>,
) {
}
pub unsafe fn Sidebar_Glyphx_Add_246(_type: RTTIType, _id: i32, _house: *mut HouseClass) {}
pub unsafe fn Speak_249(_vox: VoxType) {}

pub mod fx {
    pub use super::{
        rand_212, strtok_214, strtok_253, Adjacent_Cell_242, As_Cell_239, As_Coord_257,
        As_Object_240, As_Target_186, As_Target_198, As_Target_230, As_Target_248, As_Techno_107,
        As_Techno_117, As_Techno_128, CC_Draw_Shape_194, CC_Draw_Shape_236, Combat_Anim_206,
        Combat_Anim_250, Coord_Cell_105, Coord_Cell_115, Coord_Cell_126, Coord_Cell_77,
        Coord_Scatter_247, Coord_Spillage_List_190, Coord_Spillage_List_203,
        Coord_Spillage_List_205, Desired_Facing8_113, Desired_Facing8_124,
        Detach_This_From_All_239, Dir_Facing_189, Dir_Facing_252, Distance_231, Distance_251,
        Explosion_Damage_248, Explosion_Damage_249, Facing_Dir_188, Facing_Dir_244,
        Fancy_Text_Print_235, Find_Or_Make_216, Find_Or_Make_255, Get_Build_Frame_Height_193,
        Get_Image_Data_191, Is_Legacy_Render_Enabled_218, Is_Target_Cell_241, Is_Target_Unit_245,
        Logic_Switch_Player_Context_200, Logic_Switch_Player_Context_203,
        On_Special_Weapon_Targetting_202, Percent_Chance_187, Percent_Chance_242,
        Shake_The_Screen_196, Sidebar_Glyphx_Add_246, Sidebar_Glyphx_Add_247, Sound_Effect_199,
        Speak_204, Speak_246, Speak_249, Target_Legal_185, Target_Legal_202, Text_String_205,
        Text_String_243, Unselect_All_201, Wide_Area_Damage_195,
    };
}
// ---------------------------------------------------------------------------
// C ABI the differential harness drives (`cpp/harness/cell_diff.cpp` over
// `cell.cpp` + `cellstub.cpp`). Mirrors the `cnc_cell_td_*` surface of
// `cnc_cell_td`, adapted to the RA signatures: no `Validate` (RA has
// none), `Cell_Number` reads the `ID` field, `Goodie_Check` takes no
// steel flag, `Is_Clear_To_Move` takes locomotion/zone, and the session
// type replaces TD's `GameToPlay` global.
// ---------------------------------------------------------------------------

/// A cell with the shipped default constructor applied (`CELL.CPP:99`).
pub struct Cell {
    pub raw: CellClass,
}

/// `CellClass::CellClass(void)` (`cell.cpp:99-133`): zeroed cell with the
/// empty sentinels and `ID = Map.ID(this)` (pointer diff into the map
/// storage, or -1 while no storage exists).
pub unsafe fn cell_default_construct(cell: *mut CellClass) {
    *cell = std::mem::zeroed();
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_156);
    (*cell).ID = if map.Cells.is_null() {
        -1
    } else {
        ((cell as isize - map.Cells as isize) / std::mem::size_of::<CellClass>() as isize) as i16
    };
    (*cell).TType = TemplateType_TEMPLATE_NONE;
    (*cell).Overlay = OverlayType_OVERLAY_NONE;
    (*cell).Smudge = SmudgeType_SMUDGE_NONE;
    (*cell).Owner = HousesType_HOUSE_NONE;
    (*cell).InfType = HousesType_HOUSE_NONE;
    (*cell).Land = LandType_LAND_CLEAR;
    (*cell).OverrideLand = LandType_LAND_NONE;
}

impl Cell {
    pub unsafe fn new() -> Cell {
        let mut cell: Cell = Cell {
            raw: std::mem::zeroed(),
        };
        cell_default_construct(&mut cell.raw);
        cell
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_cell_new() -> *mut Cell {
    Box::into_raw(Box::new(Cell::new()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_destroy(cell: *mut Cell) {
    if !cell.is_null() {
        drop(Box::from_raw(cell));
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_map_cell(cell: i32) -> *mut CellClass {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_156);
    MapClass::operator_index_7(map, cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_new_object(rtti: i32) -> *mut ObjectClass {
    let mut object: Box<ObjectClass> = Box::new(std::mem::zeroed());
    object.RTTI = rtti as RTTIType;
    Box::into_raw(object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_new_foot(house: i32) -> *mut FootClass {
    let mut foot: Box<FootClass> = Box::new(std::mem::zeroed());
    foot.House.Ptr = HouseClass::As_Pointer(house as HousesType);
    Box::into_raw(foot)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_destroy_object(object: *mut ObjectClass) {
    if !object.is_null() {
        drop(Box::from_raw(object));
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_destroy_foot(foot: *mut FootClass) {
    if !foot.is_null() {
        drop(Box::from_raw(foot));
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_object_next(
    object: *mut ObjectClass,
    next: *mut ObjectClass,
) {
    (*object).Next = next;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_object_active(object: *mut ObjectClass, value: u32) {
    (*object).IsActive = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_object_coord(object: *mut ObjectClass, value: u32) {
    (*object).Coord = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_foot_house(foot: *mut FootClass, house: i32) {
    (*foot).House.Ptr = HouseClass::As_Pointer(house as HousesType);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_house(house: i32) -> *mut HouseClass {
    HouseClass::As_Pointer(house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_player_ptr(_house: i32) {
    // Stub truth: `HouseClass::As_Pointer` returns `PlayerPtr` for every
    // house (`cellstub.cpp:324`), so one static slot backs all houses.
    static mut HOUSE_SLOT: std::mem::MaybeUninit<HouseClass> = std::mem::MaybeUninit::zeroed();
    let slot = std::ptr::addr_of_mut!(HOUSE_SLOT).cast::<HouseClass>();
    *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_158) = slot;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_house_class(house: i32, type_index: i32) {
    let slot = HouseClass::As_Pointer(house as HousesType);
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_209);
    (*slot).Class = &mut types[type_index as usize] as *mut HouseTypeClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_housetype_house(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_209);
    types[index as usize].House = value as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_house_is_human(house: i32, value: u32) {
    let slot = HouseClass::As_Pointer(house as HousesType);
    (*slot).IsHuman = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_session_type(value: i32) {
    std::cell::LazyCell::force_mut(&mut *&raw mut Session_162).Type = value as GameEnum;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_session_tiberium(value: i32) {
    std::cell::LazyCell::force_mut(&mut *&raw mut Session_162)
        .Options
        .Tiberium = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_session_bases(value: i32) {
    std::cell::LazyCell::force_mut(&mut *&raw mut Session_162)
        .Options
        .Bases = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_scenario_init(value: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_160) = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_last_theater(value: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_3) = value as TheaterType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_rule_solo_crate_money(value: i32) {
    std::cell::LazyCell::force_mut(&mut *&raw mut Rule_161).SoloCrateMoney = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_rule_crates(silver: i32, wood: i32, water: i32) {
    let rule = std::cell::LazyCell::force_mut(&mut *&raw mut Rule_161);
    rule.SilverCrate = silver as CrateType;
    rule.WoodCrate = wood as CrateType;
    rule.WaterCrate = water as CrateType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_rule_tgrowth(value: u32) {
    std::cell::LazyCell::force_mut(&mut *&raw mut Rule_161).IsTGrowth = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_rule_tspread(value: u32) {
    std::cell::LazyCell::force_mut(&mut *&raw mut Rule_161).IsTSpread = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_ground(index: i32, build: bool) {
    let ground = std::cell::LazyCell::force_mut(&mut *&raw mut Ground_134);
    ground.Entries[index as usize].Build = build;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_ground_cost(index: i32, loco: i32, raw: u32) {
    let ground = std::cell::LazyCell::force_mut(&mut *&raw mut Ground_134);
    *fixed::Data_Raw_mut(&mut ground.Entries[index as usize].Cost[loco as usize]) = raw;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_overlay_type(
    index: i32,
    is_wall: u32,
    is_crate: u32,
    is_crushable: u32,
    land: i32,
    damage_levels: i32,
    damage_points: i32,
) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_215);
    let entry = &mut types[index as usize];
    entry.IsWall = is_wall;
    entry.IsCrate = is_crate;
    entry.IsCrushable = is_crushable;
    entry.Land = land as LandType;
    entry.DamageLevels = damage_levels;
    entry.DamagePoints = damage_points;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_template_type(index: i32, land: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_216);
    types[index as usize].Land = land as LandType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_template_name(index: i32, value: *const c_char) {
    if value.is_null() {
        return;
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut i = 0;
    while *value.add(i) != 0 {
        bytes.push(*value.add(i) as u8);
        i += 1;
    }
    // Owned by the static registry for the process lifetime (the stub's
    // `IniName` points at string literals); the heap buffer is stable
    // across registry growth.
    static TEMPLATE_NAMES: std::sync::LazyLock<std::sync::Mutex<Vec<std::ffi::CString>>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(Vec::new()));
    let mut names = TEMPLATE_NAMES.lock().unwrap_or_else(|e| e.into_inner());
    names.push(std::ffi::CString::new(bytes).unwrap_or_default());
    let ptr = names.last().map(|s| s.as_ptr()).unwrap_or(std::ptr::null());
    drop(names);
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_216);
    types[index as usize].IniName = ptr;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_template_image_data(
    index: i32,
    value: *const std::ffi::c_void,
) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_216);
    types[index as usize].ImageData = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_reset_cell(cell: *mut CellClass) {
    cell_default_construct(cell);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_overlay(cell: *mut CellClass, value: i32) {
    (*cell).Overlay = value as OverlayType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_overlay(cell: *const CellClass) -> i32 {
    (*cell).Overlay as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_overlay_data(cell: *mut CellClass, value: i32) {
    (*cell).OverlayData = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_overlay_data(cell: *const CellClass) -> i32 {
    (*cell).OverlayData as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_smudge(cell: *mut CellClass, value: i32) {
    (*cell).Smudge = value as SmudgeType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_ttype(cell: *mut CellClass, value: i32) {
    (*cell).TType = value as TemplateType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_ticon(cell: *mut CellClass, value: i32) {
    (*cell).TIcon = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_land(cell: *mut CellClass, value: i32) {
    (*cell).Land = value as LandType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_land(cell: *const CellClass) -> i32 {
    (*cell).Land as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_owner(cell: *mut CellClass, value: i32) {
    (*cell).Owner = value as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_owner(cell: *const CellClass) -> i32 {
    (*cell).Owner as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_flag_composite(cell: *mut CellClass, value: i32) {
    (*cell).Flag.Composite = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_flag_composite(cell: *const CellClass) -> i32 {
    (*cell).Flag.Composite as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_is_visible(cell: *mut CellClass, value: u32) {
    (*cell).IsVisible = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_is_mapped(cell: *mut CellClass, value: u32) {
    (*cell).IsMapped = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_zone(cell: *mut CellClass, index: i32, value: i32) {
    (*cell).Zones[index as usize] = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_jammed(cell: *mut CellClass, value: i32) {
    (*cell).Jammed = value as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_occupier(cell: *mut CellClass, value: *mut ObjectClass) {
    (*cell).OccupierPtr = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_occupier(cell: *const CellClass) -> *mut ObjectClass {
    (*cell).OccupierPtr
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_cell_overlapper(
    cell: *const CellClass,
    index: i32,
) -> *mut ObjectClass {
    (*cell).Overlapper[index as usize]
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_number(cell: *const CellClass) -> i32 {
    CellClass::Cell_Number(cell) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_coord(cell: *const CellClass) -> u32 {
    CellClass::Cell_Coord(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_color(cell: *const CellClass, override_: bool) -> i32 {
    CellClass::Cell_Color(cell, override_)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_clear_icon(cell: *const CellClass) -> i32 {
    CellClass::Clear_Icon(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_spot_index(coord: u32) -> i32 {
    CellClass::Spot_Index(coord)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_closest_free_spot(
    cell: *const CellClass,
    coord: u32,
    any: bool,
) -> u32 {
    CellClass::Closest_Free_Spot(cell, coord, any)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_free_spot(cell: *const CellClass) -> u32 {
    CellClass::Free_Spot(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_spot_free(cell: *const CellClass, spot: i32) -> bool {
    CellClass::Is_Spot_Free(cell, spot)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_land_type(cell: *const CellClass) -> i32 {
    CellClass::Land_Type(cell) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_override_land_type(cell: *mut CellClass, value: i32) {
    CellClass::Override_Land_Type(cell, value as LandType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_recalc_attributes(cell: *mut CellClass) {
    CellClass::Recalc_Attributes(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_reduce_tiberium(cell: *mut CellClass, levels: i32) -> i32 {
    CellClass::Reduce_Tiberium(cell, levels)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_reduce_wall(cell: *mut CellClass, damage: i32) -> i32 {
    CellClass::Reduce_Wall(cell, damage)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_tiberium_adjust(cell: *mut CellClass, pregame: bool) -> i64 {
    CellClass::Tiberium_Adjust(cell, pregame)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_concrete_calc(cell: *mut CellClass) {
    CellClass::Concrete_Calc(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_wall_update(cell: *mut CellClass) {
    CellClass::Wall_Update(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_occupy_down(cell: *mut CellClass, object: *mut ObjectClass) {
    CellClass::Occupy_Down(cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_occupy_up(cell: *mut CellClass, object: *mut ObjectClass) {
    CellClass::Occupy_Up(cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_overlap_down(cell: *mut CellClass, object: *mut ObjectClass) {
    CellClass::Overlap_Down(cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_overlap_up(cell: *mut CellClass, object: *mut ObjectClass) {
    CellClass::Overlap_Up(cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_occupier(cell: *const CellClass) -> *mut ObjectClass {
    CellClass::Cell_Occupier(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_find_object(
    cell: *const CellClass,
    rtti: i32,
) -> *mut ObjectClass {
    CellClass::Cell_Find_Object(cell, rtti as RTTIType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_building(cell: *const CellClass) -> *mut BuildingClass {
    CellClass::Cell_Building(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_unit(cell: *const CellClass) -> *mut UnitClass {
    CellClass::Cell_Unit(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_vessel(cell: *const CellClass) -> *mut VesselClass {
    CellClass::Cell_Vessel(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_infantry(cell: *const CellClass) -> *mut InfantryClass {
    CellClass::Cell_Infantry(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_terrain(cell: *const CellClass) -> *mut TerrainClass {
    CellClass::Cell_Terrain(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_object(
    cell: *const CellClass,
    x: i32,
    y: i32,
) -> *mut ObjectClass {
    CellClass::Cell_Object(cell, x, y)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_cell_techno(
    cell: *const CellClass,
    x: i32,
    y: i32,
) -> *mut TechnoClass {
    CellClass::Cell_Techno(cell, x, y)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_adjacent_cell(
    cell: *const CellClass,
    face: i32,
) -> *mut CellClass {
    CellClass::Adjacent_Cell_16(cell, face as FacingType) as *mut CellClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_as_target(cell: *const CellClass) -> i32 {
    CellClass::As_Target(cell) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_flag_place(cell: *mut CellClass, house: i32) -> bool {
    CellClass::Flag_Place(cell, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_flag_remove(cell: *mut CellClass) -> bool {
    CellClass::Flag_Remove(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_is_flagged(cell: *const CellClass) -> u32 {
    (*cell).IsFlagged
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_mapped_house(cell: *mut CellClass, house: i32, set: bool) {
    CellClass::Set_Mapped_64(cell, house as HousesType, set)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_mapped_house(cell: *const CellClass, house: i32) -> bool {
    CellClass::Is_Mapped_66(cell, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_visible_house(cell: *mut CellClass, house: i32, set: bool) {
    CellClass::Set_Visible_68(cell, house as HousesType, set)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_visible_house(cell: *const CellClass, house: i32) -> bool {
    CellClass::Is_Visible_70(cell, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_jamming_house(cell: *const CellClass, house: i32) -> bool {
    CellClass::Is_Jamming_72(cell, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_mapped_mask(cell: *const CellClass) -> u32 {
    (*cell).IsMappedByPlayerMask
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_visible_mask(cell: *const CellClass) -> u32 {
    (*cell).IsVisibleByPlayerMask
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_clear_to_move(
    cell: *const CellClass,
    loco: i32,
    ignoreinfantry: bool,
    ignorevehicles: bool,
    zone: i32,
    check: i32,
) -> bool {
    CellClass::Is_Clear_To_Move(
        cell,
        loco as SpeedType,
        ignoreinfantry,
        ignorevehicles,
        zone,
        check as MZoneType,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_clear_to_build(cell: *const CellClass, loco: i32) -> bool {
    CellClass::Is_Clear_To_Build(cell, loco as SpeedType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_is_bridge_here(cell: *const CellClass) -> bool {
    CellClass::Is_Bridge_Here(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_can_tiberium_grow(cell: *const CellClass) -> bool {
    CellClass::Can_Tiberium_Grow(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_can_tiberium_spread(cell: *const CellClass) -> bool {
    CellClass::Can_Tiberium_Spread(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_can_tiberium_germinate(cell: *const CellClass) -> bool {
    CellClass::Can_Tiberium_Germinate(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_grow_tiberium(cell: *mut CellClass) -> bool {
    CellClass::Grow_Tiberium(cell)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_spread_tiberium(cell: *mut CellClass, forced: bool) -> bool {
    CellClass::Spread_Tiberium(cell, forced)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_goodie_check(
    cell: *mut CellClass,
    object: *mut FootClass,
) -> bool {
    CellClass::Goodie_Check(cell, object)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_get_template_info(
    cell: *mut CellClass,
    name: *mut c_char,
    icon: *mut i32,
    image_data: *mut *mut std::ffi::c_void,
) -> bool {
    CellClass::Get_Template_Info(cell, name, icon, image_data)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_cell_set_cell_id(cell: *mut CellClass, value: i32) {
    (*cell).ID = value as i16;
}
