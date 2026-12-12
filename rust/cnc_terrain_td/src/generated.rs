use std::ffi::{c_char, c_void};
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
pub type TerrainType = c_char;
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
pub type WarheadType = c_char;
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
pub type SpeedType = c_char;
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
pub type FacingType = c_char;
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
pub type AnimType = c_char;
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
    return (unsafe { Coord_Cell_9((unsafe { crate::rec_as_coord(target) })) });
}
pub unsafe fn Build_Target_16(mut kind: i32, mut value: i32) -> u32 {
    return ((((kind as u32) << (24)) | (value as u32)) as u32);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {}
pub type HousesType = c_char;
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
#[derive(Clone)]
pub struct ObjectTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
    pub IniName: [c_char; 32],
    pub ImageData: *const c_void,
    pub RadarData: *const c_void,
}
impl TerrainTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const c_void {
        return (*this).RadarData;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerClass {
    pub Name: [c_char; 32],
    pub AttachCount: i32,
}
impl TriggerClass {
    pub unsafe fn Get_Name(this: *const Self) -> *const c_char {
        return (*this).Name.as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainTypeTable {}
#[repr(C)]
#[derive(Copy, Clone)]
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
        (*this).TimerStarted = (crate::rec_frame());
        (*this).TimerDelay = rate;
        (*this).Rate = rate;
    }
    pub unsafe fn Timer_Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).TimerDelay)
            - ((crate::rec_frame()) - ((*this).TimerStarted)));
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
            (*this).TimerStarted = (crate::rec_frame());
            (*this).TimerDelay = (*this).Rate;
            return true;
        }
        return false;
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractClass {
    pub _pad: [*mut c_void; 2],
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub Stage: u32,
    pub Rate: i32,
    pub TimerStarted: i32,
    pub TimerDelay: i32,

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
        (*this).TimerStarted = (crate::rec_frame());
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
pub unsafe fn Sort_Y(&self) -> u32 {
        return self.Coord;
    }
pub unsafe fn Center_Coord(&self) -> u32 {
        return self.Coord;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass_OccupyFlags {
    pub Monolith: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass_FlagStruct {
    pub Occupy: CellClass_OccupyFlags,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {
    pub Flag: CellClass_FlagStruct,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Theater: i32,
    pub FadingLight: [u8; 256],
    pub UnitShadow: [u8; 256],
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return (unsafe { crate::rec_map_cell(cell) });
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
#[derive(Copy, Clone, Default)]
pub struct RuleStub {
    pub GrowthRate: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScenStub {
    pub Theater: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {
    pub Type: i32,
    pub Coord: u32,
    pub Duration: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainPool {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsStub {}
pub unsafe fn Random_Picky_25(
    mut a: i32,
    mut b: i32,
    mut sfile: *mut c_char,
    mut line: i32,
) -> i32 {
    return (unsafe { crate::rec_irandom(a, b) });
}
#[repr(C)]
#[derive(Clone)]
pub struct TerrainClass {
    pub Stage: u32,
    pub Rate: i32,
    pub TimerStarted: i32,
    pub TimerDelay: i32,

    pub ID: i32,
    pub RTTI: RTTIType,
    pub IsActive: u32,
    pub IsInLimbo: u32,
    pub Coord: u32,
    pub Strength: i16,
    pub Height: i32,
    pub Trigger: *mut TriggerClass,

    pub Class: *const TerrainTypeClass,
    pub IsOnFire: u32,
    pub IsCrumbling: u32,
    pub IsBlossoming: u32,
    pub IsBarnacled: u32,
    pub IsSporing: u32,
    SaveLoadPadding: [u8; 8],
}
impl TerrainClass {

    pub unsafe fn destroy(this: *mut Self) {
        // `TerrainClass::~TerrainClass`: if (GameActive && Class) Limbo();
        if crate::rec_game_active() && !((*this).Class).is_null() {
            (unsafe { TerrainClass::Limbo(&mut *this) });
        }
    }
pub unsafe fn to_TerrainType(this: *const Self) -> TerrainType {
        return (*(*this).Class).Type;
    }

    pub unsafe fn construct_0(this: *mut Self) {
        // Shipped TD default ctor (TERRAIN.CPP): Class(0), flags false,
        // Strength=0, over the restored ObjectClass() base init.
                // Shipped TD base initialisation restored: `ObjectClass()` over
        // `StageClass` defaults (OBJECT.CPP:292-303): Coord=0xFFFFFFFF,
        // IsInLimbo=true, Strength=255 (ctor body overwrites), Height=0,
        // Trigger=0. IsActive untouched (pool Set_Active survives).
        (&raw mut (*this).Stage).write(0_u32);
        (&raw mut (*this).Rate).write(0_i32);
        (&raw mut (*this).TimerStarted).write(crate::rec_frame());
        (&raw mut (*this).TimerDelay).write(0_i32);  // cnc_long pin: long -> i32
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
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
pub unsafe fn construct_1(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        // Shipped TD base initialisation restored: `ObjectClass()` over
        // `StageClass` defaults (OBJECT.CPP:292-303): Coord=0xFFFFFFFF,
        // IsInLimbo=true, Strength=255 (ctor body overwrites), Height=0,
        // Trigger=0. IsActive untouched (pool Set_Active survives).
        (&raw mut (*this).Stage).write(0_u32);
        (&raw mut (*this).Rate).write(0_i32);
        (&raw mut (*this).TimerStarted).write(crate::rec_frame());
        (&raw mut (*this).TimerDelay).write(0_i32);  // cnc_long pin: long -> i32
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write((unsafe { crate::rec_type_as_reference(type_) }));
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
                { TerrainClass::destroy((this) as *mut TerrainClass); TerrainClass::operator_delete((this) as *mut c_void); }
            }
        }
        (unsafe { StageClass::Set_Rate((this as *mut StageClass), 0) });
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"TERRAIN".as_ptr()).cast_mut();
    }
pub unsafe fn Take_Damage(
        &mut self,
        damage: *mut i32,
        distance: i32,
        warhead: WarheadType,
        source: *mut TechnoClass,
    ) -> ResultType {
        let mut res: ResultType = ResultType_RESULT_NONE;
        if (((!(self.IsOnFire != 0)) || ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32)))
            && ((warhead as i32) != (WarheadType_WARHEAD_SA as i32)))
            && (!((*self.Class).IsImmune != 0))
        {
            res = (unsafe {
                ObjectClass::Take_Damage(((self as *mut TerrainClass) as *mut ObjectClass),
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
                (unsafe { ObjectClass::Detach_All(((self as *mut TerrainClass) as *mut ObjectClass)) });
                if (self.IsOnFire != 0) {
                    (unsafe { crate::rec_shorten_anims((self as *mut TerrainClass)) });
                } else {
                    (unsafe { TerrainClass::Start_To_Crumble((self as *mut TerrainClass)) });
                }
            }
        }
        return (res);
    }
pub unsafe fn As_Target(&self) -> u32 {
        return (unsafe {
            Build_Target_16(
                5,
                (unsafe {
                    TerrainPool::ID(
                        &raw mut (*crate::terrains_ptr()),
                        (self as *const TerrainClass),
                    )
                }),
            )
        });
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TerrainPool::Allocate(
                &raw mut (*crate::terrains_ptr()),
            )
        });
        if !(ptr).is_null() {
            (unsafe { ObjectClass::Set_Active(&raw mut (*(ptr as *mut TerrainClass)) as *mut ObjectClass) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TerrainClass)).IsActive = (false as u32);
        }
        (unsafe {
            TerrainPool::Free(
                &raw mut (*crate::terrains_ptr()),
                (ptr as *mut TerrainClass),
            )
        });
    }
pub unsafe fn Mark(&mut self, mark: MarkType) -> bool {
        if (unsafe { ObjectClass::Mark(((self as *mut TerrainClass) as *mut ObjectClass), mark) }) {
            let overlap: *const i16 =
                (unsafe { crate::rec_overlap_list() });
            let occupy: *const i16 =
                (unsafe { crate::rec_occupy_list() });
            let mut cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
            'switch: {
                match { (mark as i32) } {
                    __v if __v == (MarkType_MARK_UP as i32) => {
                        (unsafe {
                            MapClass::Pick_Up(
                                &raw mut (*crate::map_ptr()),
                                cell,
                                ((self as *mut TerrainClass) as *mut ObjectClass),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (MarkType_MARK_DOWN as i32) => {
                        (unsafe {
                            MapClass::Place_Down(
                                &raw mut (*crate::map_ptr()),
                                cell,
                                ((self as *mut TerrainClass) as *mut ObjectClass),
                            )
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*crate::map_ptr()),
                                cell,
                                overlap,
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*crate::map_ptr()),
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
pub unsafe fn Draw_It(&mut self, x: i32, y: i32, window: WindowNumberType) {
        let mut shapedata: *const c_void = std::ptr::null();
        shapedata = (unsafe { TerrainTypeClass::Get_Image_Data(&raw const (*self.Class)) });
        if !(shapedata).is_null() {
            let mut shapenum: i32 = 0;
            if (self.IsCrumbling != 0) || ((*self.Class).IsTransformable != 0) {
                shapenum = ((unsafe { StageClass::Fetch_Stage(((self as *mut TerrainClass) as *mut StageClass)) })
                    + (self.IsCrumbling as i32));
            } else {
                if ((self.Strength as i32) < (2)) {
                    shapenum.postfix_inc();
                }
            }
            let mut flags: ShapeFlags_Type = ShapeFlags_Type_SHAPE_NORMAL;
            if (unsafe { ObjectClass::Is_Selected_By_Player(((self as *mut TerrainClass) as *mut ObjectClass)) })
                && (crate::rec_debug_map())
            {
                flags = (unsafe {
                    let _a: ShapeFlags_Type = flags;
                    operator_bitor_0(_a, ShapeFlags_Type_SHAPE_FADING)
                });
            }
            crate::set_theater_shape(true);
            (unsafe {
                let _fadingdata: *const c_void =
                    ((*crate::map_ptr())
                        .FadingLight
                        .as_mut_ptr() as *const c_void);
                let _ghostdata: *const c_void =
                    ((*crate::map_ptr())
                        .UnitShadow
                        .as_mut_ptr() as *const c_void);
                crate::rec_draw_shape(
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
            crate::set_theater_shape(false);
        }
    }
pub unsafe fn Init() {
        let mut ptr: *mut TerrainClass = std::ptr::null_mut();
        (unsafe {
            TerrainPool::Free_All(
                &raw mut (*crate::terrains_ptr()),
            )
        });
        ptr = {
            let __p: *mut TerrainClass =
                TerrainClass::operator_new(std::mem::size_of::<TerrainClass>()) as *mut TerrainClass;
            if !__p.is_null() {
                TerrainClass::construct_0(__p);
            }
            __p
        };
        (*VTable_27_get_mut()) = crate::rec_vtable_value();
        { TerrainClass::destroy((ptr) as *mut TerrainClass); TerrainClass::operator_delete((ptr) as *mut c_void); }
    }
pub unsafe fn Can_Enter_Cell(&self, mut cell: i16, _a1: FacingType) -> MoveType {
        let mut offset: *const i16 = std::ptr::null();
        if ((cell as u32) >= (((128) * (128)) as u32)) {
            return (MoveType_MOVE_NO);
        }
        offset = (unsafe { ObjectClass::Occupy_List(((self as *const TerrainClass) as *const ObjectClass)) });
        'loop_: while (((*offset) as i32) != (32767)) {
            if !(unsafe {
                CellClass::Is_Generally_Clear(
                    &raw mut (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*crate::map_ptr()),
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
pub unsafe fn Catch_Fire(&mut self) -> bool {
        if ((!(self.IsCrumbling != 0)) && (!(self.IsOnFire != 0)))
            && ((*self.Class).IsFlammable != 0)
        {
            let mut anim: *mut AnimClass = {
                let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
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
                let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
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
pub unsafe fn Fire_Out(&mut self) {
        if (self.IsOnFire != 0) {
            self.IsOnFire = (false as u32);
            if (!(self.IsCrumbling != 0)) && (!(self.Strength != 0)) {
                (unsafe { ObjectClass::Detach_All(((self as *mut TerrainClass) as *mut ObjectClass)) });
                (unsafe { self.Mark(MarkType_MARK_CHANGE) });
                (unsafe { TerrainClass::Start_To_Crumble((self as *mut TerrainClass)) });
                {
                    let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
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
pub unsafe fn AI(&mut self) {
        (unsafe { ObjectClass::AI(((self as *mut TerrainClass) as *mut ObjectClass)) });
        if (unsafe { StageClass::Graphic_Logic(((self as *mut TerrainClass) as *mut StageClass)) }) {
            (unsafe { self.Mark(MarkType_MARK_CHANGE) });
            if (self.IsCrumbling != 0)
                && ((unsafe { StageClass::Fetch_Stage(((self as *mut TerrainClass) as *mut StageClass)) })
                    == (((unsafe {
                        crate::rec_build_frame_count(
                            (unsafe { TerrainTypeClass::Get_Image_Data(&raw const (*self.Class)) }),
                        )
                    }) as i32)
                        - (1)))
            {
                { TerrainClass::destroy(((self as *mut TerrainClass)) as *mut TerrainClass); TerrainClass::operator_delete(((self as *mut TerrainClass)) as *mut c_void); }
            }
        }
        if ((*self.Class).IsTransformable != 0) {
            if (self.IsBlossoming != 0) {
                if !(self.IsBarnacled != 0) {
                    if ((unsafe { StageClass::Fetch_Stage(((self as *mut TerrainClass) as *mut StageClass)) }) == (22)) {
                        self.IsBarnacled = (true as u32);
                        (unsafe { StageClass::Set_Rate(((self as *mut TerrainClass) as *mut StageClass), 0) });
                    }
                } else {
                    if (self.IsSporing != 0) {
                        if ((unsafe { StageClass::Fetch_Stage(((self as *mut TerrainClass) as *mut StageClass)) })
                            >= (((unsafe {
                                crate::rec_build_frame_count(
                                    (unsafe {
                                        TerrainTypeClass::Get_Image_Data(&raw const (*self.Class))
                                    }),
                                )
                            }) as i32)
                                - (1)))
                        {
                            (unsafe {
                                crate::rec_explosion_damage(
                                    (unsafe { self.Sort_Y() }),
                                    5_u32,
                                    std::ptr::null_mut(),
                                    WarheadType_WARHEAD_SPORE,
                                )
                            });
                            (unsafe { StageClass::Set_Stage(((self as *mut TerrainClass) as *mut StageClass), 30) });
                            if (((unsafe { crate::rec_random() }) & (1)) != 0) {
                                self.IsSporing = (false as u32);
                                (unsafe { StageClass::Set_Rate(((self as *mut TerrainClass) as *mut StageClass), 0) });
                            }
                        }
                    } else {
                        if ((unsafe { crate::rec_random() }) == (255)) {
                            self.IsSporing = (true as u32);
                            (unsafe {
                                StageClass::Set_Rate(((self as *mut TerrainClass) as *mut StageClass),
                                    (unsafe {
                                        OptionsStub::Normalize_Delay(
                                            &raw mut (*crate::options_ptr()),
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
                    (unsafe { StageClass::Set_Stage(((self as *mut TerrainClass) as *mut StageClass), 1) });
                    (unsafe {
                        StageClass::Set_Rate(((self as *mut TerrainClass) as *mut StageClass),
                            (unsafe {
                                OptionsStub::Normalize_Delay(
                                    &raw mut (*crate::options_ptr()),
                                    1,
                                )
                            }),
                        )
                    });
                }
            }
        }
    }
pub unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        if ((((*self.Class).Theater)
            & ((1) << ((*crate::map_ptr()).Theater)))
            != 0)
        {
            return (unsafe { ObjectClass::Unlimbo(((self as *mut TerrainClass) as *mut ObjectClass), coord, dir) });
        }
        return (false);
    }
pub unsafe fn Start_To_Crumble(this: *mut Self) {
        if !((*this).IsCrumbling != 0) {
            (*this).IsCrumbling = (true as u32);
            (unsafe { StageClass::Set_Rate((this as *mut StageClass), 2) });
            (unsafe { StageClass::Set_Stage((this as *mut StageClass), 0) });
        }
    }
pub unsafe fn Limbo(&mut self) -> bool {
        if !(self.IsInLimbo != 0) {
            let mut cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
            (*(unsafe {
                MapClass::operator_index(
                    &raw mut (*crate::map_ptr()),
                    cell,
                )
            }))
            .Flag
            .Occupy
            .Monolith = false;
        }
        return (unsafe { ObjectClass::Limbo(((self as *mut TerrainClass) as *mut ObjectClass)) });
    }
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
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut tptr: *mut TerrainClass = std::ptr::null_mut();
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            crate::rec_profile_get(
                (unsafe { TerrainClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((crate::rec_shape_buffer_size()) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            let mut terrain: TerrainType = (0 as c_char);
            let mut cell: i16 = 0_i16;
            cell = ((unsafe { cnc_atoi((tbuffer).cast_const()) }) as i16);
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                crate::rec_profile_get(
                    (unsafe { TerrainClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            terrain = (unsafe {
                crate::rec_type_from_name(
                    (unsafe { crate::rec_strtok(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            if ((terrain as i32) != (TerrainType_TERRAIN_NONE as i32)) {
                tptr = {
                            let __p: *mut TerrainClass =
                                TerrainClass::operator_new(std::mem::size_of::<TerrainClass>()) as *mut TerrainClass;
                            if !__p.is_null() {
                                TerrainClass::construct_1(__p, terrain, cell);
                            }
                            __p
                        };
                (*tptr).Trigger = (unsafe {
                    crate::rec_trigger_as_pointer(
                        (unsafe { crate::rec_strtok(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                    )
                });
                if !((*tptr).Trigger).is_null() {
                    (*(*tptr).Trigger).AttachCount.postfix_inc();
                }
            }
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char) {
        let mut index: i32 = 0_i32;
        let mut uname: [c_char; 10] = [(0 as c_char); 10];
        let mut buf: [c_char; 127] = [(0 as c_char); 127];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        tbuffer = buffer
            .offset((cnc_strlen((buffer).cast_const())) as isize)
            .offset((2) as isize);
        (unsafe {
            let _retlen: i32 =
                ((((crate::rec_shape_buffer_size()) as usize)
                    .wrapping_sub(cnc_strlen((buffer).cast_const()))) as i32);
            let _profile: *mut c_char = buffer;
            crate::rec_profile_get(
                (unsafe { TerrainClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                _retlen,
                _profile,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                crate::rec_profile_write(
                    (unsafe { TerrainClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    buffer,
                )
            });
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TerrainPool::Count(
                    &raw mut (*crate::terrains_ptr()),
                )
            }))
        {
            'for_body: {
                let mut terrain: *mut TerrainClass = std::ptr::null_mut();
                terrain = (unsafe {
                    TerrainPool::Ptr(
                        &raw mut (*crate::terrains_ptr()),
                        index,
                    )
                });
                if (!((*terrain).IsInLimbo != 0)) && ((*terrain).IsActive != 0) {
                    (unsafe {
                        cnc_sprintf(
                            uname.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((unsafe { Coord_Cell_9((*terrain).Coord) }) as i32).into()]),
                        )
                    });
                    (unsafe {
                        cnc_sprintf(
                            buf.as_mut_ptr(),
                            c"%s,%s".as_ptr(),
                            Box::new([
                                CrtArg::Str(((*(*terrain).Class).IniName.as_ptr())),
                                CrtArg::Str((if !((*terrain).Trigger).is_null() {
                                    (unsafe {
                                        crate::rec_trigger_get_name(
                                            &raw const (*((*terrain).Trigger).cast_const()),
                                        )
                                    })
                                } else {
                                    c"None".as_ptr()
                                })),
                            ]),
                        )
                    });
                    (unsafe {
                        crate::rec_profile_write(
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
unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_TERRAIN;
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        self.Class as *const ObjectTypeClass
    }
pub unsafe fn Center_Coord(&self) -> u32 {
        return (unsafe {
            let _coord1: u32 = self.Coord;
            let _coord2: u32 = (*self.Class).CenterBase;
            Coord_Add_8(_coord1, _coord2)
        });
    }
unsafe fn Render_Coord(&self) -> u32 {
        return self.Coord;
    }
pub unsafe fn Sort_Y(&self) -> u32 {
        return (unsafe {
            let _coord1: u32 = self.Coord;
            let _coord2: u32 = (*self.Class).CenterBase;
            Coord_Add_8(_coord1, _coord2)
        });
    }
pub unsafe fn Target_Coord(&self) -> u32 {
        return (unsafe { self.Sort_Y() });
    }
unsafe fn Clicked_As_Target(&mut self, _a0: HousesType, _a1: i32) {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_27_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_27_SyncCell<T> {}
unsafe impl<T> Send for VTable_27_SyncCell<T> {}

unsafe fn __static_init_VTable_27() -> VTable_27_SyncCell<*mut c_void> {
    VTable_27_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_27: std::sync::OnceLock<VTable_27_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_27_get() -> &'static *mut c_void {
    &VTable_27.get_or_init(|| unsafe { __static_init_VTable_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_27_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_27.get_or_init(|| unsafe { __static_init_VTable_27() });
    &mut (*(cell as *const VTable_27_SyncCell<*mut c_void> as *mut VTable_27_SyncCell<*mut c_void>)).0
}


impl TerrainPool {
    pub unsafe fn ID(this: *mut Self, ptr: *const TerrainClass) -> i32 {
        crate::rec_pool_id(ptr)
    }
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        crate::rec_pool_allocate()
    }
    pub unsafe fn Free(this: *mut Self, ptr: *mut TerrainClass) {
        crate::rec_pool_free(ptr)
    }
    pub unsafe fn Free_All(this: *mut Self) {
        crate::rec_pool_free_all()
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        16
    }
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *mut TerrainClass {
        crate::rec_pool_ptr(index)
    }
}

impl MapClass {
    pub unsafe fn Pick_Up(this: *mut Self, cell: i16, object: *mut ObjectClass) {
        crate::rec_map_pick_up(cell, object)
    }
    pub unsafe fn Place_Down(this: *mut Self, cell: i16, object: *mut ObjectClass) {
        crate::rec_map_place_down(cell, object)
    }
    pub unsafe fn Refresh_Cells(this: *mut Self, cell: i16, list: *const i16) {
        crate::rec_map_refresh_cells(cell, list)
    }
    pub unsafe fn Zone_Reset(this: *mut Self, flags: i32) {
        crate::rec_map_zone_reset(flags)
    }
}

impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mark: MarkType) -> bool {
        crate::rec_object_mark(mark)
    }
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        crate::rec_object_limbo()
    }
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, dir: DirType) -> bool {
        crate::rec_object_unlimbo(coord, dir)
    }
    pub unsafe fn AI(this: *mut Self) {
        crate::rec_object_ai()
    }
    pub unsafe fn Detach_All(this: *mut Self) {
        crate::rec_object_detach_all()
    }
    pub unsafe fn Take_Damage(this: *mut Self, damage: *mut i32, distance: i32,
        warhead: WarheadType, source: *mut TechnoClass) -> ResultType {
        crate::rec_object_take_damage(damage, distance, warhead, source)
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        crate::rec_get_image_data()
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        crate::rec_is_selected()
    }
    pub unsafe fn Overlap_List(this: *const Self, refresh: bool) -> *const i16 {
        crate::rec_overlap_list()
    }
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        crate::rec_occupy_list()
    }
}

impl CellClass {
    pub unsafe fn Is_Clear_To_Build_1(this: *mut Self) -> bool {
        crate::rec_cell_clear()
    }
    pub unsafe fn Is_Clear_To_Build_2(this: *mut Self, speed: SpeedType) -> bool {
        crate::rec_cell_clear_float(speed)
    }
    pub unsafe fn Is_Generally_Clear(this: *mut Self) -> bool {
        crate::rec_cell_generally_clear()
    }
    pub unsafe fn Spread_Tiberium(this: *mut Self, flag: bool) {
        crate::rec_cell_spread(this, flag)
    }
}

impl AnimClass {
    pub unsafe fn construct_1(this: *mut Self, type_: AnimType, coord: u32) {
        (&raw mut (*this).Type).write(type_ as i32);
        (&raw mut (*this).Coord).write(coord);
        (&raw mut (*this).Duration).write(-1_i32);
        crate::rec_anim_construct(type_ as i32, coord, -1);
    }
    pub unsafe fn construct_2(this: *mut Self, type_: AnimType, coord: u32, duration: i32) {
        (&raw mut (*this).Type).write(type_ as i32);
        (&raw mut (*this).Coord).write(coord);
        (&raw mut (*this).Duration).write(duration);
        crate::rec_anim_construct(type_ as i32, coord, duration);
    }
    pub unsafe fn Attach_To(this: *mut Self, terrain: *mut TerrainClass) {
        crate::rec_anim_attach((*this).Type);
    }
}

impl OptionsStub {
    pub unsafe fn Normalize_Delay(this: *mut Self, delay: i32) -> i32 {
        crate::rec_normalize_delay(delay)
    }
}

impl TerrainTypeTable {
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *const TerrainTypeClass {
        crate::rec_type_ptr(index)
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *VTable_27_get();
}
