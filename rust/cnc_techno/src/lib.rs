//! `TechnoClass` + `TechnoTypeClass` -- `REDALERT/TECHNO.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use cnc_support::libcshim::cnc_strncpy;
pub use cnc_support::postfix;
use std::ffi::c_void;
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
    pub type KeyNumType = i32;
    use crate::fx::*;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Foreign collaborators: same recorders as `technostub.cpp`.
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
        unsafe { std::mem::transmute::<*const Self, *const u32>(this).read() }
    }
    pub unsafe fn Data_Raw_mut(this: *mut Self) -> *mut u32 {
        unsafe { std::mem::transmute::<*mut Self, *mut u32>(this) }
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
impl ObjectClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_67((*this).Coord) as u16 as u32)) as u16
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
    pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        if (*this).StoredType.is_null() {
            std::ptr::null()
        } else {
            (*this).StoredType
        }
    }
    pub unsafe fn Health_Ratio(_this: *const Self, __return: *mut fixed) {
        unsafe {
            *__return = std::mem::zeroed();
        }
    }
    pub unsafe fn Can_Capture(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Can_Player_Fire(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Can_Player_Move(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Sort_Y(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Occupy_List(_this: *const Self, _standing: bool) -> *const i16 {
        EMPTY_LIST.as_ptr()
    }
    pub unsafe fn Overlap_List(_this: *const Self, _redraw: bool) -> *const i16 {
        EMPTY_LIST.as_ptr()
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).set_IsInLimbo(1);
        true
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        (*this).get_IsSelected() != 0
    }
    pub unsafe fn Weapon_Range(_this: *const Self, _which: i32) -> i32 {
        0
    }
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _cell: i16) -> i32 {
        0
    }
    pub unsafe fn Distance_163(_this: *const Self, _target: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Distance_48(_this: *const Self, _target: *const ObjectClass) -> i32 {
        0
    }
    pub unsafe fn Distance_3(_this: *const Self, _coord: u32) -> i32 {
        0
    }
    pub unsafe fn In_Which_Layer(_this: *const Self) -> LayerType {
        LayerType_LAYER_GROUND
    }
    pub unsafe fn Detach_All(_this: *mut Self, _all: bool) {}
    pub unsafe fn Scatter_1(_this: *mut Self, _where: u32, _force: bool, _follow: bool) {}
    pub unsafe fn Scatter_2(_this: *mut Self, _where: u32, _force: bool) {}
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
}
static EMPTY_LIST: [i16; 1] = [-1];

impl MissionClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
    pub unsafe fn Set_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
    pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        (*this).Mission
    }
    pub unsafe fn Commence(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn AI(_this: *mut Self) {}
}

impl RadioClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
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
    pub unsafe fn Transmit_Message_1(
        this: *mut Self,
        message: RadioMessageType,
        _param: *mut i32,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        Self::Transmit_Message_3(this, message)
    }
    pub unsafe fn Transmit_Message_2(
        this: *mut Self,
        message: RadioMessageType,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        Self::Transmit_Message_3(this, message)
    }
    pub unsafe fn Transmit_Message_3(
        _this: *mut Self,
        _message: RadioMessageType,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_ROGER
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        ObjectClass::Limbo(this as *mut ObjectClass)
    }
    pub unsafe fn Revealed(_this: *mut Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Mark(_this: *mut Self, _mark: MarkType) -> bool {
        false
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Select(_this: *mut Self, _allow_mixed: bool) -> bool {
        false
    }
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
    pub unsafe fn Detach(_this: *mut Self, _target: u16, _all: bool) {}
}

impl FlasherClass {
    pub unsafe fn Get_Flashing_Flags(_this: *const Self) -> u32 {
        0
    }
    pub unsafe fn Process(_this: *mut Self) -> bool {
        false
    }
}

impl CargoClass {
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        (*this).CargoHold
    }
    pub unsafe fn Detach_Object(this: *mut Self) -> *mut FootClass {
        let o = (*this).CargoHold;
        (*this).CargoHold = std::ptr::null_mut();
        (*this).Quantity = 0;
        o
    }
    pub unsafe fn Attach(this: *mut Self, object: *mut FootClass) {
        (*this).CargoHold = object;
        (*this).Quantity = if object.is_null() { 0 } else { 1 };
    }
}

impl DoorClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn Door_Stage(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Open_Door(this: *mut Self, _rate: i32, _stages: i32) -> bool {
        (*this).State = 2;
        true
    }
    pub unsafe fn Close_Door(this: *mut Self, _rate: i32, _stages: i32) -> bool {
        (*this).State = 0;
        true
    }
    pub unsafe fn Is_Ready_To_Open(_this: *const Self) -> bool {
        false
    }
}

impl MonoClass {
    pub unsafe fn Printf(
        _this: *mut Self,
        _fmt: *const c_char,
        _args: Box<[crate::libcshim::CrtArg]>,
    ) {
    }
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Fill_Attrib(_this: *mut Self, _x: i32, _y: i32, _w: i32, _h: i32, _a: i32) {}
}

impl CellClass {
    pub unsafe fn Is_Clear_To_Move_8(
        _this: *const Self,
        _speed: SpeedType,
        _z: bool,
        _v: bool,
        _p: i32,
        _m: MZoneType,
    ) -> bool {
        false
    }
    pub unsafe fn Is_Clear_To_Move_9(
        _this: *const Self,
        _speed: SpeedType,
        _z: bool,
        _v: bool,
    ) -> bool {
        false
    }
    pub unsafe fn Is_Clear_To_Build(_this: *const Self, _speed: SpeedType) -> bool {
        false
    }
    pub unsafe fn Is_Mapped(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Visible(_this: *const Self, _house: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Redraw_Objects(_this: *mut Self, _forced: bool) {}
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        (*this).OccupierPtr
    }
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (*this).OccupierPtr as *mut BuildingClass
    }
}

impl MapClass {
    pub unsafe fn Sight_From(
        _this: *mut Self,
        _cell: i16,
        _range: i32,
        _house: *mut HouseClass,
        _friendly: bool,
    ) {
    }
    pub unsafe fn Coord_To_Pixel(_this: *const Self, coord: u32, x: *mut i32, y: *mut i32) {
        *x = coord as i32;
        *y = 0;
    }
    pub unsafe fn AI_1(_this: *mut Self) {}
    pub unsafe fn AI_2(_this: *mut Self, _input: KeyNumType, _a: i32, _b: i32) {}
    pub unsafe fn Is_Player_Names(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Player_Names(_this: *const Self, _i: i32) -> *const c_char {
        c"".as_ptr()
    }
}

impl HouseClass {
    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        let _ = house;
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_88)
    }
    pub unsafe fn Is_Ally_1(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_2(_this: *const Self, _techno: *const TechnoClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_3(_this: *const Self, _object: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_4(_this: *const Self, _house: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Available_Money(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Spend_Money(_this: *mut Self, _money: u32) {}
    pub unsafe fn Which_Zone(_this: *const Self, _techno: *const TechnoClass) -> ZoneType {
        ZoneType_ZONE_NONE
    }
    pub unsafe fn Tracking_Remove(_this: *mut Self, _techno: *mut TechnoClass) {}
    pub unsafe fn Tracking_Add(_this: *mut Self, _techno: *mut TechnoClass) {}
    pub unsafe fn Remap_Table_1(
        _this: *const Self,
        _blushing: bool,
        _remap: RemapType,
    ) -> *const c_void {
        std::ptr::null()
    }
    pub unsafe fn Remap_Table_2(_this: *const Self) -> *const c_void {
        std::ptr::null()
    }
    pub unsafe fn Power_Fraction(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Get_Quantity(_this: *const Self, _b: StructType) -> i32 {
        0
    }
    pub unsafe fn Factory_Count(_this: *const Self, _t: RTTIType) -> i32 {
        0
    }
}

impl WeaponTypeClass {
    pub unsafe fn As_Pointer(_weapon: WeaponType) -> *mut WeaponTypeClass {
        std::ptr::null_mut()
    }
}

impl CCINIClass {
    pub unsafe fn Is_Present(_this: *mut Self, _s: *const c_char) -> bool {
        false
    }
    pub unsafe fn Get_Lepton(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: i32,
    ) -> i32 {
        def
    }
    pub unsafe fn Get_WeaponType(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: WeaponType,
    ) -> WeaponType {
        def
    }
    pub unsafe fn Get_ArmorType(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: ArmorType,
    ) -> ArmorType {
        def
    }
    pub unsafe fn Get_Buildings(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: i32,
    ) -> i32 {
        def
    }
    pub unsafe fn Get_Owners(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: i32,
    ) -> i32 {
        def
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

impl ObjectTypeClass {
    pub unsafe fn Dimensions(_this: *const Self, width: *mut i32, height: *mut i32) {
        *width = 0;
        *height = 0;
    }
    pub unsafe fn Max_Pips(&self) -> i32 {
        0
    }
    pub unsafe fn Occupy_List(_this: *const Self, _p: bool) -> *const i16 {
        EMPTY_LIST.as_ptr()
    }
    pub unsafe fn Overlap_List(_this: *const Self) -> *const i16 {
        EMPTY_LIST.as_ptr()
    }
}

impl BulletClass {
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn construct_2(
        this: *mut Self,
        _type: BulletType,
        target: u16,
        source: *mut TechnoClass,
        _damage: i32,
        _warhead: WarheadType,
        _speed: i32,
    ) {
        (*this).Class = std::ptr::null();
        (*this).Payback = source;
        (*this).TarCom = target;
        (*this).RTTI = RTTIType_RTTI_BULLET;
    }
    pub unsafe fn construct_1(this: *mut Self, _type: BulletType) {
        (*this).Class = std::ptr::null();
        (*this).Payback = std::ptr::null_mut();
        (*this).Altitude = 0;
        (*this).Riser = 0;
        (*this).TarCom = 0;
        (*this).RTTI = RTTIType_RTTI_BULLET;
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
    pub unsafe fn Repair(_this: *mut Self, _forced: bool) -> bool {
        false
    }
}

impl FootClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
    pub unsafe fn Rescue_Mission(_this: *mut Self, _target: u16) -> i32 {
        0
    }
    pub unsafe fn Scatter_1(_this: *mut Self, _where: u32, _force: bool, _follow: bool) {}
}

impl TeamClass {
    pub unsafe fn Suspend_Teams(_priority: i32, _house: *mut HouseClass) {}
}

impl TriggerClass {
    pub unsafe fn Spring_1(
        _this: *mut Self,
        _event: TEventType,
        _object: *mut ObjectClass,
    ) -> bool {
        false
    }
    pub unsafe fn Spring_3(
        _this: *mut Self,
        _event: TEventType,
        _object: *mut ObjectClass,
    ) -> bool {
        false
    }
    pub unsafe fn Spring_2(_this: *mut Self, _event: EventType, _house: HousesType) -> bool {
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

impl HouseClass {
    pub unsafe fn Is_Ally_5(_this: *const Self, _object: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_6(_this: *const Self, _object: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_7(_this: *const Self, _house: HousesType) -> bool {
        false
    }
    pub unsafe fn Remap_Table_13(
        _this: *const Self,
        _blushing: bool,
        _remap: RemapType,
    ) -> *const c_void {
        std::ptr::null()
    }
    pub unsafe fn Remap_Table_14(_this: *const Self) -> *const c_void {
        std::ptr::null()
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
    pub unsafe fn Get_String_13(
        _this: *mut Self,
        _s: *const c_char,
        _k: *const c_char,
        def: *const c_char,
        buffer: *mut c_char,
        size: i32,
    ) -> *const c_char {
        if !buffer.is_null() && size > 0 {
            cnc_strncpy(
                buffer,
                if def.is_null() { c"".as_ptr() } else { def },
                size as usize,
            );
            *buffer.offset(size as isize - 1) = 0;
        }
        buffer
    }
}
impl RadioClass {
    pub unsafe fn Transmit_Message_16(
        _this: *mut Self,
        _m: RadioMessageType,
        _to: *mut RadioClass,
    ) -> RadioMessageType {
        RadioMessageType_RADIO_ROGER
    }
    pub unsafe fn Transmit_Message_17(_this: *mut Self, _m: RadioMessageType) -> RadioMessageType {
        RadioMessageType_RADIO_ROGER
    }
}
impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total_4(_this: *mut Self, _id: i32) {}
    pub unsafe fn Increment_Captured_Unit_Total_5(_this: *mut Self, _id: i32) {}
}
impl MapClass {
    pub unsafe fn In_Radar_17(_this: *const Self, _cell: i16) -> bool {
        false
    }
    pub unsafe fn Nearby_Location_36(
        _this: *mut Self,
        _cell: i16,
        _speed: SpeedType,
        _zone: i32,
        _mzone: MZoneType,
        _force: bool,
        _mod: i32,
    ) -> u32 {
        0
    }
    pub unsafe fn AI_9(_this: *mut Self, _input: KeyNumType, _a: i32, _b: i32) {}
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
}
impl RadarClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _redraw: bool) {}
}
impl CellClass {
    pub unsafe fn Redraw_Objects_14(_this: *mut Self, _forced: bool) {}
}
impl ObjectClass {
    pub unsafe fn Distance_22(_this: *const Self, _target: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Distance_24(_this: *const Self, _coord: u32) -> i32 {
        0
    }
    pub unsafe fn Unlimbo_33(_this: *mut Self, _coord: u32, _dir: DirType) -> bool {
        true
    }
    pub unsafe fn Scatter_28(_this: *mut Self, _where: u32, _force: bool) {}
}
impl UnitClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl InfantryClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl AircraftClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl VesselClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl BuildingClass {
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
// Free functions
pub unsafe fn Percent_Chance_168(_percent: i32) -> bool {
    false
}
pub unsafe fn Sim_Random_Pick_176(_min: i32, _max: i32) -> i32 {
    0
}
pub unsafe fn Desired_Facing8_175(_x1: i32, _y1: i32, _x2: i32, _y2: i32) -> i32 {
    0
}
pub unsafe fn Unselect_All_Players_170() {}
pub unsafe fn Is_Target_Object_158(_t: u16) -> bool {
    false
}
pub unsafe fn As_Object_159(_t: u16) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Techno_165(_t: u16) -> *mut TechnoClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Unit_171(_t: u16) -> *mut UnitClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Building_162(_t: u16) -> *mut BuildingClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Infantry_172(_t: u16) -> *mut InfantryClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Aircraft_173(_t: u16) -> *mut AircraftClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Vessel_174x(_t: u16) -> *mut VesselClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Cell_167(_t: u16) -> i16 {
    0
}
pub unsafe fn Target_Legal_157(_t: u16) -> bool {
    false
}
pub unsafe fn As_Coord_164(_t: u16) -> u32 {
    0
}
pub unsafe fn As_Target_166(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn As_Target_3(coord: u32) -> u32 {
    coord
}
pub unsafe fn Dir_Facing_181(dir: DirType) -> i32 {
    dir as i32
}
pub unsafe fn Dir_Facing_174(facing: i32) -> i32 {
    facing
}
pub unsafe fn Is_Target_Aircraft_180(_t: u16) -> bool {
    false
}
pub unsafe fn Is_Target_Cell_169(_t: u16) -> bool {
    false
}
pub unsafe fn Distance_163(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Distance_48(_x1: i32, _y1: i32, _x2: i32, _y2: i32) -> i32 {
    0
}
pub unsafe fn Direction_179(_from: u32, _to: u32) -> DirType {
    0
}
pub unsafe fn Combat_Anim_187(_damage: i32, _warhead: WarheadType, _land: LandType) -> AnimType {
    AnimType_ANIM_NONE
}
pub unsafe fn Wide_Area_Damage_188(
    _coord: u32,
    _radius: i32,
    _damage: i32,
    _source: *mut TechnoClass,
    _warhead: WarheadType,
) {
}
pub unsafe fn Can_Enter_Cell_1(_techno: *const TechnoClass, _cell: i16) -> bool {
    false
}
pub unsafe fn Queue_Mission_183(
    _target: u16,
    _mission: MissionType,
    _tarcom: u16,
    _dest: u16,
    _speed: SpeedType,
    _max: MPHType,
) {
}
pub unsafe fn Queue_Mission_185(_target: u16, _mission: MissionType, _tarcom: u16, _dest: u16) {}
pub unsafe fn TargetClass_184(techno: *mut TechnoClass) -> u16 {
    if techno.is_null() {
        0
    } else {
        ObjectClass::As_Target(techno as *const ObjectClass)
    }
}
pub unsafe fn DLL_Export_Get_Input_Key_State_186(_key: KeyNumType) -> bool {
    false
}
pub unsafe fn Disable_Uncompressed_Shapes_190() {}
pub unsafe fn Enable_Uncompressed_Shapes_193() {}
pub unsafe fn CC_Draw_Shape_177(
    _o: *const TechnoClass,
    _n: *const c_char,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *mut u8,
) {
}
pub unsafe fn CC_Draw_Shape_178(
    _o: *const TechnoClass,
    _n: *const c_char,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
) {
}
pub unsafe fn CC_Draw_Shape_197(
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
) {
}
pub unsafe fn CC_Draw_Shape_199(
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
) {
}
pub unsafe fn CC_Draw_Shape_200(
    _o: *const TechnoClass,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *mut u8,
) {
}
pub unsafe fn CC_Draw_Shape_191(
    _o: *const TechnoClass,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *const c_void,
    _sh: *const c_void,
    _rot: DirType,
    _scale: i32,
) {
}
pub unsafe fn CC_Draw_Shape_192(
    _o: *const TechnoClass,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *const c_void,
    _sh: u8,
    _rot: DirType,
    _scale: i32,
) {
}
pub unsafe fn CC_Draw_Shape_194(
    _o: *const TechnoClass,
    _n: *const c_char,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *const c_void,
    _sh: *const c_void,
    _rot: DirType,
    _scale: i32,
) {
}
pub unsafe fn CC_Draw_Shape_195(
    _o: *const TechnoClass,
    _n: *const c_char,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *const c_void,
    _sh: u8,
    _rot: DirType,
    _scale: i32,
) {
}
pub unsafe fn CC_Draw_Pip_196(
    _o: *const TechnoClass,
    _s: *const c_void,
    _num: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
) {
}
pub unsafe fn CC_Draw_Pip_198(_x: i32, _y: i32, _pip: PipEnum) {}

pub unsafe fn Bound_161(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}
pub unsafe fn Sound_Effect_182(_sound: i32, _coord: u32) {}
pub unsafe fn On_Achievement_Event_189(
    _house: *mut HouseClass,
    _event: *const c_char,
    _value: *const c_char,
) {
}
pub unsafe fn __builtin_trap_160() -> ! {
    std::process::abort()
}
pub static TechnoClass_BodyShape: [i32; 32] = [
    0, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9,
    8, 7, 6, 5, 4, 3, 2, 1,
];
pub mod fx {
    pub use super::{
        __builtin_trap_160, As_Aircraft_173, As_Building_162, As_Cell_167, As_Coord_164,
        As_Infantry_172, As_Object_159, As_Target_166, As_Target_3, As_Techno_165, As_Unit_171,
        As_Vessel_174x, Bound_161, CC_Draw_Pip_196, CC_Draw_Pip_198, CC_Draw_Shape_177,
        CC_Draw_Shape_178, CC_Draw_Shape_191, CC_Draw_Shape_192, CC_Draw_Shape_194,
        CC_Draw_Shape_195, CC_Draw_Shape_197, CC_Draw_Shape_199, CC_Draw_Shape_200,
        Can_Enter_Cell_1, Combat_Anim_187, DLL_Export_Get_Input_Key_State_186, Desired_Facing8_175,
        Dir_Facing_174, Dir_Facing_181, Direction_179, Disable_Uncompressed_Shapes_190,
        Distance_163, Distance_48, Enable_Uncompressed_Shapes_193, Is_Target_Aircraft_180,
        Is_Target_Cell_169, Is_Target_Object_158, On_Achievement_Event_189, Percent_Chance_168,
        Queue_Mission_183, Queue_Mission_185, Sim_Random_Pick_176, Sound_Effect_182,
        TargetClass_184, Target_Legal_157, Unselect_All_Players_170, Wide_Area_Damage_188,
    };
}

// ---------------------------------------------------------------------------
// Typed wrapper + C ABI for harness/parity.
// ---------------------------------------------------------------------------
pub struct Techno {
    pub raw: TechnoClass,
}
impl Techno {
    pub fn new(rtti: RTTIType, id: i32, house: HousesType) -> Self {
        let mut raw: TechnoClass = unsafe { std::mem::zeroed() };
        unsafe { TechnoClass::construct_2(&mut raw, rtti, id, house) };
        Techno { raw }
    }
}
pub struct TechnoType {
    pub raw: TechnoTypeClass,
}
impl TechnoType {
    pub fn new(
        rtti: RTTIType,
        id: i32,
        name: i32,
        ini: *const c_char,
        remap: RemapType,
        vo: i32,
        po: i32,
        pl: i32,
        so: i32,
        sl: i32,
        nominal: bool,
        stealthy: bool,
        selectable: bool,
        legal: bool,
        insignificant: bool,
        immune: bool,
        theater: bool,
        turret: bool,
        remappable: bool,
        footprint: bool,
        rotation: i32,
        speed: SpeedType,
    ) -> Self {
        let mut raw: TechnoTypeClass = unsafe { std::mem::zeroed() };
        unsafe {
            TechnoTypeClass::construct_2(
                &mut raw,
                rtti,
                id,
                name,
                ini,
                remap,
                vo,
                po,
                pl,
                so,
                sl,
                nominal,
                stealthy,
                selectable,
                legal,
                insignificant,
                immune,
                theater,
                turret,
                remappable,
                footprint,
                rotation,
                speed,
                0,
            )
        };
        TechnoType { raw }
    }
}

#[no_mangle]
pub extern "C" fn cnc_techno_new(rtti: i32, id: i32, house: i32) -> *mut Techno {
    Box::into_raw(Box::new(Techno::new(
        rtti as RTTIType,
        id,
        house as HousesType,
    )))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_destroy(p: *mut Techno) {
    drop(Box::from_raw(p));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_ammo(p: *const Techno) -> i32 {
    (*p).raw.Ammo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_ammo(p: *mut Techno, v: i32) {
    (*p).raw.Ammo = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_strength(p: *const Techno) -> i16 {
    (*p).raw.Strength
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_strength(p: *mut Techno, v: i16) {
    (*p).raw.Strength = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_is_second_shot(p: *const Techno) -> u32 {
    (*p).raw.get_IsSecondShot()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_purchase_price(p: *const Techno) -> i32 {
    (*p).raw.PurchasePrice
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_purchase_price(p: *mut Techno, v: i32) {
    (*p).raw.PurchasePrice = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_tarcom(p: *const Techno) -> u16 {
    (*p).raw.TarCom
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_tarcom(p: *mut Techno, v: u16) {
    (*p).raw.TarCom = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_cloak(p: *const Techno) -> i32 {
    (*p).raw.Cloak as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_how_many_survivors(p: *const Techno) -> i32 {
    TechnoClass::How_Many_Survivors(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_combat_damage(p: *const Techno, which: i32) -> i32 {
    TechnoClass::Combat_Damage(&raw const (*p).raw, which)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_raw_cost(p: *const TechnoType) -> i32 {
    TechnoTypeClass::Raw_Cost(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_type_cost(p: *mut TechnoType, v: i32) {
    (*p).raw.Cost = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_is_two_shooter(p: *const TechnoType) -> bool {
    TechnoTypeClass::Is_Two_Shooter(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_type_new(rtti: i32, id: i32) -> *mut TechnoType {
    Box::into_raw(Box::new(TechnoType::new(
        rtti as RTTIType,
        id,
        0,
        c"TEST".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        0,
        false,
        false,
        true,
        true,
        false,
        false,
        false,
        false,
        true,
        false,
        32,
        0,
    )))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_type_destroy(p: *mut TechnoType) {
    drop(Box::from_raw(p));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_attach_type(p: *mut Techno, t: *const TechnoType) {
    (*p).raw.StoredType = t as *const ObjectTypeClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_type_is_crew(p: *mut TechnoType, v: u32) {
    (*p).raw.set_IsCrew(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_type_max_strength(p: *mut TechnoType, v: u16) {
    (*p).raw.MaxStrength = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_type_cost_of(p: *mut TechnoType, v: i32) {
    (*p).raw.Cost = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_type_level(p: *const TechnoType) -> u32 {
    (*p).raw.Level
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_type_max_ammo(p: *const TechnoType) -> i32 {
    (*p).raw.MaxAmmo
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_cost_of_type(p: *const TechnoType) -> i32 {
    TechnoTypeClass::Cost_Of(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_repair_cost(p: *const TechnoType) -> i32 {
    TechnoTypeClass::Repair_Cost(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_repair_step(p: *const TechnoType) -> i32 {
    TechnoTypeClass::Repair_Step(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_armor_bias_raw(p: *const Techno) -> u32 {
    unsafe { fixed::Data_Raw(&(*p).raw.ArmorBias) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_get_is_useless(p: *const Techno) -> u32 {
    (*p).raw.get_IsUseless()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_is_useless(p: *mut Techno, v: u32) {
    (*p).raw.set_IsUseless(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_is_players_army(p: *const Techno) -> bool {
    TechnoClass::Is_Players_Army(&raw const (*p).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_rtti(p: *mut Techno, v: i32) {
    (*p).raw.RTTI = v as RTTIType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_is_locked(p: *mut Techno, v: u32) {
    (*p).raw.set_IsLocked(v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_is_in_limbo(p: *mut Techno, v: u32) {
    // IsInLimbo lives on the ObjectClass base flattened at offset 0
    // of TechnoClass; call its setter through the cast.
    ObjectClass::set_IsInLimbo(&mut *(&raw mut (*p).raw as *mut ObjectClass), v);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_set_house_ptr(p: *mut Techno, h: *mut c_void) {
    (*p).raw.House.Ptr = h as *mut HouseClass;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_techno_body_shape(index: i32) -> i32 {
    TechnoClass_BodyShape[index as usize] as i32
}
