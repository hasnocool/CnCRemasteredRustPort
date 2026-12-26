//! `BuildingClass` -- `TIBERIANDAWN/BUILDING.CPP`, translated.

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
// Foreign collaborators (recorders mirroring buildingstub.cpp).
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

impl AbstractClass {
    pub unsafe fn Delete_This(this: *mut Self) {
        (*this).set_IsActive(0);
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).set_IsActive(1);
    }
}

impl ObjectClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        (((KindType_KIND_CELL as u32) << 12) | (Coord_Cell_92((*this).Coord) as u16 as u32)) as u16
    }
    pub unsafe fn Unlimbo_4(this: *mut Self, coord: u32) -> bool {
        (*this).Coord = coord;
        (*this).set_IsInLimbo(0);
        true
    }
    pub unsafe fn Unlimbo_5(this: *mut Self, coord: u32, _dir: DirType) -> bool {
        Self::Unlimbo_4(this, coord)
    }
}

impl MissionClass {
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        (*this).Mission = mission;
    }
    pub unsafe fn Commence(_this: *mut Self) -> bool {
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
        0
    }
    pub unsafe fn In_Radio_Contact(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Contact_With_Whom(this: *const Self) -> *mut TechnoClass {
        (*this).Radio as *mut TechnoClass
    }
    pub unsafe fn Is_Something_Attached(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Transmit_Message(
        _this: *mut Self,
        _message: RadioMessageType,
        _source: *mut RadioClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Scatter_9(_this: *mut Self, _where: u32, _force: bool) {}
}

impl TechnoClass {
    pub unsafe fn Health_Ratio(_this: *const Self) -> u32 {
        0x0100
    }
    pub unsafe fn Debug_Dump(_this: *const Self, _mono: *mut MonoClass) {}
    pub unsafe fn Fetch_Stage(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Fetch_Rate(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Set_Stage(_this: *mut Self, _stage: i32) {}
    pub unsafe fn Set_Rate(_this: *mut Self, _rate: i32) {}
    pub unsafe fn Time_To_Redraw(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Clear_Redraw_Flag(_this: *mut Self) {}
    pub unsafe fn Techno_Draw_Object(
        _this: *mut Self,
        _s: *const c_void,
        _n: i32,
        _x: i32,
        _y: i32,
        _w: WindowNumberType,
    ) {
    }
    pub unsafe fn Techno_Draw_Object_Virtual(
        _this: *mut Self,
        _s: *const c_void,
        _n: i32,
        _x: i32,
        _y: i32,
        _w: WindowNumberType,
        _name: *const c_char,
    ) {
    }
    pub unsafe fn Distance_64(_this: *const Self, _other: *const TechnoClass) -> i32 {
        0
    }
    pub unsafe fn Distance_65(_this: *const Self, _other: *const RadioClass) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_19(
        _this: *mut Self,
        _m: RadioMessageType,
        _s: *mut TechnoClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_20(
        _this: *mut Self,
        _m: RadioMessageType,
        _s: *mut RadioClass,
    ) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_21(_this: *mut Self, _m: RadioMessageType) -> i32 {
        0
    }
    pub unsafe fn Transmit_Message_22(_this: *mut Self, _m: RadioMessageType, _p: i32) -> i32 {
        0
    }
    pub unsafe fn Scatter_45(_this: *mut Self, _force: bool) {}
    pub unsafe fn Graphic_Logic_23(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn AI(_this: *mut Self) {}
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
    pub unsafe fn Attached_Object(_this: *const Self) -> *mut FootClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Detach_Object(_this: *mut Self) -> *mut FootClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u16) {
        (*this).TarCom = target;
    }
    pub unsafe fn Assign_Destination(this: *mut Self, dest: u16) {
        (*this).TarCom = dest;
    }
    pub unsafe fn In_Range_13(_this: *const Self, _t: u16) -> bool {
        false
    }
    pub unsafe fn In_Range_14(_this: *const Self, _t: u16, _u: i32) -> bool {
        false
    }
    pub unsafe fn As_Techno_15(_t: u16, _c: bool) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Is_Weapon_Equipped(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Cost_Of(_this: *const Self) -> i32 {
        0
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
    pub unsafe fn Occupy_List_77(_this: *const Self) -> *const i16 {
        static L: [i16; 2] = [0, -1];
        L.as_ptr()
    }
    pub unsafe fn Occupy_List_78(_this: *const Self, _s: bool) -> *const i16 {
        static L: [i16; 2] = [0, -1];
        L.as_ptr()
    }
    pub unsafe fn Overlap_List(_this: *const Self) -> *const i16 {
        static L: [i16; 2] = [0, -1];
        L.as_ptr()
    }
    pub unsafe fn Exit_Object(_this: *mut Self, _t: *mut TechnoClass) -> bool {
        false
    }
    pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Draw_It(_this: *mut Self, _x: i32, _y: i32, _w: WindowNumberType) {}
    pub unsafe fn Mark(_this: *mut Self, _m: MarkType) -> bool {
        true
    }
    pub unsafe fn Fire_At(_this: *mut Self, _t: u16, _w: i32) -> *mut BulletClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Door_Stage(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        (*this).set_IsInLimbo(1);
        true
    }
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        (*this).Coord
    }
    pub unsafe fn Greatest_Threat(_this: *const Self, _t: ThreatType) -> u16 {
        0
    }
    pub unsafe fn What_Action_37(_this: *const Self, _o: *mut ObjectClass) -> ActionType {
        ActionType_ACTION_NONE
    }
    pub unsafe fn What_Action_38(_this: *const Self, _c: i16) -> ActionType {
        ActionType_ACTION_NONE
    }
    pub unsafe fn Can_Fire(_this: *const Self, _t: u16, _w: i32) -> FireErrorType {
        FireErrorType_FIRE_OK
    }
    pub unsafe fn Captured(_this: *mut Self, _h: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Techno(_this: *const Self) -> bool {
        true
    }
    pub unsafe fn Sell_Back(_this: *mut Self, _c: i32) -> bool {
        false
    }
    pub unsafe fn Is_Discovered_By_Player_31(_this: *const Self, _h: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Discovered_By_Player_43(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Owned_By_Player(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Clicked_As_Target(_this: *mut Self, _h: HousesType) {}
    pub unsafe fn Revealed(_this: *mut Self, _h: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Detach(_this: *mut Self, _t: u16, _a: bool) {}
    pub unsafe fn Detach_All(_this: *mut Self, _a: bool) {}
    pub unsafe fn Refund_Amount(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Crew_Type(_this: *const Self) -> InfantryType {
        0
    }
    pub unsafe fn Hidden(_this: *mut Self) {}
    pub unsafe fn Can_Enter_Cell(_this: *const Self, _c: i16, _f: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }
    pub unsafe fn Record_The_Kill(_this: *mut Self, _s: *mut TechnoClass) {}
    pub unsafe fn Do_Uncloak(_this: *mut Self) {}
    pub unsafe fn Open_Door(_this: *mut Self, _a: i32, _b: i32) {}
    pub unsafe fn Close_Door(_this: *mut Self, _a: i32, _b: i32) {}
    pub unsafe fn Is_Door_Open(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Is_Door_Closed(_this: *const Self) -> bool {
        true
    }
    pub unsafe fn Who_Can_Build_Me(_this: *mut Self, _a: bool, _b: bool) -> *mut TechnoClass {
        std::ptr::null_mut()
    }
}

impl FootClass {
    pub unsafe fn Scatter_3(_this: *mut Self, _w: u32, _f: bool) {}
    pub unsafe fn Offload_Tiberium_Bail(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Tiberium_Load(_this: *mut Self) -> bool {
        false
    }
}

impl DriveClass {
    pub unsafe fn Force_Track(_this: *mut Self, _t: i32, _c: u32) {}
}

impl UnitClass {
    pub unsafe fn Set_Speed(_this: *mut Self, _s: i32) {}
    pub unsafe fn construct_1(this: *mut Self, _t: UnitType, _h: HousesType) {
        (*this).Flagged = HousesType_HOUSE_NONE;
        (*this).RTTI = RTTIType_RTTI_UNIT;
    }
}

impl InfantryClass {
    pub unsafe fn construct_1(this: *mut Self, _t: InfantryType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_INFANTRY;
    }
}

impl AircraftClass {
    pub unsafe fn construct_1(this: *mut Self, _t: AircraftType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_AIRCRAFT;
    }
    pub unsafe fn Pose_Dir(_this: *const Self) -> DirType {
        0
    }
}

impl BuildingClass {
    pub unsafe fn construct_2(this: *mut Self, _t: StructType, _h: HousesType) {
        (*this).RTTI = RTTIType_RTTI_BUILDING;
    }
}

impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, _t: AnimType, _c: u32, _l: i32, _d: i32) {
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn construct_1_2(this: *mut Self, _t: AnimType, _c: u32) {
        (*this).RTTI = RTTIType_RTTI_ANIM;
    }
    pub unsafe fn Attach_To_5(this: *mut Self, object: *mut ObjectClass) {
        (*this).Object = object;
    }
}

impl BulletClass {
    pub unsafe fn construct_1(this: *mut Self, _t: BulletType) {
        (*this).RTTI = RTTIType_RTTI_BULLET;
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u16) {
        (*this).TarCom = target;
    }
}

impl SmudgeClass {
    pub unsafe fn Disown(_this: *mut Self, _c: i16) {}
}

impl FactoryClass {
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
    pub unsafe fn Completion(_this: *mut Self) -> i32 {
        0
    }
    pub unsafe fn Get_Object(this: *const Self) -> *mut TechnoClass {
        (*this).Object
    }
    pub unsafe fn Get_Special_Item(this: *const Self) -> i32 {
        (*this).SpecialItem
    }
    pub unsafe fn Start(this: *mut Self) -> bool {
        (*this).set_IsActive(1);
        false
    }
    pub unsafe fn Suspend(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Set_6(_this: *mut Self, _o: *const TechnoTypeClass, _h: *mut HouseClass) -> bool {
        false
    }
}

impl TriggerClass {
    pub unsafe fn As_Pointer(_n: *const c_char) -> *mut TriggerClass {
        std::ptr::null_mut()
    }
}

impl HouseClass {
    pub unsafe fn Available_Money(this: *const Self) -> i32 {
        (*this).Credits
    }
    pub unsafe fn Spend_Money(this: *mut Self, money: u32) {
        (*this).Credits -= money as i32;
    }
    pub unsafe fn Refund_Money(this: *mut Self, money: u32) {
        (*this).Credits += money as i32;
    }
    pub unsafe fn Power_Fraction(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Tiberium_Fraction(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Adjust_Power(this: *mut Self, adjust: i32) {
        (*this).Power += adjust;
    }
    pub unsafe fn Adjust_Drain(this: *mut Self, adjust: i32) {
        (*this).Drain += adjust;
    }
    pub unsafe fn Adjust_Capacity(this: *mut Self, adjust: i32, _inanger: bool) -> i32 {
        (*this).Capacity += adjust;
        (*this).Capacity as i32
    }
    pub unsafe fn Is_Ally_11(_this: *const Self, _h: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Is_Ally(_this: *const Self, _o: *const ObjectClass) -> bool {
        false
    }
    pub unsafe fn Recalc_Center(_this: *mut Self) {}
    pub unsafe fn Check_Pertinent_Structures(_this: *mut Self) {}
    pub unsafe fn Attacked(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Tracking_Add(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Tracking_Remove(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Production_Begun(_this: *mut Self, _t: *mut TechnoClass) {}
    pub unsafe fn Flag_To_Win(_this: *mut Self) -> bool {
        false
    }
    pub unsafe fn Abandon_Production(_this: *mut Self, _t: RTTIType) -> bool {
        false
    }
    pub unsafe fn Harvested(_this: *mut Self, _a: i32) {}
    pub unsafe fn Remap_Table(_this: *mut Self, _b: bool, _f: bool) -> *const c_void {
        std::ptr::null()
    }
    pub unsafe fn Can_Build_19(_this: *const Self, _t: StructType, _h: HousesType) -> bool {
        false
    }
    pub unsafe fn Can_Build_20(_this: *const Self, _t: UnitType, _h: HousesType) -> bool {
        false
    }
    pub unsafe fn Can_Build_21(_this: *const Self, _t: InfantryType, _h: HousesType) -> bool {
        false
    }
    pub unsafe fn Can_Build_22(_this: *const Self, _t: AircraftType, _h: HousesType) -> bool {
        false
    }
    pub unsafe fn As_Pointer(_h: HousesType) -> *mut HouseClass {
        std::ptr::null_mut()
    }
    pub unsafe fn Suggest_New_Object(_this: *const Self, _t: RTTIType) -> *const TechnoTypeClass {
        std::ptr::null()
    }
    pub unsafe fn Find_Build_Location(_this: *const Self, _b: *mut BuildingClass) -> u32 {
        0
    }
}

impl UnitTrackerClass {
    pub unsafe fn Increment_Unit_Total_4(_this: *mut Self, _id: i32) {}
}

impl BuildingTypeClass {
    pub unsafe fn From_Name(_n: *const c_char) -> StructType {
        StructType_STRUCT_NONE
    }
    pub unsafe fn Bib_And_Offset(
        _this: *const Self,
        _bib: *mut SmudgeType,
        _cell: *mut i16,
    ) -> bool {
        false
    }
    pub unsafe fn Repair_Cost(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Repair_Step(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Height(_this: *const Self) -> i32 {
        0
    }
    pub unsafe fn Max_Pips(_this: *const Self) -> i32 {
        0
    }
}

impl HouseTypeClass {
    pub unsafe fn From_Name(_n: *const c_char) -> HousesType {
        HousesType_HOUSE_NONE
    }
}
impl BulletTypeClass {
    pub unsafe fn As_Reference(_t: BulletType) -> *const BulletTypeClass {
        std::ptr::null()
    }
}
impl OverlayTypeClass {
    pub unsafe fn Create_One_Of(_this: *const Self, _h: *mut HouseClass) -> *mut ObjectClass {
        std::ptr::null_mut()
    }
}
impl TechnoTypeClass {
    pub unsafe fn Legal_Placement(_this: *const Self, _c: i16) -> bool {
        false
    }
    pub unsafe fn Occupy_List(_this: *const Self, _s: bool) -> *const i16 {
        static L: [i16; 2] = [0, -1];
        L.as_ptr()
    }
    pub unsafe fn Who_Can_Build_Me_2(
        _this: *const Self,
        _a: bool,
        _b: bool,
        _h: HousesType,
    ) -> bool {
        false
    }
}

impl CellClass {
    pub unsafe fn Adjacent_Cell(this: *mut Self, _f: FacingType) -> *mut CellClass {
        this
    }
    pub unsafe fn Cell_Techno(this: *const Self) -> *mut TechnoClass {
        (*this).OccupierPtr as *mut TechnoClass
    }
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        (*this).OccupierPtr as *mut BuildingClass
    }
    pub unsafe fn Cell_Unit(this: *const Self) -> *mut UnitClass {
        (*this).OccupierPtr as *mut UnitClass
    }
    pub unsafe fn Cell_Infantry(this: *const Self) -> *mut InfantryClass {
        (*this).OccupierPtr as *mut InfantryClass
    }
    pub unsafe fn Is_Visible(_this: *const Self, _h: *mut HouseClass) -> bool {
        false
    }
    pub unsafe fn Is_Generally_Clear(_this: *const Self) -> bool {
        false
    }
    pub unsafe fn Closest_Free_Spot(_this: *const Self, coord: u32, _f: bool) -> u32 {
        coord
    }
    pub unsafe fn Incoming_11(_this: *mut Self, _p: i32, _f: bool) -> bool {
        false
    }
    pub unsafe fn Incoming_12(_this: *mut Self, _c: u32, _f: bool, _follow: bool) -> bool {
        false
    }
}

impl MapClass {
    pub unsafe fn Add_15(_this: *mut Self, _t: RTTIType, _id: i32, _cap: bool) {}
    pub unsafe fn In_Radar_9(_this: *const Self, _c: i16) -> bool {
        false
    }
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, _r: bool) {}
    pub unsafe fn Recalc(_this: *mut Self) {}
    pub unsafe fn Pick_Up(_this: *mut Self, _c: i16, _o: *mut ObjectClass) {}
    pub unsafe fn Place_Down(_this: *mut Self, _c: i16, _o: *mut ObjectClass) {}
    pub unsafe fn Refresh_Cells(_this: *mut Self, _c: i16, _l: *const i16) {}
    pub unsafe fn Sight_From(_this: *mut Self, _h: *mut HouseClass, _c: i16, _r: i32, _f: bool) {}
    pub unsafe fn Pixel_To_Coord(_this: *const Self, x: i32, y: i32) -> u32 {
        XY_Coord_90(x, y)
    }
}

impl BaseClass {
    pub unsafe fn Next_Buildable_2(_this: *mut Self, _t: StructType) -> *mut BaseNodeClass {
        std::ptr::null_mut()
    }
}

impl MonoClass {
    pub unsafe fn Print(_this: *mut Self, _fmt: *const c_char, _args: Box<[CrtArg]>) {}
    pub unsafe fn Printf(_this: *mut Self, _fmt: *const c_char, _args: Box<[CrtArg]>) {}
    pub unsafe fn Set_Cursor(_this: *mut Self, _x: i32, _y: i32) {}
    pub unsafe fn Text_Print(_this: *mut Self, _t: *const c_char, _x: i32, _y: i32) {}
}

impl FacingClass {
    pub unsafe fn Rotation_Adjust(_this: *mut Self, _r: i32) -> i32 {
        0
    }
}

impl GameOptionsClass {
    pub unsafe fn Normalize_Delay(_this: *mut Self, _r: i32) -> i32 {
        0
    }
}

// ---------------------------------------------------------------------------
// Free-function recorders.
// ---------------------------------------------------------------------------

pub unsafe fn Lepton_To_Pixel_130(lepton: i32) -> i32 {
    lepton
}
pub unsafe fn Dir_Facing_176(dir: DirType) -> i32 {
    dir as i32
}
pub unsafe fn Facing_To_32_127(facing: DirType) -> i32 {
    (facing as i32) * 8
}
pub unsafe fn Adjacent_Cell_121(cell: i16, _facing: FacingType) -> i16 {
    cell
}
pub unsafe fn Adjacent_Cell_122(coord: u32, _dir: DirType) -> i16 {
    Coord_Cell_92(coord)
}
pub unsafe fn Get_Build_Frame_Count_128(_p: *const c_void) -> u16 {
    1
}
pub unsafe fn Fixed_To_Cardinal_110(_c: i32, _f: i32) -> i32 {
    0
}
pub unsafe fn Cardinal_To_Fixed_111(base: u32, cardinal: u32) -> u32 {
    if cardinal == 0 {
        0
    } else {
        (base << 8) / cardinal
    }
}
pub unsafe fn Coord_Add_113(coord: u32, add: i32) -> u32 {
    coord.wrapping_add(add as u32)
}
pub unsafe fn Coord_Snap_170(coord: u32) -> u32 {
    coord
}
pub unsafe fn Coord_Scatter_138(coord: u32, _s: i32) -> u32 {
    coord
}
pub unsafe fn Coord_Scatter_179(coord: u32, _s: i32, _f: bool) -> u32 {
    coord
}
pub unsafe fn As_Coord_116(_t: u16) -> u32 {
    0
}
pub unsafe fn Is_Target_Aircraft_156(_t: u16) -> bool {
    false
}
pub unsafe fn As_Aircraft_157(_t: u16) -> *mut AircraftClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Object_178(_t: u16) -> *mut ObjectClass {
    std::ptr::null_mut()
}
pub unsafe fn As_Target_125(cell: i16) -> u16 {
    (((KindType_KIND_CELL as u32) << 12) | (cell as u16 as u32)) as u16
}
pub unsafe fn Sound_Effect_137(_s: i32, _c: u32) {}
pub unsafe fn Sound_Effect_142(_s: i32) {}
pub unsafe fn Speak_135(_v: VoxType) {}
pub unsafe fn Speak_143(_v: VoxType, _h: *mut HouseClass) {}
pub unsafe fn On_Achievement_Event_140(_h: *mut HouseClass, _e: *const c_char, _v: *const c_char) {}
pub unsafe fn Shake_The_Screen_139(_s: i32, _h: HousesType) {}
pub unsafe fn Base_Is_Attacked_136(_s: *mut TechnoClass) {}
pub unsafe fn Player_Assign_Mission_132(_m: MissionType, _t: u16) {}
pub unsafe fn Get_Mouse_X_133() -> i32 {
    0
}
pub unsafe fn Get_Mouse_Y_134() -> i32 {
    0
}
pub unsafe fn Nearby_Location_123(_t: *const TechnoClass) -> i16 {
    0
}
pub unsafe fn Direction_112(cell: i16) -> DirType {
    let _ = cell;
    DirType_DIR_N
}
pub unsafe fn Direction_115(from: u32, to: u32) -> DirType {
    let _ = (from, to);
    DirType_DIR_N
}
pub unsafe fn Sidebar_Glyphx_Add_124(_t: RTTIType, _id: i32, _h: *mut HouseClass, _cap: bool) {}
pub unsafe fn Create_Special_Reinforcement_126(
    _h: *mut HouseClass,
    _t: *const TechnoTypeClass,
    _s: *const TechnoTypeClass,
    _m: MissionType,
    _tgt: u16,
) -> bool {
    false
}
pub unsafe fn CC_Draw_Shape_131(
    _s: *const c_void,
    _n: i32,
    _x: i32,
    _y: i32,
    _w: WindowNumberType,
    _f: i32,
    _fa: *const c_void,
    _g: *const c_void,
) {
}
pub unsafe fn Target_Legal_114(_t: u16) -> bool {
    false
}
pub unsafe fn Distance_141(_f: u32, _t: u32) -> i32 {
    0
}
pub unsafe fn Bound_129(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}
pub unsafe fn Validate_Error_177(_n: *const c_char) {}
pub unsafe fn strtok_181(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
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
pub unsafe fn WWGetPrivateProfileString_180(
    _sec: *const c_char,
    _e: *const c_char,
    _def: *const c_char,
    buffer: *mut c_char,
    _size: i32,
    _prof: *mut c_char,
) -> *mut c_char {
    if !buffer.is_null() {
        *buffer = 0;
    }
    buffer
}
pub unsafe fn WWWritePrivateProfileString_183(
    _sec: *const c_char,
    _e: *const c_char,
    _v: *const c_char,
    _p: *mut c_char,
) -> bool {
    true
}

pub mod fx {
    pub use super::{
        strtok_181, Adjacent_Cell_121, Adjacent_Cell_122, As_Aircraft_157, As_Coord_116,
        As_Object_178, As_Target_125, Base_Is_Attacked_136, Bound_129, CC_Draw_Shape_131,
        Cardinal_To_Fixed_111, Coord_Add_113, Coord_Scatter_138, Coord_Scatter_179, Coord_Snap_170,
        Create_Special_Reinforcement_126, Dir_Facing_176, Direction_112, Direction_115,
        Distance_141, Facing_To_32_127, Fixed_To_Cardinal_110, Get_Build_Frame_Count_128,
        Get_Mouse_X_133, Get_Mouse_Y_134, Is_Target_Aircraft_156, Lepton_To_Pixel_130,
        Nearby_Location_123, On_Achievement_Event_140, Player_Assign_Mission_132,
        Shake_The_Screen_139, Sidebar_Glyphx_Add_124, Sound_Effect_137, Sound_Effect_142,
        Speak_135, Speak_143, Target_Legal_114, Validate_Error_177, WWGetPrivateProfileString_180,
        WWWritePrivateProfileString_183,
    };
}

// ---------------------------------------------------------------------------
// Typed wrapper and C ABI the differential harness drives.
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
            BuildingClass::construct_1(ptr, type_, house);
        }
        Building { raw }
    }
    pub fn bare() -> Self {
        Building {
            raw: unsafe { std::mem::zeroed() },
        }
    }
}

fn house_ptr(house: HousesType) -> *mut HouseClass {
    static mut HOUSES: [HouseClass; 12] = unsafe { std::mem::zeroed() };
    unsafe {
        let idx = if house < 0 { 0 } else { house as usize };
        let p = &mut *(&raw mut HOUSES[idx as usize]);
        p.ActLike = house;
        p
    }
}

#[no_mangle]
pub extern "C" fn cnc_building_td_new(type_: i32, house: i32) -> *mut Building {
    Box::into_raw(Box::new(Building::new(
        type_ as StructType,
        house as HousesType,
    )))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_destroy(b: *mut Building) {
    drop(Box::from_raw(b));
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_to_struct(b: *const Building) -> i32 {
    BuildingClass::to_StructType(&raw const (*b).raw) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_set_building_type(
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
    let t = (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_79))
        [(struct_type as i32) as usize]
        .clone();
    let _ = t;
    let slot = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_79))
        [(struct_type as i32) as usize];
    slot.Type = struct_type as StructType;
    slot.Cost = cost;
    slot.Power = power;
    slot.Drain = drain;
    slot.Capacity = capacity;
    slot.MaxStrength = max_strength as u16;
    slot.Primary = primary as WeaponType;
    slot.set_IsTwoShooter(two_shooter);
    slot.MaxAmmo = max_ammo;
    slot.SightRange = sight;
    slot.set_IsFactory(is_factory);
    slot.ToBuild = to_build as RTTIType;
    slot.OccupyList = slot.OccupyList;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_power_output(b: *const Building) -> i32 {
    BuildingClass::Power_Output(&raw const (*b).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_as_target(b: *const Building) -> i32 {
    (*b).raw.As_Target() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_center_coord(b: *const Building) -> u32 {
    (*b).raw.Center_Coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_target_coord(b: *const Building) -> u32 {
    (*b).raw.Target_Coord()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_refund_amount(b: *const Building) -> i32 {
    (*b).raw.Refund_Amount()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_pip_count(b: *const Building) -> i32 {
    (*b).raw.Pip_Count()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_can_demolish(b: *const Building) -> bool {
    (*b).raw.Can_Demolish()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_can_capture(b: *const Building) -> bool {
    (*b).raw.Can_Capture()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_fire_direction(b: *const Building) -> i32 {
    (*b).raw.Fire_Direction() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_get_strength(b: *const Building) -> i32 {
    (*b).raw.Strength as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_set_strength(b: *mut Building, v: i32) {
    (*b).raw.Strength = v as i16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_get_coord(b: *const Building) -> u32 {
    (*b).raw.Coord
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_set_coord(b: *mut Building, v: u32) {
    (*b).raw.Coord = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_get_bstate(b: *const Building) -> i32 {
    (*b).raw.BState as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_set_bstate(b: *mut Building, v: i32) {
    (*b).raw.BState = v as BStateType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_get_actlike(b: *const Building) -> i32 {
    (*b).raw.ActLike as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_get_is_captured(b: *const Building) -> u32 {
    (*b).raw.get_IsCaptured()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_validate(b: *const Building) -> i32 {
    BuildingClass::Validate(&raw const (*b).raw)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_set_game_to_play(v: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_40) = v as GameEnum;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_building_td_set_scenario_init(v: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_30) = v;
}
