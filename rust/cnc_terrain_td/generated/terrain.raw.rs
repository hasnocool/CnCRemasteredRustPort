extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_VESSEL: RTTIType = 5;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 6;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 7;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 8;
pub const RTTIType_RTTI_BUILDING: RTTIType = 9;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 10;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 11;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 12;
pub const RTTIType_RTTI_ANIM: RTTIType = 13;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 14;
pub const RTTIType_RTTI_BULLET: RTTIType = 15;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 16;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 17;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 18;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 19;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 20;
pub const RTTIType_RTTI_TEAM: RTTIType = 21;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 23;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 24;
pub const RTTIType_RTTI_OBJECT: RTTIType = 25;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 26;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 27;
pub const RTTIType_RTTI_CELL: RTTIType = 31;
pub type TerrainType = libc::c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_TREE3: TerrainType = 2;
pub const TerrainType_TERRAIN_TREE4: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE5: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE9: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 14;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 15;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 16;
pub const TerrainType_TERRAIN_TREE18: TerrainType = 17;
pub const TerrainType_TERRAIN_BLOSSOMTREE1: TerrainType = 18;
pub const TerrainType_TERRAIN_BLOSSOMTREE2: TerrainType = 19;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 20;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 21;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 22;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 23;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 24;
pub const TerrainType_TERRAIN_ROCK1: TerrainType = 25;
pub const TerrainType_TERRAIN_ROCK2: TerrainType = 26;
pub const TerrainType_TERRAIN_ROCK3: TerrainType = 27;
pub const TerrainType_TERRAIN_ROCK4: TerrainType = 28;
pub const TerrainType_TERRAIN_ROCK5: TerrainType = 29;
pub const TerrainType_TERRAIN_ROCK6: TerrainType = 30;
pub const TerrainType_TERRAIN_ROCK7: TerrainType = 31;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 32;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_CHANGE_REDRAW: MarkType = 3;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 4;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 5;
pub type DirType = u32;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 255;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_SMOKE_M: AnimType = 51;
pub const AnimType_ANIM_BURN_MED: AnimType = 53;
pub const AnimType_ANIM_BURN_BIG: AnimType = 54;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub type ShapeFlags_Type = u16;
pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;
pub const ShapeFlags_Type_SHAPE_HORZ_REV: ShapeFlags_Type = 1;
pub const ShapeFlags_Type_SHAPE_VERT_REV: ShapeFlags_Type = 2;
pub const ShapeFlags_Type_SHAPE_SCALING: ShapeFlags_Type = 4;
pub const ShapeFlags_Type_SHAPE_VIEWPORT_REL: ShapeFlags_Type = 16;
pub const ShapeFlags_Type_SHAPE_WIN_REL: ShapeFlags_Type = 16;
pub const ShapeFlags_Type_SHAPE_CENTER: ShapeFlags_Type = 32;
pub const ShapeFlags_Type_SHAPE_BOTTOM: ShapeFlags_Type = 64;
pub const ShapeFlags_Type_SHAPE_FADING: ShapeFlags_Type = 256;
pub const ShapeFlags_Type_SHAPE_PREDATOR: ShapeFlags_Type = 512;
pub const ShapeFlags_Type_SHAPE_COMPACT: ShapeFlags_Type = 1024;
pub const ShapeFlags_Type_SHAPE_PRIORITY: ShapeFlags_Type = 2048;
pub const ShapeFlags_Type_SHAPE_GHOST: ShapeFlags_Type = 4096;
pub const ShapeFlags_Type_SHAPE_SHADOW: ShapeFlags_Type = 8192;
pub const ShapeFlags_Type_SHAPE_PARTIAL: ShapeFlags_Type = 16384;
pub const ShapeFlags_Type_SHAPE_COLOR: ShapeFlags_Type = 32768;
pub unsafe fn operator_bitor_0(mut a: ShapeFlags_Type, mut b: ShapeFlags_Type) -> ShapeFlags_Type {
    return (((a as i32) | (b as i32)) as ShapeFlags_Type);
}
pub unsafe fn XY_Coord_5(mut x: i32, mut y: i32) -> u32 {
    return ((((((y) as u16) as u32) << (16)) | (((x) as u16) as u32)) as u32);
}
pub unsafe fn Coord_X_6(mut coord: u32) -> i32 {
    return ((((coord) & (65535_u32)) as i16) as i32);
}
pub unsafe fn Coord_Y_7(mut coord: u32) -> i32 {
    return (((((coord) >> (16)) & (65535_u32)) as i16) as i32);
}
pub unsafe fn Coord_Add_8(mut coord1: u32, mut coord2: u32) -> u32 {
    return ((((((unsafe { Coord_X_6(coord1) }) + (unsafe { Coord_X_6(coord2) })) as u16) as u32)
        | (((((unsafe { Coord_Y_7(coord1) }) + (unsafe { Coord_Y_7(coord2) })) as u16) as u32)
            << (16))) as u32);
}
pub unsafe fn Coord_Cell_9(mut coord: u32) -> i16 {
    let mut xcell: i32 = (((((unsafe { Coord_X_6(coord) }) as u16) as i32) >> (8)) & (127));
    let mut ycell: i32 = (((((unsafe { Coord_Y_7(coord) }) as u16) as i32) >> (8)) & (127));
    return (((xcell) | ((ycell) << (7))) as i16);
}
pub unsafe fn Cell_X_10(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (127));
}
pub unsafe fn Cell_Y_11(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_12(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_13(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = ((unsafe { Cell_X_10(cell) }) << (8));
        let _y: i32 = ((unsafe { Cell_Y_11(cell) }) << (8));
        XY_Coord_5(_x, _y)
    });
}
pub unsafe fn As_Cell_14(mut target: u32) -> i16 {
    return (unsafe { Coord_Cell_9((unsafe { As_Coord_15(target) })) });
}
pub unsafe fn Build_Target_16(mut kind: i32, mut value: i32) -> u32 {
    return ((((kind as u32) << (24)) | (value as u32)) as u32);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TechnoClass {}
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ObjectTypeClass {}
impl DestructibleUnsafe for ObjectTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TerrainTypeClass {
    pub Type: TerrainType,
    pub CenterBase: u32,
    pub Theater: i32,
    pub IsWaterBased: u32,
    pub IsImmune: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub IsFlammable: u32,
    pub IsTransformable: u32,
    pub IniName: [libc::c_char; 32],
    pub ImageData: *const ::libc::c_void,
    pub RadarData: *const ::libc::c_void,
}
impl TerrainTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).RadarData;
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriggerClass {
    pub Name: [libc::c_char; 32],
    pub AttachCount: i32,
}
impl TriggerClass {
    pub unsafe fn Get_Name(this: *const Self) -> *const libc::c_char {
        return (*this).Name.as_ptr();
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainTypeTable {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct StageClass {
    pub Stage: u32,
    pub Rate: i32,
    pub TimerStarted: i32,
    pub TimerDelay: i32,
}
impl StageClass {
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return (*this).Rate;
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u32);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).TimerStarted = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4));
        (*this).TimerDelay = rate;
        (*this).Rate = rate;
    }
    pub unsafe fn Timer_Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).TimerDelay)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4)) - ((*this).TimerStarted)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return remain;
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if ((unsafe { StageClass::Timer_Time((this).cast_const()) }) == (0))
            && (((*this).Rate) != (0))
        {
            (*this).Stage.postfix_inc();
            (*this).TimerStarted = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4));
            (*this).TimerDelay = (*this).Rate;
            return true;
        }
        return false;
    }
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u32);
        (&raw mut (*this).Rate).write(0);
        (&raw mut (*this).TimerStarted)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4)));
        (&raw mut (*this).TimerDelay).write(0);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = <StageClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AbstractClass {
    pub _pad: [*mut ::libc::c_void; 2],
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_into(RTTIType, to_RTTIType)]
pub struct ObjectClass {
    pub ID: i32,
    pub RTTI: RTTIType,
    pub IsActive: u32,
    pub IsInLimbo: u32,
    pub Coord: u32,
    pub Strength: i16,
    pub Height: i32,
    pub Trigger: *mut TriggerClass,
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).RTTI = rtti;
        (*this).IsInLimbo = 1_u32;
        (*this).Coord = 4294967295_u32;
        (*this).Strength = 255_i16;
        (*this).Height = 0;
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (*this).ID = 0;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).IsActive = 0_u32;
        (*this).IsInLimbo = 0_u32;
        (*this).Coord = 0_u32;
        (*this).Strength = 0_i16;
        (*this).Height = 0;
        (*this).Stage = 0_u32;
        (*this).Rate = 0;
        (*this).TimerStarted = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4));
        (*this).TimerDelay = 0;
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = 1_u32;
    }
    pub unsafe fn As_Target(this: *const Self) -> u32 {
        return (unsafe {
            let _kind: i32 = ((*this).RTTI as i32);
            let _value: i32 = (*this).ID;
            Build_Target_16(_kind, _value)
        });
    }
    pub unsafe fn to_RTTIType(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (*this).ID = 0;
        (*this).RTTI = RTTIType_RTTI_NONE;
        (*this).IsInLimbo = 1_u32;
        (*this).Coord = 4294967295_u32;
        (*this).Strength = 255_i16;
        (*this).Height = 0;
        (*this).Trigger = std::ptr::null_mut();
        (*this).Stage = 0_u32;
        (*this).Rate = 0;
        (*this).TimerStarted = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4));
        (*this).TimerDelay = 0;
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl ObjectClass {}
impl ObjectClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CellClass_OccupyFlags {
    pub Monolith: bool,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CellClass_FlagStruct {
    pub Occupy: CellClass_OccupyFlags,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CellClass {
    pub Flag: CellClass_FlagStruct,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct MapClass {
    pub Theater: i32,
    pub FadingLight: [u8; 256],
    pub UnitShadow: [u8; 256],
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return (unsafe { CNC_Terrain_Map_Cell_18(cell) });
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                Theater: 0_i32,
                FadingLight: [0_u8; 256],
                UnitShadow: [0_u8; 256],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RuleStub {
    pub GrowthRate: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ScenStub {
    pub Theater: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AnimClass {
    pub Type: i32,
    pub Coord: u32,
    pub Duration: i32,
}
impl AnimClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainPool {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OptionsStub {}
pub unsafe fn Random_Picky_25(
    mut a: i32,
    mut b: i32,
    mut sfile: *mut libc::c_char,
    mut line: i32,
) -> i32 {
    return (unsafe { IRandom_26(a, b) });
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(TerrainType, to_TerrainType)]
pub struct TerrainClass {
    pub Class: *const TerrainTypeClass,
    IsOnFire: u32,
    IsCrumbling: u32,
    IsBlossoming: u32,
    IsBarnacled: u32,
    IsSporing: u32,
    SaveLoadPadding: [u8; 8],
}
impl TerrainClass {
    pub unsafe fn to_TerrainType(this: *const Self) -> TerrainType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn construct_1(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        (&raw mut (*this).Class).write((unsafe { TerrainTypeClass::As_Reference(type_) }));
        (&raw mut (*this).IsOnFire).write(0_u32);
        (&raw mut (*this).IsCrumbling).write(0_u32);
        (&raw mut (*this).IsBlossoming).write(0_u32);
        (&raw mut (*this).IsBarnacled).write(0_u32);
        (&raw mut (*this).IsSporing).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*this).IsBlossoming = (false as u32);
        (*this).IsBarnacled = (false as u32);
        (*this).IsSporing = (false as u32);
        (*this).IsCrumbling = (false as u32);
        (*this).IsOnFire = (false as u32);
        (*this).Strength = ((*(*this).Class).MaxStrength as i16);
        if ((cell as i32) != (-1_i32)) {
            if !(unsafe { (*this).Unlimbo((unsafe { Cell_Coord_13(cell) }), DirType_DIR_N) }) {
                {
                    let __p = this;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        (unsafe { StageClass::Set_Rate(this, 0) });
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"TERRAIN".as_ptr()).cast_mut();
    }
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsOnFire).write(0_u32);
        (&raw mut (*this).IsCrumbling).write(0_u32);
        (&raw mut (*this).IsBlossoming).write(0_u32);
        (&raw mut (*this).IsBarnacled).write(0_u32);
        (&raw mut (*this).IsSporing).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*this).IsOnFire = (false as u32);
        (*this).IsCrumbling = (false as u32);
        (*this).IsBlossoming = (false as u32);
        (*this).IsBarnacled = (false as u32);
        (*this).IsSporing = (false as u32);
        (*this).Strength = 0_i16;
    }
}
static mut VTable_27: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl DestructibleUnsafe for TerrainClass {
    unsafe fn destroy(this: *mut Self) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_1))
            && (!((*this).Class).is_null())
        {
            (unsafe { (*this).Limbo() });
        }
    }
}
impl TerrainClass {
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        let res: ResultType = ResultType_RESULT_NONE;
        if (((!(self.IsOnFire != 0)) || ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)))
            && ((warhead as i32) != (WarheadType_WARHEAD_SA as i32)))
            && (!((*self.Class).IsImmune != 0))
        {
            res = (unsafe {
                ObjectClass::Take_Damage(
                    (self as *mut TerrainClass),
                    damage,
                    distance,
                    warhead,
                    source,
                )
            });
            if ((*damage) != 0) && ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)) {
                (unsafe { self.Catch_Fire() });
            }
            if ((res as i32) == (ResultType_RESULT_DESTROYED as i32)) {
                (unsafe { ObjectClass::Detach_All((self as *mut TerrainClass)) });
                if (self.IsOnFire != 0) {
                    (unsafe { Shorten_Attached_Anims_29((self as *mut TerrainClass)) });
                } else {
                    (unsafe { TerrainClass::Start_To_Crumble((self as *mut TerrainClass)) });
                }
            }
        }
        return (res);
    }
}
impl TerrainClass {
    unsafe fn As_Target(&self) -> u32 {
        return (unsafe {
            Build_Target_16(
                5,
                (unsafe {
                    TerrainPool::ID(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
                        (self as *const TerrainClass),
                    )
                }),
            )
        });
    }
}
impl TerrainClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TerrainPool::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut TerrainClass))) });
        }
        return (ptr);
    }
}
impl TerrainClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TerrainClass)).IsActive = (false as u32);
        }
        (unsafe {
            TerrainPool::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
                (ptr as *mut TerrainClass),
            )
        });
    }
}
impl TerrainClass {}
impl TerrainClass {
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut TerrainClass), mark) }) {
            let overlap: *const i16 =
                (unsafe { TerrainTypeClass::Overlap_List(&raw const (*self.Class)) });
            let occupy: *const i16 =
                (unsafe { TerrainTypeClass::Occupy_List(&raw const (*self.Class)) });
            let cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                (self as *mut TerrainClass),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        (unsafe {
                            MapClass::Place_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                (self as *mut TerrainClass),
                            )
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                overlap,
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                occupy,
                            )
                        });
                        break 'switch;
                    }
                }
            };
            return (true);
        }
        return (false);
    }
}
impl TerrainClass {
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let shapedata: *const ::libc::c_void = std::ptr::null();
        shapedata = (unsafe { TerrainTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(shapedata).is_null() {
            let shapenum: i32 = 0;
            if (self.IsCrumbling != 0) || ((*self.Class).IsTransformable != 0) {
                shapenum = ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) })
                    + (self.IsCrumbling as i32));
            } else {
                if ((self.Strength as i32) < (2)) {
                    shapenum.postfix_inc();
                }
            }
            let flags: ShapeFlags_Type = ShapeFlags_Type_SHAPE_NORMAL;
            if (unsafe { ObjectClass::Is_Selected_By_Player((self as *mut TerrainClass)) })
                && (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_2))
            {
                flags = (unsafe {
                    let _a: ShapeFlags_Type = flags;
                    operator_bitor_0(_a, ShapeFlags_Type_SHAPE_FADING)
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_3)) = true;
            (unsafe {
                let _fadingdata: *const ::libc::c_void =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19))
                        .FadingLight
                        .as_mut_ptr() as *const ::libc::c_void);
                let _ghostdata: *const ::libc::c_void =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19))
                        .UnitShadow
                        .as_mut_ptr() as *const ::libc::c_void);
                CC_Draw_Shape_28(
                    (self as *mut TerrainClass),
                    shapedata,
                    shapenum,
                    x,
                    y,
                    window,
                    (unsafe {
                        let _a: ShapeFlags_Type = (unsafe {
                            let _a: ShapeFlags_Type = flags;
                            operator_bitor_0(_a, ShapeFlags_Type_SHAPE_WIN_REL)
                        });
                        operator_bitor_0(_a, ShapeFlags_Type_SHAPE_GHOST)
                    }),
                    _fadingdata,
                    _ghostdata,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_3)) = false;
        }
    }
}
impl TerrainClass {
    pub unsafe fn Init() {
        let mut ptr: *mut TerrainClass = std::ptr::null_mut();
        (unsafe {
            TerrainPool::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
            )
        });
        ptr = {
            let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_27)) =
            (*(((ptr as *mut libc::c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
                .offset((0) as isize));
        {
            let __p = ptr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl TerrainClass {
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        let offset: *const i16 = std::ptr::null();
        if ((cell as u32) >= (((128) * (128)) as u32)) {
            return (MoveType_MOVE_NO);
        }
        offset = (unsafe { ObjectClass::Occupy_List((self as *const TerrainClass)) });
        'loop_: while (((*offset) as i32) != (32767)) {
            if !(unsafe {
                CellClass::Is_Generally_Clear(
                    &raw mut (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                            (((cell as i32) + ((*offset.postfix_inc()) as i32)) as i16),
                        )
                    })),
                )
            }) {
                return (MoveType_MOVE_NO);
            }
        }
        return (MoveType_MOVE_OK);
    }
}
impl TerrainClass {
    unsafe fn Catch_Fire(&mut self) -> bool {
        if ((!(self.IsCrumbling != 0)) && (!(self.IsOnFire != 0)))
            && ((*self.Class).IsFlammable != 0)
        {
            let anim: *mut AnimClass = {
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_1(
                    __p,
                    AnimType_ANIM_BURN_BIG,
                    (unsafe { Coord_Add_8((unsafe { self.Sort_Y() }), 4289724416_u32) }),
                );
                __p
            };
            if !(anim).is_null() {
                (unsafe { AnimClass::Attach_To(&raw mut (*anim), (self as *mut TerrainClass)) });
            }
            anim = {
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_2(
                    __p,
                    AnimType_ANIM_BURN_MED,
                    (unsafe { Coord_Add_8((unsafe { self.Sort_Y() }), 4280287232_u32) }),
                    15,
                );
                __p
            };
            if !(anim).is_null() {
                (unsafe { AnimClass::Attach_To(&raw mut (*anim), (self as *mut TerrainClass)) });
            }
            self.IsOnFire = (true as u32);
            return (true);
        }
        return (false);
    }
}
impl TerrainClass {
    unsafe fn Fire_Out(&mut self) {
        if (self.IsOnFire != 0) {
            self.IsOnFire = (false as u32);
            if (!(self.IsCrumbling != 0)) && (!(self.Strength != 0)) {
                (unsafe { ObjectClass::Detach_All((self as *mut TerrainClass)) });
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                (unsafe { TerrainClass::Start_To_Crumble((self as *mut TerrainClass)) });
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                    AnimClass::construct_1(
                        __p,
                        AnimType_ANIM_SMOKE_M,
                        (unsafe {
                            let _coord1: u32 = self.Coord;
                            let _coord2: u32 = (*self.Class).CenterBase;
                            Coord_Add_8(_coord1, _coord2)
                        }),
                    );
                    __p
                };
            }
        }
    }
}
impl TerrainClass {
    unsafe fn AI(&mut self) {
        (unsafe { ObjectClass::AI((self as *mut TerrainClass)) });
        if (unsafe { StageClass::Graphic_Logic((self as *mut TerrainClass)) }) {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (self.IsCrumbling != 0)
                && ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) })
                    == (((unsafe {
                        Get_Build_Frame_Count_30(
                            (unsafe { TerrainTypeClass::Get_Image_Data(&raw const (*self.Class)) }),
                        )
                    }) as i32)
                        - (1)))
            {
                {
                    let __p = (self as *mut TerrainClass);
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        if ((*self.Class).IsTransformable != 0) {
            if (self.IsBlossoming != 0) {
                if !(self.IsBarnacled != 0) {
                    if ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) }) == (22)) {
                        self.IsBarnacled = (true as u32);
                        (unsafe { StageClass::Set_Rate((self as *mut TerrainClass), 0) });
                    }
                } else {
                    if (self.IsSporing != 0) {
                        if ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) })
                            >= (((unsafe {
                                Get_Build_Frame_Count_30(
                                    (unsafe {
                                        TerrainTypeClass::Get_Image_Data(&raw const (*self.Class))
                                    }),
                                )
                            }) as i32)
                                - (1)))
                        {
                            (unsafe {
                                Explosion_Damage_31(
                                    (unsafe { self.Sort_Y() }),
                                    5_u32,
                                    std::ptr::null_mut(),
                                    WarheadType_WARHEAD_SPORE,
                                )
                            });
                            (unsafe { StageClass::Set_Stage((self as *mut TerrainClass), 30) });
                            if (((unsafe { Random_32() }) & (1)) != 0) {
                                self.IsSporing = (false as u32);
                                (unsafe { StageClass::Set_Rate((self as *mut TerrainClass), 0) });
                            }
                        }
                    } else {
                        if ((unsafe { Random_32() }) == (255)) {
                            self.IsSporing = (true as u32);
                            (unsafe {
                                StageClass::Set_Rate(
                                    (self as *mut TerrainClass),
                                    (unsafe {
                                        OptionsStub::Normalize_Delay(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Options_23,
                                            )),
                                            1,
                                        )
                                    }),
                                )
                            });
                        }
                    }
                }
            } else {
                if ((unsafe { Random_Picky_25(1, 5000, std::ptr::null_mut(), 0) }) == (1)) {
                    self.IsBlossoming = (true as u32);
                    (unsafe { StageClass::Set_Stage((self as *mut TerrainClass), 1) });
                    (unsafe {
                        StageClass::Set_Rate(
                            (self as *mut TerrainClass),
                            (unsafe {
                                OptionsStub::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_23,
                                    )),
                                    1,
                                )
                            }),
                        )
                    });
                }
            }
        }
    }
}
impl TerrainClass {
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        if ((((*self.Class).Theater)
            & ((1) << ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)).Theater)))
            != 0)
        {
            return (unsafe { ObjectClass::Unlimbo((self as *mut TerrainClass), coord, dir) });
        }
        return (false);
    }
}
impl TerrainClass {
    pub unsafe fn Start_To_Crumble(this: *mut Self) {
        if !((*this).IsCrumbling != 0) {
            (*this).IsCrumbling = (true as u32);
            (unsafe { StageClass::Set_Rate(this, 2) });
            (unsafe { StageClass::Set_Stage(this, 0) });
        }
    }
}
impl TerrainClass {
    unsafe fn Limbo(&mut self) -> bool {
        if !(self.IsInLimbo != 0) {
            let cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
            (*(unsafe {
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                    cell,
                )
            }))
            .Flag
            .Occupy
            .Monolith = false;
        }
        return (unsafe { ObjectClass::Limbo((self as *mut TerrainClass)) });
    }
}
impl TerrainClass {
    pub unsafe fn Radar_Icon(this: *mut Self, mut cell: i16) -> *mut u8 {
        let mut icon: *mut u8 =
            ((unsafe { TerrainTypeClass::Get_Radar_Data(&raw const (*(*this).Class)) }) as *mut u8);
        let mut width: i32 = ((*icon.postfix_inc()) as i32);
        let mut height: i32 = ((*icon.postfix_inc()) as i32);
        let mut basecell: i32 = ((unsafe { Coord_Cell_9((*this).Coord) }) as i32);
        let mut ydiff: i32 =
            ((unsafe { Cell_Y_11(cell) }) - (unsafe { Cell_Y_11((basecell as i16)) }));
        let mut xdiff: i32 =
            ((unsafe { Cell_X_10(cell) }) - (unsafe { Cell_X_10((basecell as i16)) }));
        if ((xdiff) < (width)) && ((ydiff) < (height)) {
            let mut iconnum: i32 = (((ydiff) * (width)) + (xdiff));
            return (icon.offset(((iconnum) * (9)) as isize));
        }
        return std::ptr::null_mut();
    }
}
impl TerrainClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut tptr: *mut TerrainClass = std::ptr::null_mut();
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_33(
                (unsafe { TerrainClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_24)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            let mut terrain: TerrainType = (0 as libc::c_char);
            let mut cell: i16 = 0_i16;
            cell = ((unsafe { atoi_34((tbuffer).cast_const()) }) as i16);
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_33(
                    (unsafe { TerrainClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            terrain = (unsafe {
                TerrainTypeClass::From_Name(
                    (unsafe { strtok_35(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            if ((terrain as i32) != (TerrainType_TERRAIN_NONE as i32)) {
                tptr = {
                    let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
                    TerrainClass::construct_2(__p, terrain, cell);
                    __p
                };
                (*tptr).Trigger = (unsafe {
                    TriggerClass::As_Pointer(
                        (unsafe { strtok_35(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                });
                if !((*tptr).Trigger).is_null() {
                    (*(*tptr).Trigger).AttachCount.postfix_inc();
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
}
impl TerrainClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char) {
        let mut index: i32 = 0_i32;
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        let mut buf: [libc::c_char; 127] = [(0 as libc::c_char); 127];
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((libc::strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_24)) as usize)
                    .wrapping_sub(libc::strlen((buffer).cast_const()))) as i32);
            let _profile: *mut libc::c_char = buffer;
            WWGetPrivateProfileString_33(
                (unsafe { TerrainClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            (unsafe {
                WWWritePrivateProfileString_36(
                    (unsafe { TerrainClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    buffer,
                )
            });
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TerrainPool::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
                )
            }))
        {
            'for_body: {
                let mut terrain: *mut TerrainClass = std::ptr::null_mut();
                terrain = (unsafe {
                    TerrainPool::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
                        index,
                    )
                });
                if (!((*terrain).IsInLimbo != 0)) && ((*terrain).IsActive != 0) {
                    (unsafe {
                        sprintf_37(
                            uname.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((unsafe { Coord_Cell_9((*terrain).Coord) }) as i32).into()]),
                        )
                    });
                    (unsafe {
                        sprintf_37(
                            buf.as_mut_ptr(),
                            c"%s,%s".as_ptr(),
                            Box::new([
                                ((*(*terrain).Class).IniName.as_ptr()).into(),
                                (if !((*terrain).Trigger).is_null() {
                                    (unsafe {
                                        TriggerClass::Get_Name(
                                            &raw const (*((*terrain).Trigger).cast_const()),
                                        )
                                    })
                                } else {
                                    c"None".as_ptr()
                                })
                                .into(),
                            ]),
                        )
                    });
                    (unsafe {
                        WWWritePrivateProfileString_36(
                            (unsafe { TerrainClass::INI_Name() }).cast_const(),
                            (uname.as_mut_ptr()).cast_const(),
                            (buf.as_mut_ptr()).cast_const(),
                            buffer,
                        )
                    });
                }
            }
            index.postfix_inc();
        }
    }
}
unsafe impl ObjectClass for TerrainClass {
    unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_TERRAIN;
    }
    unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        return &(*self.Class);
    }
    unsafe fn Center_Coord(&self) -> u32 {
        return (unsafe {
            let _coord1: u32 = self.Coord;
            let _coord2: u32 = (*self.Class).CenterBase;
            Coord_Add_8(_coord1, _coord2)
        });
    }
    unsafe fn Render_Coord(&self) -> u32 {
        return self.Coord;
    }
    unsafe fn Sort_Y(&self) -> u32 {
        return (unsafe {
            let _coord1: u32 = self.Coord;
            let _coord2: u32 = (*self.Class).CenterBase;
            Coord_Add_8(_coord1, _coord2)
        });
    }
    unsafe fn Target_Coord(&self) -> u32 {
        return (unsafe { self.Sort_Y() });
    }
    unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        if ((((*self.Class).Theater)
            & ((1) << ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)).Theater)))
            != 0)
        {
            return (unsafe { ObjectClass::Unlimbo((self as *mut TerrainClass), coord, dir) });
        }
        return (false);
    }
    unsafe fn Limbo(&mut self) -> bool {
        if !(self.IsInLimbo != 0) {
            let cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
            (*(unsafe {
                MapClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                    cell,
                )
            }))
            .Flag
            .Occupy
            .Monolith = false;
        }
        return (unsafe { ObjectClass::Limbo((self as *mut TerrainClass)) });
    }
    unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        let offset: *const i16 = std::ptr::null();
        if ((cell as u32) >= (((128) * (128)) as u32)) {
            return (MoveType_MOVE_NO);
        }
        offset = (unsafe { ObjectClass::Occupy_List((self as *const TerrainClass)) });
        'loop_: while (((*offset) as i32) != (32767)) {
            if !(unsafe {
                CellClass::Is_Generally_Clear(
                    &raw mut (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                            (((cell as i32) + ((*offset.postfix_inc()) as i32)) as i16),
                        )
                    })),
                )
            }) {
                return (MoveType_MOVE_NO);
            }
        }
        return (MoveType_MOVE_OK);
    }
    unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let shapedata: *const ::libc::c_void = std::ptr::null();
        shapedata = (unsafe { TerrainTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(shapedata).is_null() {
            let shapenum: i32 = 0;
            if (self.IsCrumbling != 0) || ((*self.Class).IsTransformable != 0) {
                shapenum = ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) })
                    + (self.IsCrumbling as i32));
            } else {
                if ((self.Strength as i32) < (2)) {
                    shapenum.postfix_inc();
                }
            }
            let flags: ShapeFlags_Type = ShapeFlags_Type_SHAPE_NORMAL;
            if (unsafe { ObjectClass::Is_Selected_By_Player((self as *mut TerrainClass)) })
                && (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_2))
            {
                flags = (unsafe {
                    let _a: ShapeFlags_Type = flags;
                    operator_bitor_0(_a, ShapeFlags_Type_SHAPE_FADING)
                });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_3)) = true;
            (unsafe {
                let _fadingdata: *const ::libc::c_void =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19))
                        .FadingLight
                        .as_mut_ptr() as *const ::libc::c_void);
                let _ghostdata: *const ::libc::c_void =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19))
                        .UnitShadow
                        .as_mut_ptr() as *const ::libc::c_void);
                CC_Draw_Shape_28(
                    (self as *mut TerrainClass),
                    shapedata,
                    shapenum,
                    x,
                    y,
                    window,
                    (unsafe {
                        let _a: ShapeFlags_Type = (unsafe {
                            let _a: ShapeFlags_Type = flags;
                            operator_bitor_0(_a, ShapeFlags_Type_SHAPE_WIN_REL)
                        });
                        operator_bitor_0(_a, ShapeFlags_Type_SHAPE_GHOST)
                    }),
                    _fadingdata,
                    _ghostdata,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_3)) = false;
        }
    }
    unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark((self as *mut TerrainClass), mark) }) {
            let overlap: *const i16 =
                (unsafe { TerrainTypeClass::Overlap_List(&raw const (*self.Class)) });
            let occupy: *const i16 =
                (unsafe { TerrainTypeClass::Occupy_List(&raw const (*self.Class)) });
            let cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                (self as *mut TerrainClass),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        (unsafe {
                            MapClass::Place_Down(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                (self as *mut TerrainClass),
                            )
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                overlap,
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_19)),
                                cell,
                                occupy,
                            )
                        });
                        break 'switch;
                    }
                }
            };
            return (true);
        }
        return (false);
    }
    unsafe fn Clicked_As_Target(&mut self, _a0: HousesType, _a1: i32) {}
    unsafe fn Fire_Out(&mut self) {
        if (self.IsOnFire != 0) {
            self.IsOnFire = (false as u32);
            if (!(self.IsCrumbling != 0)) && (!(self.Strength != 0)) {
                (unsafe { ObjectClass::Detach_All((self as *mut TerrainClass)) });
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                (unsafe { TerrainClass::Start_To_Crumble((self as *mut TerrainClass)) });
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                    AnimClass::construct_1(
                        __p,
                        AnimType_ANIM_SMOKE_M,
                        (unsafe {
                            let _coord1: u32 = self.Coord;
                            let _coord2: u32 = (*self.Class).CenterBase;
                            Coord_Add_8(_coord1, _coord2)
                        }),
                    );
                    __p
                };
            }
        }
    }
    unsafe fn Catch_Fire(&mut self) -> bool {
        if ((!(self.IsCrumbling != 0)) && (!(self.IsOnFire != 0)))
            && ((*self.Class).IsFlammable != 0)
        {
            let anim: *mut AnimClass = {
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_1(
                    __p,
                    AnimType_ANIM_BURN_BIG,
                    (unsafe { Coord_Add_8((unsafe { self.Sort_Y() }), 4289724416_u32) }),
                );
                __p
            };
            if !(anim).is_null() {
                (unsafe { AnimClass::Attach_To(&raw mut (*anim), (self as *mut TerrainClass)) });
            }
            anim = {
                let __p: *mut AnimClass = Box::leak(Box::new(<AnimClass>::zero_init()));
                AnimClass::construct_2(
                    __p,
                    AnimType_ANIM_BURN_MED,
                    (unsafe { Coord_Add_8((unsafe { self.Sort_Y() }), 4280287232_u32) }),
                    15,
                );
                __p
            };
            if !(anim).is_null() {
                (unsafe { AnimClass::Attach_To(&raw mut (*anim), (self as *mut TerrainClass)) });
            }
            self.IsOnFire = (true as u32);
            return (true);
        }
        return (false);
    }
    unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        let res: ResultType = ResultType_RESULT_NONE;
        if (((!(self.IsOnFire != 0)) || ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)))
            && ((warhead as i32) != (WarheadType_WARHEAD_SA as i32)))
            && (!((*self.Class).IsImmune != 0))
        {
            res = (unsafe {
                ObjectClass::Take_Damage(
                    (self as *mut TerrainClass),
                    damage,
                    distance,
                    warhead,
                    source,
                )
            });
            if ((*damage) != 0) && ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)) {
                (unsafe { self.Catch_Fire() });
            }
            if ((res as i32) == (ResultType_RESULT_DESTROYED as i32)) {
                (unsafe { ObjectClass::Detach_All((self as *mut TerrainClass)) });
                if (self.IsOnFire != 0) {
                    (unsafe { Shorten_Attached_Anims_29((self as *mut TerrainClass)) });
                } else {
                    (unsafe { TerrainClass::Start_To_Crumble((self as *mut TerrainClass)) });
                }
            }
        }
        return (res);
    }
    unsafe fn As_Target(&self) -> u32 {
        return (unsafe {
            Build_Target_16(
                5,
                (unsafe {
                    TerrainPool::ID(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
                        (self as *const TerrainClass),
                    )
                }),
            )
        });
    }
    unsafe fn AI(&mut self) {
        (unsafe { ObjectClass::AI((self as *mut TerrainClass)) });
        if (unsafe { StageClass::Graphic_Logic((self as *mut TerrainClass)) }) {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (self.IsCrumbling != 0)
                && ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) })
                    == (((unsafe {
                        Get_Build_Frame_Count_30(
                            (unsafe { TerrainTypeClass::Get_Image_Data(&raw const (*self.Class)) }),
                        )
                    }) as i32)
                        - (1)))
            {
                {
                    let __p = (self as *mut TerrainClass);
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        if ((*self.Class).IsTransformable != 0) {
            if (self.IsBlossoming != 0) {
                if !(self.IsBarnacled != 0) {
                    if ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) }) == (22)) {
                        self.IsBarnacled = (true as u32);
                        (unsafe { StageClass::Set_Rate((self as *mut TerrainClass), 0) });
                    }
                } else {
                    if (self.IsSporing != 0) {
                        if ((unsafe { StageClass::Fetch_Stage((self as *mut TerrainClass)) })
                            >= (((unsafe {
                                Get_Build_Frame_Count_30(
                                    (unsafe {
                                        TerrainTypeClass::Get_Image_Data(&raw const (*self.Class))
                                    }),
                                )
                            }) as i32)
                                - (1)))
                        {
                            (unsafe {
                                Explosion_Damage_31(
                                    (unsafe { self.Sort_Y() }),
                                    5_u32,
                                    std::ptr::null_mut(),
                                    WarheadType_WARHEAD_SPORE,
                                )
                            });
                            (unsafe { StageClass::Set_Stage((self as *mut TerrainClass), 30) });
                            if (((unsafe { Random_32() }) & (1)) != 0) {
                                self.IsSporing = (false as u32);
                                (unsafe { StageClass::Set_Rate((self as *mut TerrainClass), 0) });
                            }
                        }
                    } else {
                        if ((unsafe { Random_32() }) == (255)) {
                            self.IsSporing = (true as u32);
                            (unsafe {
                                StageClass::Set_Rate(
                                    (self as *mut TerrainClass),
                                    (unsafe {
                                        OptionsStub::Normalize_Delay(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Options_23,
                                            )),
                                            1,
                                        )
                                    }),
                                )
                            });
                        }
                    }
                }
            } else {
                if ((unsafe { Random_Picky_25(1, 5000, std::ptr::null_mut(), 0) }) == (1)) {
                    self.IsBlossoming = (true as u32);
                    (unsafe { StageClass::Set_Stage((self as *mut TerrainClass), 1) });
                    (unsafe {
                        StageClass::Set_Rate(
                            (self as *mut TerrainClass),
                            (unsafe {
                                OptionsStub::Normalize_Delay(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_23,
                                    )),
                                    1,
                                )
                            }),
                        )
                    });
                }
            }
        }
    }
    unsafe fn Center_Coord(&self) -> u32 {
        return (unsafe {
            let _coord1: u32 = self.Coord;
            let _coord2: u32 = (*self.Class).CenterBase;
            Coord_Add_8(_coord1, _coord2)
        });
    }
}
unsafe impl StageClass for ObjectClass {
    unsafe fn Sort_Y(&self) -> u32 {
        return self.Coord;
    }
    unsafe fn Center_Coord(&self) -> u32 {
        return self.Coord;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const VTable_27);
}
