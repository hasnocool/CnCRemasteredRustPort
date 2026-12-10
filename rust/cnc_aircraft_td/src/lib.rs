//! `UnitClass` -- `TIBERIANDAWN/UNIT.CPP`, translated.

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
// side is `cpp/extracted/unit_td/unitstub.cpp`; these are the same
// recorders, method for method: fixed answers (0 / false / null) and the
// stored-field reads the shipped bodies spell.
// ---------------------------------------------------------------------------

macro_rules! owner_house {
    ($t:ty) => {
        impl $t {
            pub unsafe fn Owner(&self) -> HousesType {
                if self.House.is_null() {
                    HousesType_HOUSE_NONE
                } else {
                    (*(*self.House).Class).House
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
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_84((*this).Coord) as u16 as u32)) as u16
    }
    pub unsafe fn Unlimbo_4(this: *mut Self, coord: u32) -> bool {
        (*this).Coord = coord;
        (*this).IsInLimbo = 0;
        true
    }
    pub unsafe fn Unlimbo_5(this: *mut Self, coord: u32, _dir: DirType) -> bool {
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
        _damage: *mut i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut TechnoClass,
        _force: bool,
    ) -> u8 {
        0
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
    pub unsafe fn Transmit_Message_12(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut TechnoClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_13(_this: *mut Self, _message: RadioMessageType) -> i32 {
        0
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
    pub unsafe fn construct_1(this: *mut Self, _type: AnimType, coord: u32, _a: i32, _b: i32) {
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
    pub unsafe fn Spring_4(
        _this: *mut Self,
        _event: EventType,
        _house: HousesType,
        _value: i32,
    ) -> bool {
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
        (*this).IsPresent = 0;
        (*this).IsOneTime = 0;
        (*this).IsReady = 0;
        (*this).IsSuspended = 0;
        (*this).OldStage = 0;
        (*this).SuspendTime = 0;
        (*this).VoxRecharge = VoxType_VOX_NONE;
        (*this).VoxCharging = charging;
        (*this).VoxImpatient = impatient;
        (*this).VoxSuspend = suspend;
        (*this).RechargeTime = recharge;
    }
    pub unsafe fn Suspend(this: *mut Self, on: bool) -> bool {
        (*this).IsSuspended = on as u32;
        on
    }
    pub unsafe fn Enable(this: *mut Self, _onetime: bool, _player: bool, _quiet: bool) -> bool {
        (*this).IsPresent = 1;
        true
    }
    pub unsafe fn Forced_Charge(_this: *mut Self, _player: bool) {}
    pub unsafe fn AI(_this: *mut Self, _player: bool) -> bool {
        false
    }
    pub unsafe fn Remove(this: *mut Self, _forced: bool) -> bool {
        (*this).IsPresent = 0;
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
        (*this).IsActive = 1;
        false
    }
    pub unsafe fn Suspend(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Abandon(this: *mut Self) -> bool {
        (*this).IsActive = 0;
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
    pub unsafe fn Factory_Link(_this: *mut Self, _factory: i32, _type: RTTIType, _id: i32) {}
    pub unsafe fn Abandon_Production(_this: *mut Self, _type: RTTIType, _factory: i32) {}
    pub unsafe fn Flag_Cell(_this: *mut Self, _cell: i16) {}
    pub unsafe fn Nearby_Location_27(_this: *mut Self, cell: i16) -> u32 {
        Cell_Coord_83(cell)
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
            (*this).Threat -= threat as i64;
        } else {
            (*this).Threat += threat as i64;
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

// ---------------------------------------------------------------------------
// Free-function recorders the shipped bodies spell (the C++ side is
// `unitstub.cpp`).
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
        cnc_strcat, rand_169, stricmp_136, strtok_113, strtok_171, strtok_207, Adjacent_Cell_139,
        Adjacent_Cell_152, Adjacent_Cell_156, Adjacent_Cell_186, As_Building_53, As_Cell_105,
        As_Cell_154, As_Coord_152, As_Movement_Coord_158, As_Target_125, As_Target_157,
        As_Target_159, As_Target_167, As_Techno_118, As_Unit_104, Base_Is_Attacked_150, Bound_127,
        Bound_151, CC_Draw_Shape_134, CC_Draw_Shape_194, CC_Draw_Shape_197, Cardinal_To_Fixed_160,
        Cardinal_To_Fixed_94, Cell_Coord_83, Coord_Add_128, Coord_Add_187, Coord_Cell_84,
        Coord_Scatter_150, Coord_Snap_176, Coord_Spillage_List_132, Create_Air_Reinforcement_128,
        Create_Special_Reinforcement_100, Death_Announcement_145, Dir_Diff_153, Dir_Facing_130,
        Dir_Facing_195, Direction8_160, Direction_149, Direction_150, Direction_151, Direction_153,
        Direction_176, Distance_143, Explosion_Damage_137, Explosion_Damage_147, Facing_Dir_129,
        Facing_Dir_133, Facing_Dir_190, Facing_To_32_133, Facing_To_32_192, Fetch_Techno_Type_122,
        Fixed_To_Cardinal_127, Fixed_To_Cardinal_159, Get_Build_Frame_Count_158,
        Get_Build_Frame_Height_138, IRandom_98, Logic_Switch_Player_Context_96,
        MPlayerID_To_ColorIndex_135, Move_Point_196, Name_From_Source_115,
        On_Achievement_Event_129, On_Defeated_Message_134, On_Message_103, On_Ping_130,
        Queue_Mission_198, Recalculate_Placement_Distances_107, Scan_Place_Object_99,
        Shake_The_Screen_148, Sidebar_Glyphx_Abandon_Production_124, Sidebar_Glyphx_Add_106,
        Sidebar_Glyphx_Factory_Link_123, Sim_Random_Pick_141, Sim_Random_Pick_200,
        Sound_Effect_126, Sound_Effect_131, Sound_Effect_142, Sound_Effect_146, Sound_Effect_201,
        Sound_Effect_204, Source_From_Name_112, Speak_101, Speak_108, Speak_109, Speak_161,
        Speak_168, Target_Legal_149, Target_Legal_155, Target_Legal_97, Text_String_102,
        Unselect_All_132, Validate_Error_161, Validate_Error_205, Validate_Error_95,
        WWGetPrivateProfileInt_110, WWGetPrivateProfileString_111, WWGetPrivateProfileString_170,
        WWGetPrivateProfileString_206, WWWritePrivateProfileInt_114,
        WWWritePrivateProfileString_116, WWWritePrivateProfileString_173,
        WWWritePrivateProfileString_209, XYP_Coord_149, XYP_Coord_188,
    };
}

// ---------------------------------------------------------------------------
// Unit-closure recorders (mirroring `unitstub.cpp` method for method).
// ---------------------------------------------------------------------------

impl AbstractClass {
    pub unsafe fn Delete_This(_this: *mut Self) {}
    pub unsafe fn Set_Active(_this: *mut Self) {}
}

impl ObjectClass {
    pub unsafe fn Class_Of(_this: *const Self) -> *const TechnoTypeClass {
        static DUMMY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *DUMMY.get_or_init(|| {
            Box::leak(Box::new(unsafe { std::mem::zeroed() })) as *const TechnoTypeClass as usize
        }) as *const TechnoTypeClass
    }
    pub unsafe fn Mark(_this: *const Self, _mark: MarkType) {}
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16, _facing: FacingType) -> MoveType {
        0
    }
    pub unsafe fn Unlimbo_9(_this: *mut Self, _coord: u32, _dir: DirType) -> bool {
        false
    }
}

impl MissionClass {
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Mission_From_Name(_name: *const c_char) -> MissionType {
        0
    }
    pub unsafe fn Mission_Name(_mission: MissionType) -> *const c_char {
        c"".as_ptr()
    }
    pub unsafe fn Mission_Attack(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Enter(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Guard(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Hunt(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Mission_Move(_this: *mut Self) -> i32 {
        0
    }
}

impl RadioClass {
    pub unsafe fn Contact_With_Whom(_this: *const Self) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn In_Radio_Contact(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Something_Attached(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Receive_Message(
        _this: *mut Self,
        _from: *mut RadioClass,
        _message: RadioMessageType,
        _param: *mut i64,
    ) -> RadioMessageType {
        0
    }
}

impl TechnoClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn As_Building_53(_target: u16, _check_active: bool) -> *mut BuildingClass {
        std::ptr::null_mut()
    }
    pub unsafe fn As_Techno_15(_target: u16, _check_active: bool) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Assign_Destination(_this: *mut Self, _destination: u16) {}
    pub unsafe fn Assign_Target(_this: *mut Self, _target: u16) {}
    pub unsafe fn Attach(_this: *mut Self, _techno: *mut ObjectClass) {}
    pub unsafe fn Attached_Object(_this: *mut Self) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16, _facing: FacingType) -> MoveType {
        0
    }
    pub unsafe fn Can_Fire(_this: *const Self, _target: u16, _which: i32) -> FireErrorType {
        0
    }
    pub unsafe fn Can_Player_Fire(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Close_Door(_this: *mut Self, _a: i32, _b: i32) {}
    pub unsafe fn Crew_Type(_this: *const Self) -> InfantryType {
        0
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Detach_Object(_this: *mut Self) -> *mut FootClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Distance_50(_this: *const Self, _other: *const AbstractClass) -> i32 {
        0
    }
    pub unsafe fn Distance_76(_this: *mut Self, _other: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Door_Stage(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Draw_It(_this: *mut Self, _x: i32, _y: i32, _window: WindowNumberType) {}
    pub unsafe fn Fetch_Rate(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Fetch_Stage(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Find_Docking_Bay(
        _this: *const Self,
        _type: StructType,
        _check: bool,
    ) -> *mut BuildingClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Health_Ratio(_this: *const Self) -> u32 {
        0
    }
    pub unsafe fn In_Range_14(_this: *mut Self, _target: u16, _unused: i32) -> bool {
        false
    }
    pub unsafe fn Is_Door_Closed(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Is_Door_Open(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Is_Door_Opening(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Is_Owned_By_Player(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Selected_By_Player(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Techno(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Kill_Cargo(_this: *mut Self, _source: *mut TechnoClass) {}
    pub unsafe fn Limbo(_this: *mut Self) -> bool {
        (*_this).IsInLimbo = 1;
        true
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        true
    }
    pub unsafe fn Open_Door(_this: *mut Self, _a: i32, _b: i32) {}
    pub unsafe fn Rearm_Delay(_this: *const Self, _forced: bool) -> i32 {
        0
    }
    pub unsafe fn Record_The_Kill(_this: *mut Self, _source: *mut TechnoClass) {}
    pub unsafe fn Revealed(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Set_Rate(_this: *mut Self, _rate: i32) {}
    pub unsafe fn Set_Stage(_this: *mut Self, _stage: i32) {}
    pub unsafe fn Techno_Draw_Object(
        _this: *mut Self,
        _shapefile: *const std::ffi::c_void,
        _shapenum: i32,
        _x: i32,
        _y: i32,
        _window: WindowNumberType,
    ) {
    }
    pub unsafe fn Transmit_Message_19(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut RadioClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_20(_this: *mut Self, _message: RadioMessageType) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_51(
        _this: *mut Self,
        _message: RadioMessageType,
        _param: i64,
        _source: *mut RadioClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_52(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut TechnoClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Unselect(_this: *mut Self) {}
    pub unsafe fn Visual_Character(_this: *mut Self, _raw: bool) -> VisualType {
        0
    }
    pub unsafe fn What_Action_36(_this: *const Self, _object: *mut ObjectClass) -> ActionType {
        0
    }
    pub unsafe fn What_Action_37(_this: *const Self, _cell: i16) -> ActionType {
        0
    }
}

impl FootClass {
    pub unsafe fn Do_Shimmer(_this: *mut Self) {}
    pub unsafe fn Do_Turn(_this: *mut Self, _dir: DirType) {}
    pub unsafe fn Exit_Map(_this: *mut Self) {}
    pub unsafe fn Head_To_Coord(_this: *mut Self) -> u32 {
        (*_this).HeadToCoord
    }
    pub unsafe fn How_Many(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Is_Infantry(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Look(_this: *mut Self, _incremental: bool) {}
    pub unsafe fn Mark_Track(_this: *mut Self, _coord: u32, _mark: MarkType) {}
    pub unsafe fn Overrun_Square(_this: *mut Self, _cell: i16, _threaten: bool) {}
    pub unsafe fn Scatter_3(_this: *mut Self, _where: u32, _follow: bool) {}
    pub unsafe fn Scatter_4(_this: *mut Self, _where: u32, _follow: bool) {}
    pub unsafe fn Select(_this: *mut Self) {}
    pub unsafe fn Set_Speed(_this: *mut Self, _speed: i32) {}
    pub unsafe fn Tiberium_Load_16(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Tiberium_Load_17(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Tiberium_Load_18(_this: *mut Self) -> bool {
        false
    }
}

impl DriveClass {
    pub unsafe fn Force_Track(_this: *mut Self, _track: i32, _coord: u32) {}
}

impl TarComClass {
    pub unsafe fn Active_Click_With_3(
        _this: *mut Self,
        _action: ActionType,
        _object: *mut ObjectClass,
    ) {
    }
    pub unsafe fn Active_Click_With_4(_this: *mut Self, _action: ActionType, _cell: i16) {}
    pub unsafe fn Can_Player_Move(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _center: bool) {}
    pub unsafe fn Player_Assign_Mission(
        _this: *mut Self,
        _mission: MissionType,
        _target: u16,
        _destination: u16,
    ) {
    }
    pub unsafe fn Remap_Table(_this: *mut Self) -> *const std::ffi::c_void {
        std::ptr::null()
    }
    pub unsafe fn Start_Driver(_this: *mut Self, _coord: *mut u32) -> bool {
        false
    }
    pub unsafe fn Stop_Driver(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Stun(_this: *mut Self) {}
    pub unsafe fn Target_Something_Nearby(_this: *mut Self, _threat: ThreatType) -> u16 {
        0
    }
}

impl HouseClass {
    pub unsafe fn As_Pointer(_house: HousesType) -> *mut HouseClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Check_Pertinent_Structures(_this: *mut Self) {}
    pub unsafe fn Flag_Attach_20(_this: *mut Self, _techno: *mut UnitClass) -> bool {
        false
    }
    pub unsafe fn Flag_Attach_21(_this: *mut Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Flag_Remove_23(_this: *mut Self, _target: u16, _all: bool) -> bool {
        false
    }
    pub unsafe fn Flag_To_Die(_this: *mut Self) {}
    pub unsafe fn Is_Ally_10(_this: *const Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Is_Ally_11(_this: *const Self, _object: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Remap_Table(
        _this: *mut Self,
        _blushing: bool,
        _fake: bool,
    ) -> *const std::ffi::c_void {
        std::ptr::null()
    }
    pub unsafe fn Tracking_Add(_this: *mut Self, _techno: *mut TechnoClass) {}
}

impl BuildingClass {
    pub unsafe fn construct_1(_this: *mut Self, _type: StructType, _house: HousesType) {
        (*_this).RTTI = RTTIType_RTTI_BUILDING;
        (*_this).Class = std::ptr::null();
    }
    pub unsafe fn Nearby_Location(_this: *const Self, _techno: *mut TechnoClass) -> u32 {
        0
    }
    pub unsafe fn Unlimbo(_this: *mut Self, _coord: u32) -> bool {
        false
    }
    pub unsafe fn operator_eq(_this: *const Self, type_: StructType) -> bool {
        !(*_this).Class.is_null() && (*(*_this).Class).Type == type_
    }
    pub unsafe fn operator_ne(_this: *const Self, type_: StructType) -> bool {
        !unsafe { Self::operator_eq(_this, type_) }
    }
}

impl InfantryClass {
    pub unsafe fn construct_1(_this: *mut Self, _type: InfantryType, _house: HousesType) {
        (*_this).RTTI = RTTIType_RTTI_INFANTRY;
        (*_this).Class = std::ptr::null();
    }
}

impl AnimClass {
    pub unsafe fn Attach_To_5(_this: *mut Self, _techno: *mut TechnoClass) {}
}

impl TriggerClass {
    pub unsafe fn As_Pointer(_name: *const c_char) -> *mut TriggerClass {
        std::ptr::null_mut()
    }
}

impl CellClass {
    pub unsafe fn Cell_Occupier(_this: *const Self) -> *mut ObjectClass {
        (*_this).OccupierPtr
    }
    pub unsafe fn Cell_Unit(_this: *const Self) -> *mut UnitClass {
        (*_this).OccupierPtr as *mut UnitClass
    }
    pub unsafe fn Is_Visible(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Land_Type(_this: *const Self) -> LandType {
        (*_this).Land
    }
    pub unsafe fn Reduce_Tiberium(_this: *mut Self, _amount: i32) -> i32 {
        0
    }
}

impl MapClass {
    pub unsafe fn Calculated_Cell(
        _this: *const Self,
        _source: SourceType,
        _house: HousesType,
    ) -> i16 {
        0
    }
    pub unsafe fn Coord_To_Pixel(
        _this: *const Self,
        _coord: u32,
        _x: *mut i32,
        _y: *mut i32,
    ) -> bool {
        false
    }
    pub unsafe fn Nearby_Location_28(_this: *mut Self, _cell: i16) -> u32 {
        0
    }
    pub unsafe fn Sight_From(
        _this: *mut Self,
        _house: *mut HouseClass,
        _cell: i16,
        _sightrange: i32,
        _fake: bool,
    ) {
    }
}

impl UnitTypeClass {
    pub unsafe fn Get_Image_Data(_this: *const Self) -> *const std::ffi::c_void {
        (*_this).ImageData
    }
    pub unsafe fn Max_Passengers(_this: *const Self) -> i32 {
        0
    }
}

// ---------------------------------------------------------------------------
// Free-function recorders the unit bodies spell (suffixed names match the
// generated calls; bodies mirror `unitstub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn Adjacent_Cell_139(_coord: u32, _facing: FacingType) -> i16 {
    0
}
pub unsafe fn Adjacent_Cell_152(_cell: i16, _facing: FacingType) -> i16 {
    0
}
pub unsafe fn Adjacent_Cell_156(_coord: u32, _dir: DirType) -> i16 {
    0
}
pub unsafe fn As_Target_157(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Target_159(coord: u32) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (((coord >> 8) & 0xFF) | ((coord >> 26) & 0x3F)) as u32)
        as u16
}
pub unsafe fn Base_Is_Attacked_150(_source: *mut TechnoClass) -> bool {
    false
}
pub unsafe fn CC_Draw_Shape_134(
    _object: *const ObjectClass,
    _name: *const c_char,
    _shapefile: *const std::ffi::c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: i32,
    _fadingdata: *const std::ffi::c_void,
    _ghostdata: i32,
    _remapcolor: i32,
) {
}
pub unsafe fn Coord_Add_128(coord: u32, add: i64) -> u32 {
    coord.wrapping_add(add as u32)
}
pub unsafe fn Coord_Spillage_List_132(_coord: u32, _size: i32) -> *const i16 {
    static LIST: [i16; 1] = [-1];
    LIST.as_ptr()
}
pub unsafe fn Death_Announcement_145(_source: *mut TechnoClass) {}
pub unsafe fn Dir_Diff_153(_from: DirType, _to: DirType) -> i32 {
    0
}
pub unsafe fn Dir_Facing_130(dir: DirType) -> FacingType {
    (dir >> 5) as FacingType
}
pub unsafe fn Direction8_160(_from: u32, _to: u32) -> DirType {
    0
}
pub unsafe fn Direction_151(_object: *const ObjectClass) -> DirType {
    0
}
pub unsafe fn Direction_176(_cell: i16) -> DirType {
    0
}
pub unsafe fn Explosion_Damage_147(
    _coord: u32,
    _damage: i32,
    _source: *mut TechnoClass,
    _warhead: WarheadType,
) -> i32 {
    0
}
pub unsafe fn Facing_Dir_129(facing: i32) -> DirType {
    facing as DirType
}
pub unsafe fn Facing_To_32_133(facing: DirType) -> i32 {
    static FACING32: [u8; 256] = [
        0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3,
        3, 3, 3, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7,
        8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11,
        11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 14, 14,
        14, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16,
        16, 17, 17, 17, 17, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19,
        19, 19, 19, 19, 19, 19, 20, 20, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 22, 22, 22, 22,
        22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 24, 24, 24, 24, 25, 25, 25, 25, 25, 25,
        25, 26, 26, 26, 26, 26, 26, 26, 27, 27, 27, 27, 27, 27, 27, 28, 28, 28, 28, 28, 28, 28, 28,
        29, 29, 29, 29, 29, 29, 29, 29, 30, 30, 30, 30, 30, 30, 30, 30, 30, 31, 31, 31, 31, 31, 31,
        31, 31, 31, 0, 0, 0, 0, 0, 0,
    ];
    FACING32[facing as usize] as i32
}
pub unsafe fn Fixed_To_Cardinal_127(_cardinal: i32, _fixed: i32) -> i32 {
    0
}
pub unsafe fn Get_Build_Frame_Count_158(_dataptr: *const std::ffi::c_void) -> i32 {
    0
}
pub unsafe fn Get_Build_Frame_Height_138(_dataptr: *const std::ffi::c_void) -> i32 {
    0
}
pub unsafe fn Shake_The_Screen_148(_amount: i32, _house: HousesType) {}
pub unsafe fn Sim_Random_Pick_141(min: i32, _max: i32) -> i32 {
    min
}
pub unsafe fn Sound_Effect_142(_sound: i32, _volume: i32, _priority: i32) {}
pub unsafe fn Sound_Effect_146(_sound: i32, _coord: u32) {}
pub unsafe fn Speak_168(_vox: VoxType) {}
pub unsafe fn Target_Legal_155(_target: u16) -> bool {
    false
}
pub unsafe fn Validate_Error_161(_name: *const c_char) {}
pub unsafe fn WWGetPrivateProfileString_170(
    _section: *const c_char,
    _entry: *const c_char,
    def: *const c_char,
    buffer: *mut c_char,
    size: i32,
    _profile: *mut c_char,
) -> *mut c_char {
    if !buffer.is_null() && size > 0 {
        let src = if def.is_null() { c"".as_ptr() } else { def };
        let mut i = 0usize;
        while (i as i32) < size - 1 && *src.add(i) != 0 {
            *buffer.add(i) = *src.add(i);
            i += 1;
        }
        *buffer.add((size - 1) as usize) = 0;
    }
    buffer
}
pub unsafe fn WWWritePrivateProfileString_173(
    _section: *const c_char,
    _entry: *const c_char,
    _value: *const c_char,
    _profile: *mut c_char,
) -> bool {
    true
}
pub unsafe fn XYP_Coord_149(x: i32, y: i32) -> u32 {
    ((x << 8) | (y & 0xFF)) as u32
}
pub unsafe fn rand_169() -> i32 {
    0
}
static mut STRTOK_STATE_171: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_171(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    if !string.is_null() {
        STRTOK_STATE_171 = string;
    }
    if STRTOK_STATE_171.is_null() {
        return std::ptr::null_mut();
    }
    let start = STRTOK_STATE_171;
    let mut p = start;
    while *p != 0 {
        let mut q = delimiters;
        let mut found = false;
        while *q != 0 {
            if *p == *q {
                found = true;
                break;
            }
            q = q.add(1);
        }
        if found {
            break;
        }
        p = p.add(1);
    }
    if *p == 0 {
        STRTOK_STATE_171 = std::ptr::null_mut();
        return start;
    }
    *p = 0;
    STRTOK_STATE_171 = p.add(1);
    start
}

impl BulletTypeClass {
    pub unsafe fn As_Reference(_type: BulletType) -> *const BulletTypeClass {
        static DUMMY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *DUMMY.get_or_init(|| {
            Box::leak(Box::new(unsafe { std::mem::zeroed() })) as *const BulletTypeClass as usize
        }) as *const BulletTypeClass
    }
}

impl MonoClass {
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Print(_this: *mut Self, _fmt: *const c_char, _args: Box<[libcshim::CrtArg]>) {}
    pub unsafe fn Printf(_this: *mut Self, _fmt: *const c_char, _args: Box<[libcshim::CrtArg]>) {}
}

impl CargoClass {
    pub unsafe fn Debug_Dump(_mono: *mut MonoClass) {}
}

impl MixFileClass {
    pub unsafe fn Retrieve(_name: *const c_char) -> *const std::ffi::c_void {
        std::ptr::null()
    }
}

impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total_4(_this: *mut Self, _id: i32) {}
}

pub unsafe fn Coord_Cell_84(coord: u32) -> i16 {
    (((coord >> 8) & 0xFF) | ((coord >> 26) & 0x3F)) as i16
}
pub unsafe fn Cell_Coord_83(cell: i16) -> u32 {
    let x = ((cell as u16) & 0x3F) as u32;
    let y = (((cell as u16) >> 6) & 0x3F) as u32;
    ((x & 0xFFFF) << 16) | (y & 0xFFFF)
}

// ---------------------------------------------------------------------------
// aircraft_td recorder additions (same fixed answers as aircraftstub.cpp).
// ---------------------------------------------------------------------------

pub unsafe fn Validate_Error_205(_name: *const c_char) {}
pub unsafe fn Facing_To_32_192(facing: DirType) -> i32 {
    (facing as i32) * 8
}
pub unsafe fn Dir_Facing_195(dir: DirType) -> FacingType {
    ((((dir as u32) + 0x10) & 0xFF) >> 5) as FacingType
}
pub unsafe fn Move_Point_196(_x: *mut i16, _y: *mut i16, _dir: DirType, _distance: u16) {}
pub unsafe fn CC_Draw_Shape_194(
    _object: *const ObjectClass,
    _shapefile: *const std::ffi::c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: i32,
    _fading: *const std::ffi::c_void,
    _ghost: *const std::ffi::c_void,
) {
}
pub unsafe fn CC_Draw_Shape_197(
    _object: *const ObjectClass,
    _name: *const c_char,
    _shapefile: *const std::ffi::c_void,
    _shapenum: i32,
    _x: i32,
    _y: i32,
    _window: WindowNumberType,
    _flags: i32,
    _fading: *const std::ffi::c_void,
    _ghost: i32,
    _remapcolor: i32,
) {
}
pub unsafe fn WWGetPrivateProfileString_206(
    section: *const c_char,
    key: *const c_char,
    default: *const c_char,
    buffer: *mut c_char,
    size: i32,
    file: *mut c_char,
) -> *mut c_char {
    WWGetPrivateProfileString_170(section, key, default, buffer, size, file)
}
pub unsafe fn WWWritePrivateProfileString_209(
    section: *const c_char,
    key: *const c_char,
    value: *const c_char,
    file: *mut c_char,
) -> bool {
    WWWritePrivateProfileString_173(section, key, value, file)
}
pub unsafe fn strtok_207(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    strtok_171(string, delimiters)
}
pub unsafe fn Fixed_To_Cardinal_159(_cardinal: i32, _fixed: i32) -> i32 {
    0
}
pub unsafe fn Target_Legal_149(_target: u16) -> bool {
    false
}
pub unsafe fn Direction_150(_cell: i16) -> DirType {
    DirType_DIR_N
}
pub unsafe fn Direction_153(_from: u32, _to: u32) -> DirType {
    DirType_DIR_N
}
pub unsafe fn As_Cell_154(_target: u16) -> i16 {
    0
}
pub unsafe fn As_Coord_152(_target: u16) -> u32 {
    0
}
pub unsafe fn As_Movement_Coord_158(_target: u16) -> u32 {
    0
}
pub unsafe fn As_Target_167(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | ((cell as u16) as u32)) as u16
}
pub unsafe fn As_Building_53(_target: u16, _check_active: bool) -> *mut BuildingClass {
    std::ptr::null_mut()
}
pub unsafe fn Bound_151(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}
pub unsafe fn Cardinal_To_Fixed_160(base: u32, cardinal: u32) -> u32 {
    if base == 0 {
        cardinal
    } else {
        (cardinal << 8) / base
    }
}
pub unsafe fn Coord_Add_187(coord: u32, add: i64) -> u32 {
    coord.wrapping_add(add as u32)
}
pub unsafe fn Coord_Snap_176(coord: u32) -> u32 {
    coord
}
pub unsafe fn Adjacent_Cell_186(cell: i16, _facing: FacingType) -> i16 {
    cell
}
pub unsafe fn Facing_Dir_190(facing: i32) -> DirType {
    facing as DirType
}
pub unsafe fn Sim_Random_Pick_200(min: i32, _max: i32) -> i32 {
    min
}
pub unsafe fn Sound_Effect_201(_sound: i32, _volume: i32, _priority: i32) {}
pub unsafe fn Sound_Effect_204(_sound: i32, _coord: u32) {}
pub unsafe fn Speak_161(_vox: VoxType, _house: *mut HouseClass, _coord: u32) {}
pub unsafe fn XYP_Coord_188(x: i32, y: i32) -> u32 {
    ((x << 8) | (y & 0xFF)) as u32
}
pub unsafe fn Queue_Mission_198(
    _whom: u16,
    _mission: MissionType,
    _target: u16,
    _destination: u16,
) -> bool {
    false
}

impl TechnoClass {
    pub unsafe fn Greatest_Threat(_this: *const Self, _threat: ThreatType) -> u16 {
        0
    }
    pub unsafe fn Distance_78(_this: *mut Self, _target: u16) -> i32 {
        0
    }
    pub unsafe fn Distance_79(_this: *mut Self, _coord: u32) -> i32 {
        0
    }
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Find_Exit_Cell(_this: *const Self, _techno: *const TechnoClass) -> i16 {
        0
    }
    pub unsafe fn Death_Announcement(_this: *const Self, _source: *const TechnoClass) {}
    pub unsafe fn Fire_At(_this: *mut Self, _target: u16, _which: i32) -> *mut BulletClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Occupy_List_93(_this: *const Self) -> *const i16 {
        std::ptr::null()
    }
}

impl ObjectClass {
    pub unsafe fn Weapon_Range(_this: *const Self, _which: i32) -> i32 {
        0
    }
    pub unsafe fn Unlimbo_8(this: *mut Self, coord: u32) -> bool {
        (*this).Coord = coord;
        (*this).IsInLimbo = 0;
        true
    }
    pub unsafe fn Look(_this: *mut Self, _incremental: bool) {}
}

impl FootClass {
    pub unsafe fn Active_Click_With_9(
        _this: *mut Self,
        _action: ActionType,
        _object: *mut ObjectClass,
    ) {
    }
    pub unsafe fn Active_Click_With_10(_this: *mut Self, _action: ActionType, _cell: i16) {}
    pub unsafe fn Stun(_this: *mut Self) {}
    pub unsafe fn Mission_Guard_Area(_this: *mut Self) -> i32 {
        0
    }
}

impl CellClass {
    pub unsafe fn Incoming_11(_this: *mut Self, _param: i32, _force: bool) -> bool {
        false
    }
    pub unsafe fn Is_Generally_Clear(_this: *const Self, _ignore_cloaked: bool) -> bool {
        false
    }
    pub unsafe fn Cell_Object(this: *const Self, _x: i32, _y: i32) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
}

impl MapClass {
    pub unsafe fn Remove(_this: *mut Self, _object: *mut ObjectClass, _layer: LayerType) {}
    pub unsafe fn Submit(_this: *mut Self, _object: *const ObjectClass, _layer: LayerType) {}
    pub unsafe fn In_View(_this: *mut Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Place_Down(_this: *mut Self, _cell: i16, _object: *mut ObjectClass) {}
    pub unsafe fn Pick_Up(_this: *mut Self, _cell: i16, _object: *mut ObjectClass) {}
    pub unsafe fn Refresh_Cells(_this: *mut Self, _cell: i16, _list: *const i16) {}
}

impl AircraftTypeClass {
    pub unsafe fn Overlap_List(_this: *const Self) -> *const i16 {
        std::ptr::null()
    }
    pub unsafe fn Max_Passengers(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Max_Pips(_this: *const Self) -> i32 {
        0
    }
}

impl HouseClass {
    pub unsafe fn Available_Money(this: *const Self) -> i64 {
        (*this).Credits
    }
    pub unsafe fn Refund_Money(this: *mut Self, money: u32) {
        (*this).Credits += money as i64;
    }
}

impl MonoClass {
    pub unsafe fn Text_Print(_this: *mut Self, _string: *const c_char, _x: i32, _y: i32) {}
}

impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _rate: i32) -> i32 {
        0
    }
}

impl FlyClass {
    pub unsafe fn Physics(_this: *mut Self, _coord: *mut u32, _facing: DirType) -> ImpactType {
        ImpactType_IMPACT_NONE
    }
    pub unsafe fn Fly_Speed(_this: *mut Self, _speed: i32, _maximum: MPHType) {}
}

// ---------------------------------------------------------------------------
// The typed wrapper and C ABI the differential harness drives. The C++ side
// is `cpp/harness/aircraft_td_diff.cpp` over `aircraft.cpp` +
// `aircraftstub.cpp`; every entry below calls the same shipped body on
// both sides.
// ---------------------------------------------------------------------------

/// An aircraft with the shipped constructor applied (`AIRCRAFT.CPP:222`);
/// the `Class` pointer the base constructor sets is preset to the
/// aircraft-type table entry, as the shipped constructor does.
pub struct Aircraft {
    pub raw: AircraftClass,
}

impl Aircraft {
    pub unsafe fn new(type_: AircraftType, house: HousesType) -> Aircraft {
        let mut air: Aircraft = Aircraft {
            raw: std::mem::zeroed(),
        };
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111);
        air.raw.Class = &types[(type_ as usize).min(4)] as *const AircraftTypeClass;
        static mut STUB_HOUSES: std::cell::LazyCell<[HouseClass; 10]> =
            std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
        if house >= 0 && house < 10 {
            let houses = std::cell::LazyCell::force_mut(&mut *&raw mut STUB_HOUSES);
            air.raw.House = &mut houses[house as usize];
        }
        AircraftClass::construct_1(&mut air.raw, type_, house);
        air
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_new(type_: i32, house: i32) -> *mut Aircraft {
    Box::into_raw(Box::new(Aircraft::new(
        type_ as AircraftType,
        house as HousesType,
    )))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_destroy(air: *mut Aircraft) {
    drop(Box::from_raw(air));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_to_type(air: *const Aircraft) -> i32 {
    AircraftClass::to_AircraftType(&raw const (*air).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_what_am_i(air: *const Aircraft) -> i32 {
    (*air).raw.What_Am_I() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_validate(air: *const Aircraft) -> i32 {
    AircraftClass::Validate(&raw const (*air).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_as_target(air: *const Aircraft) -> i32 {
    (*air).raw.As_Target() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_sort_y(air: *const Aircraft) -> u32 {
    (*air).raw.Sort_Y()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_target_coord(air: *const Aircraft) -> u32 {
    (*air).raw.Target_Coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_pip_count(air: *const Aircraft) -> i32 {
    (*air).raw.Pip_Count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_in_which_layer(air: *const Aircraft) -> i32 {
    (*air).raw.In_Which_Layer() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_pose_dir(air: *const Aircraft) -> i32 {
    AircraftClass::Pose_Dir(&raw const (*air).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_mission_retreat(air: *mut Aircraft) -> i32 {
    (*air).raw.Mission_Retreat()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_coord(air: *mut Aircraft, value: u32) {
    (*air).raw.Coord = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_get_coord(air: *const Aircraft) -> u32 {
    (*air).raw.Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_altitude(air: *mut Aircraft, value: i32) {
    (*air).raw.Altitude = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_get_altitude(air: *const Aircraft) -> i32 {
    (*air).raw.Altitude
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_ammo(air: *mut Aircraft, value: i32) {
    (*air).raw.Ammo = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_get_ammo(air: *const Aircraft) -> i32 {
    (*air).raw.Ammo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_get_status(air: *const Aircraft) -> i32 {
    (*air).raw.Status as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_aircrafttype_type(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111);
    types[index as usize].Type = value as AircraftType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_aircrafttype_maxammo(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111);
    types[index as usize].MaxAmmo = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_aircrafttype_is_fixed_wing(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111);
    types[index as usize].IsFixedWing = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_aircraft_td_set_aircrafttype_is_transporter(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut AircraftTypes_111);
    types[index as usize].IsTransporter = value;
}
