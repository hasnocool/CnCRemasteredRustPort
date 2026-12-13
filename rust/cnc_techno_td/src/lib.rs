//! `TechnoClass` -- `TIBERIANDAWN/TECHNO.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use cnc_support::libcshim::CrtArg;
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
    use crate::fx::*;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Foreign collaborators the shipped unit calls but does not define. The C++
// side is `cpp/extracted/techno_td/technostub.cpp`; these are the same
// recorders, method for method: fixed answers (0 / false / null) and the
// stored-field reads the shipped bodies spell.
// ---------------------------------------------------------------------------

macro_rules! owner_house {
    ($name:ident) => {
        impl $name {
            pub unsafe fn owner_house(this: *const Self) -> *mut HouseClass {
                (*this).House
            }
        }
    };
}
macro_rules! owner_none {
    ($name:ident) => {
        impl $name {
            pub unsafe fn owner_house(_this: *const Self) -> *mut HouseClass {
                std::ptr::null_mut()
            }
        }
    };
}
owner_none!(AbstractClass);
owner_none!(ObjectClass);
owner_none!(MissionClass);
owner_none!(RadioClass);
owner_none!(FlasherClass);
owner_none!(StageClass);
owner_none!(CargoClass);
owner_none!(DoorClass);
owner_none!(CrewClass);
owner_none!(AnimClass);
owner_none!(BulletClass);
owner_none!(SmudgeClass);
owner_none!(TeamClass);
owner_house!(FootClass);
owner_house!(DriveClass);
owner_house!(TurretClass);
owner_house!(TarComClass);
owner_house!(UnitClass);
owner_house!(InfantryClass);
owner_house!(AircraftClass);
owner_house!(BuildingClass);

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_97((*this).Coord) as u16 as u32)) as u16
    }
    pub unsafe fn Unlimbo_4(this: *mut Self, coord: u32) -> bool {
        (*this).Coord = coord;
        (*this).set_IsInLimbo(0);
        true
    }
    pub unsafe fn Unlimbo_5(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        Self::Unlimbo_4(this, coord)
    }
    pub unsafe fn Detach_This_From_All(_target: u16, _all: bool) {}
    pub unsafe fn Revealed(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Look(_this: *mut Self, _incremental: bool) {}
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Select(_this: *mut Self, _allow_mixed: bool) -> bool {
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
    pub unsafe fn Detach(_this: *mut Self, _target: u16, _all: bool) {}
    pub unsafe fn Detach_All(_this: *mut Self, _all: bool) {}
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Can_Capture(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }
    pub unsafe fn Is_Selected_By_Player(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Techno(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Weapon_Range(_this: *const Self, _which: i32) -> i32 {
        0
    }
    pub unsafe fn Health_Ratio(_this: *const Self) -> u32 {
        0
    }
    pub unsafe fn Fire_Coord(_this: *const Self, _which: i32) -> u32 {
        (*_this).Coord
    }
    pub unsafe fn Fire_Data(_this: *const Self, _which: i32) -> FireDataType {
        FireDataType {
            Center: (*_this).Coord,
            Distance: 0,
        }
    }
    pub unsafe fn Target_Coord(_this: *const Self) -> u32 {
        (*_this).Coord
    }
    pub unsafe fn Docking_Coord(_this: *const Self) -> u32 {
        (*_this).Coord
    }
    pub unsafe fn Unselect_All_Players(_this: *mut Self) {}
    pub unsafe fn Distance_31(_this: *const Self, _object: *const AbstractClass) -> i32 {
        0
    }
    pub unsafe fn Owner(_this: *const Self) -> HousesType {
        HousesType_HOUSE_NONE
    }
}

impl MissionClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
    pub unsafe fn AI(_this: *mut Self) {}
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
}

impl RadioClass {
    pub unsafe fn Receive_Message(
        _this: *mut Self,
        _from: *mut RadioClass,
        _message: RadioMessageType,
        _param: *mut i32,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_STATIC
    }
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
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
}

impl MonoClass {
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Printf<const N: usize>(
        _this: *mut Self,
        _fmt: *const c_char,
        _args: Box<[CrtArg; N]>,
    ) {
    }
    pub unsafe fn Text_Print(_this: *mut Self, _text: *const c_char, _x: i32, _y: i32) {}
}

impl FlasherClass {
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Process(_this: *mut Self) -> bool {
        false
    }
}

impl StageClass {
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
}

impl HouseClass {
    pub unsafe fn As_Pointer(_house: HousesType) -> *mut HouseClass {
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22)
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
    pub unsafe fn Available_Money(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Spend_Money(_this: *mut Self, _money: u32) {}
    pub unsafe fn Power_Fraction(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Remap_Table(_this: *const Self, _blushing: bool, _unit: bool) -> *const u8 {
        std::ptr::null()
    }
    pub unsafe fn Tracking_Add(_this: *mut Self, _techno: *const TechnoClass) {}
    pub unsafe fn Tracking_Remove(_this: *mut Self, _techno: *const TechnoClass) {}
}

impl TechnoClass {
    pub unsafe fn Is_Selected_By_Player(_this: *const Self) -> bool {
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

impl FootClass {
    pub unsafe fn Rescue_Mission(_this: *mut Self, _tarcom: u16) -> i32 {
        0
    }
}

impl BuildingClass {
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
    pub unsafe fn construct_1(this: *mut Self, _type: BulletType) {
        (*this).Class = std::ptr::null();
        (*this).Payback = std::ptr::null_mut();
        (*this).Altitude = 0;
        (*this).Riser = 0;
        (*this).TarCom = 0;
        (*this).RTTI = RTTIType_RTTI_BULLET;
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u16) {
        (*this).TarCom = target;
    }
}

impl TriggerClass {
    pub unsafe fn Spring(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Spring_3(_this: *mut Self, _event: EventType, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Spring_4(_this: *mut Self, _event: EventType, _object: *mut ObjectClass) -> bool {
        false
    }
}

impl SuperClass {
    pub unsafe fn construct(
        this: *mut Self,
        recharge: i32,
        charging: VoxType,
        _ready: VoxType,
        impatient: VoxType,
        suspend: VoxType,
    ) {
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
        _uscan: u64,
        _iscan: u64,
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
    pub unsafe fn Width(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Height(_this: *const Self) -> i32 {
        0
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
    pub unsafe fn Is_Generally_Clear(_this: *const Self, _ignore_cloaked: bool) -> bool {
        false
    }
    pub unsafe fn Is_Clear_To_Move(
        _this: *const Self,
        _ignoreinfantry: bool,
        _ignorevehicles: bool,
    ) -> bool {
        false
    }
    pub unsafe fn Cell_Occupier(_this: *const Self) -> *mut ObjectClass {
        (*_this).OccupierPtr
    }
    pub unsafe fn Is_Visible_15(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Mapped_20(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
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
    pub unsafe fn Player_Names(_this: *mut Self, _redraw: bool) {}
    pub unsafe fn Is_Player_Names(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Coord_To_Pixel(_this: *const Self, _coord: u32, x: &mut i32, y: &mut i32) {
        *x = 0;
        *y = 0;
    }
    pub unsafe fn Sight_From(
        _this: *mut Self,
        _house: *mut HouseClass,
        _cell: i16,
        _sightrange: i32,
        _incremental: bool,
    ) {
    }
    pub unsafe fn Factory_Link(_this: *mut Self, _factory: i32, _type: RTTIType, _id: i32) {}
    pub unsafe fn Abandon_Production(_this: *mut Self, _type: RTTIType, _factory: i32) {}
    pub unsafe fn Flag_Cell(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Nearby_Location_27(_this: *mut Self, cell: i16) -> u32 {
        Cell_Coord_96(cell)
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
}

impl RegionClass {
    pub unsafe fn Adjust_Threat(this: *mut Self, threat: i32, negative: bool) {
        if negative {
            (*this).Threat -= threat as i32;
        } else {
            (*this).Threat += threat as i32;
        }
    }
}

impl GameOptionsClass {
    pub unsafe fn Normalize_Delay(_this: *mut Self, delay: i32) -> i32 {
        delay
    }
}

impl MessagesClass {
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

impl BulletTypeClass {
    pub unsafe fn As_Reference(_type: BulletType) -> *const BulletTypeClass {
        static BULLET: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        (*BULLET.get_or_init(|| {
            let b = Box::leak(Box::new(unsafe { std::mem::zeroed() }));
            b as *mut BulletTypeClass as usize
        })) as *const BulletTypeClass
    }
}

impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(_this: *mut Self, _x1: i32, _y1: i32, _x2: i32, _y2: i32, _color: i32) {
    }
    pub unsafe fn Draw_Rect(_this: *mut Self, _x1: i32, _y1: i32, _x2: i32, _y2: i32, _color: i32) {
    }
    pub unsafe fn Fill_Rect(_this: *mut Self, _x1: i32, _y1: i32, _x2: i32, _y2: i32, _color: i32) {
    }
    pub unsafe fn Remap(
        _this: *mut Self,
        _x1: i32,
        _y1: i32,
        _x2: i32,
        _y2: i32,
        _remap: *const u8,
    ) {
    }
}

impl Keyboard {
    pub unsafe fn Down(_key: KeyNumType) -> bool {
        false
    }
}

impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total_4(_this: *mut Self, _unit_type: i32) {}
}

impl CargoClass {
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        (*this).CargoHold
    }
    pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass {
        let hold = (*this).CargoHold;
        (*this).CargoHold = std::ptr::null_mut();
        (*this).Quantity = 0;
        hold
    }
}

impl ObjectTypeClass {
    pub unsafe fn Max_Pips(_this: *const Self) -> i32 {
        0
    }
}

impl SmudgeClass {
    pub unsafe fn construct_1(this: *mut Self, _type: SmudgeType, _pos: u32, _house: HousesType) {
        (*this).Coord = _pos;
        (*this).RTTI = RTTIType_RTTI_SMUDGE;
    }
}

impl TeamClass {
    pub unsafe fn Suspend_Teams(_priority: i32) {}
}

impl TechnoTypeClass {
    pub unsafe fn Occupy_List(_this: *const Self, _standing: bool) -> *const i16 {
        std::ptr::null()
    }
}

impl BuildingTypeClass {
    pub unsafe fn Legal_Placement(_this: *const Self, _pos: i16) -> i32 {
        0
    }
}

impl ObjectTypeClass {
    pub unsafe fn Dimensions(_this: *const Self, width: &mut i32, height: &mut i32) {
        *width = 0;
        *height = 0;
    }
}

impl AnimClass {
    pub unsafe fn Attach_To(_this: *mut Self, _obj: *mut ObjectClass) {}
}

impl DoorClass {
    pub unsafe fn AI(_this: *mut Self) {}
}

impl AircraftClass {
    pub unsafe fn to_AircraftType(_this: *const Self) -> AircraftType {
        AircraftType_AIRCRAFT_NONE
    }
}

impl UnitClass {
    pub unsafe fn to_UnitType(_this: *const Self) -> UnitType {
        UnitType_UNIT_NONE
    }
}

// ---------------------------------------------------------------------------
// Free-function recorders the shipped bodies spell (the C++ side is
// `technostub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn As_Building_111(_target: u16) -> *mut BuildingClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Coord_113(_target: u16) -> u32 {
    0
}
pub unsafe fn As_Object_114(_target: u16, _check_active: bool) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Target_117(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Techno_115(_target: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn Bound_109(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}
pub unsafe fn CC_Draw_Line_107(
    _x: i32,
    _y: i32,
    _x1: i32,
    _y1: i32,
    _color: u8,
    _frame: i32,
    _window: WindowNumberType,
) {
}
pub unsafe fn CC_Draw_Pip_127(
    _object: *mut ObjectClass,
    _shapefile: *const c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: ShapeFlags_Type,
    _fadingdata: *const c_void,
    _ghostdata: *const c_void,
) {
}
pub unsafe fn CC_Draw_Shape_125(
    _object: *mut ObjectClass,
    _shapefile: *const c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: ShapeFlags_Type,
    _fadingdata: *const c_void,
    _ghostdata: *const c_void,
    _scale: i32,
    _width: i32,
    _height: i32,
) {
}
pub unsafe fn CC_Draw_Shape_126(
    _object: *mut ObjectClass,
    _shape_file_name: *const c_char,
    _shapefile: *const c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: ShapeFlags_Type,
    _fadingdata: *const c_void,
    _ghostdata: *const c_void,
    _override_owner: i8,
) {
}
pub unsafe fn Cardinal_To_Fixed_124(base: u32, cardinal: u32) -> u32 {
    (base << 8) | (cardinal & 0xFF)
}
pub unsafe fn DLL_Export_Get_Input_Key_State_121(_key: KeyNumType) -> bool {
    false
}
pub unsafe fn Dir_Facing_119(facing: DirType) -> FacingType {
    (((facing as u32).wrapping_add(0x10) & 0xFF) >> 5) as FacingType
}
pub unsafe fn Direction_118(_from: u32, _to: u32) -> DirType {
    0
}
pub unsafe fn Distance_112(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Fixed_To_Cardinal_108(base: u32, _fixed: u32) -> u32 {
    base
}
pub unsafe fn On_Achievement_Event_122(
    _house: *mut HouseClass,
    _event: *const c_char,
    _value: *const c_char,
) {
}
pub unsafe fn Queue_Mission_120(
    _whom: u16,
    _mission: MissionType,
    _target: u16,
    _destination: u16,
) -> bool {
    false
}
pub unsafe fn Random_Pick_100(_min: i32, _max: i32) -> i32 {
    0
}
pub unsafe fn Random_Pick_101(_min: i32, _max: i32) -> i32 {
    0
}
pub unsafe fn Sound_Effect_123(_sound: i32, _coord: u32) {}
pub unsafe fn Target_Legal_110(_target: u16) -> bool {
    false
}

/// Free functions the generated bodies call, re-exported into the module.
pub mod fx {
    pub use super::{
        As_Building_111, As_Coord_113, As_Object_114, As_Target_117, As_Techno_115, Bound_109,
        CC_Draw_Line_107, CC_Draw_Pip_127, CC_Draw_Shape_125, CC_Draw_Shape_126,
        Cardinal_To_Fixed_124, DLL_Export_Get_Input_Key_State_121, Dir_Facing_119, Direction_118,
        Distance_112, Fixed_To_Cardinal_108, On_Achievement_Event_122, Queue_Mission_120,
        Random_Pick_100, Random_Pick_101, Sound_Effect_123, Target_Legal_110,
    };
}

// ---------------------------------------------------------------------------
// The typed wrapper and C ABI the differential harness drives. The C++ side
// is `cpp/harness/techno_td_diff.cpp` over `techno.cpp` + `technostub.cpp`;
// every entry below calls the same shipped body on both sides.
// ---------------------------------------------------------------------------

/// A techno with the shipped constructor applied (`TECHNO.CPP:897`).
pub struct Techno {
    pub raw: TechnoClass,
}

impl Techno {
    pub fn new(house: HousesType) -> Self {
        let mut raw: TechnoClass = unsafe { std::mem::zeroed() };
        unsafe { TechnoClass::construct_1(&mut raw, house) };
        Techno { raw }
    }
}

/// A techno type with the shipped constructor applied (`TECHNO.CPP:147`).
pub struct TechnoType {
    pub raw: TechnoTypeClass,
}

#[allow(clippy::too_many_arguments)]
impl TechnoType {
    pub fn new(
        name: i32,
        ininame: *const c_char,
        level: u8,
        pre: i32,
        is_leader: bool,
        is_scanner: bool,
        is_nominal: bool,
        is_transporter: bool,
        is_flammable: bool,
        is_crushable: bool,
        is_stealthy: bool,
        is_selectable: bool,
        is_legal_target: bool,
        is_insignificant: bool,
        is_immune: bool,
        is_theater: bool,
        is_twoshooter: bool,
        is_turret_equipped: bool,
        is_repairable: bool,
        is_buildable: bool,
        is_crew: bool,
        ammo: i32,
        strength: u16,
        maxspeed: MPHType,
        sightrange: i32,
        cost: i32,
        scenario: i32,
        risk: i32,
        reward: i32,
        ownable: i32,
        primary: WeaponType,
        secondary: WeaponType,
        armor: ArmorType,
    ) -> Self {
        let mut raw: TechnoTypeClass = unsafe { std::mem::zeroed() };
        unsafe {
            TechnoTypeClass::construct(
                &mut raw,
                name,
                ininame,
                level,
                pre,
                is_leader,
                is_scanner,
                is_nominal,
                is_transporter,
                is_flammable,
                is_crushable,
                is_stealthy,
                is_selectable,
                is_legal_target,
                is_insignificant,
                is_immune,
                is_theater,
                is_twoshooter,
                is_turret_equipped,
                is_repairable,
                is_buildable,
                is_crew,
                ammo,
                strength,
                maxspeed,
                sightrange,
                cost,
                scenario,
                risk,
                reward,
                ownable,
                primary,
                secondary,
                armor,
            )
        };
        TechnoType { raw }
    }
}

#[no_mangle]
pub extern "C" fn cnc_techno_td_new(house: i32) -> *mut Techno {
    Box::into_raw(Box::new(Techno::new(house as HousesType)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_destroy(techno: *mut Techno) {
    drop(Box::from_raw(techno));
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn cnc_techno_td_new_type(
    name: i32,
    ininame: *const c_char,
    level: u8,
    pre: i32,
    is_leader: bool,
    is_scanner: bool,
    is_nominal: bool,
    is_transporter: bool,
    is_flammable: bool,
    is_crushable: bool,
    is_stealthy: bool,
    is_selectable: bool,
    is_legal_target: bool,
    is_insignificant: bool,
    is_immune: bool,
    is_theater: bool,
    is_twoshooter: bool,
    is_turret_equipped: bool,
    is_repairable: bool,
    is_buildable: bool,
    is_crew: bool,
    ammo: i32,
    strength: u16,
    maxspeed: MPHType,
    sightrange: i32,
    cost: i32,
    scenario: i32,
    risk: i32,
    reward: i32,
    ownable: i32,
    primary: WeaponType,
    secondary: WeaponType,
    armor: ArmorType,
) -> *mut TechnoType {
    Box::into_raw(Box::new(TechnoType::new(
        name,
        ininame,
        level,
        pre,
        is_leader,
        is_scanner,
        is_nominal,
        is_transporter,
        is_flammable,
        is_crushable,
        is_stealthy,
        is_selectable,
        is_legal_target,
        is_insignificant,
        is_immune,
        is_theater,
        is_twoshooter,
        is_turret_equipped,
        is_repairable,
        is_buildable,
        is_crew,
        ammo,
        strength,
        maxspeed,
        sightrange,
        cost,
        scenario,
        risk,
        reward,
        ownable,
        primary,
        secondary,
        armor,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_destroy_type(ty: *mut TechnoType) {
    drop(Box::from_raw(ty));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_classof(techno: *mut Techno, ty: *const TechnoType) {
    (*techno).raw.ClassOf = ty as *const ObjectTypeClass;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_make_house(houses: i32) -> *mut HouseClass {
    let mut house_type: HouseTypeClass = std::mem::zeroed();
    house_type.House = houses as HousesType;
    let house_type_ptr = Box::leak(Box::new(house_type));
    let mut house: HouseClass = std::mem::zeroed();
    house.Class = house_type_ptr;
    Box::into_raw(Box::new(house))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_destroy_house(house: *mut HouseClass) {
    drop(Box::from_raw(house));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_player_ptr(house: *mut HouseClass) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_22) = house;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_game_to_play(value: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21) = value as GameEnum;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_weapon(index: i32, attack: u8, range: i32, rof: u8) {
    let weapons = std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_25);
    weapons[index as usize].Attack = attack;
    weapons[index as usize].Range = range;
    weapons[index as usize].ROF = rof;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_house_fields(
    house: *mut HouseClass,
    is_human: u32,
    is_active: u32,
    difficulty: i32,
    iq: i32,
    rof_bias: f32,
    power: i32,
    drain: i32,
) {
    (*house).set_IsHuman(is_human);
    (*house).set_IsActive(is_active);
    (*house).Difficulty = difficulty as DiffType;
    (*house).IQ = iq;
    (*house).ROFBias = rof_bias;
    (*house).Power = power;
    (*house).Drain = drain;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_rule_diff(index: i32, slowdown: u32) {
    let rule = std::cell::LazyCell::force_mut(&mut *&raw mut Rule_37);
    rule.Diff[index as usize].set_IsBuildSlowdown(slowdown);
    rule.MaxIQ = 4;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_ammo(techno: *const Techno) -> i32 {
    (*techno).raw.Ammo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_arm(techno: *const Techno) -> i32 {
    (*techno).raw.Arm as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_cloak(techno: *const Techno) -> i32 {
    (*techno).raw.Cloak as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_tarcom(techno: *const Techno) -> i32 {
    (*techno).raw.TarCom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_suspended_tarcom(techno: *const Techno) -> i32 {
    (*techno).raw.SuspendedTarCom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_archive_target(techno: *const Techno) -> i32 {
    (*techno).raw.ArchiveTarget as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_house_nonnull(techno: *const Techno) -> i32 {
    if (*techno).raw.House.is_null() {
        0
    } else {
        1
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_is_owned_by_player(techno: *const Techno) -> u32 {
    (*techno).raw.get_IsOwnedByPlayer()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_is_lemon(techno: *const Techno) -> u32 {
    (*techno).raw.get_IsALemon()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_is_discovered_by_player(techno: *const Techno) -> u32 {
    (*techno).raw.get_IsDiscoveredByPlayer()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_mask(techno: *const Techno) -> u32 {
    (*techno).raw.IsDiscoveredByPlayerMask
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_line_count(techno: *const Techno) -> i32 {
    (*techno).raw.LineCount
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_purchase_price(techno: *const Techno) -> i32 {
    (*techno).raw.PurchasePrice
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_cloak_stage(techno: *const Techno) -> i32 {
    (*techno).raw.CloakingDevice.Stage as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_primary_facing(techno: *const Techno) -> i32 {
    FacingClass::Current(&raw const (*techno).raw.PrimaryFacing) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_cloak(techno: *mut Techno, value: i32) {
    (*techno).raw.Cloak = value as CloakType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_owner(techno: *const Techno) -> i32 {
    (&(*techno).raw).Owner() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_is_techno(techno: *const Techno) -> bool {
    TechnoClass::Is_Techno(&raw const (*techno).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_risk(techno: *const Techno) -> i32 {
    TechnoClass::Risk(&raw const (*techno).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_value(techno: *const Techno) -> i32 {
    TechnoClass::Value(&raw const (*techno).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_rearm_delay(techno: *const Techno, second: bool) -> i32 {
    TechnoClass::Rearm_Delay(&raw const (*techno).raw, second)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_ownable(techno: *const Techno) -> i32 {
    TechnoClass::Get_Ownable(&raw const (*techno).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_tiberium_load(techno: *const Techno) -> i32 {
    TechnoClass::Tiberium_Load(&raw const (*techno).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_pip_count(techno: *const Techno) -> i32 {
    TechnoClass::Pip_Count(&raw const (*techno).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_fire_direction(techno: *const Techno) -> i32 {
    TechnoClass::Fire_Direction(&raw const (*techno).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_is_cloaked_houses(
    techno: *const Techno,
    house: i32,
) -> bool {
    TechnoClass::Is_Cloaked_53(&raw const (*techno).raw, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_is_discovered_by_player(
    techno: *const Techno,
    player: *mut HouseClass,
) -> bool {
    TechnoClass::Is_Discovered_By_Player(&raw const (*techno).raw, player)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_set_discovered_by_player(
    techno: *mut Techno,
    player: *mut HouseClass,
) {
    TechnoClass::Set_Discovered_By_Player(&mut (*techno).raw, player)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_clear_discovered(techno: *mut Techno) {
    TechnoClass::Clear_Discovered_By_Players(&mut (*techno).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_is_owned_by_player(
    techno: *const Techno,
    player: *mut HouseClass,
) -> bool {
    TechnoClass::Is_Owned_By_Player(&raw const (*techno).raw, player)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_cost_of(ty: *const TechnoType) -> i32 {
    TechnoTypeClass::Cost_Of(&raw const (*ty).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_raw_cost(ty: *const TechnoType) -> i32 {
    TechnoTypeClass::Raw_Cost(&raw const (*ty).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_repair_cost(ty: *const TechnoType) -> i32 {
    TechnoTypeClass::Repair_Cost(&raw const (*ty).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_repair_step(ty: *const TechnoType) -> i32 {
    TechnoTypeClass::Repair_Step(&raw const (*ty).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_type_get_ownable(ty: *const TechnoType) -> i32 {
    TechnoTypeClass::Get_Ownable(&raw const (*ty).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_max_passengers(ty: *const TechnoType) -> i32 {
    TechnoTypeClass::Max_Passengers(&raw const (*ty).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_time_to_build(ty: *const TechnoType, house: i32) -> i32 {
    TechnoTypeClass::Time_To_Build(&raw const (*ty).raw, house as HousesType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_cameo_is_null(ty: *const TechnoType) -> i32 {
    if TechnoTypeClass::Get_Cameo_Data(&raw const (*ty).raw).is_null() {
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_legal_placement(ty: *const TechnoType, cell: i32) -> i32 {
    TechnoTypeClass::Legal_Placement(&raw const (*ty).raw, cell as i16)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_cost(ty: *const TechnoType) -> i32 {
    (*ty).raw.Cost
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_pre(ty: *const TechnoType) -> i32 {
    (*ty).raw.Pre
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_level(ty: *const TechnoType) -> i32 {
    (*ty).raw.Level as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_scenario(ty: *const TechnoType) -> i32 {
    (*ty).raw.Scenario as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_sightrange(ty: *const TechnoType) -> i32 {
    (*ty).raw.SightRange
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_maxammo(ty: *const TechnoType) -> i32 {
    (*ty).raw.MaxAmmo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_primary(ty: *const TechnoType) -> i32 {
    (*ty).raw.Primary as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_secondary(ty: *const TechnoType) -> i32 {
    (*ty).raw.Secondary as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_risk_field(ty: *const TechnoType) -> i32 {
    (*ty).raw.Risk
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_reward(ty: *const TechnoType) -> i32 {
    (*ty).raw.Reward
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_ownable_field(ty: *const TechnoType) -> i32 {
    (*ty).raw.Ownable as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_is_transporter(ty: *const TechnoType) -> u32 {
    (*ty).raw.get_IsTransporter()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_is_buildable(ty: *const TechnoType) -> u32 {
    (*ty).raw.get_IsBuildable()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_name(ty: *const TechnoType) -> i32 {
    (*ty).raw.Name
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_td_get_maxstrength(ty: *const TechnoType) -> i32 {
    (*ty).raw.MaxStrength as i32
}
