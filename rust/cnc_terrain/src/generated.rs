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
pub const TerrainType_TERRAIN_TREE5: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 14;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 15;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 16;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 17;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 18;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 19;
pub const TerrainType_TERRAIN_ICE01: TerrainType = 20;
pub const TerrainType_TERRAIN_ICE02: TerrainType = 21;
pub const TerrainType_TERRAIN_ICE03: TerrainType = 22;
pub const TerrainType_TERRAIN_ICE04: TerrainType = 23;
pub const TerrainType_TERRAIN_ICE05: TerrainType = 24;
pub const TerrainType_TERRAIN_BOXES01: TerrainType = 25;
pub const TerrainType_TERRAIN_BOXES02: TerrainType = 26;
pub const TerrainType_TERRAIN_BOXES03: TerrainType = 27;
pub const TerrainType_TERRAIN_BOXES04: TerrainType = 28;
pub const TerrainType_TERRAIN_BOXES05: TerrainType = 29;
pub const TerrainType_TERRAIN_BOXES06: TerrainType = 30;
pub const TerrainType_TERRAIN_BOXES07: TerrainType = 31;
pub const TerrainType_TERRAIN_BOXES08: TerrainType = 32;
pub const TerrainType_TERRAIN_BOXES09: TerrainType = 33;
pub const TerrainType_TERRAIN_MINE: TerrainType = 34;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 35;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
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
pub const AnimType_ANIM_SMOKE_M: AnimType = 18;
pub const AnimType_ANIM_BURN_MED: AnimType = 20;
pub const AnimType_ANIM_BURN_BIG: AnimType = 21;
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
pub struct CCINIClass {}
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

    pub Class: *const TerrainTypeClass,
    pub IsOnFire: u32,
    pub IsCrumbling: u32,
    SaveLoadPadding: [u8; 8],
}
impl TerrainClass {
pub unsafe fn operator_new_2(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn construct(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        // Shipped base initialisation restored: `ObjectClass(RTTI_TERRAIN,
        // Terrains.ID(this))` over `StageClass` defaults (ABSTRACT.H:89,
        // OBJECT.CPP:130-140). IsActive is deliberately untouched: the pool
        // operator new's Set_Active must survive construction.
        (&raw mut (*this).Stage).write(0_u32);
        (&raw mut (*this).Rate).write(0_i32);
        (&raw mut (*this).TimerStarted).write(crate::rec_frame());
        (&raw mut (*this).TimerDelay).write(0_i32);  // cnc_long pin: long -> i32
        (&raw mut (*this).ID).write(crate::rec_pool_id(this.cast_const()));
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_TERRAIN);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Class).write(
            (unsafe {
                TerrainTypeTable::Ptr(
                    &raw mut (*crate::terrain_types_ptr()),
                    (type_ as i32),
                )
            }),
        );
        (&raw mut (*this).IsOnFire).write((false as u32));
        (&raw mut (*this).IsCrumbling).write((false as u32));
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
        (*this).Strength = ((*(*this).Class).MaxStrength as i16);
        if ((cell as i32) != (-1_i32)) {
            if !(unsafe { (*this).Unlimbo((unsafe { Cell_Coord_13(cell) }), DirType_DIR_N) }) {
                { TerrainClass::destroy((this) as *mut TerrainClass); TerrainClass::operator_delete((this) as *mut c_void); }
            }
        }
        (unsafe { StageClass::Set_Rate((this as *mut StageClass), 0) });
    }

    pub unsafe fn destroy(this: *mut Self) {
        // `TerrainClass::~TerrainClass`: if (GameActive && Class) Limbo();
        if crate::rec_game_active() && !((*this).Class).is_null() {
            (unsafe { TerrainClass::Limbo(&mut *this) });
        }
    }
pub unsafe fn to_TerrainType(this: *const Self) -> TerrainType {
        return (*(*this).Class).Type;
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
        forced: bool,
    ) -> ResultType {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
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
                    forced,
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
pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {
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
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if (unsafe { ObjectClass::Mark(((self as *mut TerrainClass) as *mut ObjectClass), mark) }) {
            let cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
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
                                (unsafe {
                                    ObjectClass::Overlap_List(((self as *mut TerrainClass) as *mut ObjectClass), true)
                                }),
                            )
                        });
                        (unsafe {
                            MapClass::Refresh_Cells(
                                &raw mut (*crate::map_ptr()),
                                cell,
                                (unsafe { ObjectClass::Occupy_List(((self as *mut TerrainClass) as *mut ObjectClass)) }),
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
pub unsafe fn Draw_It(&self, x: i32, y: i32, window: WindowNumberType) {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *const TerrainClass),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let mut shapedata: *const c_void = std::ptr::null();
        shapedata = (unsafe { ObjectClass::Get_Image_Data(((self as *const TerrainClass) as *const ObjectClass)) });
        if !(shapedata).is_null() {
            let mut shapenum: i32 = 0;
            if (self.IsCrumbling != 0) {
                shapenum = ((unsafe { StageClass::Fetch_Stage(((self as *const TerrainClass) as *const StageClass)) })
                    + (self.IsCrumbling as i32));
            } else {
                if ((self.Strength as i32) < (2)) {
                    shapenum.postfix_inc();
                }
            }
            let mut flags: ShapeFlags_Type = ShapeFlags_Type_SHAPE_NORMAL;
            if (unsafe { ObjectClass::Is_Selected_By_Player(((self as *const TerrainClass) as *const ObjectClass)) })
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
                    (self as *const TerrainClass),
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
        (unsafe {
            TerrainPool::Free_All(
                &raw mut (*crate::terrains_ptr()),
            )
        });
    }
pub unsafe fn Can_Enter_Cell(&self, cell: i16, _a1: FacingType) -> MoveType {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *const TerrainClass),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        let mut offset: *const i16 = std::ptr::null();
        if ((cell as u32) >= (((128) * (128)) as u32)) {
            return (MoveType_MOVE_NO);
        }
        offset = (unsafe { ObjectClass::Occupy_List(((self as *const TerrainClass) as *const ObjectClass)) });
        'loop_: while (((*offset) as i32) != (32767)) {
            if ((*self.Class).IsWaterBased != 0) {
                if !(unsafe {
                    CellClass::Is_Clear_To_Build_2(
                        &raw mut (*(unsafe {
                            MapClass::operator_index(
                                &raw mut (*crate::map_ptr()),
                                (((cell as i32) + ((*offset.postfix_inc()) as i32)) as i16),
                            )
                        })),
                        SpeedType_SPEED_FLOAT,
                    )
                }) {
                    return (MoveType_MOVE_NO);
                }
            } else {
                if !(unsafe {
                    CellClass::Is_Clear_To_Build_1(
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
        }
        return (MoveType_MOVE_OK);
    }
pub unsafe fn Catch_Fire(&mut self) -> bool {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((!(self.IsCrumbling != 0)) && (!(self.IsOnFire != 0)))
            && (((*self.Class).Armor as i32) == (ArmorType_ARMOR_WOOD as i32))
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
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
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
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        (unsafe { ObjectClass::AI(((self as *mut TerrainClass) as *mut ObjectClass)) });
        if (((unsafe { TerrainClass::to_TerrainType(&raw const (*(self as *mut TerrainClass))) })
            as i32)
            == (TerrainType_TERRAIN_MINE as i32))
            && (((crate::rec_frame())
                % (((*crate::rule_ptr()).GrowthRate)
                    * ((15) * (60))))
                == (0))
        {
            (unsafe {
                CellClass::Spread_Tiberium(
                    &raw mut (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*crate::map_ptr()),
                            (unsafe {
                                As_Cell_14(
                                    (unsafe {
                                        ObjectClass::As_Target(((self as *mut TerrainClass) as *mut ObjectClass))
                                    }),
                                )
                            }),
                        )
                    })),
                    true,
                )
            });
        }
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
                (unsafe {
                    MapClass::Zone_Reset(
                        &raw mut (*crate::map_ptr()),
                        ((((1) << (0)) | ((1) << (1))) | ((1) << (2))),
                    )
                });
            }
        }
    }
pub unsafe fn Unlimbo(&mut self, coord: u32, dir: DirType) -> bool {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if ((((*self.Class).Theater)
            & ((1) << ((*crate::scen_ptr()).Theater)))
            != 0)
        {
            return (unsafe { ObjectClass::Unlimbo(((self as *mut TerrainClass) as *mut ObjectClass), coord, dir) });
        }
        return (false);
    }
pub unsafe fn Start_To_Crumble(this: *mut Self) {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (this).cast_const(),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
        if !((*this).IsCrumbling != 0) {
            (*this).IsCrumbling = (true as u32);
            (unsafe { StageClass::Set_Rate((this as *mut StageClass), 2) });
            (unsafe { StageClass::Set_Stage((this as *mut StageClass), 0) });
        }
    }
pub unsafe fn Limbo(&mut self) -> bool {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *mut TerrainClass).cast_const(),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
        if !(self.IsInLimbo != 0) {
            let cell: i16 = (unsafe { Coord_Cell_9(self.Coord) });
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
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (this).cast_const(),
                )
            }) == ((*this).ID))
        );
        assert!(((*this).IsActive != 0));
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
pub unsafe fn Target_Coord(&self) -> u32 {
        return (unsafe {
            let _coord1: u32 = (unsafe { XY_Coord_5(0, -self.Height) });
            let _coord2: u32 = (unsafe { self.Sort_Y() });
            Coord_Add_8(_coord1, _coord2)
        });
    }
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut tptr: *mut TerrainClass = std::ptr::null_mut();
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw mut (*ini),
                (unsafe { TerrainClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    let mut entry: *const c_char = (unsafe {
                        CCINIClass::Get_Entry(
                            &raw mut (*ini),
                            (unsafe { TerrainClass::INI_Name() }).cast_const(),
                            index,
                        )
                    });
                    let mut terrain: TerrainType = (unsafe {
                        CCINIClass::Get_TerrainType(
                            &raw mut (*ini),
                            (unsafe { TerrainClass::INI_Name() }).cast_const(),
                            entry,
                            TerrainType_TERRAIN_NONE,
                        )
                    });
                    let mut cell: i16 = ((unsafe { cnc_atoi(entry) }) as i16);
                    if ((terrain as i32) != (TerrainType_TERRAIN_NONE as i32)) {
                        tptr = {
                            let __p: *mut TerrainClass =
                                TerrainClass::operator_new_1(std::mem::size_of::<TerrainClass>()) as *mut TerrainClass;
                            if !__p.is_null() {
                                TerrainClass::construct(__p, terrain, cell);
                            }
                            __p
                        };
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { TerrainClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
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
                    if ((!((terrain).is_null())) && (!((*terrain).IsInLimbo != 0)))
                        && ((*terrain).IsActive != 0)
                    {
                        let mut uname: [c_char; 10] = [(0 as c_char); 10];
                        (unsafe {
                            cnc_sprintf(
                                uname.as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([
                                    ((unsafe { Coord_Cell_9((*terrain).Coord) }) as i32).into()
                                ]),
                            )
                        });
                        (unsafe {
                            CCINIClass::Put_TerrainType(
                                &raw mut (*ini),
                                (unsafe { TerrainClass::INI_Name() }).cast_const(),
                                (uname.as_mut_ptr()).cast_const(),
                                (unsafe { TerrainClass::to_TerrainType(&raw const (*terrain)) }),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
unsafe fn Class_Of(&self) -> *const ObjectTypeClass {
        self.Class as *const ObjectTypeClass
    }
pub unsafe fn Center_Coord(&self) -> u32 {
        assert!(
            ((unsafe {
                TerrainPool::ID(
                    &raw mut (*crate::terrains_ptr()),
                    (self as *const TerrainClass),
                )
            }) == (self.ID))
        );
        assert!((self.IsActive != 0));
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
unsafe fn Clicked_As_Target(&mut self, house: HousesType, _a1: i32) {}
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
        warhead: WarheadType, source: *mut TechnoClass, forced: bool) -> ResultType {
        crate::rec_object_take_damage(damage, distance, warhead, source, forced)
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

impl CCINIClass {
    pub unsafe fn Entry_Count(this: *mut Self, section: *const c_char) -> i32 {
        crate::rec_ini_entry_count()
    }
    pub unsafe fn Get_Entry(this: *mut Self, section: *const c_char, index: i32) -> *const c_char {
        crate::rec_ini_get_entry(index)
    }
    pub unsafe fn Get_TerrainType(this: *mut Self, section: *const c_char, entry: *const c_char,
        def: TerrainType) -> TerrainType {
        crate::rec_ini_get_terrain_type(entry, def)
    }
    pub unsafe fn Clear(this: *mut Self, section: *const c_char) {
        crate::rec_ini_clear(section)
    }
    pub unsafe fn Put_TerrainType(this: *mut Self, section: *const c_char, entry: *const c_char,
        type_: TerrainType) {
        crate::rec_ini_put(section, entry, type_)
    }
}

impl TerrainTypeTable {
    pub unsafe fn Ptr(this: *mut Self, index: i32) -> *const TerrainTypeClass {
        crate::rec_type_ptr(index)
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
