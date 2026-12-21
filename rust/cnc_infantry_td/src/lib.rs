//! `InfantryClass` -- `TIBERIANDAWN/INFANTRY.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use cnc_support::libcshim::cnc_strlen;
pub use cnc_support::postfix;
use std::os::raw::c_char;

#[macro_export]
macro_rules! switch {
    ($e:expr) => {{
        $e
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
// Foreign collaborators the shipped unit calls but does not define. The C++
// side is `cpp/extracted/infantry_td/infantrystub.cpp`; these are the same
// recorders, method for method: fixed answers (0 / false / null) and the
// stored-field reads the shipped bodies spell.
// ---------------------------------------------------------------------------

macro_rules! owner_house {
    ($t:ty) => {
        impl $t {
            pub unsafe fn Owner(&self) -> HousesType {
                if self.House.is_null() || (*self.House).Class.is_null() {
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
        (*this).set_IsInLimbo(0);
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
            (*this).Threat -= threat;
        } else {
            (*this).Threat += threat;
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
// `infantrystub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn Speak_101(_vox: VoxType) {}
pub unsafe fn Speak_108(_vox: VoxType, _house: *mut HouseClass, _coord: u32) {}
pub unsafe fn Speak_109(_vox: VoxType, _house: *mut HouseClass) {}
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
pub unsafe fn As_Cell_157(_target: u16) -> i16 {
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
pub unsafe fn MPlayerID_To_ColorIndex_135(_id: i32) -> i32 {
    0
}
pub unsafe fn Recalculate_Placement_Distances_107() {}

static mut STRTOK_STATE: *mut c_char = std::ptr::null_mut();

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

pub unsafe fn WWWritePrivateProfileInt_114(
    _section: *const c_char,
    _entry: *const c_char,
    _value: i32,
    _profile: *mut c_char,
) -> bool {
    true
}

/// Free functions the generated bodies call, re-exported into the module.
pub mod fx {
    pub use super::{
        cnc_strcat, rand_169, stricmp_136, strtok_169, Adjacent_Cell_158, Adjacent_Cell_160,
        As_Cell_157, As_Coord_155, As_Target_125, As_Target_161, As_Techno_118, As_Unit_104,
        Base_Is_Attacked_150, Bound_127, CC_Draw_Shape_134, Cardinal_To_Fixed_94, Cell_Coord_83,
        Coord_Add_137, Coord_Cell_84, Coord_Scatter_150, Coord_Spillage_List_138,
        Create_Air_Reinforcement_128, Create_Special_Reinforcement_100, Death_Announcement_150,
        Desired_Facing8_166, Dir_Diff_153, Dir_Facing_165, Direction8_156, Direction_152,
        Distance_143, Explosion_Damage_151, Facing_Dir_163, Facing_To_32_139,
        Fetch_Techno_Type_122, Fixed_To_Cardinal_162, Get_Build_Frame_Count_158,
        Get_Build_Frame_Height_138, IRandom_98, Logic_Switch_Player_Context_96,
        MPlayerID_To_ColorIndex_135, Name_From_Source_115, On_Achievement_Event_129,
        On_Defeated_Message_134, On_Message_103, On_Ping_130, Recalculate_Placement_Distances_107,
        Scan_Place_Object_99, Shake_The_Screen_148, Sidebar_Glyphx_Abandon_Production_124,
        Sidebar_Glyphx_Add_106, Sidebar_Glyphx_Factory_Link_123, Sim_Random_Pick_141,
        Sound_Effect_143, Sound_Effect_149, Sound_Effect_159, Source_From_Name_112, Speak_101,
        Speak_108, Speak_109, Speak_168, Target_Legal_136, Text_String_102, Unselect_All_132,
        Validate_Error_167, WWGetPrivateProfileInt_110, WWGetPrivateProfileString_168,
        WWWritePrivateProfileInt_114, WWWritePrivateProfileString_171, XYP_Coord_149,
    };
}

// ---------------------------------------------------------------------------
// Unit-closure recorders (mirroring `infantrystub.cpp` method for method).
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
        _param: *mut i32,
    ) -> RadioMessageType {
        0
    }
}

impl TechnoClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn As_Building_56(_target: u16, _check_active: bool) -> *mut BuildingClass {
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
    pub unsafe fn Distance_50(_this: *const Self, _target: u16) -> i32 {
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
        (*_this).set_IsInLimbo(1);
        true
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) {}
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
        _param: i32,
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
// generated calls; bodies mirror `infantrystub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn Adjacent_Cell_160(_coord: u32, _facing: FacingType) -> i16 {
    0
}
pub unsafe fn Adjacent_Cell_158(_cell: i16, _facing: FacingType) -> i16 {
    0
}
pub unsafe fn As_Target_161(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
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
pub unsafe fn Coord_Add_137(coord: u32, add: i32) -> u32 {
    coord.wrapping_add(add as u32)
}
pub unsafe fn Coord_Spillage_List_138(_coord: u32, _size: i32) -> *const i16 {
    static LIST: [i16; 1] = [-1];
    LIST.as_ptr()
}
pub unsafe fn Death_Announcement_150(_source: *mut TechnoClass) {}
pub unsafe fn Dir_Diff_153(_from: DirType, _to: DirType) -> i32 {
    0
}
pub unsafe fn Dir_Facing_165(dir: DirType) -> FacingType {
    (dir >> 5) as FacingType
}
pub unsafe fn Direction8_156(_from: u32, _to: u32) -> DirType {
    0
}
pub unsafe fn Direction_152(_cell: i16) -> DirType {
    0
}
pub unsafe fn Explosion_Damage_151(
    _coord: u32,
    _damage: i32,
    _source: *mut TechnoClass,
    _warhead: WarheadType,
) -> i32 {
    0
}
pub unsafe fn Facing_Dir_163(facing: i32) -> DirType {
    facing as DirType
}
pub unsafe fn Facing_To_32_139(facing: DirType) -> i32 {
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
pub unsafe fn Fixed_To_Cardinal_162(_cardinal: i32, _fixed: i32) -> i32 {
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
pub unsafe fn Sound_Effect_143(_sound: i32, _volume: i32, _priority: i32) {}
pub unsafe fn Sound_Effect_149(_sound: i32, _coord: u32) {}
pub unsafe fn Speak_168(_vox: VoxType) {}
pub unsafe fn Target_Legal_136(_target: u16) -> bool {
    false
}
pub unsafe fn Validate_Error_167(_name: *const c_char) {}
pub unsafe fn WWGetPrivateProfileString_168(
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
pub unsafe fn WWWritePrivateProfileString_171(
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
static mut STRTOK_STATE_169: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_169(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    if !string.is_null() {
        STRTOK_STATE_169 = string;
    }
    if STRTOK_STATE_169.is_null() {
        return std::ptr::null_mut();
    }
    let start = STRTOK_STATE_169;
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
        STRTOK_STATE_169 = std::ptr::null_mut();
        return start;
    }
    *p = 0;
    STRTOK_STATE_169 = p.add(1);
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
// Infantry-closure recorders added for the surface the infantry bodies
// reach (mirroring `infantrystub.cpp` method for method).
// ---------------------------------------------------------------------------

impl ObjectClass {
    pub unsafe fn Can_Capture(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Unlimbo_10(_this: *mut Self, coord: u32, _dir: DirType) -> bool {
        (*_this).Coord = coord;
        (*_this).set_IsInLimbo(0);
        true
    }
}

impl TechnoClass {
    pub unsafe fn Stun(_this: *mut Self) {}
    pub unsafe fn Clicked_As_Target(_this: *mut Self, _house: HousesType, _count: i32) {}
    pub unsafe fn Greatest_Threat(_this: *const Self, _threat: ThreatType) -> u16 {
        0
    }
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn Detach(_this: *mut Self, _target: u16, _all: bool) {}
    pub unsafe fn Captured(_this: *mut Self, _newowner: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Fire_At(_this: *mut Self, _target: u16, _which: i32) -> *mut BulletClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Transmit_Message_55(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut TechnoClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Is_Cloaked_61(_this: *const Self, _object: *const TechnoClass) -> bool {
        false
    }
    pub unsafe fn Distance_51(_this: *const Self, _coord: u32) -> i32 {
        0
    }
}

impl FootClass {
    pub unsafe fn Start_Driver(_this: *mut Self, _coord: *mut u32) -> bool {
        false
    }
    pub unsafe fn Stop_Driver(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Per_Cell_Process(_this: *mut Self, _center: bool) {}
    pub unsafe fn Made_A_Kill(_this: *mut Self) -> i32 {
        (*_this).Kills += 1;
        (*_this).Kills as i32
    }
    pub unsafe fn Basic_Path(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Override_Mission(
        _this: *mut Self,
        _mission: MissionType,
        _tarcom: u16,
        _navcom: u16,
    ) {
    }
    pub unsafe fn Active_Click_With(
        _this: *mut Self,
        _action: ActionType,
        _object: *mut ObjectClass,
    ) {
    }
}

impl CellClass {
    pub unsafe fn Spot_Index(_coord: u32) -> i32 {
        0
    }
    pub unsafe fn Closest_Free_Spot(_this: *const Self, coord: u32, _fake: bool) -> u32 {
        coord
    }
    pub unsafe fn Cell_Object(_this: *const Self, _x: i32, _y: i32) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Incoming_12(_this: *mut Self, _param: i32, _force: bool) -> bool {
        false
    }
}

impl AircraftClass {
    pub unsafe fn Pip_Count(_this: *const Self) -> i32 {
        0
    }
}

impl InfantryTypeClass {
    pub unsafe fn Full_Name(_this: *const Self) -> i32 {
        0
    }
}

impl MonoClass {
    pub unsafe fn Text_Print(_this: *mut Self, _fmt: *const c_char, _x: i32, _y: i32) {}
}

pub unsafe fn As_Coord_155(_target: u16) -> u32 {
    0
}
pub unsafe fn Desired_Facing8_166(_x1: i32, _y1: i32, _x2: i32, _y2: i32) -> i32 {
    0
}

pub unsafe fn Coord_Scatter_150(coord: u32, _scatter: i32, _follow: bool) -> u32 {
    coord
}
pub unsafe fn Text_String_102(_string: i32) -> *const c_char {
    c"".as_ptr()
}
pub unsafe fn Unselect_All_132() {}
pub unsafe fn Sound_Effect_159(_sound: i32) {}

// ---------------------------------------------------------------------------
// The typed wrapper and C ABI the differential harness drives. The C++ side
// is `cpp/harness/infantry_td_diff.cpp` over `infantry.cpp` +
// `infantrystub.cpp`; every entry below calls the same shipped body on both
// sides.
// ---------------------------------------------------------------------------

/// An infantry unit with the shipped constructor applied
/// (`INFANTRY.CPP:238`); the `House` pointer the base constructor sets is
/// preset to the stub-house slot, as the shipped `FootClass` constructor
/// does (the generated constructor body dereferences it).
pub struct Infantry {
    pub raw: InfantryClass,
}

impl Infantry {
    pub unsafe fn new(type_: InfantryType, house: HousesType) -> Infantry {
        let mut inf: Infantry = Infantry {
            raw: std::mem::zeroed(),
        };
        static mut STUB_HOUSES: std::cell::LazyCell<[HouseClass; 10]> =
            std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
        if house >= 0 && house < 10 {
            let houses = std::cell::LazyCell::force_mut(&mut *&raw mut STUB_HOUSES);
            inf.raw.House = &mut houses[house as usize];
        }
        InfantryClass::construct_1(&mut inf.raw, type_, house);
        inf
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_new(type_: i32, house: i32) -> *mut Infantry {
    Box::into_raw(Box::new(Infantry::new(
        type_ as InfantryType,
        house as HousesType,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_destroy(inf: *mut Infantry) {
    drop(Box::from_raw(inf));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_to_type(inf: *const Infantry) -> i32 {
    InfantryClass::to_InfantryType(&raw const (*inf).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_what_am_i(inf: *const Infantry) -> i32 {
    (*inf).raw.What_Am_I() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_validate(inf: *const Infantry) -> i32 {
    InfantryClass::Validate(&raw const (*inf).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_as_target(inf: *const Infantry) -> i32 {
    (*inf).raw.As_Target() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_is_infantry(inf: *const Infantry) -> bool {
    (*inf).raw.Is_Infantry()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_full_name(inf: *const Infantry) -> i32 {
    (*inf).raw.Full_Name()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_infantry_add(_inf: *mut Infantry) {
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_55);
    DynamicVectorClass_InfantryClass_ptr_::Allocate(vec);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_infantry_clear() {
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_55);
    DynamicVectorClass_InfantryClass_ptr_::Free_All(vec);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_infantry_count() -> i32 {
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_55);
    DynamicVectorClass_InfantryClass_ptr_::Count(&raw const *vec)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_coord(inf: *mut Infantry, value: u32) {
    (*inf).raw.Coord = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_coord(inf: *const Infantry) -> u32 {
    (*inf).raw.Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_is_in_limbo(inf: *mut Infantry, value: u32) {
    (*inf).raw.set_IsInLimbo(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_is_in_limbo(inf: *const Infantry) -> u32 {
    (*inf).raw.get_IsInLimbo()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_doing(inf: *mut Infantry, value: i32) {
    (*inf).raw.Doing = value as DoType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_doing(inf: *const Infantry) -> i32 {
    (*inf).raw.Doing as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_fear(inf: *mut Infantry, value: i32) {
    (*inf).raw.Fear = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_fear(inf: *const Infantry) -> i32 {
    (*inf).raw.Fear as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_is_technician(inf: *mut Infantry, value: u32) {
    (*inf).raw.set_IsTechnician(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_is_prone(inf: *mut Infantry, value: u32) {
    (*inf).raw.set_IsProne(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_is_prone(inf: *const Infantry) -> u32 {
    (*inf).raw.get_IsProne()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_is_boxing(inf: *mut Infantry, value: u32) {
    (*inf).raw.set_IsBoxing(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_is_boxing(inf: *const Infantry) -> u32 {
    (*inf).raw.get_IsBoxing()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_strength(inf: *const Infantry) -> i32 {
    (*inf).raw.Strength as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_ammo(inf: *const Infantry) -> i32 {
    (*inf).raw.Ammo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_is_second_shot(inf: *const Infantry) -> u32 {
    (*inf).raw.get_IsSecondShot()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_kills(inf: *const Infantry) -> i32 {
    (*inf).raw.Kills as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_fire_coord(inf: *const Infantry, which: i32) -> u32 {
    (*inf).raw.Fire_Coord(which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_can_fire(
    inf: *const Infantry,
    target: u16,
    which: i32,
) -> i32 {
    (*inf).raw.Can_Fire(target, which) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_rearm_delay(inf: *const Infantry, second: bool) -> i32 {
    (*inf).raw.Rearm_Delay(second)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_limbo(inf: *mut Infantry) -> bool {
    (*inf).raw.Limbo()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_mission_attack(inf: *mut Infantry) -> i32 {
    (*inf).raw.Mission_Attack()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_made_a_kill(inf: *mut Infantry) -> i32 {
    (*inf).raw.Made_A_Kill()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_do_action(
    inf: *mut Infantry,
    todo: i32,
    force: bool,
) -> bool {
    (*inf).raw.Do_Action(todo as DoType, force)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_assign_mission(inf: *mut Infantry, order: i32) {
    (*inf).raw.Assign_Mission(order as MissionType);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_stop_driver(inf: *mut Infantry) -> bool {
    (*inf).raw.Stop_Driver()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_greatest_threat(inf: *const Infantry, threat: u16) -> u16 {
    (*inf).raw.Greatest_Threat(threat as ThreatType)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_can_enter_cell(
    inf: *const Infantry,
    cell: i16,
    facing: i32,
) -> i32 {
    (*inf).raw.Can_Enter_Cell(cell, facing as FacingType) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_read_ini(buffer: *mut c_char) {
    InfantryClass::Read_INI(buffer);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_type(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].Type = value as InfantryType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_max_strength(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].MaxStrength = value as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_max_ammo(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].MaxAmmo = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_is_two_shooter(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].set_IsTwoShooter(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_is_civilian(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].set_IsCivilian(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_is_capture(index: i32, value: u32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].set_IsCapture(value);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_primary(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].Primary = value as WeaponType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_infantrytype_sight_range(index: i32, value: i32) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut InfantryTypes_103);
    types[(index as usize).min(19)].SightRange = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_game_to_play(value: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_57) = value as GameEnum;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_cell_land(cell: i16, land: i32) {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_43);
    map.Cells[(cell as u16) as usize].Land = land as LandType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_cell_flag_composite(cell: i16, value: i32) {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_43);
    map.Cells[(cell as u16) as usize].Flag.Composite = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_set_cell_occupier(cell: i16, inf: *mut Infantry) {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_43);
    map.Cells[(cell as u16) as usize].OccupierPtr = (inf as *mut InfantryClass) as *mut ObjectClass;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_is_stoked(inf: *const Infantry) -> u32 {
    (*inf).raw.get_IsStoked()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_infantry_td_get_cell_flag_composite(cell: i16) -> i32 {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_43);
    map.Cells[(cell as u16) as usize].Flag.Composite as i32
}
