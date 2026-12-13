//! `HouseClass` -- `REDALERT/HOUSE.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use cnc_support::libcshim::{cnc_strchr, cnc_strlen, cnc_strncpy};
pub use cnc_support::postfix;
use std::os::raw::c_char;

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
// Foreign collaborators the shipped unit calls but does not define. The C++
// side is `cpp/extracted/house/housestub.cpp`; these are the same
// recorders, method for method: fixed answers (0 / false / null) and the
// stored-field reads the shipped bodies spell.
// ---------------------------------------------------------------------------

impl PartialEq for fixed {
    fn eq(&self, other: &Self) -> bool {
        unsafe { self.Data.Raw == other.Data.Raw }
    }
}
impl PartialOrd for fixed {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        unsafe { self.Data.Raw.partial_cmp(&other.Data.Raw) }
    }
}

macro_rules! owner_house {
    ($t:ty) => {
        impl $t {
            pub unsafe fn Owner(&self) -> HousesType {
                if (*self.House).Class.Ptr.is_null() {
                    HousesType_HOUSE_NONE
                } else {
                    (*(*self.House).Class.Ptr).House
                }
            }
        }
    };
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
owner_none!(MissionClass);
owner_none!(RadioClass);
owner_house!(TechnoClass);
owner_house!(FootClass);
owner_house!(DriveClass);
owner_house!(TurretClass);
owner_house!(TarComClass);
owner_house!(UnitClass);
owner_house!(InfantryClass);
owner_house!(AircraftClass);
owner_house!(BuildingClass);
owner_none!(AnimClass);
owner_none!(BulletClass);
owner_none!(TeamClass);

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_128((*this).Coord) as u16 as u32)) as u16
    }
    pub unsafe fn Unlimbo_4(this: *mut Self, coord: u32) -> bool {
        (*this).Coord = coord;
        (*this).set_IsInLimbo(0);
        true
    }
    pub unsafe fn Unlimbo_5(this: *mut Self, coord: u32) -> bool {
        Self::Unlimbo_4(this, coord)
    }
    pub unsafe fn Unlimbo_6(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        Self::Unlimbo_4(this, coord)
    }
    pub unsafe fn Detach_This_From_All(_target: u16, _all: bool) {}
}

impl MissionClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
}

impl TechnoClass {
    pub unsafe fn Take_Damage(
        _this: *mut Self,
        _damage: i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut TechnoClass,
        _force: bool,
    ) {
    }
    pub unsafe fn Is_Weapon_Equipped(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Who_Can_Build_Me(
        _this: *mut Self,
        _must_have_frame: bool,
        _must_have_power: bool,
    ) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Transmit_Message_15(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut TechnoClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_16(_this: *mut Self, _message: RadioMessageType) -> i32 {
        0
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) {}
    pub unsafe fn Assign_Target(this: *mut Self, target: u16) {
        (*this).TarCom = target;
    }
    pub unsafe fn Scatter(_this: *mut Self, _where: u32, _force: bool, _follow: bool) {}
    pub unsafe fn Exit_Object(_this: *mut Self, _techno: *mut TechnoClass) -> bool {
        false
    }
    pub unsafe fn Occupy_List(_this: *const Self, _standing: bool) -> *const i16 {
        std::ptr::null()
    }
    pub unsafe fn Anti_Air(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Armor(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Infantry(_this: *const Self) -> i32 {
        0
    }
}

impl DriveClass {
    pub unsafe fn Teleport_To(_this: *mut Self, _cell: i16) -> bool {
        false
    }
}

impl FootClass {
    pub unsafe fn Anti_Air(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Armor(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Infantry(_this: *const Self) -> i32 {
        0
    }
}

impl BuildingClass {
    pub unsafe fn operator_ne(_this: *const Self, type_: StructType) -> bool {
        (*_this).Class.is_null() || unsafe { (*(*_this).Class).Type != type_ }
    }
    pub unsafe fn Begin_Mode(_this: *mut Self, _bstate: BStateType) {}
    pub unsafe fn Sell_Back(_this: *mut Self, _flag: i32) -> bool {
        false
    }
    pub unsafe fn Anti_Air(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Armor(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Infantry(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) {}
    pub unsafe fn Value(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Health_Ratio(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Passes_Proximity_Check(_this: *mut Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Update_Specials(_this: *mut Self) {}
    pub unsafe fn Update_Buildables(_this: *mut Self) {}
}

impl UnitClass {
    pub unsafe fn Is_Recruitable(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn operator_ne(_this: *const Self, type_: UnitType) -> bool {
        (*_this).Class.is_null() || unsafe { (*(*_this).Class).Type != type_ }
    }
    pub unsafe fn construct_1(this: *mut Self, _type: UnitType, house: HousesType) {
        (*this).Flagged = house;
        (*this).TiberiumUnloadRefinery = std::ptr::null_mut();
        (*this).RTTI = RTTIType_RTTI_UNIT;
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) {}
    pub unsafe fn Flag_Attach(_this: *mut Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Flag_Remove(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Anti_Air(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Armor(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Infantry(_this: *const Self) -> i32 {
        0
    }
}

impl InfantryClass {
    pub unsafe fn Is_Recruitable(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) {}
    pub unsafe fn Anti_Air(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Armor(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Infantry(_this: *const Self) -> i32 {
        0
    }
}

impl AircraftClass {
    pub unsafe fn Anti_Air(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Armor(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Anti_Infantry(_this: *const Self) -> i32 {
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
    pub unsafe fn Set_Owner(this: *mut Self, house: HousesType) {
        (*this).OwnerHouse = house;
    }
}

impl BulletClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        _type: BulletType,
        target: u16,
        payback: *mut TechnoClass,
        _strength: i32,
        _warhead: WarheadType,
        _speed: i32,
    ) {
        (*this).Class = std::ptr::null();
        (*this).Payback = payback;
        (*this).Altitude = 0;
        (*this).Riser = 0;
        (*this).TarCom = target;
        (*this).RTTI = RTTIType_RTTI_BULLET;
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u16) {
        (*this).TarCom = target;
    }
}

impl TriggerClass {
    pub unsafe fn Spring(
        _this: *mut Self,
        _event: TEventType,
        _object: *mut ObjectClass,
        _cell: i16,
        _forced: bool,
    ) -> bool {
        false
    }
}

impl SuperClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        recharge: i32,
        powered: bool,
        charging: VoxType,
        _ready: VoxType,
        impatient: VoxType,
        suspend: VoxType,
    ) {
        (*this).set_IsPowered(powered as u32);
        (*this).set_IsPresent(0);
        (*this).set_IsOneTime(0);
        (*this).set_IsReady(0);
        (*this).set_IsSuspended(0);
        (*this).OldStage = 0;
        (*this).SuspendTime = 0;
        (*this).VoxRecharge = VoxType_VOX_NONE;
        (*this).VoxCharging = charging;
        (*this).VoxImpatient = impatient;
        (*this).VoxSuspend = suspend;
        (*this).RechargeTime = recharge;
    }
    pub unsafe fn Suspend(this: *mut Self, on: bool) -> bool {
        (*this).set_IsSuspended(on as u32);
        on
    }
    pub unsafe fn Enable(this: *mut Self, _onetime: bool, _player: bool, _quiet: bool) -> bool {
        (*this).set_IsPresent(1);
        true
    }
    pub unsafe fn Forced_Charge(_this: *mut Self, _player: bool) {}
    pub unsafe fn AI(_this: *mut Self, _player: bool) -> bool {
        false
    }
    pub unsafe fn Remove(this: *mut Self, _forced: bool) -> bool {
        (*this).set_IsPresent(0);
        false
    }
    pub unsafe fn Impatient_Click(_this: *const Self) {}
    pub unsafe fn Anim_Stage(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Discharged(_this: *mut Self, _player: bool) -> bool {
        false
    }
}

impl CreditClass {
    pub unsafe fn Update(_this: *mut Self, _forced: bool, _redraw: bool) {}
    pub unsafe fn Graphic_Logic(_this: *mut Self, _forced: bool) {}
    pub unsafe fn AI(
        _this: *mut Self,
        _forced: bool,
        _player_ptr: *mut HouseClass,
        _logic_only: bool,
    ) {
    }
}

impl FactoryClass {
    pub unsafe fn Set_6(
        _this: *mut Self,
        _object: *const TechnoTypeClass,
        _house: *mut HouseClass,
    ) -> bool {
        false
    }
    pub unsafe fn Set_7(_this: *mut Self, _type: *const i32, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Start(this: *mut Self) -> bool {
        (*this).set_IsActive(1);
        false
    }
    pub unsafe fn Suspend(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Abandon(this: *mut Self) -> bool {
        (*this).set_IsActive(0);
        false
    }
    pub unsafe fn Completed(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Has_Completed(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        (*this).Object
    }
    pub unsafe fn Get_Special_Item(this: *const Self) -> i32 {
        (*this).SpecialItem
    }
}

impl TeamClass {
    pub unsafe fn Remove_2(_this: *mut Self, _unit: *mut UnitClass) {}
    pub unsafe fn Remove_3(_this: *mut Self, _infantry: *mut InfantryClass) {}
    pub unsafe fn Remove_4(_this: *mut Self, _aircraft: *mut AircraftClass) {}
    pub unsafe fn Remove_5(_this: *mut Self, _vessel: *mut VesselClass) {}
}

impl TeamTypeClass {
    pub unsafe fn Create_One_Of(_this: *const Self) -> *mut TeamClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Destroy_All_Of(_this: *const Self) {}
    pub unsafe fn As_Pointer(_name: *mut c_char) -> *mut TeamTypeClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Suggested_New_Team(
        _house: *mut HouseClass,
        _ascan: u32,
        _uscan: u32,
        _iscan: u32,
        _vscan: u32,
        _alertcheck: bool,
    ) -> *const TeamTypeClass {
        std::ptr::null()
    }
}

impl HouseTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl BuildingTypeClass {
    pub unsafe fn Raw_Cost(_this: *const Self) -> i32 {
        unsafe { (*_this).Cost }
    }
    pub unsafe fn From_Name(_name: *const c_char) -> StructType {
        StructType_STRUCT_NONE
    }
    pub unsafe fn Create_One_Of(_this: *const Self, _house: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
}
impl UnitTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> UnitType {
        -1 as UnitType
    }
    pub unsafe fn Create_One_Of(_this: *const Self, _house: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
}
impl InfantryTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> InfantryType {
        -1 as InfantryType
    }
    pub unsafe fn Create_One_Of(_this: *const Self, _house: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
}
impl AircraftTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> AircraftType {
        -1 as AircraftType
    }
    pub unsafe fn Create_One_Of(_this: *const Self, _house: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
}
impl OverlayTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> OverlayType {
        -1 as OverlayType
    }
}

impl VesselTypeClass {
    pub unsafe fn From_Name(_name: *const c_char) -> VesselType {
        -1 as VesselType
    }
    pub unsafe fn Create_One_Of(_this: *const Self, _house: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
}

impl VesselClass {
    pub unsafe fn Is_Recruitable(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) {}
    pub unsafe fn operator_eq(_this: *const Self, type_: VesselType) -> bool {
        !(*_this).Class.is_null() && unsafe { (*(*_this).Class).Type == type_ }
    }
    pub unsafe fn operator_ne(_this: *const Self, type_: VesselType) -> bool {
        !Self::operator_eq(_this, type_)
    }
    pub unsafe fn Flag_Attach(_this: *mut Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Flag_Remove(_this: *mut Self) -> bool {
        false
    }
}

impl TechnoTypeClass {
    pub unsafe fn Legal_Placement(_this: *const Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Who_Can_Build_Me(
        _this: *const Self,
        _house: HousesType,
        _must_have_frame: bool,
        _must_have_power: bool,
    ) -> bool {
        false
    }
}

impl CellClass {
    pub unsafe fn Wall_Update(_this: *mut Self) {}
    pub unsafe fn Adjacent_Cell(this: *mut Self, _facing: FacingType) -> *mut CellClass {
        this
    }
    pub unsafe fn Redraw_Objects(_this: *mut Self) {}
    pub unsafe fn Recalc_Attributes(_this: *mut Self) {}
    pub unsafe fn Flag_Place(_this: *mut Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Flag_Remove(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Flag_Update(_this: *mut Self) {}
    pub unsafe fn Flag_Create(_this: *mut Self) {}
    pub unsafe fn Flag_Destroy(_this: *mut Self) {}
    pub unsafe fn Cell_Techno_8(this: *const Self) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
    pub unsafe fn Cell_Techno_14(this: *const Self, _x: i32, _y: i32) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (*this).OccupierPtr as *mut BuildingClass
    }
}

impl MapClass {
    pub unsafe fn Add_14(_this: *mut Self, _type: RTTIType, _id: i32) {}
    pub unsafe fn In_Radar_9(_this: *const Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn In_Radar(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
    pub unsafe fn Radar_Activate(_this: *mut Self, _houseid: i32) -> bool {
        false
    }
    pub unsafe fn Set_Cursor_Shape_15(_this: *mut Self, _shape: i32) {}
    pub unsafe fn Set_Cursor_Shape_16(_this: *mut Self, _list: *const i16) {}
    pub unsafe fn Set_Cursor_Pos(_this: *mut Self, _coord: u32) {}
    pub unsafe fn Sell_Mode_Control(_this: *mut Self, _mode: i32) {}
    pub unsafe fn Repair_Mode_Control(_this: *mut Self, _mode: i32) {}
    pub unsafe fn Is_Radar_Active(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Radar_Existing(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Radar_Activating(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Factory_Link(_this: *mut Self, _factory: i32, _type: RTTIType, _id: i32) {}
    pub unsafe fn Abandon_Production(_this: *mut Self, _type: RTTIType, _factory: i32) {}
    pub unsafe fn Flag_Cell(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Nearby_Location_27(_this: *mut Self, cell: i16) -> u32 {
        Cell_Coord_127(cell)
    }
    pub unsafe fn Recalc(_this: *mut Self) {}
    pub unsafe fn Passes_Proximity_Check(
        _this: *mut Self,
        _type: *const TechnoTypeClass,
        _house: HousesType,
        _list: *const i16,
        _cell: i16,
    ) -> bool {
        false
    }
    pub unsafe fn Zone_Reset(_this: *mut Self, _flags: i32) {}
    pub unsafe fn Sight_From(
        _this: *mut Self,
        _cell: i16,
        _range: i32,
        _house: *mut HouseClass,
        _safemargin: bool,
    ) {
    }
    pub unsafe fn Set_Jammed(_this: *mut Self, _house: *mut HouseClass, _jammed: bool) {}
    pub unsafe fn Radar_Pixel(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Flash_Power(_this: *mut Self) {}
    pub unsafe fn Flash_Money(_this: *mut Self) {}
    pub unsafe fn All_To_Look(_this: *mut Self, _house: *mut HouseClass) {}
    pub unsafe fn Activate_Pulse(_this: *mut Self) {}
    pub unsafe fn Shroud_The_Map(_this: *mut Self, _house: *mut HouseClass) {}
    pub unsafe fn Nearby_Location_26(_this: *mut Self, coord: u32, _force: bool) -> u32 {
        coord
    }
    pub unsafe fn Nearby_Location_40(
        _this: *mut Self,
        cell: i16,
        _speed: SpeedType,
        _zones: MoveType,
        _mzone: MZoneType,
    ) -> i16 {
        cell
    }
    pub unsafe fn Nearby_Location_41(
        _this: *mut Self,
        cell: i16,
        _speed: SpeedType,
        _zones: i32,
        _mzone: MZoneType,
        _force: bool,
    ) -> i16 {
        cell
    }
}

impl RegionClass {
    pub unsafe fn Adjust_Threat(this: *mut Self, threat: i32, negative: bool) {
        if negative {
            (*this).Threat -= threat;
        } else {
            (*this).Threat += threat;
        }
    }
}

impl CCINIClass {
    pub unsafe fn Get_Int(_this: *mut Self, _s: *const c_char, _k: *const c_char, def: i32) -> i32 {
        def
    }
    pub unsafe fn Get_Bool(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: bool,
    ) -> bool {
        def
    }
    pub unsafe fn Get_String(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: *const c_char,
    ) -> *const c_char {
        def
    }
    pub unsafe fn Put_Int(_this: *mut Self, _s: *const c_char, _k: *const c_char, _v: i32) {}
    pub unsafe fn Put_Bool(_this: *mut Self, _s: *const c_char, _k: *const c_char, _v: bool) {}
    pub unsafe fn Put_String(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        _v: *const c_char,
    ) {
    }
    pub unsafe fn Clear_2(_this: *mut Self, _section: *const c_char) {}
    pub unsafe fn Get_Owners(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: i32,
    ) -> i32 {
        def
    }
    pub unsafe fn Put_Owners(_this: *mut Self, _s: *const c_char, _k: *const c_char, _v: i32) {}
    pub unsafe fn Get_SourceType(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: SourceType,
    ) -> SourceType {
        def
    }
    pub unsafe fn Put_SourceType(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        _v: SourceType,
    ) {
    }
}

impl MonoClass {
    pub unsafe fn Print(
        _this: *mut Self,
        _fmt: *const c_char,
        _args: Box<[cnc_support::libcshim::CrtArg]>,
    ) {
    }
    pub unsafe fn Printf(
        _this: *mut Self,
        _fmt: *const c_char,
        _args: Box<[cnc_support::libcshim::CrtArg]>,
    ) {
    }
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Fill_Attrib(_this: *mut Self, _x: i32, _y: i32, _w: i32, _h: i32, _a: i32) {}
}

impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total(_this: *mut Self, _id: i32) {}
    pub unsafe fn Increment_Captured_Unit_Total(_this: *mut Self, _id: i32) {}
}

impl ScenarioClass {
    pub unsafe fn Do_BW_Fade(_this: *mut Self) {}
}

impl GameOptionsClass {
    pub unsafe fn Normalize_Delay(_this: *mut Self, delay: i32) -> i32 {
        delay
    }
}

impl MessagesClass {
    pub unsafe fn Add_Message_2(
        _this: *mut Self,
        _player: *const c_char,
        _id: i32,
        _text: *const c_char,
        _color: i32,
        _flags: i32,
        _duration: i32,
    ) {
    }
    pub unsafe fn Add_Message(
        _this: *mut Self,
        _message: *const c_char,
        _color: i32,
        _flags: i32,
        _duration: i32,
        _x: i32,
        _y: i32,
    ) {
    }
}

impl IPXManagerClass {
    pub unsafe fn Num_Connections(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Connection_ID(_this: *mut Self, _index: i32) -> i32 {
        0
    }
    pub unsafe fn Delete_Connection(_this: *mut Self, _id: i32) {}
}

impl GraphicBufferClass {
    pub unsafe fn Clear(_this: *mut Self) {}
}

impl BaseClass {
    pub unsafe fn Next_Buildable(_this: *mut Self) -> *mut BaseNodeClass {
        std::ptr::null_mut()
    }
}

// ---------------------------------------------------------------------------
// Free-function recorders the shipped bodies spell (the C++ side is
// `housestub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn Speak_101(_vox: VoxType) {}
pub unsafe fn Speak_108(_vox: VoxType, _house: *mut HouseClass, _coord: u32) {}
pub unsafe fn Speak_109(_vox: VoxType, _house: *mut HouseClass) {}
pub unsafe fn Sound_Effect_126(_sound: i32, _coord: u32) {}
pub unsafe fn Sound_Effect_131(_sound: i32) {}
pub unsafe fn Text_String_102(_string: i32) -> *const c_char {
    c"".as_ptr()
}
pub unsafe fn On_Message_103(_text: *const c_char, _x: f32, _y: i64) {}
pub unsafe fn On_Ping_130(_house: *const HouseClass, _coord: u32) {}
pub unsafe fn On_Defeated_Message_134(_text: *const c_char, _timeout: f32) {}
pub unsafe fn On_Achievement_Event_129(
    _house: *mut HouseClass,
    _event: *const c_char,
    _value: *const c_char,
) {
}
pub unsafe fn IRandom_98(_min: i32, _max: i32) -> i32 {
    0
}
pub unsafe fn Distance_143(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Direction_149(_from: u32, _to: u32) -> DirType {
    0
}
pub unsafe fn Facing_Dir_133(facing: i32) -> DirType {
    facing as DirType
}
pub unsafe fn Target_Legal_97(_target: u16) -> bool {
    false
}
pub unsafe fn Cardinal_To_Fixed_94(base: u32, cardinal: u32) -> u32 {
    if base == 0 {
        cardinal
    } else {
        (cardinal << 8) / base
    }
}
pub unsafe fn Bound_127(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}
pub unsafe fn As_Target_125(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Cell_105(_target: u16) -> i16 {
    0
}
pub unsafe fn As_Techno_118(_target: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Unit_104(_target: u16) -> *mut UnitClass {
    std::ptr::null_mut()
}
pub unsafe fn Logic_Switch_Player_Context_96(_this: *mut HouseClass) {}
pub unsafe fn Scan_Place_Object_99(_object: *mut ObjectClass, _cell: i16) -> bool {
    false
}
pub unsafe fn Create_Special_Reinforcement_100(
    _house: *mut HouseClass,
    _type: *const TechnoTypeClass,
    _source: *mut HouseClass,
) -> bool {
    false
}
pub unsafe fn Create_Air_Reinforcement_128(
    _house: *mut HouseClass,
    _aircraft: AircraftType,
    _strike: i32,
    _mission: MissionType,
    _target: u16,
    _dest: u16,
) -> bool {
    false
}
pub unsafe fn Fetch_Techno_Type_122(_type: RTTIType, _id: i32) -> *const TechnoTypeClass {
    std::ptr::null()
}
pub unsafe fn Sidebar_Glyphx_Add_106(_type: RTTIType, _id: i32, _house: *mut HouseClass) {}
pub unsafe fn Sidebar_Glyphx_Factory_Link_123(
    _factory: i32,
    _type: RTTIType,
    _id: i32,
    _house: *mut HouseClass,
) {
}
pub unsafe fn Sidebar_Glyphx_Abandon_Production_124(
    _type: RTTIType,
    _factory: i32,
    _house: *mut HouseClass,
) {
}
pub unsafe fn Source_From_Name_112(_name: *const c_char) -> SourceType {
    0
}
pub unsafe fn Name_From_Source_115(_source: SourceType) -> *const c_char {
    c"".as_ptr()
}
pub unsafe fn Explosion_Damage_137(
    _coord: u32,
    _damage: i32,
    _source: *mut HouseClass,
    _warhead: WarheadType,
) -> i32 {
    0
}
pub unsafe fn MPlayerID_To_ColorIndex_135(_id: i32) -> i32 {
    0
}
pub unsafe fn Validate_Error_95(_name: *const c_char) {}
pub unsafe fn Unselect_All_132() {}
pub unsafe fn Coord_Scatter_150(coord: u32, _scatter: i32, _follow: bool) -> u32 {
    coord
}
pub unsafe fn Recalculate_Placement_Distances_107() {}

pub unsafe fn As_Cell_145(_target: u16) -> i16 {
    0
}
pub unsafe fn As_Object_148(_target: u16) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Target_159(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Techno_151(_target: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Trigger_168(_target: u16) -> *mut TriggerClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Unit_144(_target: u16) -> *mut UnitClass {
    std::ptr::null_mut()
}
pub unsafe fn Coord_Scatter_182(coord: u32, _scatter: i32, _follow: bool) -> u32 {
    coord
}
pub unsafe fn Create_Air_Reinforcement_161(
    _house: *mut HouseClass,
    _aircraft: AircraftType,
    _strike: i32,
    _mission: MissionType,
    _target: u16,
    _dest: u16,
) -> bool {
    false
}
pub unsafe fn Detach_This_From_All_172(_target: u16, _all: bool) {}
pub unsafe fn Direction_181(_from: u32, _to: u32) -> DirType {
    0
}
pub unsafe fn Distance_175(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Do_Reinforcements_160(_teamtype: *const TeamTypeClass) {}
pub unsafe fn Fetch_Techno_Type_155(_type: RTTIType, _id: i32) -> *const TechnoTypeClass {
    // The shipped Begin_Production dereferences the fetched type; a static
    // zeroed record keeps that defined (the Factory recorder ignores it).
    static mut TECHNO_TYPE_ZERO: std::cell::LazyCell<TechnoTypeClass> =
        std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
    std::cell::LazyCell::force_mut(&mut *&raw mut TECHNO_TYPE_ZERO) as *const TechnoTypeClass
}
pub unsafe fn IRandom_39(_min: i32, _max: i32) -> i32 {
    0
}
pub unsafe fn Is_Target_Trigger_167(_target: u16) -> bool {
    false
}
pub unsafe fn Logic_Switch_Player_Context_141(_this: *mut HouseClass) {}
pub unsafe fn On_Achievement_Event_164(
    _house: *mut HouseClass,
    _event: *const c_char,
    _value: *const c_char,
) {
}
pub unsafe fn On_Defeated_Message_169(_text: *const c_char, _timeout: f32) {}
pub unsafe fn On_Ping_165(_house: *const HouseClass, _coord: u32) {}
pub unsafe fn On_Special_Weapon_Targetting_163(
    _house: *const HouseClass,
    _weapon: SpecialWeaponType,
) {
}
pub unsafe fn Recalculate_Placement_Distances_146() {}
pub unsafe fn Sidebar_Glyphx_Abandon_Production_157(
    _type: RTTIType,
    _factory: i32,
    _house: *mut HouseClass,
) {
}
pub unsafe fn Sidebar_Glyphx_Add_147(_type: RTTIType, _id: i32, _house: *mut HouseClass) {}
pub unsafe fn Sidebar_Glyphx_Factory_Link_156(
    _factory: i32,
    _type: RTTIType,
    _id: i32,
    _house: *mut HouseClass,
) {
}
pub unsafe fn Sound_Effect_158(_sound: i32) {}
pub unsafe fn Sound_Effect_162(_sound: i32, _coord: u32) {}
pub unsafe fn Speak_143(_vox: VoxType) {}
pub unsafe fn Speak_149(_vox: VoxType, _house: *mut HouseClass, _coord: u32) {}
pub unsafe fn Speak_150(_vox: VoxType, _house: *mut HouseClass) {}
pub unsafe fn Target_Legal_142(_target: u16) -> bool {
    false
}
pub unsafe fn Text_String_138(_string: i32) -> *const c_char {
    c"".as_ptr()
}
pub unsafe fn Unselect_All_166() {}
pub unsafe fn stricmp_170(a: *const c_char, b: *const c_char) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = *a.offset(i as isize) as u8;
        let cb = *b.offset(i as isize) as u8;
        let la = ca.to_ascii_lowercase();
        let lb = cb.to_ascii_lowercase();
        if la != lb {
            return la as i32 - lb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

static mut STRTOK_STATE: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_113(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    let mut current = if string.is_null() {
        STRTOK_STATE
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
        STRTOK_STATE = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let start = current;
    while *current != 0 && cnc_strchr(delimiters, *current as i32) == std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current != 0 {
        *current = 0;
        STRTOK_STATE = current.offset(1);
    } else {
        STRTOK_STATE = std::ptr::null_mut();
    }
    start
}

pub unsafe fn stricmp_136(a: *const c_char, b: *const c_char) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = *a.offset(i as isize) as u8;
        let cb = *b.offset(i as isize) as u8;
        let la = ca.to_ascii_lowercase();
        let lb = cb.to_ascii_lowercase();
        if la != lb {
            return la as i32 - lb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let dlen = cnc_strlen(dest);
    let mut i = 0usize;
    loop {
        let c = *src.offset(i as isize);
        *dest.offset((dlen + i) as isize) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
    dest
}

pub unsafe fn WWGetPrivateProfileInt_110(
    _section: *const c_char,
    _entry: *const c_char,
    def: i32,
    _profile: *mut c_char,
) -> i32 {
    def
}

pub unsafe fn WWGetPrivateProfileString_111(
    _section: *const c_char,
    _entry: *const c_char,
    def: *const c_char,
    buffer: *mut c_char,
    size: i32,
    _profile: *mut c_char,
) -> *mut c_char {
    if size > 0 && !buffer.is_null() {
        cnc_strncpy(
            buffer,
            if def.is_null() { c"".as_ptr() } else { def },
            size as usize,
        );
        *buffer.offset(size as isize - 1) = 0;
    }
    buffer
}

pub unsafe fn WWWritePrivateProfileInt_114(
    _section: *const c_char,
    _entry: *const c_char,
    _value: i32,
    _profile: *mut c_char,
) -> bool {
    true
}

pub unsafe fn WWWritePrivateProfileString_116(
    _section: *const c_char,
    _entry: *const c_char,
    _value: *const c_char,
    _profile: *mut c_char,
) -> bool {
    true
}

/// Free functions the generated bodies call, re-exported into the module.
pub mod fx {
    pub use super::{
        cnc_strcat, stricmp_136, stricmp_170, strtok_113, As_Cell_105, As_Cell_145, As_Object_148,
        As_Target_125, As_Target_159, As_Techno_118, As_Techno_151, As_Trigger_168, As_Unit_104,
        As_Unit_144, Bound_127, Cardinal_To_Fixed_94, Coord_Scatter_150, Coord_Scatter_182,
        Create_Air_Reinforcement_128, Create_Air_Reinforcement_161,
        Create_Special_Reinforcement_100, Detach_This_From_All_172, Direction_149, Direction_181,
        Distance_143, Distance_175, Do_Reinforcements_160, Explosion_Damage_137, Facing_Dir_133,
        Fetch_Techno_Type_122, Fetch_Techno_Type_155, IRandom_39, IRandom_98,
        Is_Target_Trigger_167, Logic_Switch_Player_Context_141, Logic_Switch_Player_Context_96,
        MPlayerID_To_ColorIndex_135, Name_From_Source_115, On_Achievement_Event_129,
        On_Achievement_Event_164, On_Defeated_Message_134, On_Defeated_Message_169, On_Message_103,
        On_Ping_130, On_Ping_165, On_Special_Weapon_Targetting_163,
        Recalculate_Placement_Distances_107, Recalculate_Placement_Distances_146,
        Scan_Place_Object_99, Sidebar_Glyphx_Abandon_Production_124,
        Sidebar_Glyphx_Abandon_Production_157, Sidebar_Glyphx_Add_106, Sidebar_Glyphx_Add_147,
        Sidebar_Glyphx_Factory_Link_123, Sidebar_Glyphx_Factory_Link_156, Sound_Effect_126,
        Sound_Effect_131, Sound_Effect_158, Sound_Effect_162, Source_From_Name_112, Speak_101,
        Speak_108, Speak_109, Speak_143, Speak_149, Speak_150, Target_Legal_142, Target_Legal_97,
        Text_String_102, Text_String_138, Unselect_All_132, Unselect_All_166, Validate_Error_95,
        WWGetPrivateProfileInt_110, WWGetPrivateProfileString_111, WWWritePrivateProfileInt_114,
        WWWritePrivateProfileString_116,
    };
}

// ---------------------------------------------------------------------------
// The typed wrapper and C ABI the differential harness drives. The C++ side
// is `cpp/harness/house_diff.cpp` over `house.cpp` + `housestub.cpp`;
// every entry below calls the same shipped body on both sides.
// ---------------------------------------------------------------------------

/// A house obtained the shipped way (`HOUSE.CPP:461-468, 511-685`): storage
/// from `HouseClass::operator new` (a slot in the `Houses` heap, marked
/// active), then the shipped constructor in place. The heap slot is the
/// object's identity -- `HouseClass::ID` is its index there -- so the
/// wrapper holds the slot pointer, never a copy.
pub struct House {
    pub ptr: *mut HouseClass,
}

impl House {
    pub fn new(house: HousesType) -> Self {
        unsafe {
            let ptr =
                HouseClass::operator_new_1(std::mem::size_of::<HouseClass>()) as *mut HouseClass;
            if !ptr.is_null() {
                HouseClass::construct_1(ptr, house);
                // The shipped ctor never initializes `IsActive` (operator
                // new set it true); the generated construct_1 writes the
                // zero default, so restore the shipped net effect.
                (*ptr).set_IsActive(1);
            }
            House { ptr }
        }
    }
}

impl std::ops::Deref for House {
    type Target = HouseClass;
    fn deref(&self) -> &HouseClass {
        unsafe { &*self.ptr }
    }
}

impl std::ops::DerefMut for House {
    fn deref_mut(&mut self) -> &mut HouseClass {
        unsafe { &mut *self.ptr }
    }
}

#[no_mangle]
pub extern "C" fn cnc_house_new(house: i32) -> *mut House {
    Box::into_raw(Box::new(House::new(house as HousesType)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_house_destroy(house: *mut House) {
    if house.is_null() {
        return;
    }
    let ptr = (*house).ptr;
    if !ptr.is_null() {
        // `~HouseClass` body (HOUSE.CPP:702-707): `Class = 0`, then free
        // the unit trackers `Init_Unit_Trackers` allocated.
        (*ptr).Class.Ptr = std::ptr::null_mut();
        HouseClass::Free_Unit_Trackers(ptr);
        // `operator delete` (HOUSE.CPP:486-492): `IsActive = false`, then
        // release the `Houses` heap slot for reuse.
        HouseClass::operator_delete(ptr as *mut std::ffi::c_void);
    }
    drop(Box::from_raw(house));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_house_to_house(house: *const House) -> i32 {
    HouseClass::to_HousesType_7((*house).ptr.cast_const()) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_tiberium(house: *mut House, value: i64) {
    (*(*house).ptr).Tiberium = value as i32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_tiberium(house: *const House) -> i64 {
    (*(*house).ptr).Tiberium as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_credits(house: *mut House, value: i64) {
    (*(*house).ptr).Credits = value as i32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_credits(house: *const House) -> i64 {
    (*(*house).ptr).Credits as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_capacity(house: *mut House, value: i64) {
    (*(*house).ptr).Capacity = value as i32;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_capacity(house: *const House) -> i64 {
    (*(*house).ptr).Capacity as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_power(house: *mut House, value: i32) {
    (*(*house).ptr).Power = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_power(house: *const House) -> i32 {
    (*(*house).ptr).Power
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_drain(house: *mut House, value: i32) {
    (*(*house).ptr).Drain = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_drain(house: *const House) -> i32 {
    (*(*house).ptr).Drain
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_is_human(house: *mut House, value: u32) {
    (*(*house).ptr).set_IsHuman(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_bquantity(house: *mut House, index: i32, value: i32) {
    (*(*house).ptr).BQuantity[index as usize] = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_aquantity(house: *mut House, index: i32, value: i32) {
    (*(*house).ptr).AQuantity[index as usize] = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_allies(house: *const House) -> u32 {
    HouseClass::Get_Allies((*house).ptr.cast_const())
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_difficulty(house: *const House) -> i32 {
    (*(*house).ptr).Difficulty as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_bias(house: *const House, index: i32) -> i32 {
    let raw = match index {
        0 => (*(*house).ptr).FirepowerBias.Data.Raw,
        1 => (*(*house).ptr).GroundspeedBias.Data.Raw,
        2 => (*(*house).ptr).AirspeedBias.Data.Raw,
        3 => (*(*house).ptr).ArmorBias.Data.Raw,
        4 => (*(*house).ptr).ROFBias.Data.Raw,
        5 => (*(*house).ptr).CostBias.Data.Raw,
        6 => (*(*house).ptr).BuildSpeedBias.Data.Raw,
        7 => (*(*house).ptr).RepairDelay.Data.Raw,
        _ => (*(*house).ptr).BuildDelay.Data.Raw,
    };
    raw as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_is_to_win(house: *const House) -> u32 {
    (*(*house).ptr).get_IsToWin()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_borrowed_delay(house: *const House) -> i64 {
    (*(*house).ptr).BorrowedTime.DelayTime as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_actlike(house: *const House) -> i32 {
    (*(*house).ptr).ActLike as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_remap_color(house: *const House) -> i32 {
    (*(*house).ptr).RemapColor as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_initial_credits(house: *const House) -> i64 {
    (*(*house).ptr).Control.InitialCredits as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_visible_current(house: *const House) -> i64 {
    (*(*house).ptr).VisibleCredits.Current as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_remap_table_nonnull(house: *const House) -> i32 {
    let table = HouseClass::Remap_Table((*house).ptr.cast_const(), false, RemapType_REMAP_NORMAL);
    if table.is_null() {
        0
    } else {
        1
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_cur_buildings(house: *const House) -> u32 {
    (*(*house).ptr).CurBuildings
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_bscan(house: *const House) -> u64 {
    (*(*house).ptr).BScan as u64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_available_money(house: *const House) -> i64 {
    HouseClass::Available_Money((*house).ptr.cast_const()) as i64
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_spend_money(house: *mut House, money: u32) {
    HouseClass::Spend_Money((*house).ptr, money);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_refund_money(house: *mut House, money: u32) {
    HouseClass::Refund_Money((*house).ptr, money);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_harvested(house: *mut House, tiberium: u32) {
    HouseClass::Harvested((*house).ptr, tiberium);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_adjust_capacity(
    house: *mut House,
    adjust: i32,
    inanger: bool,
) -> i32 {
    HouseClass::Adjust_Capacity((*house).ptr, adjust, inanger)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_power_fraction(house: *const House) -> i32 {
    let mut out: fixed = std::mem::zeroed();
    HouseClass::Power_Fraction((*house).ptr.cast_const(), &mut out);
    out.Data.Raw as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_tiberium_fraction(house: *mut House) -> i32 {
    let mut out: fixed = std::mem::zeroed();
    HouseClass::Tiberium_Fraction((*house).ptr.cast_const(), &mut out);
    out.Data.Raw as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_is_ally(house: *const House, other: i32) -> bool {
    HouseClass::Is_Ally_52((*house).ptr.cast_const(), other as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_make_ally(house: *mut House, other: i32) {
    HouseClass::Make_Ally_48((*house).ptr, other as HousesType);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_make_enemy(house: *mut House, other: i32) {
    HouseClass::Make_Enemy_50((*house).ptr, other as HousesType);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_assign_handicap(house: *mut House, handicap: i32) -> i32 {
    HouseClass::Assign_Handicap((*house).ptr, handicap as DiffType) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_flag_to_win(house: *mut House) -> bool {
    HouseClass::Flag_To_Win((*house).ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_flag_to_lose(house: *mut House) -> bool {
    HouseClass::Flag_To_Lose((*house).ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_flag_to_die(house: *mut House) -> bool {
    HouseClass::Flag_To_Die((*house).ptr)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_init_data(
    house: *mut House,
    color: i32,
    which: i32,
    credits: i32,
) {
    HouseClass::Init_Data(
        (*house).ptr,
        color as PlayerColorType,
        which as HousesType,
        credits,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_factory_counter_set(house: *mut House, rtti: i32, value: i32) {
    let ptr = HouseClass::Factory_Counter((*house).ptr, rtti as RTTIType);
    *ptr = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_factory_count(house: *const House, rtti: i32) -> i32 {
    HouseClass::Factory_Count((*house).ptr.cast_const(), rtti as RTTIType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_quantity_struct(house: *mut House, building: i32) -> i32 {
    HouseClass::Get_Quantity_63((*house).ptr, building as StructType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_quantity_aircraft(house: *mut House, aircraft: i32) -> i32 {
    HouseClass::Get_Quantity_62((*house).ptr, aircraft as AircraftType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_can_build_struct(
    house: *const House,
    structure: i32,
    which: i32,
) -> bool {
    let table = std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_114);
    let ty = &table[structure as usize] as *const BuildingTypeClass as *const ObjectTypeClass;
    HouseClass::Can_Build_61((*house).ptr.cast_const(), ty, which as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_begin_production(house: *mut House, rtti: i32, id: i32) -> i32 {
    HouseClass::Begin_Production_24((*house).ptr, rtti as RTTIType, id) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_suspend_production(house: *mut House, rtti: i32) -> i32 {
    HouseClass::Suspend_Production((*house).ptr, rtti as RTTIType) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_abandon_production(house: *mut House, rtti: i32) -> i32 {
    HouseClass::Abandon_Production((*house).ptr, rtti as RTTIType) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_tracking_add(
    house: *mut House,
    techno: *const std::ffi::c_void,
) {
    HouseClass::Tracking_Add((*house).ptr, techno as *const TechnoClass);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_tracking_remove(
    house: *mut House,
    techno: *const std::ffi::c_void,
) {
    HouseClass::Tracking_Remove((*house).ptr, techno as *const TechnoClass);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_make_building(struct_type: i32) -> *mut std::ffi::c_void {
    let mut b: BuildingClass = unsafe { std::mem::zeroed() };
    b.RTTI = RTTIType_RTTI_BUILDING;
    let table = std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_114);
    table[struct_type as usize].Type = struct_type as StructType;
    let cls = &table[struct_type as usize] as *const BuildingTypeClass;
    b.Class = cls;
    b.ClassOf = cls as *const TechnoTypeClass;
    Box::into_raw(Box::new(b)) as *mut std::ffi::c_void
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_destroy_building(ptr: *mut std::ffi::c_void) {
    drop(Box::from_raw(ptr as *mut BuildingClass));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_building_type(
    struct_type: i32,
    level: i32,
    cost: i32,
    pre: i64,
    buildable: i32,
    scenario: i32,
    ownable: i32,
) {
    let table = std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_114);
    let e = &mut table[struct_type as usize];
    e.Type = struct_type as StructType;
    e.Level = level as u8;
    e.Cost = cost;
    e.Pre = pre as i32;
    e.set_IsBuildable(buildable as u32);
    e.Scenario = scenario as u8;
    e.Ownable = ownable as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_tech_level(house: *mut House, value: i32) {
    (*(*house).ptr).Control.TechLevel = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_scen_diff(value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_65)).CDifficulty = value as DiffType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_rule_gamespeed(value: i32) {
    let rule = std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63);
    fixed::construct_1(&mut rule.GameSpeedBias, value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_savour_delay(value: i32) {
    let rule = std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63);
    fixed::construct_1(&mut rule.SavourDelay, value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_session_type(value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_64)).Type = value as GameEnum;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_housetype_house(index: i32, value: i32) {
    let table = std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_112);
    let e = TFixedIHeapClass_HouseTypeClass_::Ptr_12(table, index);
    (*e).House = value as HousesType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_vquantity(house: *mut House, index: i32, value: i32) {
    (*(*house).ptr).VQuantity[index as usize] = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_rule_diff(
    index: i32,
    fp: f32,
    gs: f32,
    as_: f32,
    armor: f32,
    rof: f32,
    cost: f32,
    bs: f32,
    repair: f32,
    build: f32,
) {
    let rule = std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63);
    let d = &mut rule.Diff[index as usize];
    fixed::construct_3(&mut d.FirepowerBias, fp);
    fixed::construct_3(&mut d.GroundspeedBias, gs);
    fixed::construct_3(&mut d.AirspeedBias, as_);
    fixed::construct_3(&mut d.ArmorBias, armor);
    fixed::construct_3(&mut d.ROFBias, rof);
    fixed::construct_3(&mut d.CostBias, cost);
    fixed::construct_3(&mut d.BuildSpeedBias, bs);
    fixed::construct_3(&mut d.RepairDelay, repair);
    fixed::construct_3(&mut d.BuildDelay, build);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_housetype_bias(
    house: i32,
    fp: f32,
    gs: f32,
    as_: f32,
    armor: f32,
    rof: f32,
    cost: f32,
    bs: f32,
) {
    let table = std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_112);
    let e = TFixedIHeapClass_HouseTypeClass_::Ptr_12(table, house);
    fixed::construct_3(&mut (*e).FirepowerBias, fp);
    fixed::construct_3(&mut (*e).GroundspeedBias, gs);
    fixed::construct_3(&mut (*e).AirspeedBias, as_);
    fixed::construct_3(&mut (*e).ArmorBias, armor);
    fixed::construct_3(&mut (*e).ROFBias, rof);
    fixed::construct_3(&mut (*e).CostBias, cost);
    fixed::construct_3(&mut (*e).BuildSpeedBias, bs);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_houses_add(house: *mut House) {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59);
    let slot = DynamicVectorClass_HouseClass_ptr_::Allocate(houses);
    *slot = (*house).ptr;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_houses_count() -> i32 {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59);
    DynamicVectorClass_HouseClass_ptr_::Count(&raw const *houses)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_house_slot_max_unit(index: i32) -> u32 {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59);
    let slot = *DynamicVectorClass_HouseClass_ptr_::Ptr_6(houses, index);
    if slot.is_null() {
        0
    } else {
        (*slot).Control.MaxUnit
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_house_slot_max_building(index: i32) -> u32 {
    let houses = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_59);
    let slot = *DynamicVectorClass_HouseClass_ptr_::Ptr_6(houses, index);
    if slot.is_null() {
        0
    } else {
        (*slot).Control.MaxBuilding
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_read_ini(ini: *mut std::ffi::c_void) {
    HouseClass::Read_INI(ini as *mut CCINIClass);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_get_is_active(house: *const House) -> u32 {
    (*(*house).ptr).get_IsActive()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_init_unit_trackers(house: *mut House) {
    HouseClass::Init_Unit_Trackers((*house).ptr);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_superweapon_powered(house: *const House, index: i32) -> u32 {
    (*(*house).ptr).SuperWeapon[index as usize].get_IsPowered()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_superweapon_recharge(house: *const House, index: i32) -> i32 {
    (*(*house).ptr).SuperWeapon[index as usize].RechargeTime
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_superweapon_vox(
    house: *const House,
    index: i32,
    which: i32,
) -> i32 {
    let s = &(*(*house).ptr).SuperWeapon[index as usize];
    match which {
        0 => s.VoxCharging as i32,
        1 => s.VoxImpatient as i32,
        _ => s.VoxSuspend as i32,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_tracker_nonnull_count(house: *const House) -> i32 {
    let h = &*(*house).ptr;
    let trackers = [
        h.AircraftTotals,
        h.InfantryTotals,
        h.UnitTotals,
        h.BuildingTotals,
        h.VesselTotals,
        h.DestroyedAircraft,
        h.DestroyedInfantry,
        h.DestroyedUnits,
        h.DestroyedBuildings,
        h.DestroyedVessels,
        h.CapturedBuildings,
        h.TotalCrates,
    ];
    trackers.iter().filter(|t| !t.is_null()).count() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_house_set_rule_super_time(index: i32, value: f32) {
    let rule = std::cell::LazyCell::force_mut(&mut *&raw mut Rule_63);
    match index {
        x if x == SpecialWeaponType_SPC_SONAR_PULSE as i32 => {
            fixed::construct_3(&mut rule.SonarTime, value)
        }
        x if x == SpecialWeaponType_SPC_NUCLEAR_BOMB as i32 => {
            fixed::construct_3(&mut rule.NukeTime, value)
        }
        x if x == SpecialWeaponType_SPC_CHRONOSPHERE as i32 => {
            fixed::construct_3(&mut rule.ChronoTime, value)
        }
        x if x == SpecialWeaponType_SPC_PARA_BOMB as i32 => {
            fixed::construct_3(&mut rule.ParaBombTime, value)
        }
        x if x == SpecialWeaponType_SPC_PARA_INFANTRY as i32 => {
            fixed::construct_3(&mut rule.ParaInfantryTime, value)
        }
        x if x == SpecialWeaponType_SPC_SPY_MISSION as i32 => {
            fixed::construct_3(&mut rule.SpyTime, value)
        }
        x if x == SpecialWeaponType_SPC_IRON_CURTAIN as i32 => {
            fixed::construct_3(&mut rule.IronCurtainTime, value)
        }
        x if x == SpecialWeaponType_SPC_GPS as i32 => fixed::construct_3(&mut rule.GPSTime, value),
        _ => {}
    }
}
