//! Reinforcements -- `TIBERIANDAWN/REINF.CPP`, translated.
//!
//! The TD unit is the older monolithic form: `Do_Reinforcements`
//! (transport/source determination, shipping/north/air/beach placement
//! switches) plus `Create_Special_Reinforcement` and
//! `Create_Air_Reinforcement`. Team types carry `Class[]`/`DesiredNum[]`
//! and mission `Argument` fields.
//!
//! Measured with `tools/measure_units.py --defines shipped`: 304 own live
//! lines reaching `AircraftClass`, `AircraftTypeClass`, `BuildingClass`,
//! `CellClass`, `FootClass`, `HouseClass`, `ObjectClass`, `TeamClass`,
//! `TeamTypeClass`, `TechnoClass`, `TechnoTypeClass` and `UnitClass`. The
//! eight shipped bodies (`_Pop_Group_Out_Of_Object`, `_Need_To_Take`,
//! `_Create_Group`, `_Consists_Only_Of_Infantry`, `_Who_Can_Pop_Out_Of`,
//! `Do_Reinforcements`, `Create_Special_Reinforcement`,
//! `Create_Air_Reinforcement`) are translated over the de-virtualised
//! closure in `cpp/extracted/reinf_td/reinfstub.h`: flattened object/team/map
//! fields with recorder hooks, the harness object/type/house/cell registries,
//! and the shipped helper formulas. The recorder layout mirrors
//! `reinfstub.cpp` field for field.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;
use std::ffi::{c_char, c_void};

// ---------------------------------------------------------------------------
// Recorder + registries (mirror `reinfstub.cpp`)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub TeamCtor_Calls: i32,
    pub TeamForceActive_Calls: i32,
    pub TeamAdd_Calls: i32,
    pub TeamAdd_Return: i32,
    pub TeamAdd_LastId: i32,
    pub CreateOneOf_Calls: i32,
    pub CreateOneOf_LastHouseId: i32,
    pub HouseAsPointer_Calls: i32,
    pub HouseAsPointer_LastHouse: i32,
    pub GetQuantity_Calls: i32,
    pub GetQuantity_LastStruct: i32,
    pub GetQuantity_Return: i32,
    pub MapCalcCell_Calls: i32,
    pub MapCalcCell_LastSource: i32,
    pub MapCalcCell_LastOrigin: i32,
    pub MapCalcCell_LastArg3: i32,
    pub MapCalcCell_LastSpeed: i32,
    pub MapCalcCell_Return: i32,
    pub MapInRadar_Calls: i32,
    pub MapInRadar_Return: i32,
    pub ExitObject_Calls: i32,
    pub ExitObject_Return: i32,
    pub Attach_Calls: i32,
    pub Attach_LastFootId: i32,
    pub Attach_LastThisId: i32,
    pub AssignMission_Calls: i32,
    pub AssignMission_LastMission: i32,
    pub AssignDest_Calls: i32,
    pub AssignDest_LastTarget: u32,
    pub AssignTarget_Calls: i32,
    pub AssignTarget_LastTarget: u32,
    pub Commence_Calls: i32,
    pub Unlimbo_Calls: i32,
    pub Unlimbo_LastCoord: u32,
    pub Unlimbo_LastDir: i32,
    pub Unlimbo_Return: i32,
    pub CanEnter_Calls: i32,
    pub CanEnter_LastCell: i32,
    pub CanEnter_Return: i32,
    pub DeleteFoot_Calls: i32,
    pub DeleteTechno_Calls: i32,
    pub DeleteTeam_Calls: i32,
    pub DeleteTeamType_Calls: i32,
    pub Speak_Calls: i32,
    pub Speak_LastVox: i32,
    pub Speak_LastCoord: u32,
    pub Speak_HouseNull: i32,
    pub RandomPick_Calls: i32,
    pub RandomPick_Return: i32,
    pub AircraftCount_Calls: i32,
    pub AircraftPtr_Calls: i32,
    pub TeamCtor_LastHouseId: i32,
    pub FindDockingBay_Calls: i32,
    pub FindDockingBay_LastStruct: i32,
    pub FindDockingBay_LastKeepOnly: i32,
    pub FindDockingBay_ReturnId: i32,
    pub DockingCoord_Calls: i32,
    pub DockingCoord_Return: u32,
    pub GreatestThreat_Calls: i32,
    pub GreatestThreat_LastThreat: i32,
    pub GreatestThreat_Return: u32,
    pub SetReinfDelay_Calls: i32,
    pub SetReinfDelay_LastDelay: i64,
    pub SomethingAttached_Calls: i32,
    pub SomethingAttached_Return: i32,
    pub CellGenerallyClear_Calls: i32,
    pub CellGenerallyClear_Return: i32,
    pub BuildingAsTarget_Calls: i32,
    pub BuildingAsTarget_Return: u32,
}

const fn record_default() -> Record {
    Record {
        TeamCtor_Calls: 0,
        TeamForceActive_Calls: 0,
        TeamAdd_Calls: 0,
        TeamAdd_Return: 1,
        TeamAdd_LastId: 0,
        CreateOneOf_Calls: 0,
        CreateOneOf_LastHouseId: 0,
        HouseAsPointer_Calls: 0,
        HouseAsPointer_LastHouse: 0,
        GetQuantity_Calls: 0,
        GetQuantity_LastStruct: 0,
        GetQuantity_Return: 0,
        MapCalcCell_Calls: 0,
        MapCalcCell_LastSource: 0,
        MapCalcCell_LastOrigin: 0,
        MapCalcCell_LastArg3: 0,
        MapCalcCell_LastSpeed: 0,
        MapCalcCell_Return: 0,
        MapInRadar_Calls: 0,
        MapInRadar_Return: 0,
        ExitObject_Calls: 0,
        ExitObject_Return: 2,
        Attach_Calls: 0,
        Attach_LastFootId: 0,
        Attach_LastThisId: 0,
        AssignMission_Calls: 0,
        AssignMission_LastMission: 0,
        AssignDest_Calls: 0,
        AssignDest_LastTarget: 0,
        AssignTarget_Calls: 0,
        AssignTarget_LastTarget: 0,
        Commence_Calls: 0,
        Unlimbo_Calls: 0,
        Unlimbo_LastCoord: 0,
        Unlimbo_LastDir: 0,
        Unlimbo_Return: 1,
        CanEnter_Calls: 0,
        CanEnter_LastCell: 0,
        CanEnter_Return: 0,
        DeleteFoot_Calls: 0,
        DeleteTechno_Calls: 0,
        DeleteTeam_Calls: 0,
        DeleteTeamType_Calls: 0,
        Speak_Calls: 0,
        Speak_LastVox: 0,
        Speak_LastCoord: 0,
        Speak_HouseNull: 0,
        RandomPick_Calls: 0,
        RandomPick_Return: 0,
        AircraftCount_Calls: 0,
        AircraftPtr_Calls: 0,
        TeamCtor_LastHouseId: 0,
        FindDockingBay_Calls: 0,
        FindDockingBay_LastStruct: 0,
        FindDockingBay_LastKeepOnly: 0,
        FindDockingBay_ReturnId: -1,
        DockingCoord_Calls: 0,
        DockingCoord_Return: 0,
        GreatestThreat_Calls: 0,
        GreatestThreat_LastThreat: 0,
        GreatestThreat_Return: 0,
        SetReinfDelay_Calls: 0,
        SetReinfDelay_LastDelay: 0,
        SomethingAttached_Calls: 0,
        SomethingAttached_Return: 0,
        CellGenerallyClear_Calls: 0,
        CellGenerallyClear_Return: 1,
        BuildingAsTarget_Calls: 0,
        BuildingAsTarget_Return: 0,
    }
}

static mut RECORD: Record = record_default();
static mut MAP: MapClass = MapClass {
    MapCellX: 0,
    MapCellY: 0,
    MapCellWidth: 0,
    MapCellHeight: 0,
};
static mut SPECIAL: SpecialStub = SpecialStub { ModernBalance: 0 };
static mut GAME_TO_PLAY: GameType = GameType_GAME_NORMAL;
static mut SCEN: ScenStub = ScenStub { Waypoint: [0; 64] };
static mut AIRCRAFT_LIST: AircraftList = AircraftList {};
static mut PLAYER_PTR: *mut HouseClass = std::ptr::null_mut();
static mut SCENARIO_INIT: i32 = 0;
static mut IS_TANYA_DEAD: bool = false;

static mut TYPE_PTRS: [*mut TechnoTypeClass; 16] = [std::ptr::null_mut(); 16];
static mut AIR_TYPE_TABLE: [AircraftTypeClass; 16] = [AircraftTypeClass {
    MaxPassengersValue: 0,
    Speed: 0,
    IsTransporter: 0,
    TypeRTTI: 0,
    Type: 0,
    MaxSpeed: 0,
    IsFixedWing: 0,
}; 16];
static mut UNIT_TYPE_TABLE: [UnitTypeClass; 16] = [UnitTypeClass {
    MaxPassengersValue: 0,
    Speed: 0,
    IsTransporter: 0,
    TypeRTTI: 0,
    Type: 0,
}; 16];
static mut HOUSE_TABLE: [HouseClass; 32] = [HouseClass {
    Class: std::ptr::null(),
    Edge: 0,
    Control: ControlStub { Edge: 0 },
}; 32];
static mut HOUSE_TYPE_TABLE: [HouseTypeClass; 32] = [HouseTypeClass { House: 0 }; 32];
static mut HOUSE_REGISTERED: [bool; 32] = [false; 32];
static mut CELLS: [CellClass; 16384] = [CellClass {
    BuildingPtr: std::ptr::null_mut(),
    UnitPtr: std::ptr::null_mut(),
}; 16384];

#[derive(Clone, Copy)]
struct ObjEntry {
    Ptr: *mut c_void,
    Kind: i32,
}
static mut OBJ_TABLE: [ObjEntry; 32] = [ObjEntry {
    Ptr: std::ptr::null_mut(),
    Kind: 0,
}; 32];
static mut OBJ_COUNT: i32 = 0;
static mut CREATE_QUEUE: [i32; 32] = [0; 32];
static mut CREATE_QUEUE_LEN: i32 = 0;
static mut CREATE_QUEUE_POS: i32 = 0;
static mut AIRCRAFT_TABLE: [*mut AircraftClass; 16] = [std::ptr::null_mut(); 16];
static mut AIRCRAFT_COUNT_REG: i32 = 0;

fn rec_mut() -> &'static mut Record {
    unsafe { &mut *(&raw mut RECORD) }
}

pub fn record_reset() {
    unsafe {
        (&raw mut RECORD).write(record_default());
        OBJ_COUNT = 0;
        CREATE_QUEUE_LEN = 0;
        CREATE_QUEUE_POS = 0;
        AIRCRAFT_COUNT_REG = 0;
        HOUSE_REGISTERED = [false; 32];
        PLAYER_PTR = std::ptr::null_mut();
        SCENARIO_INIT = 0;
        IS_TANYA_DEAD = false;
        SCEN = ScenStub { Waypoint: [0; 64] };
        for i in 0..16384 {
            (*(&raw mut CELLS))[i].BuildingPtr = std::ptr::null_mut();
            (*(&raw mut CELLS))[i].UnitPtr = std::ptr::null_mut();
        }
    }
}

pub fn record_ptr() -> *const Record {
    &raw const RECORD
}

fn obj_id_of(ptr: *const c_void) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        for i in 0..OBJ_COUNT {
            if (*(&raw const OBJ_TABLE))[i as usize].Ptr == ptr as *mut c_void {
                return i;
            }
        }
        -1
    }
}

fn house_id_of(house: *const HouseClass) -> i32 {
    if house.is_null() {
        return -1;
    }
    unsafe {
        for i in 0..32 {
            if &raw const (*(&raw const HOUSE_TABLE))[i] == house {
                return i as i32;
            }
        }
        -1
    }
}

pub unsafe fn map_ptr() -> *mut MapClass {
    &raw mut MAP
}
pub unsafe fn scen_ptr() -> *mut ScenStub {
    &raw mut SCEN
}
pub unsafe fn aircraft_ptr() -> *mut AircraftList {
    &raw mut AIRCRAFT_LIST
}
pub unsafe fn rec_player_ptr() -> *mut HouseClass {
    unsafe { *(&raw const PLAYER_PTR) }
}
pub unsafe fn rec_is_tanya_dead() -> bool {
    unsafe { *(&raw const IS_TANYA_DEAD) }
}
pub unsafe fn scenario_init_inc() {
    unsafe { SCENARIO_INIT += 1 }
}
pub unsafe fn scenario_init_dec() {
    unsafe { SCENARIO_INIT -= 1 }
}
pub fn get_scenario_init() -> i32 {
    unsafe { *(&raw const SCENARIO_INIT) }
}

// -- recorder hooks -----------------------------------------------------------

pub unsafe fn rec_create_one_of(house: *mut HouseClass) -> *mut FootClass {
    unsafe {
        let r = rec_mut();
        r.CreateOneOf_Calls += 1;
        r.CreateOneOf_LastHouseId = house_id_of(house.cast_const());
        if (*(&raw const CREATE_QUEUE_POS)) >= (*(&raw const CREATE_QUEUE_LEN)) {
            return std::ptr::null_mut();
        }
        let pos = *(&raw const CREATE_QUEUE_POS);
        (*(&raw mut CREATE_QUEUE_POS)) = pos + 1;
        let id = (*(&raw const CREATE_QUEUE))[pos as usize];
        if id < 0 || id >= (*(&raw const OBJ_COUNT)) {
            return std::ptr::null_mut();
        }
        (*(&raw const OBJ_TABLE))[id as usize].Ptr as *mut FootClass
    }
}

pub unsafe fn rec_aircraft_type_ptr(type_: AircraftType) -> *mut AircraftTypeClass {
    unsafe {
        let idx = type_ as i32;
        if idx < 0 || idx >= 16 {
            return std::ptr::null_mut();
        }
        &raw mut (*(&raw mut AIR_TYPE_TABLE))[idx as usize]
    }
}

pub unsafe fn rec_get_quantity(type_: StructType) -> i32 {
    let r = rec_mut();
    r.GetQuantity_Calls += 1;
    r.GetQuantity_LastStruct = type_ as i32;
    r.GetQuantity_Return
}

pub unsafe fn rec_house_as_pointer(house: HousesType) -> *mut HouseClass {
    unsafe {
        let r = rec_mut();
        r.HouseAsPointer_Calls += 1;
        r.HouseAsPointer_LastHouse = house as i32;
        let idx = house as i32;
        if idx < 0 || idx >= 32 || !(*(&raw const HOUSE_REGISTERED))[idx as usize] {
            return std::ptr::null_mut();
        }
        &raw mut (*(&raw mut HOUSE_TABLE))[idx as usize]
    }
}

pub unsafe fn rec_team_construct(_teamtype: *const TeamTypeClass, house: *mut HouseClass) {
    let r = rec_mut();
    r.TeamCtor_Calls += 1;
    r.TeamCtor_LastHouseId = house_id_of(house.cast_const());
}
pub unsafe fn rec_team_force_active() {
    rec_mut().TeamForceActive_Calls += 1;
}
pub unsafe fn rec_team_add(foot: *mut FootClass) -> bool {
    let r = rec_mut();
    r.TeamAdd_Calls += 1;
    r.TeamAdd_LastId = obj_id_of(foot.cast_const() as *const c_void);
    r.TeamAdd_Return != 0
}
pub unsafe fn rec_exit_object(_techno: *mut TechnoClass) -> i32 {
    let r = rec_mut();
    r.ExitObject_Calls += 1;
    r.ExitObject_Return
}
pub unsafe fn rec_attach(this: *mut TechnoClass, foot: *mut FootClass) {
    let r = rec_mut();
    r.Attach_Calls += 1;
    r.Attach_LastFootId = obj_id_of(foot.cast_const() as *const c_void);
    r.Attach_LastThisId = obj_id_of(this.cast_const() as *const c_void);
}
pub unsafe fn rec_assign_mission(mission: MissionType) {
    let r = rec_mut();
    r.AssignMission_Calls += 1;
    r.AssignMission_LastMission = mission as i32;
}
pub unsafe fn rec_assign_destination(target: u32) {
    let r = rec_mut();
    r.AssignDest_Calls += 1;
    r.AssignDest_LastTarget = target;
}
pub unsafe fn rec_assign_target(target: u32) {
    let r = rec_mut();
    r.AssignTarget_Calls += 1;
    r.AssignTarget_LastTarget = target;
}
pub unsafe fn rec_commence() {
    rec_mut().Commence_Calls += 1;
}
pub unsafe fn rec_unlimbo(coord: u32, dir: DirType) -> bool {
    let r = rec_mut();
    r.Unlimbo_Calls += 1;
    r.Unlimbo_LastCoord = coord;
    r.Unlimbo_LastDir = dir as i32;
    r.Unlimbo_Return != 0
}
pub unsafe fn rec_can_enter_cell(cell: i16) -> MoveType {
    let r = rec_mut();
    r.CanEnter_Calls += 1;
    r.CanEnter_LastCell = cell as i32;
    r.CanEnter_Return as MoveType
}
pub unsafe fn rec_cell_adjacent(this: *mut CellClass, facing: FacingType) -> *mut CellClass {
    unsafe {
        let base = (&raw mut CELLS) as *mut CellClass;
        let idx = (((this as usize) - (base as usize)) / std::mem::size_of::<CellClass>()) as i32;
        let x = Cell_X_2(idx as i16);
        let y = Cell_Y_3(idx as i16);
        let (nx, ny) = match facing as i32 {
            0 => (x, y - 1),
            1 => (x + 1, y - 1),
            2 => (x + 1, y),
            3 => (x + 1, y + 1),
            4 => (x, y + 1),
            5 => (x - 1, y + 1),
            6 => (x - 1, y),
            7 => (x - 1, y - 1),
            _ => (x, y),
        };
        if nx < 0 || ny < 0 || nx >= 128 || ny >= 128 {
            return std::ptr::null_mut();
        }
        &raw mut (*(&raw mut CELLS))[(ny * 128 + nx) as usize]
    }
}
pub unsafe fn rec_map_cell(cell: i16) -> *mut CellClass {
    unsafe {
        let mut c = cell as i32;
        if c < 0 || c >= 16384 {
            c = 0;
        }
        &raw mut (*(&raw mut CELLS))[c as usize]
    }
}
pub unsafe fn rec_map_calculated_cell(
    source: SourceType,
    origin: i32,
    arg3: i32,
    speed: i32,
) -> i16 {
    let r = rec_mut();
    r.MapCalcCell_Calls += 1;
    r.MapCalcCell_LastSource = source as i32;
    r.MapCalcCell_LastOrigin = origin;
    r.MapCalcCell_LastArg3 = arg3;
    r.MapCalcCell_LastSpeed = speed;
    r.MapCalcCell_Return as i16
}
pub unsafe fn rec_map_in_radar(_cell: i16) -> bool {
    let r = rec_mut();
    r.MapInRadar_Calls += 1;
    r.MapInRadar_Return != 0
}
pub unsafe fn rec_aircraft_count() -> i32 {
    let r = rec_mut();
    r.AircraftCount_Calls += 1;
    unsafe { *(&raw const AIRCRAFT_COUNT_REG) }
}
pub unsafe fn rec_aircraft_ptr(index: i32) -> *mut AircraftClass {
    unsafe {
        rec_mut().AircraftPtr_Calls += 1;
        if index < 0 || index >= (*(&raw const AIRCRAFT_COUNT_REG)) {
            return std::ptr::null_mut();
        }
        (*(&raw const AIRCRAFT_TABLE))[index as usize]
    }
}
pub unsafe fn rec_random_pick(_low: DirType, _high: DirType) -> DirType {
    let r = rec_mut();
    r.RandomPick_Calls += 1;
    r.RandomPick_Return as DirType
}
pub unsafe fn rec_speak(vox: i32, house: *mut HouseClass, coord: u32) {
    let r = rec_mut();
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox;
    r.Speak_LastCoord = coord;
    r.Speak_HouseNull = house.is_null() as i32;
}
pub unsafe fn rec_delete_foot(_ptr: *mut FootClass) {
    rec_mut().DeleteFoot_Calls += 1;
}
pub unsafe fn rec_delete_techno(_ptr: *mut TechnoClass) {
    rec_mut().DeleteTechno_Calls += 1;
}
pub unsafe fn rec_delete_team(_ptr: *mut TeamClass) {
    rec_mut().DeleteTeam_Calls += 1;
}
pub unsafe fn rec_delete_teamtype(_ptr: *mut TeamTypeClass) {
    rec_mut().DeleteTeamType_Calls += 1;
}

pub unsafe fn special_ptr() -> *mut SpecialStub {
    &raw mut SPECIAL
}
pub unsafe fn rec_game_to_play() -> GameType {
    unsafe { *(&raw const GAME_TO_PLAY) }
}
pub unsafe fn rec_unit_type_as_reference(type_: UnitType) -> *const UnitTypeClass {
    let mut index = type_ as i32;
    if index < 0 || index >= 16 {
        index = 0;
    }
    unsafe { &raw const (*(&raw const UNIT_TYPE_TABLE))[index as usize] }
}
pub unsafe fn rec_find_docking_bay(type_: StructType, keeponly: bool) -> *const BuildingClass {
    let r = rec_mut();
    r.FindDockingBay_Calls += 1;
    r.FindDockingBay_LastStruct = type_ as i32;
    r.FindDockingBay_LastKeepOnly = keeponly as i32;
    let id = r.FindDockingBay_ReturnId;
    if id < 0 {
        return std::ptr::null();
    }
    object_ptr(id) as *const BuildingClass
}
pub unsafe fn rec_docking_coord() -> u32 {
    let r = rec_mut();
    r.DockingCoord_Calls += 1;
    r.DockingCoord_Return
}
pub unsafe fn rec_building_as_target() -> u32 {
    let r = rec_mut();
    r.BuildingAsTarget_Calls += 1;
    r.BuildingAsTarget_Return
}
pub unsafe fn rec_greatest_threat(threat: i32) -> u32 {
    let r = rec_mut();
    r.GreatestThreat_Calls += 1;
    r.GreatestThreat_LastThreat = threat;
    r.GreatestThreat_Return
}
pub unsafe fn rec_set_reinforcement_delay(delay: i64) {
    let r = rec_mut();
    r.SetReinfDelay_Calls += 1;
    r.SetReinfDelay_LastDelay = delay;
}
pub unsafe fn rec_something_attached() -> bool {
    let r = rec_mut();
    r.SomethingAttached_Calls += 1;
    r.SomethingAttached_Return != 0
}
pub unsafe fn rec_cell_generally_clear() -> bool {
    let r = rec_mut();
    r.CellGenerallyClear_Calls += 1;
    r.CellGenerallyClear_Return != 0
}

// -- fixture setters ----------------------------------------------------------

pub fn new_object(kind: i32, rtti: RTTIType) -> i32 {
    unsafe {
        let ptr: *mut c_void = match kind {
            1 => Box::leak(Box::new(std::mem::zeroed::<AircraftClass>())) as *mut AircraftClass
                as *mut c_void,
            2 => Box::leak(Box::new(std::mem::zeroed::<UnitClass>())) as *mut UnitClass
                as *mut c_void,
            3 => Box::leak(Box::new(std::mem::zeroed::<BuildingClass>())) as *mut BuildingClass
                as *mut c_void,
            4 => Box::leak(Box::new(std::mem::zeroed::<InfantryClass>())) as *mut InfantryClass
                as *mut c_void,
            _ => Box::leak(Box::new(std::mem::zeroed::<FootClass>())) as *mut FootClass
                as *mut c_void,
        };
        (*(ptr as *mut ObjectClass)).RTTI = rtti;
        (*(ptr as *mut ObjectClass)).Next = std::ptr::null_mut();
        (*(ptr as *mut ObjectClass)).Strength = 0;
        if kind == 1 {
            (*(ptr as *mut AircraftClass)).Passenger = InfantryType_INFANTRY_NONE;
        }
        let id = *(&raw const OBJ_COUNT);
        (*(&raw mut OBJ_TABLE))[id as usize] = ObjEntry {
            Ptr: ptr,
            Kind: kind,
        };
        (*(&raw mut OBJ_COUNT)) = id + 1;
        id
    }
}

pub fn object_ptr(id: i32) -> *mut c_void {
    unsafe { (*(&raw const OBJ_TABLE))[id as usize].Ptr }
}

pub fn obj_id_of_ptr(ptr: *const c_void) -> i32 {
    obj_id_of(ptr)
}

pub fn set_next(id: i32, next_id: i32) {
    unsafe {
        (*(object_ptr(id) as *mut ObjectClass)).Next = if next_id >= 0 {
            object_ptr(next_id) as *mut ObjectClass
        } else {
            std::ptr::null_mut()
        };
    }
}

pub fn obj_next_id(id: i32) -> i32 {
    unsafe { obj_id_of((*(object_ptr(id) as *mut ObjectClass)).Next.cast_const() as *const c_void) }
}

pub fn set_strength(id: i32, value: i32) {
    unsafe { (*(object_ptr(id) as *mut ObjectClass)).Strength = value }
}

pub fn set_is_locked(id: i32, value: u32) {
    unsafe { (*(object_ptr(id) as *mut TechnoClass)).IsLocked = value }
}

pub fn get_is_locked(id: i32) -> u32 {
    unsafe { (*(object_ptr(id) as *mut TechnoClass)).IsLocked }
}

pub fn set_is_loaner(id: i32, value: u32) {
    unsafe { (*(object_ptr(id) as *mut TechnoClass)).IsALoaner = value }
}

pub fn get_is_loaner(id: i32) -> u32 {
    unsafe { (*(object_ptr(id) as *mut TechnoClass)).IsALoaner }
}

pub fn set_is_initiated(id: i32, value: u32) {
    unsafe { (*(object_ptr(id) as *mut FootClass)).IsInitiated = value }
}

pub fn get_is_initiated(id: i32) -> u32 {
    unsafe { (*(object_ptr(id) as *mut FootClass)).IsInitiated }
}

pub fn set_object_house(id: i32, house_index: i32) {
    unsafe {
        (*(object_ptr(id) as *mut TechnoClass)).House =
            &raw mut (*(&raw mut HOUSE_TABLE))[house_index as usize];
    }
}

pub fn type_ptr_mut(index: usize) -> *mut TechnoTypeClass {
    unsafe {
        if (*(&raw const TYPE_PTRS))[index].is_null() {
            (*(&raw mut TYPE_PTRS))[index] =
                Box::leak(Box::new(std::mem::zeroed::<TechnoTypeClass>()));
        }
        (*(&raw const TYPE_PTRS))[index]
    }
}

pub fn set_type(
    index: usize,
    maxpass: i32,
    speed: SpeedType,
    transporter: u32,
    type_rtti: RTTIType,
) {
    unsafe {
        (*type_ptr_mut(index)).MaxPassengersValue = maxpass;
        (*type_ptr_mut(index)).Speed = speed;
        (*type_ptr_mut(index)).IsTransporter = transporter;
        (*type_ptr_mut(index)).TypeRTTI = type_rtti;
    }
}

pub fn set_aircraft_type(
    index: usize,
    type_: AircraftType,
    maxpass: i32,
    speed: SpeedType,
    transporter: u32,
    maxspeed: i32,
    fixedwing: u32,
) {
    unsafe {
        (*(&raw mut AIR_TYPE_TABLE))[index].Type = type_;
        (*(&raw mut AIR_TYPE_TABLE))[index].MaxPassengersValue = maxpass;
        (*(&raw mut AIR_TYPE_TABLE))[index].Speed = speed;
        (*(&raw mut AIR_TYPE_TABLE))[index].IsTransporter = transporter;
        (*(&raw mut AIR_TYPE_TABLE))[index].TypeRTTI = RTTIType_RTTI_AIRCRAFTTYPE;
        (*(&raw mut AIR_TYPE_TABLE))[index].MaxSpeed = maxspeed;
        (*(&raw mut AIR_TYPE_TABLE))[index].IsFixedWing = fixedwing;
    }
}

pub fn set_unit_type(
    index: usize,
    type_: UnitType,
    maxpass: i32,
    speed: SpeedType,
    transporter: u32,
) {
    unsafe {
        (*(&raw mut UNIT_TYPE_TABLE))[index].Type = type_;
        (*(&raw mut UNIT_TYPE_TABLE))[index].MaxPassengersValue = maxpass;
        (*(&raw mut UNIT_TYPE_TABLE))[index].Speed = speed;
        (*(&raw mut UNIT_TYPE_TABLE))[index].IsTransporter = transporter;
        (*(&raw mut UNIT_TYPE_TABLE))[index].TypeRTTI = RTTIType_RTTI_UNITTYPE;
    }
}

pub fn type_ptr(index: usize) -> *const TechnoTypeClass {
    type_ptr_mut(index)
}

pub fn unit_type_ptr(index: usize) -> *const UnitTypeClass {
    unsafe { &raw const (*(&raw const UNIT_TYPE_TABLE))[index] }
}

pub fn aircraft_type_ptr(index: usize) -> *const AircraftTypeClass {
    unsafe { &raw const (*(&raw const AIR_TYPE_TABLE))[index] }
}

pub fn set_object_type_ptr(id: i32, type_index: usize) {
    unsafe { (*(object_ptr(id) as *mut TechnoClass)).TypePtr = type_ptr(type_index) }
}

pub fn set_object_aircraft_class(id: i32, air_index: usize) {
    unsafe { (*(object_ptr(id) as *mut AircraftClass)).Class = aircraft_type_ptr(air_index) }
}

pub fn set_object_unit_class(id: i32, unit_index: usize) {
    unsafe {
        (*(object_ptr(id) as *mut UnitClass)).Class =
            &raw const (*(&raw const UNIT_TYPE_TABLE))[unit_index];
    }
}

pub fn set_is_owned_by_player(id: i32, value: u32) {
    unsafe { (*(object_ptr(id) as *mut AircraftClass)).IsOwnedByPlayer = value }
}

pub fn set_passenger(id: i32, passenger: InfantryType) {
    unsafe { (*(object_ptr(id) as *mut AircraftClass)).Passenger = passenger }
}

pub fn get_passenger(id: i32) -> InfantryType {
    unsafe { (*(object_ptr(id) as *mut AircraftClass)).Passenger }
}

pub fn queue_create(id: i32) {
    unsafe {
        let len = *(&raw const CREATE_QUEUE_LEN);
        (*(&raw mut CREATE_QUEUE))[len as usize] = id;
        (*(&raw mut CREATE_QUEUE_LEN)) = len + 1;
    }
}

pub fn set_house(index: usize, house: HousesType, edge: SourceType, is_player: bool) {
    unsafe {
        (*(&raw mut HOUSE_TYPE_TABLE))[index].House = house;
        (*(&raw mut HOUSE_TABLE))[index].Class = &raw const (*(&raw const HOUSE_TYPE_TABLE))[index];
        (*(&raw mut HOUSE_TABLE))[index].Edge = edge;
        (*(&raw mut HOUSE_TABLE))[index].Control.Edge = edge;
        (*(&raw mut HOUSE_REGISTERED))[index] = true;
        if is_player {
            PLAYER_PTR = &raw mut (*(&raw mut HOUSE_TABLE))[index];
        }
    }
}

pub fn house_ptr(index: usize) -> *mut HouseClass {
    unsafe { &raw mut (*(&raw mut HOUSE_TABLE))[index] }
}

pub fn set_waypoint(index: usize, value: i32) {
    unsafe { (*(&raw mut SCEN)).Waypoint[index] = value }
}

pub fn set_cell_building(cell: i32, object_id: i32) {
    unsafe {
        (*(&raw mut CELLS))[cell as usize].BuildingPtr = if object_id >= 0 {
            object_ptr(object_id) as *mut BuildingClass
        } else {
            std::ptr::null_mut()
        };
    }
}

pub fn set_cell_unit(cell: i32, object_id: i32) {
    unsafe {
        (*(&raw mut CELLS))[cell as usize].UnitPtr = if object_id >= 0 {
            object_ptr(object_id) as *mut UnitClass
        } else {
            std::ptr::null_mut()
        };
    }
}

pub fn register_aircraft(object_id: i32) {
    unsafe {
        let n = *(&raw const AIRCRAFT_COUNT_REG);
        (*(&raw mut AIRCRAFT_TABLE))[n as usize] = object_ptr(object_id) as *mut AircraftClass;
        (*(&raw mut AIRCRAFT_COUNT_REG)) = n + 1;
    }
}

pub fn set_is_tanya_dead(value: bool) {
    unsafe { IS_TANYA_DEAD = value }
}

pub fn set_team_add_return(value: i32) {
    rec_mut().TeamAdd_Return = value;
}
pub fn set_get_quantity_return(value: i32) {
    rec_mut().GetQuantity_Return = value;
}
pub fn set_map_calc_cell_return(value: i32) {
    rec_mut().MapCalcCell_Return = value;
}
pub fn set_map_in_radar_return(value: i32) {
    rec_mut().MapInRadar_Return = value;
}
pub fn set_exit_object_return(value: i32) {
    rec_mut().ExitObject_Return = value;
}
pub fn set_unlimbo_return(value: i32) {
    rec_mut().Unlimbo_Return = value;
}
pub fn set_can_enter_return(value: i32) {
    rec_mut().CanEnter_Return = value;
}
pub fn set_random_pick_return(value: i32) {
    rec_mut().RandomPick_Return = value;
}
pub fn set_find_docking_bay_return(value: i32) {
    rec_mut().FindDockingBay_ReturnId = value;
}
pub fn set_docking_coord_return(value: u32) {
    rec_mut().DockingCoord_Return = value;
}
pub fn set_greatest_threat_return(value: u32) {
    rec_mut().GreatestThreat_Return = value;
}
pub fn set_something_attached_return(value: i32) {
    rec_mut().SomethingAttached_Return = value;
}
pub fn set_cell_generally_clear_return(value: i32) {
    rec_mut().CellGenerallyClear_Return = value;
}
pub fn set_building_as_target_return(value: u32) {
    rec_mut().BuildingAsTarget_Return = value;
}
pub fn set_map_cell_bounds(x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        MAP.MapCellX = x;
        MAP.MapCellY = y;
        MAP.MapCellWidth = w;
        MAP.MapCellHeight = h;
    }
}
pub fn set_special_modern_balance(value: bool) {
    unsafe { SPECIAL.ModernBalance = value as u32 }
}
pub fn set_game_to_play(value: GameType) {
    unsafe { GAME_TO_PLAY = value }
}

// -- safe wrappers over the free functions ------------------------------------

pub fn teamtype_new() -> *mut TeamTypeClass {
    unsafe {
        let ptr: *mut TeamTypeClass = Box::leak(Box::new(std::mem::zeroed()));
        TeamTypeClass::construct(ptr);
        ptr
    }
}

pub fn do_reinforcements(teamtype: *mut TeamTypeClass) -> bool {
    unsafe { Do_Reinforcements_23(teamtype) }
}

pub fn create_special(
    house: *mut HouseClass,
    type_: *const TechnoTypeClass,
    another: *const TechnoTypeClass,
    mission: TeamMissionType,
    argument: i32,
) -> bool {
    unsafe { Create_Special_Reinforcement_26(house, type_, another, mission, argument) }
}

pub fn create_air(
    house: *mut HouseClass,
    air: AircraftType,
    number: i32,
    mission: MissionType,
    tarcom: u32,
    navcom: u32,
) -> i32 {
    unsafe { Create_Air_Reinforcement_28(house, air, number, mission, tarcom, navcom) }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_reinf_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_record_get() -> *const Record {
    record_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_new_object(kind: i32, rtti: u8) -> i32 {
    new_object(kind, rtti)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_object_ptr(id: i32) -> *mut c_void {
    object_ptr(id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_obj_id_of(ptr: *const c_void) -> i32 {
    obj_id_of_ptr(ptr)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_next(id: i32, next_id: i32) {
    set_next(id, next_id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_obj_next_id(id: i32) -> i32 {
    obj_next_id(id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_strength(id: i32, value: i32) {
    set_strength(id, value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_is_loaner(id: i32, value: i32) {
    set_is_loaner(id, value as u32)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_get_is_loaner(id: i32) -> i32 {
    get_is_loaner(id) as i32
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_is_initiated(id: i32, value: i32) {
    set_is_initiated(id, value as u32)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_get_is_initiated(id: i32) -> i32 {
    get_is_initiated(id) as i32
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_object_house(id: i32, house_index: i32) {
    set_object_house(id, house_index)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_type(
    index: i32,
    maxpass: i32,
    speed: i8,
    transporter: i32,
    type_rtti: u8,
) {
    set_type(
        index as usize,
        maxpass,
        speed as SpeedType,
        transporter as u32,
        type_rtti,
    )
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_aircraft_type(
    index: i32,
    type_: i8,
    maxpass: i32,
    speed: i8,
    transporter: i32,
    maxspeed: i32,
    fixedwing: i32,
) {
    set_aircraft_type(
        index as usize,
        type_ as AircraftType,
        maxpass,
        speed as SpeedType,
        transporter as u32,
        maxspeed,
        fixedwing as u32,
    )
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_unit_type(
    index: i32,
    type_: i8,
    maxpass: i32,
    speed: i8,
    transporter: i32,
) {
    set_unit_type(
        index as usize,
        type_ as UnitType,
        maxpass,
        speed as SpeedType,
        transporter as u32,
    )
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_type_ptr(index: i32) -> *const TechnoTypeClass {
    type_ptr(index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_unit_type_ptr(index: i32) -> *const UnitTypeClass {
    unit_type_ptr(index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_aircraft_type_ptr(index: i32) -> *const AircraftTypeClass {
    aircraft_type_ptr(index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_object_type_ptr(id: i32, type_index: i32) {
    set_object_type_ptr(id, type_index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_object_aircraft_class(id: i32, air_index: i32) {
    set_object_aircraft_class(id, air_index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_object_unit_class(id: i32, unit_index: i32) {
    set_object_unit_class(id, unit_index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_is_owned_by_player(id: i32, value: i32) {
    set_is_owned_by_player(id, value as u32)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_passenger(id: i32, passenger: i8) {
    set_passenger(id, passenger as InfantryType)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_get_passenger(id: i32) -> i8 {
    get_passenger(id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_queue_create(id: i32) {
    queue_create(id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_house(index: i32, house: i8, edge: i8, is_player: i32) {
    set_house(
        index as usize,
        house as HousesType,
        edge as SourceType,
        is_player != 0,
    )
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_house_ptr(index: i32) -> *mut HouseClass {
    house_ptr(index as usize)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_waypoint(index: i32, value: i32) {
    set_waypoint(index as usize, value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_cell_building(cell: i32, object_id: i32) {
    set_cell_building(cell, object_id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_cell_unit(cell: i32, object_id: i32) {
    set_cell_unit(cell, object_id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_register_aircraft(object_id: i32) {
    register_aircraft(object_id)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_is_tanya_dead(value: i32) {
    set_is_tanya_dead(value != 0)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_get_scenario_init() -> i32 {
    get_scenario_init()
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_team_add_return(value: i32) {
    set_team_add_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_get_quantity_return(value: i32) {
    set_get_quantity_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_map_calc_cell_return(value: i32) {
    set_map_calc_cell_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_map_in_radar_return(value: i32) {
    set_map_in_radar_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_exit_object_return(value: i32) {
    set_exit_object_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_unlimbo_return(value: i32) {
    set_unlimbo_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_can_enter_return(value: i32) {
    set_can_enter_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_set_random_pick_return(value: i32) {
    set_random_pick_return(value)
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_teamtype_create() -> *mut TeamTypeClass {
    teamtype_new()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_house(ptr: *mut TeamTypeClass, house: i8) {
    if ptr.is_null() {
        // C++ TeamTypeClass methods have no null-check on 'this'; guard before deref.
        return;
    }
    // SAFETY: caller must ensure ptr pointer is valid.
    (*ptr).House = house as HousesType;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_origin(ptr: *mut TeamTypeClass, origin: i32) {
    (*ptr).Origin = origin;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_class_count(
    ptr: *mut TeamTypeClass,
    count: i32,
) {
    (*ptr).ClassCount = count;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_mission_count(
    ptr: *mut TeamTypeClass,
    count: i32,
) {
    (*ptr).MissionCount = count;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_class(
    ptr: *mut TeamTypeClass,
    index: i32,
    class_ptr: *const TechnoTypeClass,
) {
    (*ptr).Class[index as usize] = class_ptr;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_desired_num(
    ptr: *mut TeamTypeClass,
    index: i32,
    quantity: i32,
) {
    (*ptr).DesiredNum[index as usize] = quantity;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_set_mission(
    ptr: *mut TeamTypeClass,
    index: i32,
    mission: i8,
    value: i32,
) {
    (*ptr).MissionList[index as usize].Mission = mission as TeamMissionType;
    (*ptr).MissionList[index as usize].Argument = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_get_mission_count(ptr: *const TeamTypeClass) -> i32 {
    (*ptr).MissionCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_get_mission_type(
    ptr: *const TeamTypeClass,
    index: i32,
) -> i8 {
    (*ptr).MissionList[index as usize].Mission
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_get_mission_argument(
    ptr: *const TeamTypeClass,
    index: i32,
) -> i32 {
    (*ptr).MissionList[index as usize].Argument
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_get_class_count(ptr: *const TeamTypeClass) -> i32 {
    (*ptr).ClassCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_teamtype_get_ini_name(
    ptr: *const TeamTypeClass,
) -> *const c_char {
    (*ptr).IniName.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_do_reinforcements(teamtype: *mut TeamTypeClass) -> u32 {
    if teamtype.is_null() {
        // C++ Do_Reinforcements has no null-check; guard before deref.
        return 0;
    }
    // SAFETY: caller must ensure teamtype pointer is valid.
    do_reinforcements(teamtype) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_create_special(
    house: *mut HouseClass,
    type_: *const TechnoTypeClass,
    another: *const TechnoTypeClass,
    mission: i8,
    argument: i32,
) -> u32 {
    create_special(house, type_, another, mission as TeamMissionType, argument) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_create_air(
    house: *mut HouseClass,
    air: i8,
    number: i32,
    mission: i8,
    tarcom: u32,
    navcom: u32,
) -> i32 {
    create_air(
        house,
        air as AircraftType,
        number,
        mission as MissionType,
        tarcom,
        navcom,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_is_locked(id: i32, value: i32) {
    set_is_locked(id, value as u32);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_get_is_locked(id: i32) -> i32 {
    get_is_locked(id) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_find_docking_bay_return(value: i32) {
    set_find_docking_bay_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_docking_coord_return(value: u32) {
    set_docking_coord_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_greatest_threat_return(value: u32) {
    set_greatest_threat_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_something_attached_return(value: i32) {
    set_something_attached_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_cell_generally_clear_return(value: i32) {
    set_cell_generally_clear_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_building_as_target_return(value: u32) {
    set_building_as_target_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_map_cell_bounds(x: i32, y: i32, w: i32, h: i32) {
    set_map_cell_bounds(x, y, w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_special_modern_balance(value: i32) {
    set_special_modern_balance(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_reinf_td_set_game_to_play(value: u8) {
    set_game_to_play(value);
}

#[no_mangle]
pub extern "C" fn cnc_reinf_td_struct_size() -> usize {
    std::mem::size_of::<TeamTypeClass>()
}
