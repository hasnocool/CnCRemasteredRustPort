//! `BuildingClass` -- `REDALERT/BUILDING.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use cnc_support::libcshim::cnc_strchr;
use cnc_support::libcshim::CrtArg;
pub use cnc_support::postfix;
use std::ffi::c_void;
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
// Foreign collaborators (recorders; same pattern as cnc_techno/cnc_unit).
// ---------------------------------------------------------------------------

impl fixed {
    pub unsafe fn Data_Raw(this: *const Self) -> u32 {
        unsafe { std::mem::transmute::<*const Self, *const u32>(this).read() }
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
owner_none!(RadioClass);
owner_none!(TechnoClass);
owner_none!(FootClass);
owner_none!(DriveClass);
owner_none!(TurretClass);
owner_none!(TarComClass);
owner_none!(UnitClass);
owner_none!(InfantryClass);
owner_none!(AircraftClass);
owner_none!(BuildingClass);
owner_none!(VesselClass);
owner_none!(AnimClass);
owner_none!(BulletClass);
owner_none!(TeamClass);
owner_none!(OverlayClass);
owner_none!(SmudgeClass);

impl BuildingClass {
    pub unsafe fn Health_Ratio(&self, __return: *mut fixed) {
        unsafe {
            *__return = std::mem::zeroed();
        }
    }
    pub unsafe fn Commence(&self) -> bool {
        false
    }
}

impl UnitClass {
    pub unsafe fn Commence(&self) -> bool {
        false
    }
    pub unsafe fn construct_1(this: *mut Self, _t: UnitType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_UNIT;
    }
}

impl InfantryClass {
    pub unsafe fn construct_1(this: *mut Self, _t: InfantryType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_INFANTRY;
    }
    pub unsafe fn Scatter(&self, _threat: u32, _forced: bool, _nokidding: bool) {}
}

impl AircraftClass {
    pub unsafe fn construct_1(this: *mut Self, _t: AircraftType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_AIRCRAFT;
    }
}

impl AnimClass {
    pub unsafe fn construct_2(this: *mut Self, _t: AnimType, _c: u32, _l: u8, _d: c_char) {
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn construct_3(this: *mut Self, _t: AnimType, _c: u32, _l: u8) {
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn construct_4(this: *mut Self, _t: AnimType, _door: u32) {
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
}

impl BulletClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        _t: BulletType,
        _target: u16,
        _source: *mut TechnoClass,
        _damage: i32,
        _warhead: WarheadType,
        _speed: i32,
    ) {
        (*this).RTTI = RTTIType_RTTI_BULLET;
    }
}

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_53((*this).Coord) as u16 as u32)) as u16
    }
    pub unsafe fn Unlimbo_6(this: *mut Self, coord: u32) -> bool {
        (*this).Coord = coord;
        (*this).IsInLimbo = 0;
        true
    }
    pub unsafe fn Unlimbo_7(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        Self::Unlimbo_6(this, coord)
    }
}

impl MissionClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
}

impl RadioClass {
    pub unsafe fn Receive_Message(
        _this: *mut Self,
        _from: *mut RadioClass,
        _message: RadioMessageType,
        _param: *mut i64,
    ) -> RadioMessageType {
        0
    }
    pub unsafe fn Transmit_Message_6(
        _this: *mut Self,
        _message: RadioMessageType,
        _param: *mut i64,
        _source: *mut RadioClass,
    ) -> RadioMessageType {
        0
    }
    pub unsafe fn Transmit_Message_8(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut RadioClass,
    ) -> RadioMessageType {
        0
    }
    pub unsafe fn Scatter(&self, _threat: u32, _forced: bool, _nokidding: bool) {}
}

impl TechnoClass {
    pub unsafe fn Health_Ratio(&self, __return: *mut fixed) {
        unsafe {
            *__return = std::mem::zeroed();
        }
    }
    pub unsafe fn AI(_this: *mut Self) {}
    pub unsafe fn As_Techno_4(_t: u16) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Can_Fire(_this: *const Self, _t: u16, _w: i32) -> FireErrorType {
        FireErrorType_FIRE_OK
    }
    pub unsafe fn Crew_Type(_this: *const Self) -> InfantryType {
        0
    }
    pub unsafe fn Detach(_this: *mut Self, _t: u16, _a: bool) {}
    pub unsafe fn Detach_All(_this: *mut Self, _a: bool) {}
    pub unsafe fn Direction_60(_this: *const Self, _coord: u32) -> DirType {
        DirType_DIR_N
    }
    pub unsafe fn Direction_61(_this: *const Self, _target: u16) -> DirType {
        DirType_DIR_N
    }
    pub unsafe fn Direction_62(_this: *const Self, _cell: i16) -> DirType {
        DirType_DIR_N
    }
    pub unsafe fn Distance_65(_this: *const Self, _other: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Get_Image_Data(_this: *const Self) -> *const c_void {
        std::ptr::null()
    }
    pub unsafe fn Is_Weapon_Equipped(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Occupy_List(_this: *const Self, _s: bool) -> *const i16 {
        static L: [i16; 2] = [0, -1];
        L.as_ptr()
    }
    pub unsafe fn Overlap_List(_this: *const Self, _redraw: bool) -> *const i16 {
        static L: [i16; 2] = [0, -1];
        L.as_ptr()
    }
    pub unsafe fn Revealed(_this: *mut Self, _h: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Scatter(&self, _threat: u32, _forced: bool, _nokidding: bool) {}
    pub unsafe fn Take_Damage(
        _this: *mut Self,
        _d: *mut i32,
        _dist: i32,
        _w: WarheadType,
        _s: *mut TechnoClass,
        _f: bool,
    ) -> ResultType {
        ResultType_RESULT_NONE
    }
    pub unsafe fn Value(_this: *const Self) -> i32 {
        0
    }
}

impl HouseClass {
    pub unsafe fn Abandon_Production(_this: *mut Self, _t: RTTIType) -> bool {
        false
    }
    pub unsafe fn Active_Add(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Active_Remove(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Adjust_Capacity(this: *mut Self, adjust: i32, _inanger: bool) -> i32 {
        (*this).Capacity += adjust as i64;
        (*this).Capacity as i32
    }
    pub unsafe fn Adjust_Drain(this: *mut Self, adjust: i32) {
        (*this).Drain += adjust;
    }
    pub unsafe fn Adjust_Power(this: *mut Self, adjust: i32) {
        (*this).Power += adjust;
    }
    pub unsafe fn As_Pointer_33(_h: HousesType) -> *mut HouseClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Attacked(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Available_Money(this: *const Self) -> i64 {
        (*this).Credits
    }
    pub unsafe fn Can_Build(
        _this: *const Self,
        _t: *const TechnoTypeClass,
        _h: HousesType,
    ) -> bool {
        false
    }
    pub unsafe fn Check_Pertinent_Structures(_this: *mut Self) {}
    pub unsafe fn Factory_Counter(_this: *mut Self, _t: RTTIType) -> *mut i32 {
        static mut COUNTER: i32 = 0;
        &raw mut COUNTER
    }
    pub unsafe fn Fetch_Factory(_this: *mut Self, _t: RTTIType) -> *mut FactoryClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Find_Build_Location(_this: *const Self, _b: *mut BuildingClass) -> u32 {
        0
    }
    pub unsafe fn Harvested(_this: *mut Self, _a: u32) {}
    pub unsafe fn Is_Ally_12(_this: *const Self, _h: *const HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_13(_this: *const Self, _t: *const TechnoClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally_14(_this: *const Self, _o: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Power_Fraction(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Production_Begun(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Recalc_Center(_this: *mut Self) {}
    pub unsafe fn Refund_Money(this: *mut Self, money: u32) {
        (*this).Credits += money as i64;
    }
    pub unsafe fn Remap_Table(
        _this: *const Self,
        _blushing: bool,
        _remap: RemapType,
    ) -> *const c_void {
        std::ptr::null()
    }
    pub unsafe fn Spend_Money(this: *mut Self, money: u32) {
        (*this).Credits -= money as i64;
    }
    pub unsafe fn Stole(_this: *mut Self, _amount: i32) {}
    pub unsafe fn Suggest_New_Object(
        _this: *const Self,
        _t: RTTIType,
        _kennel: bool,
    ) -> *const TechnoTypeClass {
        std::ptr::null()
    }
    pub unsafe fn Tiberium_Fraction(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Tracking_Add(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Where_To_Go(_this: *mut Self, _b: *mut FootClass) -> i16 {
        0
    }
    pub unsafe fn Which_Zone(_this: *const Self, _t: *const TechnoClass) -> ZoneType {
        ZoneType_ZONE_NONE
    }
}

impl FactoryClass {
    pub unsafe fn Abandon(this: *mut Self) -> bool {
        (*this).IsActive = 0;
        false
    }
    pub unsafe fn Completed(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Completion(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        (*this).Object
    }
    pub unsafe fn Has_Completed(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Set_6(_this: *mut Self, _o: &TechnoTypeClass, _h: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Start(this: *mut Self) -> bool {
        (*this).IsActive = 1;
        false
    }
}

impl CellClass {
    pub unsafe fn Adjacent_Cell(this: *mut Self, _f: FacingType) -> *mut CellClass {
        this
    }
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (*this).OccupierPtr as *mut BuildingClass
    }
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
}

impl MapClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _r: bool) {}
    pub unsafe fn In_Radar_19(_this: *const Self, _c: i16) -> bool {
        false
    }
}

impl MonoClass {
    pub unsafe fn Fill_Attrib(_this: *mut Self, _a: i32, _b: i32, _c: i32, _d: i32, _e: i32) {}
    pub unsafe fn Print(_this: *mut Self, _fmt: *const c_char, _args: Box<[CrtArg]>) {}
    pub unsafe fn Printf(_this: *mut Self, _fmt: *const c_char, _args: Box<[CrtArg]>) {}
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
}

impl CCINIClass {
    pub unsafe fn Clear(_this: *mut Self, _section: *const c_char) {}
    pub unsafe fn Entry_Count(_this: *mut Self, _section: *const c_char) -> i32 {
        0
    }
    pub unsafe fn Get_Entry(
        _this: *mut Self,
        _section: *const c_char,
        _index: i32,
    ) -> *const c_char {
        std::ptr::null()
    }
    pub unsafe fn Get_String_10(
        _this: *mut Self,
        _section: *const c_char,
        _entry: *const c_char,
        _default: *const c_char,
        _buffer: *mut c_char,
        _len: i32,
    ) {
    }
    pub unsafe fn Put_String(
        _this: *mut Self,
        _section: *const c_char,
        _key: *const c_char,
        _value: *const c_char,
    ) {
    }
}

impl GameOptionsClass {
    pub unsafe fn Normalize_Delay(_this: *mut Self, _r: i32) -> i32 {
        0
    }
}

impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _r: i32) -> i32 {
        0
    }
}

impl TechnoTypeClass {
    pub unsafe fn Legal_Placement(_this: *const Self, _c: i16) -> bool {
        false
    }
}
impl BuildingTypeClass {
    pub unsafe fn From_Name(_n: *const c_char) -> StructType {
        StructType_STRUCT_NONE
    }
}
impl HouseTypeClass {
    pub unsafe fn From_Name(_n: *const c_char) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl TriggerTypeClass {
    pub unsafe fn From_Name(_n: *const c_char) -> *mut TriggerTypeClass {
        std::ptr::null_mut()
    }
}
impl VesselTypeClass {
    pub unsafe fn As_Reference(_t: VesselType) -> *const VesselTypeClass {
        std::ptr::null()
    }
}
impl BuildingClass {
    pub unsafe fn construct_3(this: *mut Self, _t: StructType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_BUILDING;
    }
}

// ---------------------------------------------------------------------------
// Free-function recorders (fx).
// ---------------------------------------------------------------------------

pub unsafe fn Adjacent_Cell_148(cell: i16, _facing: FacingType) -> i16 {
    cell
}
pub unsafe fn Adjacent_Cell_150(coord: u32, _dir: DirType) -> u32 {
    coord
}
pub unsafe fn As_Aircraft_185(_t: u16) -> *mut AircraftClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Animation_203(_t: u16) -> *mut AnimClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Coord_142(_t: u16) -> u32 {
    0
}
pub unsafe fn As_Object_211(_t: u16) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Target_152(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn Base_Is_Attacked_162(_s: *mut TechnoClass) {}
pub unsafe fn Bound_140(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}
pub unsafe fn CC_Draw_Shape_156(
    _s: *const c_void,
    _n: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
) {
}
pub unsafe fn CC_Draw_Shape_157(
    _s: *const c_void,
    _n: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _r: *const c_void,
) {
}
pub unsafe fn Coord_Add_149(coord: u32, add: u32) -> u32 {
    coord.wrapping_add(add)
}
pub unsafe fn Coord_Scatter_164(coord: u32, _s: u32, _follow: bool) -> u32 {
    coord
}
pub unsafe fn Coord_Scatter_212(coord: u32, _s: u32, _follow: bool) -> u32 {
    coord
}
pub unsafe fn Coord_Snap_197(coord: u32) -> u32 {
    coord
}
pub unsafe fn Dir_To_32_210(dir: DirType) -> i32 {
    dir as i32
}
pub unsafe fn Direction_143(_from: u32, _to: u32) -> DirType {
    DirType_DIR_N
}
pub unsafe fn Distance_166(_from: u32, _to: u32) -> i32 {
    0
}
pub unsafe fn Find_Or_Make_215(_type: *mut TriggerTypeClass) -> *mut TriggerClass {
    std::ptr::null_mut()
}
pub unsafe fn Get_Mouse_X_159() -> i32 {
    0
}
pub unsafe fn Get_Mouse_Y_160() -> i32 {
    0
}
pub unsafe fn Is_MCV_Deploy_145() -> bool {
    false
}
pub unsafe fn Is_Target_Aircraft_184(_t: u16) -> bool {
    false
}
pub unsafe fn Lepton_To_Pixel_154(lepton: i32) -> i32 {
    lepton
}
pub unsafe fn On_Achievement_Event_167(
    _house: *mut HouseClass,
    _event: *const c_char,
    _value: *const c_char,
) {
}
pub unsafe fn Percent_Chance_144(_percent: i32) -> bool {
    false
}
pub unsafe fn Player_Assign_Mission_158(_m: MissionType, _t: u16) {}
pub unsafe fn Record_The_Kill_198(_s: *mut TechnoClass) {}
pub unsafe fn Shake_The_Screen_165(_amount: i32, _house: HousesType) {}
pub unsafe fn Sidebar_Glyphx_Add_151(
    _type: RTTIType,
    _id: i32,
    _house: *mut HouseClass,
    _cap: bool,
) {
}
pub unsafe fn Sound_Effect_163(_sound: i32, _coord: u32) {}
pub unsafe fn Sound_Effect_168(_sound: i32) {}
pub unsafe fn Speak_161(_vox: VoxType) {}
pub unsafe fn Speak_169(_vox: VoxType, _house: *mut HouseClass) {}
pub unsafe fn Target_Legal_141(_t: u16) -> bool {
    false
}
pub unsafe fn Techno_Draw_Object_153(
    _s: *const c_void,
    _n: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
) {
}
pub unsafe fn Techno_Draw_Object_Virtual_155(
    _s: *const c_void,
    _n: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _dir: DirType,
    _scale: i32,
    _name: *const c_char,
) {
}
pub unsafe fn Text_String_209(_string: i32) -> *const c_char {
    std::ptr::null()
}
pub unsafe fn strtok_213(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    static mut STATE: *mut c_char = std::ptr::null_mut();
    unsafe {
        let mut s = if string.is_null() { STATE } else { string };
        if s.is_null() {
            return std::ptr::null_mut();
        }
        let start = s;
        while !(*s == 0) && cnc_strchr(delimiters, *s as i32).is_null() {
            s = s.add(1);
        }
        if !(*s == 0) {
            *s = 0;
            STATE = s.add(1);
        } else {
            STATE = std::ptr::null_mut();
        }
        start
    }
}

pub mod fx {
    pub use super::{
        strtok_213, Adjacent_Cell_148, Adjacent_Cell_150, As_Aircraft_185, As_Animation_203,
        As_Coord_142, As_Object_211, As_Target_152, Base_Is_Attacked_162, Bound_140,
        CC_Draw_Shape_156, CC_Draw_Shape_157, Coord_Add_149, Coord_Scatter_164, Coord_Scatter_212,
        Coord_Snap_197, Dir_To_32_210, Direction_143, Distance_166, Find_Or_Make_215,
        Get_Mouse_X_159, Get_Mouse_Y_160, Is_MCV_Deploy_145, Is_Target_Aircraft_184,
        Lepton_To_Pixel_154, On_Achievement_Event_167, Percent_Chance_144,
        Player_Assign_Mission_158, Record_The_Kill_198, Shake_The_Screen_165,
        Sidebar_Glyphx_Add_151, Sound_Effect_163, Sound_Effect_168, Speak_161, Speak_169,
        Target_Legal_141, Techno_Draw_Object_153, Techno_Draw_Object_Virtual_155, Text_String_209,
    };
}

// ---------------------------------------------------------------------------
// Typed wrapper and C ABI the differential harness drives (mirrors the
// cnc_building_td wrapper, adapted to the RA generated names: ctor is
// construct_2, BuildingTypes is a DynamicVector of pointers, and the
// BuildingClass methods carry ID/IsActive asserts instead of Validate).
// ---------------------------------------------------------------------------

/// A building with the shipped constructor applied (`BUILDING.CPP` ctor).
pub struct Building {
    pub raw: BuildingClass,
}

impl Building {
    pub fn new(type_: StructType, house: HousesType) -> Self {
        let mut raw: BuildingClass = unsafe { std::mem::zeroed() };
        // TechnoClass(house) base: House points at a static house stub so
        // (*House).ActLike reads deterministically on both sides.
        unsafe {
            let ptr = &mut raw as *mut BuildingClass;
            let techno = ptr as *mut TechnoClass;
            (*techno).House = house_ptr(house);
            BuildingClass::construct_2(ptr, type_, house);
        }
        // The shipped vector `ID()` compares slot addresses, so an
        // unregistered building answers -1 on both sides; preset the field
        // the shipped constructor copies from `Buildings.ID(this)`, and
        // mark active as shipped `operator new`/`Set_Active` does. The
        // generated methods assert both.
        raw.ID = -1;
        raw.IsActive = 1;
        Building { raw }
    }
    pub fn bare() -> Self {
        Building {
            raw: unsafe { std::mem::zeroed() },
        }
    }
}

fn house_ptr(house: HousesType) -> *mut HouseClass {
    static mut HOUSES: [HouseClass; 20] = unsafe { std::mem::zeroed() };
    unsafe {
        let idx = if house < 0 || house >= 20 {
            0
        } else {
            house as usize
        };
        let p = &mut *(&raw mut HOUSES[idx]);
        p.ActLike = house;
        p
    }
}

#[no_mangle]
pub extern "C" fn cnc_building_new(type_: i32, house: i32) -> *mut Building {
    Box::into_raw(Box::new(Building::new(
        type_ as StructType,
        house as HousesType,
    )))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_destroy(b: *mut Building) {
    drop(Box::from_raw(b));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_to_struct(b: *const Building) -> i32 {
    BuildingClass::to_StructType(&raw const (*b).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_building_type(
    struct_type: i32,
    cost: i32,
    power: i32,
    drain: i32,
    capacity: u32,
    max_strength: i32,
    primary: i32,
    two_shooter: u32,
    max_ammo: i32,
    sight: i32,
    is_factory: u32,
    to_build: i32,
) {
    if struct_type < 0 || struct_type >= 1024 {
        return;
    }
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_109);
    let slot_ptr = DynamicVectorClass_BuildingTypeClass_ptr_::Ptr_6(vec, struct_type);
    if (*slot_ptr).is_null() {
        *slot_ptr = Box::into_raw(Box::new(std::mem::zeroed::<BuildingTypeClass>()));
    }
    let slot = &mut **slot_ptr;
    slot.Type = struct_type as StructType;
    slot.Cost = cost;
    slot.Power = power;
    slot.Drain = drain;
    slot.Capacity = capacity;
    slot.MaxStrength = max_strength as u16;
    slot.Primary = primary as WeaponType;
    slot.IsTwoShooter = two_shooter;
    slot.MaxAmmo = max_ammo;
    slot.SightRange = sight;
    slot.IsFactory = is_factory;
    slot.ToBuild = to_build as RTTIType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_power_output(b: *const Building) -> i32 {
    BuildingClass::Power_Output(&raw const (*b).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_as_target(b: *const Building) -> i32 {
    ObjectClass::As_Target(&raw const (*b).raw as *const ObjectClass) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_center_coord(b: *const Building) -> u32 {
    (*b).raw.Center_Coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_target_coord(b: *const Building) -> u32 {
    (*b).raw.Target_Coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_refund_amount(b: *const Building) -> i32 {
    TechnoClass::Refund_Amount(&raw const (*b).raw as *const TechnoClass)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_pip_count(b: *const Building) -> i32 {
    (*b).raw.Pip_Count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_can_demolish(b: *const Building) -> bool {
    (*b).raw.Can_Demolish()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_can_capture(b: *const Building) -> bool {
    (*b).raw.Can_Capture()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_fire_direction(b: *const Building) -> i32 {
    (*b).raw.Fire_Direction() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_get_strength(b: *const Building) -> i32 {
    (*b).raw.Strength as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_strength(b: *mut Building, v: i32) {
    (*b).raw.Strength = v as i16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_get_coord(b: *const Building) -> u32 {
    (*b).raw.Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_coord(b: *mut Building, v: u32) {
    (*b).raw.Coord = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_get_bstate(b: *const Building) -> i32 {
    (*b).raw.BState as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_bstate(b: *mut Building, v: i32) {
    (*b).raw.BState = v as BStateType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_get_actlike(b: *const Building) -> i32 {
    (*b).raw.ActLike as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_get_is_captured(b: *const Building) -> u32 {
    (*b).raw.IsCaptured
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_scenario_init(v: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_60) = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_session_type(v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_62)).Type = v as GameEnum;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_set_type_flags(
    struct_type: i32,
    captureable: u32,
    unsellable: u32,
    has_buildup: u32,
) {
    if !(0..1024).contains(&struct_type) {
        return;
    }
    let vec = std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_109);
    let slot_ptr = DynamicVectorClass_BuildingTypeClass_ptr_::Ptr_6(vec, struct_type);
    if (*slot_ptr).is_null() {
        *slot_ptr = Box::into_raw(Box::new(std::mem::zeroed()));
    }
    let slot = &mut **slot_ptr;
    slot.IsCaptureable = captureable;
    slot.IsUnsellable = unsellable;
    slot.BuildupData = if has_buildup != 0 {
        1 as *const std::ffi::c_void
    } else {
        std::ptr::null()
    };
}
