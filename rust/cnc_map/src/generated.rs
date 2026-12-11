use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 19;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 20;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 21;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 22;
pub const RTTIType_RTTI_UNIT: RTTIType = 23;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 24;
pub type ZoneType = c_char;
pub const ZoneType_ZONE_CORE: ZoneType = 0;
pub const ZoneType_ZONE_NORTH: ZoneType = 1;
pub const ZoneType_ZONE_EAST: ZoneType = 2;
pub const ZoneType_ZONE_SOUTH: ZoneType = 3;
pub const ZoneType_ZONE_WEST: ZoneType = 4;
pub const ZoneType_ZONE_COUNT: ZoneType = 5;
pub const ZoneType_ZONE_FIRST: ZoneType = 0;
pub const ZoneType_ZONE_NONE: ZoneType = -1;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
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
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_GOLD1: OverlayType = 5;
pub const OverlayType_OVERLAY_GOLD2: OverlayType = 6;
pub const OverlayType_OVERLAY_GOLD3: OverlayType = 7;
pub const OverlayType_OVERLAY_GOLD4: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 11;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 12;
pub const OverlayType_OVERLAY_V12: OverlayType = 13;
pub const OverlayType_OVERLAY_V13: OverlayType = 14;
pub const OverlayType_OVERLAY_V14: OverlayType = 15;
pub const OverlayType_OVERLAY_V15: OverlayType = 16;
pub const OverlayType_OVERLAY_V16: OverlayType = 17;
pub const OverlayType_OVERLAY_V17: OverlayType = 18;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 19;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 20;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 22;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 23;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 24;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type SmudgeType = c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub type LandType = c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 100;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 101;
pub const TemplateType_TEMPLATE_BRIDGE_1C: TemplateType = 102;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 103;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 104;
pub const TemplateType_TEMPLATE_BRIDGE_2C: TemplateType = 105;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 106;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 107;
pub const TemplateType_TEMPLATE_BRIDGE_3C: TemplateType = 108;
pub const TemplateType_TEMPLATE_BRIDGE_3D: TemplateType = 109;
pub const TemplateType_TEMPLATE_BRIDGE_3E: TemplateType = 110;
pub const TemplateType_TEMPLATE_BRIDGE_3F: TemplateType = 111;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 120;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 121;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 122;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 123;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 124;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 125;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 200;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 65535;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub unsafe fn Cell_X_0(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_1(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_2(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn XY_Coord_3(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn Coord_X_4(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_5(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Cell_6(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_2(_x, _y)
    });
}
pub unsafe fn Cell_Coord_7(mut cell: i16) -> u32 {
    let mut xraw: u32 = ((((unsafe { Cell_X_0(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    let mut yraw: u32 = ((((unsafe { Cell_Y_1(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Add_8(mut c1: u32, mut c2: u32) -> u32 {
    let mut xraw: u32 = ((((((unsafe { Coord_X_4(c1) }) as i16) as i32)
        + (((unsafe { Coord_X_4(c2) }) as i16) as i32)) as u16) as u32);
    let mut yraw: u32 = ((((((unsafe { Coord_Y_5(c1) }) as i16) as i32)
        + (((unsafe { Coord_Y_5(c2) }) as i16) as i32)) as u16) as u32);
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Distance_9(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 =
        (((unsafe { Coord_Y_5(coord1) }) as i32) - ((unsafe { Coord_Y_5(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 =
        (((unsafe { Coord_X_4(coord1) }) as i32) - ((unsafe { Coord_X_4(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn List_Copy_10(mut source: *const i16, mut len: i32, mut dest: *mut i16) {
    if (dest).is_null() {
        return;
    }
    'loop_: while ((len) > (0)) {
        (*dest) = (*source);
        if (((*dest) as i32) == (32767)) {
            break;
        }
        dest.postfix_inc();
        source.postfix_inc();
        len.postfix_dec();
    }
}
pub unsafe fn Mem_Copy_11(
    mut dest: *mut c_void,
    mut source: *const c_void,
    mut size: usize,
) {
    {
        if size != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, size)
        }
        dest
    };
}
pub unsafe fn operator_inc_12(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_13(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return old;
}
pub unsafe fn operator_inc_14(n: *mut TemplateType) -> TemplateType {
    (*n) = ((((*n) as i32) + (1)) as TemplateType);
    return (*n);
}
pub unsafe fn operator_post_inc_15(n: *mut TemplateType, mut _a1: i32) -> TemplateType {
    let mut old: TemplateType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TemplateType);
    return old;
}
pub unsafe fn itoa_16(
    mut value: i32,
    mut str: *mut c_char,
    mut radix: i32,
) -> *mut c_char {
    let mut tmp: [c_char; 32] = [(0 as c_char); 32];
    let mut i: i32 = 0;
    let mut neg: i32 = (((value) < (0)) as i32);
    let mut v: u32 = if (neg != 0) {
        ((-((value) + (1))) as u32).wrapping_add((1_u32 as u32))
    } else {
        (value as u32)
    };
    if ((v) == (0_u32)) {
        tmp[(i.postfix_inc()) as usize] = ('0' as c_char);
    }
    'loop_: while ((v) > (0_u32)) {
        tmp[(i.postfix_inc()) as usize] = (((('0' as c_char) as u32)
            .wrapping_add(((v).wrapping_rem(10_u32))))
            as c_char);
        v = (v).wrapping_div(10_u32);
    }
    let mut j: i32 = 0;
    if (neg != 0) {
        (*str.offset((j.postfix_inc()) as isize)) = ('-' as c_char);
    }
    'loop_: while ((i) > (0)) {
        (*str.offset((j.postfix_inc()) as isize)) = tmp[((i.prefix_dec_deref())) as usize];
    }
    (*str.offset((j) as isize)) = (0 as c_char);
    return str;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            Pipe {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            Straw {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
                Pos: 0_i32,
            }
        }
    }
}
pub type anon_17 = u32;
pub const anon_17_COMPRESS: anon_17 = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LCWPipe {
    pub Target: *mut Pipe,
    pub Mode: i32,
}
pub type anon_18 = u32;
pub const anon_18_DECOMPRESS: anon_18 = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LCWStraw {
    pub Source: *mut Straw,
    pub Mode: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Id: i32,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub IsFootprint: bool,
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: i32,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: i32,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
    pub House: *mut HouseClass,
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: i32,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub Width: i32,
    pub Height: i32,
    pub IsCrate: bool,
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub IsCrate: bool,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeList {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseRegion {
    pub Threat: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsPlayerControl: bool,
    pub IsActive: bool,
    pub IsDefeated: bool,
    pub Center: u32,
    pub Id: i32,
    pub IsHuman: bool,
    pub ZoneResult: ZoneType,
    pub Regions: [HouseRegion; 1156],
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            HouseClass {
                IsPlayerControl: false,
                IsActive: false,
                IsDefeated: false,
                Center: 0_u32,
                Id: 0_i32,
                IsHuman: false,
                ZoneResult: (0 as c_char),
                Regions: [<HouseRegion>::default(); 1156],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodePlayerRec {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodeNameType {
    pub Player: NodePlayerRec,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerList {
    pub Items: [*mut NodeNameType; 16],
    pub ActiveCount: i32,
}
impl PlayerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
}
impl Default for PlayerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsType {
    pub Tiberium: i32,
    pub Goodies: i32,
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
    pub Options: GameOptionsType,
    pub Players: PlayerList,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub GapShroudRadius: i32,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub GrowthRate: i32,
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub BridgeCount: i32,
    pub IsBridgeChanged: bool,
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsCaptureTheFlag: bool,
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CrateClass {
    pub Cell: i16,
    pub ExpiredFlag: bool,
    pub CreateResult: bool,
    pub RemoveResult: bool,
    pub InitCount: i32,
    pub CreateCount: i32,
    pub RemoveCount: i32,
    pub LastCreateCell: i32,
}
impl Default for CrateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrateClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub ID: i16,
    pub Zones: [u8; 4],
    pub Jammed: u16,
    pub Trigger: *mut TriggerClass,
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub InfType: HousesType,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 6],
    pub IsMappedByPlayerMask: u32,
    pub IsVisibleByPlayerMask: u32,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub IsFlagged: bool,
    pub ClearToMove: i32,
    pub CanGrowFlag: i32,
    pub CanSpreadFlag: i32,
    pub TiberiumValue: i32,
    pub RecalcCount: i32,
    pub RedrawCount: i32,
    pub GrowCount: i32,
    pub SpreadCount: i32,
    pub OccupyDownCount: i32,
    pub OccupyUpCount: i32,
    pub OverlapDownCount: i32,
    pub OverlapUpCount: i32,
    pub TemplateName: [c_char; 64],
    pub TemplateNameSet: i32,
    pub TemplateImageData: *mut c_void,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            CellClass {
                ID: 0_i16,
                Zones: [0_u8; 4],
                Jammed: 0_u16,
                Trigger: std::ptr::null_mut(),
                TType: 0_u16,
                TIcon: 0_u8,
                Overlay: (0 as c_char),
                OverlayData: 0_u8,
                Smudge: (0 as c_char),
                SmudgeData: 0_u8,
                Owner: (0 as c_char),
                InfType: (0 as c_char),
                OccupierPtr: std::ptr::null_mut(),
                Overlapper: [std::ptr::null_mut(); 6],
                IsMappedByPlayerMask: 0_u32,
                IsVisibleByPlayerMask: 0_u32,
                Land: (0 as c_char),
                OverrideLand: (0 as c_char),
                CTFFlag: std::ptr::null_mut(),
                IsFlagged: false,
                ClearToMove: 0_i32,
                CanGrowFlag: 0_i32,
                CanSpreadFlag: 0_i32,
                TiberiumValue: 0_i32,
                RecalcCount: 0_i32,
                RedrawCount: 0_i32,
                GrowCount: 0_i32,
                SpreadCount: 0_i32,
                OccupyDownCount: 0_i32,
                OccupyUpCount: 0_i32,
                OverlapDownCount: 0_i32,
                OverlapUpCount: 0_i32,
                TemplateName: [(0 as c_char); 64],
                TemplateNameSet: 0_i32,
                TemplateImageData: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VectorClass_CellClass_ {
    pub Data: *mut CellClass,
    pub Count_: i32,
    pub Capacity_: i32,
}
impl VectorClass_CellClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).Capacity_).write(0);
    }
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Data).is_null() {
            free_unsafe(((*this).Data as *mut c_void));
        }
        (*this).Data = ((malloc_unsafe(
            (::std::mem::size_of::<CellClass>() as usize)
                .wrapping_mul(((if ((count) > (0)) { count } else { 1 }) as usize)),
        )) as *mut CellClass);
        (*this).Count_ = count;
        (*this).Capacity_ = count;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    {
                        CellClass::construct(&raw mut *((*this).Data.offset(i as isize)));
                    }
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        free_unsafe(((*this).Data as *mut c_void));
        (*this).Data = std::ptr::null_mut();
        (*this).Count_ = 0;
        (*this).Capacity_ = 0;
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &mut ZERO_CELL;
        }
        return &mut (*(*this).Data.offset((index) as isize));
    }
    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, Count_) for valid cell access.
        if index < 0 || index >= (*this).Count_ {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &ZERO_CELL;
        }
        return &(*(*this).Data.offset((index) as isize));
    }
    pub unsafe fn ID_8(this: *const Self, mut ptr: *const CellClass) -> i32 {
        if !(!((*this).Data).is_null()) {
            return -1_i32;
        }
        return ((((ptr as usize - (*this).Data as usize) / ::std::mem::size_of::<CellClass>())
            as i64) as i32);
    }
    pub unsafe fn ID_9(this: *const Self, ref_: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_8(this, (ref_)) });
    }
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerList {
    pub Items: [*mut TriggerClass; 64],
    pub ActiveCount: i32,
}
impl TriggerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut TriggerClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) {
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).ActiveCount)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        if (((*this).ActiveCount) > (0)) {
            (*this).ActiveCount.postfix_dec();
        }
    }
    pub unsafe fn Add(this: *mut Self, mut trigger: *mut TriggerClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = trigger;
        return (*this).ActiveCount.postfix_inc();
    }
}
impl Default for TriggerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftList {
    pub Items: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl AircraftList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut aircraft: *mut AircraftClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = aircraft;
        return (*this).ActiveCount.postfix_inc();
    }
}
impl Default for AircraftList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ActiveCount: i32,
}
impl LayerClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut object: *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = object;
        return (*this).ActiveCount.postfix_inc();
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GScreenClass {}
impl GScreenClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type MapClass_MapEnum = u32;
pub const MapClass_MapEnum_SCAN_AMOUNT: MapClass_MapEnum = 16384;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub Crates: [CrateClass; 256],
    pub TiberiumGrowth: [i16; 64],
    pub TiberiumGrowthCount: i32,
    pub TiberiumGrowthExcess: i32,
    pub TiberiumSpread: [i16; 64],
    pub TiberiumSpreadCount: i32,
    pub TiberiumSpreadExcess: i32,
    pub TiberiumScan: i16,
    pub SaveLoadPadding: [u8; 1024],
}
impl MapClass {
pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).TotalValue).write(0_i32);
        VectorClass_CellClass_::construct_1(&raw mut (*this).Array, x);
        (&raw mut (*this).XSize).write(0_i32);
        (&raw mut (*this).YSize).write(0_i32);
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Crates).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CrateClass = std::mem::zeroed();
            
            __v
        }));
        (&raw mut (*this).TiberiumGrowth).write([0_i16; 64]);
        (&raw mut (*this).TiberiumGrowthCount).write(0_i32);
        (&raw mut (*this).TiberiumGrowthExcess).write(0_i32);
        (&raw mut (*this).TiberiumSpread).write([0_i16; 64]);
        (&raw mut (*this).TiberiumSpreadCount).write(0_i32);
        (&raw mut (*this).TiberiumSpreadExcess).write(0_i32);
        (&raw mut (*this).TiberiumScan).write(0_i16);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
    }
pub unsafe fn Detach_13(this: *mut Self, mut _a0: *mut ObjectClass) {}
pub unsafe fn operator_index_41(this: *mut Self, mut coord: u32) -> *mut CellClass {
        return &mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(
                &raw mut (*this).Array,
                ((unsafe { Coord_Cell_6(coord) }) as i32),
            )
        }));
    }
pub unsafe fn operator_index_42(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, (cell as i32))
        }));
    }
pub unsafe fn operator_index_43(this: *const Self, mut coord: u32) -> *const CellClass {
        return &(*(unsafe {
            VectorClass_CellClass_::operator_index_7(
                &raw const (*this).Array,
                ((unsafe { Coord_Cell_6(coord) }) as i32),
            )
        }));
    }
pub unsafe fn operator_index_44(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*(unsafe {
            VectorClass_CellClass_::operator_index_7(&raw const (*this).Array, (cell as i32))
        }));
    }
pub unsafe fn ID_45(this: *mut Self, mut ptr: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_8(&raw const (*this).Array, ptr) });
    }
pub unsafe fn ID_46(this: *mut Self, mut ptr: *const CellClass) -> i32 {
        return (unsafe { VectorClass_CellClass_::ID_9(&raw const (*this).Array, ptr) });
    }
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { GScreenClass::One_Time(this as *mut GScreenClass) });
        (*this).XSize = 128;
        (*this).YSize = 128;
        (*this).Size = (((*this).XSize) * ((*this).YSize));
        (unsafe { MapClass::Alloc_Cells(this) });
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe { GScreenClass::Init_Clear(this as *mut GScreenClass) });
        (unsafe { MapClass::Init_Cells(this) });
        (*this).TiberiumScan = 0_i16;
        (*this).TiberiumGrowthCount = 0;
        (*this).TiberiumGrowthExcess = 0;
        (*this).TiberiumSpreadCount = 0;
        (*this).TiberiumSpreadExcess = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[CrateClass; 256]>() as usize)
                    .wrapping_div((::std::mem::size_of::<CrateClass>() as usize))))
            {
                'for_body: {
                    (unsafe { CrateClass::Init(&raw mut (*this).Crates[(index) as usize]) });
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Alloc_Cells(this: *mut Self) {
        {
            let __p: *mut VectorClass_CellClass_ =
                Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        (unsafe {
            let _count: i32 = (*this).Size;
            VectorClass_CellClass_::Resize(&raw mut (*this).Array, _count)
        });
    }
pub unsafe fn Free_Cells(this: *mut Self) {
        (unsafe { VectorClass_CellClass_::Clear(&raw mut (*this).Array) });
    }
pub unsafe fn Init_Cells(this: *mut Self) {
        (*this).TotalValue = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((128) * (128))) {
                'for_body: {
                    {
                        CellClass::construct(&raw mut (*MapClass::operator_index_42(this, index as i16)));
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Map_Dimensions(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).MapCellX = x;
        (*this).MapCellY = y;
        (*this).MapCellWidth = w;
        (*this).MapCellHeight = h;
    }
pub unsafe fn Sight_From(
        this: *mut Self,
        mut cell: i16,
        mut sightrange: i32,
        mut house: *mut HouseClass,
        mut incremental: bool,
    ) {
        let mut xx: i32 = 0_i32;
        let mut ptr: *const i32 = std::ptr::null();
        let mut count: i32 = 0_i32;
        if !(unsafe { MapClass::In_Radar((this).cast_const(), cell) }) {
            return;
        }
        if (!(sightrange != 0)) || ((sightrange) > (10)) {
            return;
        }
        xx = (unsafe { Cell_X_0(cell) });
        count =
            (*RadiusCount_32_get_mut())[(sightrange) as usize];
        ptr = (&(*RadiusOffset_33_get_mut())[(0) as usize]
            as *const i32);
        if incremental {
            if ((sightrange) > (2)) {
                ptr = (ptr).wrapping_add(
                    (*RadiusCount_32_get_mut())
                        [((sightrange) - (3)) as usize] as usize,
                );
                count -= (*RadiusCount_32_get_mut())
                    [((sightrange) - (3)) as usize];
            }
        }
        'loop_: while (count.postfix_dec() != 0) {
            let mut newcell: i16 = 0_i16;
            let mut xdiff: i32 = 0_i32;
            newcell = (((cell as i32) + (*ptr.postfix_inc())) as i16);
            if ((newcell as u32) >= (((128) * (128)) as u32)) {
                continue 'loop_;
            }
            xdiff = ((unsafe { Cell_X_0(newcell) }) - (xx));
            xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
            if ((xdiff) > (sightrange)) {
                continue 'loop_;
            }
            if ((unsafe {
                let _coord1: u32 = (unsafe { Cell_Coord_7(newcell) });
                let _coord2: u32 = (unsafe { Cell_Coord_7(cell) });
                Distance_9(_coord1, _coord2)
            }) > ((sightrange) * (256)))
            {
                continue 'loop_;
            }
            (unsafe {
                DisplayClass::Map_Cell(
                    (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                    newcell,
                    house,
                    true,
                    true,
                )
            });
        }
    }
pub unsafe fn Shroud_From(
        this: *mut Self,
        mut cell: i16,
        mut sightrange: i32,
        mut house: *mut HouseClass,
    ) {
        let mut xx: i32 = 0_i32;
        let mut ptr: *const i32 = std::ptr::null();
        let mut count: i32 = 0_i32;
        if !(unsafe { MapClass::In_Radar((this).cast_const(), cell) }) {
            return;
        }
        if (!(sightrange != 0))
            || ((sightrange)
                > ((*Rule_get_mut()).GapShroudRadius))
        {
            return;
        }
        xx = (unsafe { Cell_X_0(cell) });
        count =
            (*RadiusCount_32_get_mut())[(sightrange) as usize];
        ptr = (&(*RadiusOffset_33_get_mut())[(0) as usize]
            as *const i32);
        'loop_: while (count.postfix_dec() != 0) {
            let mut newcell: i16 = 0_i16;
            let mut xdiff: i32 = 0_i32;
            newcell = (((cell as i32) + (*ptr.postfix_inc())) as i16);
            if ((newcell as u32) >= (((128) * (128)) as u32)) {
                continue 'loop_;
            }
            xdiff = ((unsafe { Cell_X_0(newcell) }) - (xx));
            xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
            if ((xdiff) > (sightrange)) {
                continue 'loop_;
            }
            if ((unsafe {
                let _coord1: u32 = (unsafe { Cell_Coord_7(newcell) });
                let _coord2: u32 = (unsafe { Cell_Coord_7(cell) });
                Distance_9(_coord1, _coord2)
            }) > ((sightrange) * (256)))
            {
                continue 'loop_;
            }
            (unsafe {
                DisplayClass::Shroud_Cell(
                    (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                    newcell,
                    house,
                )
            });
        }
    }
pub unsafe fn Jam_From(
        this: *mut Self,
        mut cell: i16,
        mut jamrange: i32,
        mut house: *mut HouseClass,
    ) {
        let mut xx: i32 = 0_i32;
        let mut ptr: *const i32 = std::ptr::null();
        let mut count: i32 = 0_i32;
        if (!(jamrange != 0))
            || ((jamrange)
                > ((*Rule_get_mut()).GapShroudRadius))
        {
            return;
        }
        xx = (unsafe { Cell_X_0(cell) });
        count =
            (*RadiusCount_32_get_mut())[(jamrange) as usize];
        ptr = (&(*RadiusOffset_33_get_mut())[(0) as usize]
            as *const i32);
        'loop_: while (count.postfix_dec() != 0) {
            let mut newcell: i16 = 0_i16;
            let mut xdiff: i32 = 0_i32;
            newcell = (((cell as i32) + (*ptr.postfix_inc())) as i16);
            if ((newcell as u32) >= (((128) * (128)) as u32)) {
                continue 'loop_;
            }
            xdiff = ((unsafe { Cell_X_0(newcell) }) - (xx));
            xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
            if ((xdiff) > (jamrange)) {
                continue 'loop_;
            }
            if ((unsafe {
                let _coord1: u32 = (unsafe { Cell_Coord_7(newcell) });
                let _coord2: u32 = (unsafe { Cell_Coord_7(cell) });
                Distance_9(_coord1, _coord2)
            }) > ((jamrange) * (256)))
            {
                continue 'loop_;
            }
            (unsafe {
                DisplayClass::Jam_Cell(
                    (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                    newcell,
                    house,
                )
            });
        }
        if (((*Session_get_mut()).Type as i32)
            != (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if !((*house).IsPlayerControl) {
                (unsafe {
                    DisplayClass::Constrained_Look(
                        (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                        (unsafe { Cell_Coord_7(cell) }),
                        ((((*Rule_get_mut())
                            .GapShroudRadius)
                            * (256)) as u16),
                        (*PlayerPtr_get_mut()),
                    )
                });
            }
        } else {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        PlayerList::Count(
                            &raw const (*Session_get_mut())
                                .Players,
                        )
                    }))
                {
                    'for_body: {
                        let mut player_house: *mut HouseClass = (unsafe {
                            HouseClass::As_Pointer(
                                (*(unsafe {
                                    PlayerList::operator_index(
                                        &raw const (*Session_get_mut())
                                        .Players,
                                        i,
                                    )
                                }))
                                .Player
                                .ID,
                            )
                        });
                        if ((*player_house).IsHuman) && ((player_house) != (house)) {
                            (unsafe {
                                DisplayClass::Constrained_Look(
                                    (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                                    (unsafe { Cell_Coord_7(cell) }),
                                    ((((*Rule_get_mut())
                                        .GapShroudRadius)
                                        * (256)) as u16),
                                    player_house,
                                )
                            });
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
pub unsafe fn UnJam_From(
        this: *mut Self,
        mut cell: i16,
        mut jamrange: i32,
        mut house: *mut HouseClass,
    ) {
        let mut xx: i32 = 0_i32;
        let mut ptr: *const i32 = std::ptr::null();
        let mut count: i32 = 0_i32;
        if (!(jamrange != 0))
            || ((jamrange)
                > ((*Rule_get_mut()).GapShroudRadius))
        {
            return;
        }
        xx = (unsafe { Cell_X_0(cell) });
        count =
            (*RadiusCount_32_get_mut())[(jamrange) as usize];
        ptr = (&(*RadiusOffset_33_get_mut())[(0) as usize]
            as *const i32);
        'loop_: while (count.postfix_dec() != 0) {
            let mut newcell: i16 = 0_i16;
            let mut xdiff: i32 = 0_i32;
            newcell = (((cell as i32) + (*ptr.postfix_inc())) as i16);
            if ((newcell as u32) >= (((128) * (128)) as u32)) {
                continue 'loop_;
            }
            xdiff = ((unsafe { Cell_X_0(newcell) }) - (xx));
            xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
            if ((xdiff) > (jamrange)) {
                continue 'loop_;
            }
            if ((unsafe {
                let _coord1: u32 = (unsafe { Cell_Coord_7(newcell) });
                let _coord2: u32 = (unsafe { Cell_Coord_7(cell) });
                Distance_9(_coord1, _coord2)
            }) > ((jamrange) * (256)))
            {
                continue 'loop_;
            }
            (unsafe {
                DisplayClass::UnJam_Cell(
                    (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                    newcell,
                    house,
                )
            });
        }
    }
pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if ((cell as u32) > (((128) * (128)) as u32)) {
            return (false);
        }
        if ((((unsafe { Cell_X_0(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return (false);
        }
        if ((((unsafe { Cell_Y_1(cell) }) - ((*this).MapCellY)) as u32)
            >= ((*this).MapCellHeight as u32))
        {
            return (false);
        }
        return (true);
    }
pub unsafe fn Place_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        if ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).IsFootprint)
            && (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(object).cast_const())) })
                as i32)
                == (LayerType_LAYER_GROUND as i32))
        {
            let mut xlist: [i16; 32] = [0_i16; 32];
            (unsafe {
                let _len: i32 = (((::std::mem::size_of::<[i16; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as i32);
                let _dest: *mut i16 = xlist.as_mut_ptr();
                List_Copy_10(
                    (unsafe { ObjectClass::Occupy_List(&raw const (*(object).cast_const())) }),
                    _len,
                    _dest,
                )
            });
            let mut list: *const i16 = (xlist.as_mut_ptr()).cast_const();
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if ((newcell as u32) < (((128) * (128)) as u32)) {
                    (unsafe {
                        CellClass::Occupy_Down(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                            object,
                        )
                    });
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                    (unsafe {
                        CellClass::Redraw_Objects(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                }
            }
            (unsafe {
                let _len: i32 = (((::std::mem::size_of::<[i16; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as i32);
                let _dest: *mut i16 = xlist.as_mut_ptr();
                List_Copy_10(
                    (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) }),
                    _len,
                    _dest,
                )
            });
            list = (xlist.as_mut_ptr()).cast_const();
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if ((newcell as u32) < (((128) * (128)) as u32)) {
                    (unsafe {
                        CellClass::Overlap_Down(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                            object,
                        )
                    });
                    (unsafe {
                        CellClass::Redraw_Objects(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                }
            }
        }
    }
pub unsafe fn Pick_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        if ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).IsFootprint)
            && (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(object).cast_const())) })
                as i32)
                == (LayerType_LAYER_GROUND as i32))
        {
            let mut xlist: [i16; 32] = [0_i16; 32];
            (unsafe {
                let _len: i32 = (((::std::mem::size_of::<[i16; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as i32);
                let _dest: *mut i16 = xlist.as_mut_ptr();
                List_Copy_10(
                    (unsafe { ObjectClass::Occupy_List(&raw const (*(object).cast_const())) }),
                    _len,
                    _dest,
                )
            });
            let mut list: *const i16 = (xlist.as_mut_ptr()).cast_const();
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if ((newcell as u32) < (((128) * (128)) as u32)) {
                    (unsafe {
                        CellClass::Occupy_Up(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                            object,
                        )
                    });
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                    (unsafe {
                        CellClass::Redraw_Objects(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                }
            }
            (unsafe {
                let _len: i32 = (((::std::mem::size_of::<[i16; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as i32);
                let _dest: *mut i16 = xlist.as_mut_ptr();
                List_Copy_10(
                    (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) }),
                    _len,
                    _dest,
                )
            });
            list = (xlist.as_mut_ptr()).cast_const();
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if ((newcell as u32) < (((128) * (128)) as u32)) {
                    (unsafe {
                        CellClass::Overlap_Up(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                            object,
                        )
                    });
                    (unsafe {
                        CellClass::Redraw_Objects(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                }
            }
        }
    }
pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        if ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).IsFootprint)
            && (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(object).cast_const())) })
                as i32)
                == (LayerType_LAYER_GROUND as i32))
        {
            let mut xlist: [i16; 32] = [0_i16; 32];
            (unsafe {
                let _len: i32 = (((::std::mem::size_of::<[i16; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as i32);
                let _dest: *mut i16 = xlist.as_mut_ptr();
                List_Copy_10(
                    (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) }),
                    _len,
                    _dest,
                )
            });
            let mut list: *const i16 = (xlist.as_mut_ptr()).cast_const();
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if ((newcell as u32) < (((128) * (128)) as u32)) {
                    (unsafe {
                        CellClass::Overlap_Down(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                            object,
                        )
                    });
                    (unsafe {
                        CellClass::Redraw_Objects(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                }
            }
        }
    }
pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        if ((*(unsafe { ObjectClass::Class_Of(&raw const (*(object).cast_const())) })).IsFootprint)
            && (((unsafe { ObjectClass::In_Which_Layer(&raw const (*(object).cast_const())) })
                as i32)
                == (LayerType_LAYER_GROUND as i32))
        {
            let mut xlist: [i16; 32] = [0_i16; 32];
            (unsafe {
                let _len: i32 = (((::std::mem::size_of::<[i16; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as i32);
                let _dest: *mut i16 = xlist.as_mut_ptr();
                List_Copy_10(
                    (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) }),
                    _len,
                    _dest,
                )
            });
            let mut list: *const i16 = (xlist.as_mut_ptr()).cast_const();
            'loop_: while (((*list) as i32) != (32767)) {
                let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
                if ((newcell as u32) < (((128) * (128)) as u32)) {
                    (unsafe {
                        CellClass::Overlap_Up(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                            object,
                        )
                    });
                    (unsafe {
                        CellClass::Redraw_Objects(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), newcell)
                            })),
                        )
                    });
                }
            }
        }
    }
pub unsafe fn Overpass(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < ((*this).MapCellHeight)) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__2: while ((x) < ((*this).MapCellWidth)) {
                            'for_body_2: {
                                let mut cell: i16 = ((((((*this).MapCellY) + (y)) * (128))
                                    + (((*this).MapCellX) + (x)))
                                    as i16);
                                value += (unsafe {
                                    CellClass::Tiberium_Adjust(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_42(&raw mut (*this), cell)
                                        })),
                                        true,
                                    )
                                });
                                (unsafe {
                                    CellClass::Recalc_Attributes(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index_42(&raw mut (*this), cell)
                                        })),
                                    )
                                });
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        return (value);
    }
pub unsafe fn Write_Binary(this: *mut Self, pipe: *mut Pipe) -> i32 {
        let mut total: i32 = 0;
        let mut comp: LCWPipe = std::mem::zeroed();
    LCWPipe::construct(&raw mut comp, (anon_17_COMPRESS as i32));
        (unsafe { LCWPipe::Put_To(&raw mut comp, (pipe)) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, 0)
        })) as *mut CellClass);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((128) * (128))) {
                'for_body: {
                    total += (unsafe {
                        let _source: *const c_void =
                            ((&mut (*cellptr).TType as *mut TemplateType) as *const c_void);
                        let _size: i32 = (::std::mem::size_of::<TemplateType>() as i32);
                        LCWPipe::Put(&raw mut comp, _source, _size)
                    });
                    cellptr.postfix_inc();
                }
                i.postfix_inc();
            }
        }
        cellptr = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, 0)
        })) as *mut CellClass);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((128) * (128))) {
                'for_body: {
                    total += (unsafe {
                        let _source: *const c_void =
                            ((&mut (*cellptr).TIcon as *mut u8) as *const c_void);
                        let _size: i32 = (::std::mem::size_of::<u8>() as i32);
                        LCWPipe::Put(&raw mut comp, _source, _size)
                    });
                    cellptr.postfix_inc();
                }
                i.postfix_inc();
            }
        }
        return (total);
    }
pub unsafe fn Read_Binary(this: *mut Self, straw: *mut Straw) -> bool {
        let mut decomp: LCWStraw = std::mem::zeroed();
    LCWStraw::construct(&raw mut decomp, (anon_18_DECOMPRESS as i32));
        (unsafe { LCWStraw::Get_From(&raw mut decomp, (straw)) });
        let mut cell: i16 = 0_i16;
        let mut cellptr: *mut CellClass = std::ptr::null_mut();
        'switch: {
            match { (*NewINIFormat_get_mut()) } {
                __v if __v == 0 || __v == 1 || __v == 2 => {
                    cellptr = (&mut (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, 0)
                    })) as *mut CellClass);
                    cell = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            (unsafe {
                                let _dest: *mut c_void = ((&mut (*cellptr).TType
                                    as *mut TemplateType)
                                    as *mut c_void);
                                let _size: i32 = (::std::mem::size_of::<TemplateType>() as i32);
                                LCWStraw::Get(&raw mut decomp, _dest, _size)
                            });
                            (unsafe {
                                let _dest: *mut c_void =
                                    ((&mut (*cellptr).TIcon as *mut u8) as *mut c_void);
                                let _size: i32 = (::std::mem::size_of::<u8>() as i32);
                                LCWStraw::Get(&raw mut decomp, _dest, _size)
                            });
                            (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                            cellptr.postfix_inc();
                        }
                        cell.postfix_inc();
                    }
                    break 'switch;
                }
                _ => {
                    cellptr = (&mut (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, 0)
                    })) as *mut CellClass);
                    cell = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            (unsafe {
                                let _dest: *mut c_void = ((&mut (*cellptr).TType
                                    as *mut TemplateType)
                                    as *mut c_void);
                                let _size: i32 = (::std::mem::size_of::<TemplateType>() as i32);
                                LCWStraw::Get(&raw mut decomp, _dest, _size)
                            });
                            cellptr.postfix_inc();
                        }
                        cell.postfix_inc();
                    }
                    cellptr = (&mut (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, 0)
                    })) as *mut CellClass);
                    cell = 0_i16;
                    'loop_: while ((cell as i32) < ((128) * (128))) {
                        'for_body: {
                            (unsafe {
                                let _dest: *mut c_void =
                                    ((&mut (*cellptr).TIcon as *mut u8) as *mut c_void);
                                let _size: i32 = (::std::mem::size_of::<u8>() as i32);
                                LCWStraw::Get(&raw mut decomp, _dest, _size)
                            });
                            (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                            cellptr.postfix_inc();
                        }
                        cell.postfix_inc();
                    }
                    break 'switch;
                }
            }
        };
        return (true);
    }
pub unsafe fn Logic(this: *mut Self) {
        if *Debug_Force_Crash_get_mut() {
            unreachable!()
        }
        if (((*Session_get_mut()).Type as i32)
            != (GameType_GAME_NORMAL as i32))
            && ((*Session_get_mut())
                .Options
                .Goodies
                != 0)
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index as usize)
                    < ((::std::mem::size_of::<[CrateClass; 256]>() as usize)
                        .wrapping_div((::std::mem::size_of::<CrateClass>() as usize))))
                {
                    'for_body: {
                        if (unsafe {
                            CrateClass::Is_Expired(&raw const (*this).Crates[(index) as usize])
                        }) {
                            (unsafe {
                                CrateClass::Remove_It(&raw mut (*this).Crates[(index) as usize])
                            });
                            (unsafe { MapClass::Place_Random_Crate(this) });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if (!((*Rule_get_mut()).IsTGrowth))
            && (!((*Rule_get_mut()).IsTSpread))
        {
            return;
        }
        let mut subcount: i32 = (((128) * (128))
            / (((*Rule_get_mut()).GrowthRate)
                * ((15) * (60))));
        if (((*Session_get_mut()).Type as i32)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            if (((*Session_get_mut())
                .Options
                .Tiberium)
                > (1))
            {
                subcount *= (*Session_get_mut())
                    .Options
                    .Tiberium;
            }
        }
        subcount = (if ((subcount) > (1)) { (subcount) } else { (1) });
        let mut index: i32 = 0_i32;
        index = ((*this).TiberiumScan as i32);
        'loop_: while ((index) < ((128) * (128))) {
            'for_body: {
                let mut cell: i16 = (index as i16);
                if (unsafe { MapClass::In_Radar((this).cast_const(), cell) }) {
                    let mut ptr: *mut CellClass =
                        (&mut (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) }))
                            as *mut CellClass);
                    if (unsafe { CellClass::Can_Tiberium_Grow(&raw const (*(ptr).cast_const())) }) {
                        if ((unsafe { Random_Pick(0, (*this).TiberiumGrowthExcess) })
                            <= ((*this).TiberiumGrowthCount))
                        {
                            if (((*this).TiberiumGrowthCount as usize)
                                < ((::std::mem::size_of::<[i16; 64]>() as usize)
                                    .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                            {
                                (*this).TiberiumGrowth
                                    [((*this).TiberiumGrowthCount.postfix_inc()) as usize] = cell;
                            } else {
                                (*this).TiberiumGrowth[(unsafe {
                                    Random_Pick(0, (((*this).TiberiumGrowthCount) - (1)))
                                })
                                    as usize] = cell;
                            }
                        }
                        (*this).TiberiumGrowthExcess.postfix_inc();
                    }
                    if (unsafe { CellClass::Can_Tiberium_Spread(&raw const (*(ptr).cast_const())) })
                    {
                        if ((unsafe { Random_Pick(0, (*this).TiberiumSpreadExcess) })
                            <= ((*this).TiberiumSpreadCount))
                        {
                            if (((*this).TiberiumSpreadCount as usize)
                                < ((::std::mem::size_of::<[i16; 64]>() as usize)
                                    .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                            {
                                (*this).TiberiumSpread
                                    [((*this).TiberiumSpreadCount.postfix_inc()) as usize] = cell;
                            } else {
                                (*this).TiberiumSpread[(unsafe {
                                    Random_Pick(0, (((*this).TiberiumSpreadCount) - (1)))
                                })
                                    as usize] = cell;
                            }
                        }
                        (*this).TiberiumSpreadExcess.postfix_inc();
                    }
                }
                subcount.postfix_dec();
                if ((subcount) == (0)) {
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        (*this).TiberiumScan = (index as i16);
        if (((*this).TiberiumScan as i32) >= ((128) * (128))) {
            (*this).TiberiumScan = 0_i16;
            if ((*this).TiberiumGrowthCount != 0) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < ((*this).TiberiumGrowthCount)) {
                        'for_body: {
                            let mut cell: i16 = (*this).TiberiumGrowth[(i) as usize];
                            let mut newcell: *mut CellClass = (&mut (*(unsafe {
                                MapClass::operator_index_42(&raw mut (*this), cell)
                            }))
                                as *mut CellClass);
                            (unsafe { CellClass::Grow_Tiberium(&raw mut (*newcell)) });
                        }
                        i.postfix_inc();
                    }
                }
            }
            (*this).TiberiumGrowthCount = 0;
            (*this).TiberiumGrowthExcess = 0;
            if ((*this).TiberiumSpreadCount != 0) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < ((*this).TiberiumSpreadCount)) {
                        'for_body: {
                            (unsafe {
                                CellClass::Spread_Tiberium(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index_42(
                                            (&raw mut (*Map_get_mut()) as *mut MapClass),
                                            (*this).TiberiumSpread[(i) as usize],
                                        )
                                    })),
                                    false,
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
            }
            (*this).TiberiumSpreadCount = 0;
            (*this).TiberiumSpreadExcess = 0;
        }
    }
pub unsafe fn Cell_Region(this: *mut Self, mut cell: i16) -> i32 {
        return ((((unsafe { Cell_X_0(cell) }) / (4)) + (1))
            + ((((unsafe { Cell_Y_1(cell) }) / (4)) + (1))
                * ((((128) + ((4) - (1))) / (4)) + (2))));
    }
pub unsafe fn Cell_Threat(this: *mut Self, mut cell: i16, mut house: HousesType) -> i32 {
        let mut threat: i32 = (unsafe {
            HouseRegion::Threat_Value(
                &raw const (*(unsafe { HouseClass::As_Pointer(house) })).Regions[(unsafe {
                    let _cell: i16 = (unsafe {
                        CellClass::Cell_Number(
                            &raw const (*(unsafe {
                                MapClass::operator_index_42(
                                    (&raw mut (*Map_get_mut()) as *mut MapClass),
                                    cell,
                                )
                            })),
                        )
                    });
                    MapClass::Cell_Region(
                        (&raw mut (*Map_get_mut()) as *mut MapClass),
                        _cell,
                    )
                })
                    as usize],
            )
        });
        if (!(threat != 0))
            && (unsafe {
                CellClass::Is_Visible_type(
                    &raw const (*(unsafe {
                        MapClass::operator_index_42(
                            (&raw mut (*Map_get_mut()) as *mut MapClass),
                            cell,
                        )
                    })),
                    house,
                )
            })
        {
            threat = 1;
        }
        return (threat);
    }
pub unsafe fn Place_Random_Crate(this: *mut Self) -> bool {
        let mut crateindex: i32 = 0;
        crateindex = 0;
        'loop_: while ((crateindex as usize)
            < ((::std::mem::size_of::<[CrateClass; 256]>() as usize)
                .wrapping_div((::std::mem::size_of::<CrateClass>() as usize))))
        {
            'for_body: {
                if !(unsafe {
                    CrateClass::Is_Valid(&raw const (*this).Crates[(crateindex) as usize])
                }) {
                    break 'loop_;
                }
            }
            crateindex.postfix_inc();
        }
        if ((crateindex as usize)
            == ((::std::mem::size_of::<[CrateClass; 256]>() as usize)
                .wrapping_div((::std::mem::size_of::<CrateClass>() as usize))))
        {
            return (false);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (1000)) {
                'for_body: {
                    let mut cell: i16 = (unsafe {
                        MapClass::Pick_Random_Location(
                            (&raw const (*Map_get_mut()) as *const MapClass),
                        )
                    });
                    if (unsafe {
                        CrateClass::Create_Crate(
                            &raw mut (*this).Crates[(crateindex) as usize],
                            cell,
                        )
                    }) {
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn Remove_Crate(this: *mut Self, mut cell: i16) -> bool {
        if (((*Session_get_mut()).Type as i32)
            != (GameType_GAME_NORMAL as i32))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index as usize)
                    < ((::std::mem::size_of::<[CrateClass; 256]>() as usize)
                        .wrapping_div((::std::mem::size_of::<CrateClass>() as usize))))
                {
                    'for_body: {
                        if (unsafe {
                            CrateClass::Is_Here(&raw const (*this).Crates[(index) as usize], cell)
                        }) {
                            return (unsafe {
                                CrateClass::Remove_It(&raw mut (*this).Crates[(index) as usize])
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        let mut cellptr: *mut CellClass =
            (&mut (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) }))
                as *mut CellClass);
        if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
            && ((*(unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) })).IsCrate)
        {
            (*cellptr).Overlay = OverlayType_OVERLAY_NONE;
            (*cellptr).OverlayData = 0_u8;
            return (true);
        }
        return (false);
    }
pub unsafe fn Validate(this: *mut Self) -> i32 {
        let mut cell: i16 = 0_i16;
        let mut ttype: TemplateType = 0_u16;
        let mut ticon: u8 = 0_u8;
        let mut tclass: *const TemplateTypeClass = std::ptr::null();
        let mut map: [u8; 104] = [0_u8; 104];
        let mut overlay: OverlayType = (0 as c_char);
        let mut smudge: SmudgeType = (0 as c_char);
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut land: LandType = (0 as c_char);
        let mut i: i32 = 0_i32;
        (*BlubCell_36_get_mut()) = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, 797)
        }))
            as *mut CellClass);
        if !((*(*BlubCell_36_get_mut())).Overlapper
            [(1) as usize])
            .is_null()
        {
            obj = (*(*BlubCell_36_get_mut())).Overlapper
                [(1) as usize];
            if !(obj).is_null() {
                if (*obj).IsInLimbo {
                    obj = obj;
                }
            }
        }
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((128) * (128))) {
            'for_body: {
                ttype = (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) })).TType;
                ticon = (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) })).TIcon;
                if ((ttype as i32) >= (TemplateType_TEMPLATE_COUNT as i32))
                    && ((ttype as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    return ((false) as i32);
                }
                if ((ttype as i32) != (TemplateType_TEMPLATE_NONE as i32)) {
                    tclass = (unsafe { TemplateTypeClass::As_Reference(ttype) });
                    ticon =
                        (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) })).TIcon;
                    (unsafe {
                        let _dest: *mut c_void = ((unsafe {
                            Get_Icon_Set_Map(
                                (unsafe {
                                    TemplateTypeClass::Get_Image_Data(&raw const (*tclass))
                                }),
                            )
                        })
                            as *mut c_void);
                        let _size: usize = ((((*tclass).Width) * ((*tclass).Height)) as usize);
                        Mem_Copy_11(_dest, (map.as_mut_ptr() as *const c_void), _size)
                    });
                    if (((ticon as i32) < (0))
                        || ((ticon as i32) >= (((*tclass).Width) * ((*tclass).Height))))
                        || ((map[(ticon) as usize] as i32) == (255))
                    {
                        return ((false) as i32);
                    }
                }
                overlay =
                    (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) })).Overlay;
                if ((overlay as i32) < (OverlayType_OVERLAY_NONE as i32))
                    || ((overlay as i32) >= (OverlayType_OVERLAY_COUNT as i32))
                {
                    return ((false) as i32);
                }
                smudge = (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) })).Smudge;
                if ((smudge as i32) < (SmudgeType_SMUDGE_NONE as i32))
                    || ((smudge as i32) >= (SmudgeType_SMUDGE_COUNT as i32))
                {
                    return ((false) as i32);
                }
                land = (unsafe {
                    CellClass::Land_Type(
                        &raw const (*(unsafe {
                            MapClass::operator_index_42(&raw mut (*this), cell)
                        })),
                    )
                });
                if ((land as i32) < (LandType_LAND_CLEAR as i32))
                    || ((land as i32) >= (LandType_LAND_COUNT as i32))
                {
                    return ((false) as i32);
                }
                obj = (unsafe {
                    CellClass::Cell_Occupier(
                        &raw const (*(unsafe {
                            MapClass::operator_index_42(&raw mut (*this), cell)
                        })),
                    )
                });
                if !(obj).is_null() {
                    if (((((obj as u32) & (4278190080_u32)) != 0)
                        || ((((*obj).Next as u32) & (4278190080_u32)) != 0))
                        || ((*obj).IsInLimbo))
                        || (((unsafe { Coord_Cell_6((*obj).Coord) }) as u32)
                            >= (((128) * (128)) as u32))
                    {
                        return ((false) as i32);
                    }
                }
                i = 0;
                'loop__3: while ((i as usize)
                    < ((::std::mem::size_of::<[*mut ObjectClass; 6]>() as usize)
                        .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
                {
                    'for_body_3: {
                        obj = (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) }))
                            .Overlapper[(i) as usize];
                        if !(obj).is_null() {
                            if (((((obj as u32) & (4278190080_u32)) != 0)
                                || ((((*obj).Next as u32) & (4278190080_u32)) != 0))
                                || ((*obj).IsInLimbo))
                                || (((unsafe { Coord_Cell_6((*obj).Coord) }) as u32)
                                    >= (((128) * (128)) as u32))
                            {
                                return ((false) as i32);
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            cell.postfix_inc();
        }
        return ((true) as i32);
    }
pub unsafe fn Close_Object(this: *const Self, mut coord: u32) -> *mut ObjectClass {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut distance: i32 = 0;
        let mut cell: i16 = (unsafe { Coord_Cell_6(coord) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[i32; 9]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i32>() as usize))))
            {
                'for_body: {
                    let mut newcell: i16 = (((cell as i32)
                        + ((*_offsets_39_get_mut())
                            [(index) as usize]))
                        as i16);
                    if (unsafe { MapClass::In_Radar(this, newcell) }) {
                        let mut o: *mut ObjectClass = (unsafe {
                            CellClass::Cell_Occupier(
                                &raw const (*(unsafe {
                                    VectorClass_CellClass_::operator_index_7(
                                        &raw const (*this).Array,
                                        (newcell as i32),
                                    )
                                })),
                            )
                        });
                        'loop__4: while !((o).is_null()) {
                            if (!(unsafe {
                                ObjectClass::Is_Techno(&raw const (*(o).cast_const()))
                            })) || (!(unsafe {
                                TechnoClass::Is_Cloaked(
                                    &raw const (*(o as *mut TechnoClass).cast_const()),
                                    (*PlayerPtr_get_mut()),
                                )
                            })) {
                                let mut d: i32 = -1_i32;
                                if (((unsafe {
                                    ObjectClass::What_Am_I(&raw const (*(o).cast_const()))
                                }) as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                {
                                    d = (unsafe {
                                        Distance_9(coord, (unsafe { Cell_Coord_7(newcell) }))
                                    });
                                    if ((d) > (192)) {
                                        d = -1_i32;
                                    }
                                } else {
                                    d = (unsafe {
                                        Distance_9(
                                            coord,
                                            (unsafe {
                                                ObjectClass::Center_Coord(
                                                    &raw const (*(o).cast_const()),
                                                )
                                            }),
                                        )
                                    });
                                }
                                if ((d) >= (0)) && ((!(!(object).is_null())) || ((d) < (distance)))
                                {
                                    distance = d;
                                    object = o;
                                }
                            }
                            o = (*o).Next;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AircraftList::Count(
                        &raw const (*Aircraft_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut aircraft: *mut AircraftClass = (unsafe {
                        AircraftList::Ptr(
                            &raw const (*Aircraft_get_mut()),
                            index,
                        )
                    });
                    if (((unsafe { ObjectClass::In_Which_Layer((&raw const (*aircraft) as *const ObjectClass)) }) as i32)
                        != (LayerType_LAYER_GROUND as i32))
                    {
                        if !(unsafe {
                            TechnoClass::Is_Cloaked(
                                (&raw const (*aircraft) as *const TechnoClass),
                                (*PlayerPtr_get_mut()),
                            )
                        }) {
                            let mut d: i32 = (unsafe {
                                Distance_9(
                                    coord,
                                    (unsafe {
                                        let _c1: u32 = (unsafe {
                                            ObjectClass::Center_Coord((&raw const (*aircraft) as *const ObjectClass))
                                        });
                                        let _c2: u32 = (unsafe {
                                            XY_Coord_3(0_u16, (-(*aircraft).Height as u16))
                                        });
                                        Coord_Add_8(_c1, _c2)
                                    }),
                                )
                            });
                            if ((d) >= (0)) && ((!(!(object).is_null())) || ((d) < (distance))) {
                                distance = d;
                                object = aircraft as *mut ObjectClass;
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if (!(object).is_null()) && ((distance) > (192)) {
            object = std::ptr::null_mut();
        }
        return (object);
    }
pub unsafe fn Zone_Reset(this: *mut Self, mut method: i32) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((128) * (128))) {
                'for_body: {
                    if (((method) & ((1) << (MZoneType_MZONE_NORMAL as i32))) != 0) {
                        (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, index)
                        }))
                        .Zones[(MZoneType_MZONE_NORMAL) as usize] = 0_u8;
                    }
                    if (((method) & ((1) << (MZoneType_MZONE_CRUSHER as i32))) != 0) {
                        (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, index)
                        }))
                        .Zones[(MZoneType_MZONE_CRUSHER) as usize] = 0_u8;
                    }
                    if (((method) & ((1) << (MZoneType_MZONE_DESTROYER as i32))) != 0) {
                        (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, index)
                        }))
                        .Zones[(MZoneType_MZONE_DESTROYER) as usize] = 0_u8;
                    }
                    if (((method) & ((1) << (MZoneType_MZONE_WATER as i32))) != 0) {
                        (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(&raw mut (*this).Array, index)
                        }))
                        .Zones[(MZoneType_MZONE_WATER) as usize] = 0_u8;
                    }
                }
                index.postfix_inc();
            }
        }
        if (((method) & ((1) << (MZoneType_MZONE_NORMAL as i32))) != 0) {
            let mut zone: i32 = 1;
            {
                let mut cell: i16 = 0_i16;
                'loop_: while ((cell as i32) < ((128) * (128))) {
                    'for_body: {
                        if ((unsafe {
                            MapClass::Zone_Span(this, cell, zone, MZoneType_MZONE_NORMAL)
                        }) != 0)
                        {
                            zone.postfix_inc();
                        }
                    }
                    cell.postfix_inc();
                }
            }
        }
        if (((method) & ((1) << (MZoneType_MZONE_CRUSHER as i32))) != 0) {
            let mut zone: i32 = 1;
            {
                let mut cell: i16 = 0_i16;
                'loop_: while ((cell as i32) < ((128) * (128))) {
                    'for_body: {
                        if ((unsafe {
                            MapClass::Zone_Span(this, cell, zone, MZoneType_MZONE_CRUSHER)
                        }) != 0)
                        {
                            zone.postfix_inc();
                        }
                    }
                    cell.postfix_inc();
                }
            }
        }
        if (((method) & ((1) << (MZoneType_MZONE_DESTROYER as i32))) != 0) {
            let mut zone: i32 = 1;
            {
                let mut cell: i16 = 0_i16;
                'loop_: while ((cell as i32) < ((128) * (128))) {
                    'for_body: {
                        if ((unsafe {
                            MapClass::Zone_Span(this, cell, zone, MZoneType_MZONE_DESTROYER)
                        }) != 0)
                        {
                            zone.postfix_inc();
                        }
                    }
                    cell.postfix_inc();
                }
            }
        }
        if (((method) & ((1) << (MZoneType_MZONE_WATER as i32))) != 0) {
            let mut zone: i32 = 1;
            {
                let mut cell: i16 = 0_i16;
                'loop_: while ((cell as i32) < ((128) * (128))) {
                    'for_body: {
                        if ((unsafe {
                            MapClass::Zone_Span(this, cell, zone, MZoneType_MZONE_WATER)
                        }) != 0)
                        {
                            zone.postfix_inc();
                        }
                    }
                    cell.postfix_inc();
                }
            }
        }
        return (false);
    }
pub unsafe fn Zone_Span(
        this: *mut Self,
        mut cell: i16,
        mut zone: i32,
        mut check: MZoneType,
    ) -> i32 {
        let mut filled: i32 = 0;
        let mut xbegin: i32 = (unsafe { Cell_X_0(cell) });
        let mut xend: i32 = xbegin;
        let mut y: i32 = (unsafe { Cell_Y_1(cell) });
        if ((((y) < ((*this).MapCellY)) || ((y) >= (((*this).MapCellY) + ((*this).MapCellHeight))))
            || ((xbegin) < ((*this).MapCellX)))
            || ((xbegin) >= (((*this).MapCellX) + ((*this).MapCellWidth)))
        {
            return (0);
        }
        'loop_: while ((xbegin) >= ((*this).MapCellX)) {
            'for_body: {
                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_42(&raw mut (*this), (unsafe { XY_Cell_2(xbegin, y) }))
                })) as *mut CellClass);
                if (((*cellptr).Zones[(check) as usize] as i32) != (0))
                    || (!(unsafe {
                        let _loco: SpeedType = if ((check as i32) == (MZoneType_MZONE_WATER as i32))
                        {
                            SpeedType_SPEED_FLOAT
                        } else {
                            SpeedType_SPEED_TRACK
                        };
                        let _check: MZoneType = check;
                        CellClass::Is_Clear_To_Move(
                            &raw const (*(cellptr).cast_const()),
                            _loco,
                            true,
                            true,
                            -1_i32,
                            _check,
                        )
                    }))
                {
                    if ((xbegin) == (unsafe { Cell_X_0(cell) })) {
                        return (0);
                    }
                    xbegin.postfix_inc();
                    break 'loop_;
                }
            }
            xbegin.postfix_dec();
        }
        xbegin = (if ((xbegin) > ((*this).MapCellX)) {
            (xbegin)
        } else {
            ((*this).MapCellX)
        });
        'loop_: while ((xend) < (((*this).MapCellX) + ((*this).MapCellWidth))) {
            'for_body: {
                let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                    MapClass::operator_index_42(&raw mut (*this), (unsafe { XY_Cell_2(xend, y) }))
                })) as *mut CellClass);
                if (((*cellptr).Zones[(check) as usize] as i32) != (0))
                    || (!(unsafe {
                        let _loco: SpeedType = if ((check as i32) == (MZoneType_MZONE_WATER as i32))
                        {
                            SpeedType_SPEED_FLOAT
                        } else {
                            SpeedType_SPEED_TRACK
                        };
                        let _check: MZoneType = check;
                        CellClass::Is_Clear_To_Move(
                            &raw const (*(cellptr).cast_const()),
                            _loco,
                            true,
                            true,
                            -1_i32,
                            _check,
                        )
                    }))
                {
                    xend.postfix_dec();
                    break 'loop_;
                }
            }
            xend.postfix_inc();
        }
        xend = (if ((xend) < ((((*this).MapCellX) + ((*this).MapCellWidth)) - (1))) {
            (xend)
        } else {
            ((((*this).MapCellX) + ((*this).MapCellWidth)) - (1))
        });
        {
            let mut x: i32 = xbegin;
            'loop_: while ((x) <= (xend)) {
                'for_body: {
                    (*(unsafe {
                        MapClass::operator_index_42(&raw mut (*this), (unsafe { XY_Cell_2(x, y) }))
                    }))
                    .Zones[(check) as usize] = (zone as u8);
                    filled.postfix_inc();
                }
                x.postfix_inc();
            }
        }
        {
            let mut x: i32 = ((xbegin) - (1));
            'loop_: while ((x) <= (xend)) {
                'for_body: {
                    filled += (unsafe {
                        MapClass::Zone_Span(
                            this,
                            (unsafe { XY_Cell_2(x, ((y) - (1))) }),
                            zone,
                            check,
                        )
                    });
                    filled += (unsafe {
                        MapClass::Zone_Span(
                            this,
                            (unsafe { XY_Cell_2(x, ((y) + (1))) }),
                            zone,
                            check,
                        )
                    });
                }
                x.postfix_inc();
            }
        }
        return (filled);
    }
pub unsafe fn Nearby_Location(
        this: *const Self,
        mut cell: i16,
        mut speed: SpeedType,
        mut zone: i32,
        mut check: MZoneType,
        mut checkflagged: bool,
        mut locationmod: i32,
    ) -> i16 {
        let mut topten: [i16; 10] = [0_i16; 10];
        let mut count: i32 = 0;
        let mut xx: i32 = (unsafe { Cell_X_0(cell) });
        let mut yy: i32 = (unsafe { Cell_Y_1(cell) });
        let mut left: i32 = (*this).MapCellX;
        let mut right: i32 = ((((*this).MapCellX) + ((*this).MapCellWidth)) - (1));
        let mut top: i32 = (*this).MapCellY;
        let mut bottom: i32 = ((((*this).MapCellY) + ((*this).MapCellHeight)) - (1));
        {
            let mut radius: i32 = 0;
            'loop_: while ((radius) < (128)) {
                'for_body: {
                    let mut newcell: i16 = 0_i16;
                    let mut cellptr: *const CellClass = std::ptr::null();
                    {
                        let mut x: i32 = ((xx) - (radius));
                        'loop__5: while ((x) <= ((xx) + (radius))) {
                            'for_body_4: {
                                if ((x) >= (left)) && ((x) <= (right)) {
                                    let mut y: i32 = ((yy) - (radius));
                                    if ((y) >= (top)) {
                                        newcell = (unsafe { XY_Cell_2(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_42(
                                                (&raw mut (*Map_get_mut()) as *mut MapClass),
                                                newcell,
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged)) || (!((*cellptr).IsFlagged)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__5;
                                    }
                                    y = ((yy) + (radius));
                                    if ((y) <= (bottom)) {
                                        newcell = (unsafe { XY_Cell_2(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_42(
                                                (&raw mut (*Map_get_mut()) as *mut MapClass),
                                                newcell,
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged)) || (!((*cellptr).IsFlagged)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__5;
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                    if ((count as usize)
                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                    {
                        break 'loop_;
                    }
                    {
                        let mut y: i32 = ((yy) - (radius));
                        'loop__6: while ((y) <= ((yy) + (radius))) {
                            'for_body_5: {
                                if ((y) >= (top)) && ((y) <= (bottom)) {
                                    let mut x: i32 = ((xx) - (radius));
                                    if ((x) >= (left)) {
                                        newcell = (unsafe { XY_Cell_2(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_42(
                                                (&raw mut (*Map_get_mut()) as *mut MapClass),
                                                newcell,
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged)) || (!((*cellptr).IsFlagged)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__6;
                                    }
                                    x = ((xx) + (radius));
                                    if ((x) <= (right)) {
                                        newcell = (unsafe { XY_Cell_2(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_42(
                                                (&raw mut (*Map_get_mut()) as *mut MapClass),
                                                newcell,
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged)) || (!((*cellptr).IsFlagged)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__6;
                                    }
                                }
                            }
                            y.postfix_inc();
                        }
                    }
                    if ((count) > (0)) {
                        break 'loop_;
                    }
                }
                radius.postfix_inc();
            }
        }
        if ((count) > (0)) {
            return (topten[(((*Frame_get_mut())
                + (locationmod))
                % (count)) as usize]);
        }
        return ((0) as i16);
    }
pub unsafe fn Base_Region(
        this: *const Self,
        mut cell: i16,
        house: *mut HousesType,
        zone: *mut ZoneType,
    ) -> bool {
        if ((cell as u32) < (((128) * (128)) as u32)) && (unsafe { MapClass::In_Radar(this, cell) })
        {
            (*house) = HousesType_HOUSE_FIRST;
            'loop_: while (((*house) as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut h: *mut HouseClass = (unsafe { HouseClass::As_Pointer((*house)) });
                    if (((!(h).is_null()) && ((*h).IsActive)) && (!((*h).IsDefeated)))
                        && ((*h).Center != 0)
                    {
                        (*zone) = (unsafe {
                            HouseClass::Which_Zone(&raw const (*(h).cast_const()), cell)
                        });
                        if (((*zone) as i32) != (ZoneType_ZONE_NONE as i32)) {
                            return (true);
                        }
                    }
                }
                (unsafe {
                    let _ht: *mut HousesType = house;
                    operator_post_inc_13(_ht, 0)
                });
            }
        }
        return (false);
    }
pub unsafe fn Destroy_Bridge_At(this: *mut Self, mut cell: i16) -> bool {
        let mut destroyed: bool = false;
        if (unsafe { MapClass::In_Radar((this).cast_const(), cell) })
            && (!((*Special_get_mut()).IsCaptureTheFlag))
        {
            let mut cellptr: *mut CellClass =
                (&mut (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) }))
                    as *mut CellClass);
            let mut ttype: TemplateType = (*cellptr).TType;
            let mut cell_updates: [CellUpdateStruct; 8] = [<CellUpdateStruct>::default(); 8];
            let mut update_count: i32 = 0;
            if ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE1 as i32))
                || ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE2 as i32))
            {
                let mut icon: i32 = ((*cellptr).TIcon as i32);
                let mut w: i32 = (*(unsafe { TemplateTypeClass::As_Reference(ttype) })).Width;
                let mut h: i32 = (*(unsafe { TemplateTypeClass::As_Reference(ttype) })).Height;
                cell = ((cell as i32) - ((icon) % (w))) as i16;
                cell = ((cell as i32) - ((128) * ((icon) / (w)))) as i16;
                if ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE1 as i32)) {
                    (unsafe {
                        Add_Cell_Update_41(
                            cell_updates.as_mut_ptr(),
                            &mut update_count,
                            TemplateType_TEMPLATE_BRIDGE1H,
                            cell,
                        )
                    });
                } else {
                    (unsafe {
                        Add_Cell_Update_41(
                            cell_updates.as_mut_ptr(),
                            &mut update_count,
                            TemplateType_TEMPLATE_BRIDGE2H,
                            cell,
                        )
                    });
                }
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct(
                        __p,
                        AnimType_ANIM_NAPALM3,
                        (unsafe {
                            Cell_Coord_7(
                                ((((cell as i32) + ((w) / (2))) + (((h) / (2)) * (128))) as i16),
                            )
                        }),
                    );
                    __p
                };
            }
            if ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE1H as i32))
                || ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE2H as i32))
            {
                let mut icon: i32 = ((*cellptr).TIcon as i32);
                let mut bridge_w: i32 =
                    (*(unsafe { TemplateTypeClass::As_Reference(ttype) })).Width;
                let mut bridge_h: i32 =
                    (*(unsafe { TemplateTypeClass::As_Reference(ttype) })).Height;
                cell = ((cell as i32) - ((icon) % (bridge_w))) as i16;
                cell = ((cell as i32) - ((128) * ((icon) / (bridge_w)))) as i16;
                if ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE1H as i32)) {
                    (unsafe {
                        Add_Cell_Update_41(
                            cell_updates.as_mut_ptr(),
                            &mut update_count,
                            TemplateType_TEMPLATE_BRIDGE1D,
                            cell,
                        )
                    });
                } else {
                    (unsafe {
                        Add_Cell_Update_41(
                            cell_updates.as_mut_ptr(),
                            &mut update_count,
                            TemplateType_TEMPLATE_BRIDGE2D,
                            cell,
                        )
                    });
                }
                (*Scen_get_mut())
                    .BridgeCount
                    .postfix_dec();
                (*Scen_get_mut()).IsBridgeChanged = true;
                {
                    let __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                    AnimClass::construct(
                        __p,
                        AnimType_ANIM_NAPALM3,
                        (unsafe {
                            Cell_Coord_7(
                                ((((cell as i32) + ((bridge_w) / (2)))
                                    + (((bridge_h) / (2)) * (128)))
                                    as i16),
                            )
                        }),
                    );
                    __p
                };
                (unsafe {
                    MapClass::Zone_Reset(
                        (&raw mut (*Map_get_mut()) as *mut MapClass),
                        (((((1) << (MZoneType_MZONE_NORMAL as i32))
                            | ((1) << (MZoneType_MZONE_CRUSHER as i32)))
                            | ((1) << (MZoneType_MZONE_DESTROYER as i32)))
                            | ((1) << (MZoneType_MZONE_WATER as i32))),
                    )
                });
                let mut cell2: i16 = cell;
                {
                    let mut y: i32 = 0;
                    'loop_: while ((y) < (bridge_h)) {
                        'for_body: {
                            {
                                let mut x: i32 = 0;
                                'loop__7: while ((x) < (bridge_w)) {
                                    'for_body_6: {
                                        let mut bridge_cell: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_42(&raw mut (*this), cell2)
                                        }))
                                            as *mut CellClass);
                                        if (((*bridge_cell).TType as i32) == (ttype as i32)) {
                                            (unsafe {
                                                Detach_This_From_All(
                                                    (unsafe { As_Target(cell2) }),
                                                    true,
                                                )
                                            });
                                            let mut obj: *mut ObjectClass = (unsafe {
                                                CellClass::Cell_Occupier(
                                                    &raw const (*(bridge_cell).cast_const()),
                                                )
                                            });
                                            'loop__8: while !((obj).is_null()) {
                                                let mut next: *mut ObjectClass = (*obj).Next;
                                                if (unsafe {
                                                    ObjectClass::Is_Techno(
                                                        &raw const (*(obj).cast_const()),
                                                    )
                                                }) {
                                                    let mut damage: i32 = (*obj).Strength;
                                                    (unsafe {
                                                        ObjectClass::Take_Damage(
                                                            &raw mut (*obj),
                                                            damage,
                                                            0,
                                                            WarheadType_WARHEAD_HE,
                                                            std::ptr::null_mut(),
                                                            true,
                                                        )
                                                    });
                                                }
                                                obj = next;
                                            }
                                        }
                                        cell2.postfix_inc();
                                    }
                                    x.postfix_inc();
                                }
                            }
                            cell2 = ((cell2 as i32) + ((128) - (bridge_w))) as i16;
                        }
                        y.postfix_inc();
                    }
                }
                (unsafe { Shake_The_Screen(3) });
                destroyed = true;
            } else {
                if ((ttype as i32) >= (TemplateType_TEMPLATE_BRIDGE_1A as i32))
                    && ((ttype as i32) <= (TemplateType_TEMPLATE_BRIDGE_3E as i32))
                {
                    let mut icon: i32 = ((*cellptr).TIcon as i32);
                    let mut w: i32 = (*(unsafe { TemplateTypeClass::As_Reference(ttype) })).Width;
                    let mut h: i32 = (*(unsafe { TemplateTypeClass::As_Reference(ttype) })).Height;
                    cell = ((cell as i32) - ((icon) % (w))) as i16;
                    cell = ((cell as i32) - ((128) * ((icon) / (w)))) as i16;
                    'switch: {
                        match { (ttype as i32) } {
                            __v if __v == (TemplateType_TEMPLATE_BRIDGE_1A as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_1B as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_2A as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_2B as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_3A as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_3B as i32) =>
                            {
                                (unsafe {
                                    let _n: *mut TemplateType = &mut ttype;
                                    operator_post_inc_15(_n, 0)
                                });
                                (unsafe {
                                    Add_Cell_Update_41(
                                        cell_updates.as_mut_ptr(),
                                        &mut update_count,
                                        ttype,
                                        cell,
                                    )
                                });
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                    if ((ttype as i32) == (TemplateType_TEMPLATE_BRIDGE_3C as i32)) {
                        let mut cell2: i16 = (((cell as i32) + ((128) - (1))) as i16);
                        let mut celptr: *mut CellClass = (&mut (*(unsafe {
                            MapClass::operator_index_42(&raw mut (*this), cell2)
                        }))
                            as *mut CellClass);
                        if (((*celptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_3C as i32)) {
                            (unsafe {
                                Add_Cell_Update_41(
                                    cell_updates.as_mut_ptr(),
                                    &mut update_count,
                                    TemplateType_TEMPLATE_BRIDGE_3D,
                                    cell,
                                )
                            });
                            (unsafe {
                                Add_Cell_Update_41(
                                    cell_updates.as_mut_ptr(),
                                    &mut update_count,
                                    TemplateType_TEMPLATE_BRIDGE_3E,
                                    cell2,
                                )
                            });
                        }
                        cell2 = (((cell as i32) - ((128) - (1))) as i16);
                        celptr = (&mut (*(unsafe {
                            MapClass::operator_index_42(&raw mut (*this), cell2)
                        })) as *mut CellClass);
                        if (((*celptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_3C as i32)) {
                            if (((*cellptr).TType as i32)
                                == (TemplateType_TEMPLATE_BRIDGE_3D as i32))
                            {
                                (unsafe {
                                    Add_Cell_Update_41(
                                        cell_updates.as_mut_ptr(),
                                        &mut update_count,
                                        TemplateType_TEMPLATE_BRIDGE_3F,
                                        cell,
                                    )
                                });
                            } else {
                                (unsafe {
                                    Add_Cell_Update_41(
                                        cell_updates.as_mut_ptr(),
                                        &mut update_count,
                                        TemplateType_TEMPLATE_BRIDGE_3E,
                                        cell,
                                    )
                                });
                            }
                            (unsafe {
                                Add_Cell_Update_41(
                                    cell_updates.as_mut_ptr(),
                                    &mut update_count,
                                    TemplateType_TEMPLATE_BRIDGE_3D,
                                    cell2,
                                )
                            });
                        }
                        (unsafe {
                            MapClass::Zone_Reset(
                                (&raw mut (*Map_get_mut()) as *mut MapClass),
                                (((((1) << (MZoneType_MZONE_NORMAL as i32))
                                    | ((1) << (MZoneType_MZONE_CRUSHER as i32)))
                                    | ((1) << (MZoneType_MZONE_DESTROYER as i32)))
                                    | ((1) << (MZoneType_MZONE_WATER as i32))),
                            )
                        });
                    }
                    if (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_1C as i32)) {
                        (*Scen_get_mut())
                            .BridgeCount
                            .postfix_dec();
                        (*Scen_get_mut()).IsBridgeChanged =
                            true;
                        let mut cell2: i16 = ((((cell as i32) + ((128) * (2))) - (1)) as i16);
                        'switch: {
                            match {
                                ((*(unsafe {
                                    MapClass::operator_index_42(&raw mut (*this), cell2)
                                }))
                                .TType as i32)
                            } {
                                __v if __v == (TemplateType_TEMPLATE_BRIDGE_3A as i32)
                                    || __v == (TemplateType_TEMPLATE_BRIDGE_3B as i32)
                                    || __v == (TemplateType_TEMPLATE_BRIDGE_3C as i32) =>
                                {
                                    (unsafe {
                                        Add_Cell_Update_41(
                                            cell_updates.as_mut_ptr(),
                                            &mut update_count,
                                            TemplateType_TEMPLATE_BRIDGE_3E,
                                            cell2,
                                        )
                                    });
                                    break 'switch;
                                }
                                __v if __v == (TemplateType_TEMPLATE_BRIDGE_3D as i32) => {
                                    (unsafe {
                                        Add_Cell_Update_41(
                                            cell_updates.as_mut_ptr(),
                                            &mut update_count,
                                            TemplateType_TEMPLATE_BRIDGE_3F,
                                            cell2,
                                        )
                                    });
                                    break 'switch;
                                }
                                _ => {}
                            }
                        };
                    } else {
                        if (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_2C as i32)) {
                            let mut cell2: i16 = (((cell as i32) - ((128) - (2))) as i16);
                            'switch: {
                                match {
                                    ((*(unsafe {
                                        MapClass::operator_index_42(&raw mut (*this), cell2)
                                    }))
                                    .TType as i32)
                                } {
                                    __v if __v == (TemplateType_TEMPLATE_BRIDGE_3A as i32)
                                        || __v == (TemplateType_TEMPLATE_BRIDGE_3B as i32)
                                        || __v == (TemplateType_TEMPLATE_BRIDGE_3C as i32) =>
                                    {
                                        (unsafe {
                                            Add_Cell_Update_41(
                                                cell_updates.as_mut_ptr(),
                                                &mut update_count,
                                                TemplateType_TEMPLATE_BRIDGE_3D,
                                                cell2,
                                            )
                                        });
                                        break 'switch;
                                    }
                                    __v if __v == (TemplateType_TEMPLATE_BRIDGE_3E as i32) => {
                                        (unsafe {
                                            Add_Cell_Update_41(
                                                cell_updates.as_mut_ptr(),
                                                &mut update_count,
                                                TemplateType_TEMPLATE_BRIDGE_3F,
                                                cell2,
                                            )
                                        });
                                        break 'switch;
                                    }
                                    _ => {}
                                }
                            };
                        }
                    }
                    if ((((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_1C as i32))
                        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_2C as i32)))
                        || ((((*cellptr).TType as i32) >= (TemplateType_TEMPLATE_BRIDGE_3C as i32))
                            && (((*cellptr).TType as i32)
                                <= (TemplateType_TEMPLATE_BRIDGE_3E as i32)))
                    {
                        let mut x: i32 = 0_i32;
                        let mut y: i32 = 0_i32;
                        let mut tdata: i32 = 0;
                        y = 0;
                        'loop_: while ((y) < (h)) {
                            'for_body: {
                                x = 0;
                                'loop__9: while ((x) < (w)) {
                                    'for_body_7: {
                                        let mut ptr: *mut CellClass = (&mut (*(unsafe {
                                            MapClass::operator_index_42(
                                                &raw mut (*this),
                                                (((cell as i32) + (x)) as i16),
                                            )
                                        }))
                                            as *mut CellClass);
                                        if ((((*ptr).TType as i32) == ((*cellptr).TType as i32))
                                            || (((unsafe {
                                                CellClass::Land_Type(
                                                    &raw const (*(ptr).cast_const()),
                                                )
                                            })
                                                as i32)
                                                == (LandType_LAND_RIVER as i32)))
                                            || (((unsafe {
                                                CellClass::Land_Type(
                                                    &raw const (*(ptr).cast_const()),
                                                )
                                            })
                                                as i32)
                                                == (LandType_LAND_WATER as i32))
                                        {
                                            (unsafe {
                                                Detach_This_From_All(
                                                    (unsafe {
                                                        As_Target(
                                                            (((cell as i32) + (tdata)) as i16),
                                                        )
                                                    }),
                                                    true,
                                                )
                                            });
                                            let mut obj: *mut ObjectClass = (unsafe {
                                                CellClass::Cell_Occupier(
                                                    &raw const (*(ptr).cast_const()),
                                                )
                                            });
                                            'loop__10: while !((obj).is_null()) {
                                                let mut next: *mut ObjectClass = (*obj).Next;
                                                if (unsafe {
                                                    ObjectClass::Is_Techno(
                                                        &raw const (*(obj).cast_const()),
                                                    )
                                                }) {
                                                    let mut damage: i32 = (*obj).Strength;
                                                    (unsafe {
                                                        ObjectClass::Take_Damage(
                                                            &raw mut (*obj),
                                                            damage,
                                                            0,
                                                            WarheadType_WARHEAD_HE,
                                                            std::ptr::null_mut(),
                                                            true,
                                                        )
                                                    });
                                                }
                                                obj = next;
                                            }
                                        }
                                        tdata.postfix_inc();
                                    }
                                    x.postfix_inc();
                                }
                                cell = ((cell as i32) + 128) as i16;
                            }
                            y.postfix_inc();
                        }
                        (unsafe {
                            MapClass::Zone_Reset(
                                (&raw mut (*Map_get_mut()) as *mut MapClass),
                                (((((1) << (MZoneType_MZONE_NORMAL as i32))
                                    | ((1) << (MZoneType_MZONE_CRUSHER as i32)))
                                    | ((1) << (MZoneType_MZONE_DESTROYER as i32)))
                                    | ((1) << (MZoneType_MZONE_WATER as i32))),
                            )
                        });
                        destroyed = true;
                    }
                    (unsafe { Shake_The_Screen(3) });
                }
            }
            let mut cell_index: i32 = 0;
            let mut cell_name: [c_char; 260] = [(0 as c_char); 260];
            let mut icon_number: [c_char; 32] = [(0 as c_char); 32];
            let mut icon: i32 = 0;
            let mut image_data: *mut c_void = std::ptr::null_mut();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (update_count)) {
                    'for_body: {
                        let mut type_: *const TemplateTypeClass = cell_updates[(i) as usize].Type;
                        let mut cell: i16 = cell_updates[(i) as usize].Cell;
                        {
                            let mut y: i32 = 0;
                            'loop__11: while ((y) < ((*type_).Height)) {
                                'for_body_8: {
                                    {
                                        let mut x: i32 = 0;
                                        'loop__12: while ((x) < ((*type_).Width)) {
                                            'for_body_9: {
                                                let mut newcell: i16 =
                                                    ((((cell as i32) + ((y) * (128))) + (x))
                                                        as i16);
                                                if (unsafe {
                                                    MapClass :: In_Radar ( (&raw const (*Map_get_mut()) as *const MapClass) , newcell , )
                                                }) {
                                                    let mut newcellptr: *mut CellClass = (&mut (*(unsafe {
                                                        MapClass :: operator_index_42 ( (&raw mut (*Map_get_mut()) as *mut MapClass) , newcell , )
                                                    }))
                                                        as *mut CellClass);
                                                    if (unsafe {
                                                        CellClass::Get_Template_Info(
                                                            &raw mut (*newcellptr),
                                                            cell_name.as_mut_ptr(),
                                                            &mut icon,
                                                            &mut image_data,
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            itoa_16(
                                                                icon,
                                                                icon_number.as_mut_ptr(),
                                                                10,
                                                            )
                                                        });
                                                        (unsafe {
                                                            cnc_strncat(
                                                                cell_name.as_mut_ptr(),
                                                                c"_i".as_ptr(),
                                                                32_usize,
                                                            )
                                                        });
                                                        (unsafe {
                                                            cnc_strncat(
                                                                cell_name.as_mut_ptr(),
                                                                (icon_number.as_mut_ptr())
                                                                    .cast_const(),
                                                                32_usize,
                                                            )
                                                        });
                                                        (unsafe {
                                                            cnc_strncat(
                                                                cell_name.as_mut_ptr(),
                                                                c".tga".as_ptr(),
                                                                32_usize,
                                                            )
                                                        });
                                                        (unsafe {
                                                            let _cell_x: i32 =
                                                                (unsafe { Cell_X_0(newcell) });
                                                            let _cell_y: i32 =
                                                                (unsafe { Cell_Y_1(newcell) });
                                                            On_Update_Map_Cell(
                                                                _cell_x,
                                                                _cell_y,
                                                                (cell_name.as_mut_ptr())
                                                                    .cast_const(),
                                                            )
                                                        });
                                                    }
                                                }
                                            }
                                            x.postfix_inc();
                                        }
                                    }
                                }
                                y.postfix_inc();
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        return (destroyed);
    }
pub unsafe fn Detach_33(this: *mut Self, mut target: i32, mut _a1: bool) {
        if (unsafe { Is_Target_Trigger(target) }) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TriggerList::Count(
                            &raw const (*MapTriggers_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            TriggerList::operator_index(
                                &raw const (*MapTriggers_get_mut()),
                                index,
                            )
                        }) == (unsafe { As_Trigger(target) }))
                        {
                            (unsafe {
                                TriggerList::Delete(
                                    &raw mut (*MapTriggers_get_mut()),
                                    index,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
            }
            {
                let mut cell: i16 = 0_i16;
                'loop_: while ((cell as i32) < ((128) * (128))) {
                    'for_body: {
                        if (((*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) }))
                            .Trigger)
                            == (unsafe { As_Trigger(target) }))
                        {
                            (*(unsafe { MapClass::operator_index_42(&raw mut (*this), cell) }))
                                .Trigger = std::ptr::null_mut();
                        }
                    }
                    cell.postfix_inc();
                }
            }
        }
    }
pub unsafe fn Intact_Bridge_Count(this: *const Self) -> i32 {
        let mut count: i32 = 0;
        let mut cellptr: *const CellClass =
            (&(*(unsafe { MapClass::operator_index_44(&raw const (*this), 0_i16) }))
                as *const CellClass);
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    'switch: {
                        match { ((*cellptr).TType as i32) } {
                            __v if __v == (TemplateType_TEMPLATE_BRIDGE1 as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE1H as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE2 as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE2H as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_1A as i32)
                                || __v == (TemplateType_TEMPLATE_BRIDGE_1B as i32) =>
                            {
                                if (((*cellptr).TIcon as i32) == (6)) {
                                    count.postfix_inc();
                                }
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                    cellptr.postfix_inc();
                }
                cell.postfix_inc();
            }
        }
        return (count);
    }
pub unsafe fn Pick_Random_Location(this: *const Self) -> i16 {
        let mut x: i32 = (((*Map_get_mut()).MapCellX)
            + (unsafe {
                Random_Pick(
                    0,
                    (((*Map_get_mut()).MapCellWidth) - (1)),
                )
            }));
        let mut y: i32 = (((*Map_get_mut()).MapCellY)
            + (unsafe {
                Random_Pick(
                    0,
                    (((*Map_get_mut()).MapCellHeight)
                        - (1)),
                )
            }));
        return (unsafe { XY_Cell_2(x, y) });
    }
pub unsafe fn Shroud_The_Map(this: *mut Self, mut house: *mut HouseClass) {
        {
            let mut cell: i16 = 0_i16;
            'loop_: while ((cell as i32) < ((128) * (128))) {
                'for_body: {
                    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                        MapClass::operator_index_42(
                            (&raw mut (*Map_get_mut()) as *mut MapClass),
                            cell,
                        )
                    })) as *mut CellClass);
                    if (unsafe {
                        CellClass::Is_Mapped_house(&raw const (*(cellptr).cast_const()), house)
                    }) || (unsafe {
                        CellClass::Is_Visible_house(&raw const (*(cellptr).cast_const()), house)
                    }) {
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr)) });
                        let mut x: i32 = (unsafe { Cell_X_0(cell) });
                        let mut y: i32 = (unsafe { Cell_Y_1(cell) });
                        if ((((x)
                            >= ((*Map_get_mut())
                                .MapCellX))
                            && ((x)
                                < (((*Map_get_mut())
                                    .MapCellX)
                                    + ((*Map_get_mut())
                                        .MapCellWidth))))
                            && ((y)
                                >= ((*Map_get_mut())
                                    .MapCellY)))
                            && ((y)
                                < (((*Map_get_mut())
                                    .MapCellY)
                                    + ((*Map_get_mut())
                                        .MapCellHeight)))
                        {
                            (unsafe {
                                CellClass::Set_Mapped(&raw mut (*cellptr), house, false)
                            });
                            (unsafe {
                                CellClass::Set_Visible(&raw mut (*cellptr), house, false)
                            });
                        }
                    }
                }
                cell.postfix_inc();
            }
        }
        {
            let mut obj_index: i32 = 0;
            'loop_: while ((obj_index)
                < (unsafe {
                    LayerClass::Count(
                        &raw const (*Layer_get_mut())
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut layer_object: *mut ObjectClass = (unsafe {
                        LayerClass::operator_index(
                            &raw const (*Layer_get_mut())
                                [(LayerType_LAYER_GROUND) as usize],
                            obj_index,
                        )
                    });
                    if ((!(layer_object).is_null())
                        && (unsafe {
                            ObjectClass::Is_Techno(&raw const (*(layer_object).cast_const()))
                        }))
                        && (((*(layer_object as *mut TechnoClass)).House) == (house))
                    {
                        (unsafe { ObjectClass::Look(&raw mut (*layer_object)) });
                    }
                }
                obj_index.postfix_inc();
            }
        }
        (unsafe { GScreenClass::Flag_To_Redraw(this as *mut GScreenClass, true) });
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub Crates: [CrateClass; 256],
    pub TiberiumGrowth: [i16; 64],
    pub TiberiumGrowthCount: i32,
    pub TiberiumGrowthExcess: i32,
    pub TiberiumSpread: [i16; 64],
    pub TiberiumSpreadCount: i32,
    pub TiberiumSpreadExcess: i32,
    pub TiberiumScan: i16,
    pub SaveLoadPadding: [u8; 1024],
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
    pub ProximityCheck: bool,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        MapClass::construct_1(this as *mut MapClass, x);
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0_u16);
        (&raw mut (*this).TacLeptonHeight).write(0_u16);
        (&raw mut (*this).ZoneCell).write(0_i16);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
        (&raw mut (*this).ProximityCheck).write(false);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write((0 as c_char));
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub Array: VectorClass_CellClass_,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub Crates: [CrateClass; 256],
    pub TiberiumGrowth: [i16; 64],
    pub TiberiumGrowthCount: i32,
    pub TiberiumGrowthExcess: i32,
    pub TiberiumSpread: [i16; 64],
    pub TiberiumSpreadCount: i32,
    pub TiberiumSpreadExcess: i32,
    pub TiberiumScan: i16,
    pub SaveLoadPadding: [u8; 1024],
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
    pub ProximityCheck: bool,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
}
impl MouseClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        DisplayClass::construct_1(this as *mut DisplayClass, x);
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RadiusOffset_33_SyncCell<T>(T);
impl<T> std::ops::Deref for RadiusOffset_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RadiusOffset_33_SyncCell<T> {}
unsafe impl<T> Send for RadiusOffset_33_SyncCell<T> {}

unsafe fn __static_init_RadiusOffset_33() -> RadiusOffset_33_SyncCell<[i32; 309]> {
    RadiusOffset_33_SyncCell(unsafe { 
    [
        0,
        (((-128_i32) * (1)) - (1)),
        (((-128_i32) * (1)) + (0)),
        (((-128_i32) * (1)) + (1)),
        -1_i32,
        1,
        (((128) * (1)) - (1)),
        (((128) * (1)) + (0)),
        (((128) * (1)) + (1)),
        (((-128_i32) * (2)) - (1)),
        (((-128_i32) * (2)) + (0)),
        (((-128_i32) * (2)) + (1)),
        (((-128_i32) * (1)) - (2)),
        (((-128_i32) * (1)) + (2)),
        -2_i32,
        2,
        (((128) * (1)) - (2)),
        (((128) * (1)) + (2)),
        (((128) * (2)) - (1)),
        (((128) * (2)) + (0)),
        (((128) * (2)) + (1)),
        (((-128_i32) * (3)) - (1)),
        (((-128_i32) * (3)) + (0)),
        (((-128_i32) * (3)) + (1)),
        (((-128_i32) * (2)) - (2)),
        (((-128_i32) * (2)) + (2)),
        (((-128_i32) * (1)) - (3)),
        (((-128_i32) * (1)) + (3)),
        -3_i32,
        3,
        (((128) * (1)) - (3)),
        (((128) * (1)) + (3)),
        (((128) * (2)) - (2)),
        (((128) * (2)) + (2)),
        (((128) * (3)) - (1)),
        (((128) * (3)) + (0)),
        (((128) * (3)) + (1)),
        (((-128_i32) * (4)) - (1)),
        (((-128_i32) * (4)) + (0)),
        (((-128_i32) * (4)) + (1)),
        (((-128_i32) * (3)) - (3)),
        (((-128_i32) * (3)) - (2)),
        (((-128_i32) * (3)) + (2)),
        (((-128_i32) * (3)) + (3)),
        (((-128_i32) * (2)) - (3)),
        (((-128_i32) * (2)) + (3)),
        (((-128_i32) * (1)) - (4)),
        (((-128_i32) * (1)) + (4)),
        -4_i32,
        4,
        (((128) * (1)) - (4)),
        (((128) * (1)) + (4)),
        (((128) * (2)) - (3)),
        (((128) * (2)) + (3)),
        (((128) * (3)) - (3)),
        (((128) * (3)) - (2)),
        (((128) * (3)) + (2)),
        (((128) * (3)) + (3)),
        (((128) * (4)) - (1)),
        (((128) * (4)) + (0)),
        (((128) * (4)) + (1)),
        (((-128_i32) * (5)) - (1)),
        (((-128_i32) * (5)) + (0)),
        (((-128_i32) * (5)) + (1)),
        (((-128_i32) * (4)) - (3)),
        (((-128_i32) * (4)) - (2)),
        (((-128_i32) * (4)) + (2)),
        (((-128_i32) * (4)) + (3)),
        (((-128_i32) * (3)) - (4)),
        (((-128_i32) * (3)) + (4)),
        (((-128_i32) * (2)) - (4)),
        (((-128_i32) * (2)) + (4)),
        (((-128_i32) * (1)) - (5)),
        (((-128_i32) * (1)) + (5)),
        -5_i32,
        5,
        (((128) * (1)) - (5)),
        (((128) * (1)) + (5)),
        (((128) * (2)) - (4)),
        (((128) * (2)) + (4)),
        (((128) * (3)) - (4)),
        (((128) * (3)) + (4)),
        (((128) * (4)) - (3)),
        (((128) * (4)) - (2)),
        (((128) * (4)) + (2)),
        (((128) * (4)) + (3)),
        (((128) * (5)) - (1)),
        (((128) * (5)) + (0)),
        (((128) * (5)) + (1)),
        (((-128_i32) * (6)) - (1)),
        (((-128_i32) * (6)) + (0)),
        (((-128_i32) * (6)) + (1)),
        (((-128_i32) * (5)) - (3)),
        (((-128_i32) * (5)) - (2)),
        (((-128_i32) * (5)) + (2)),
        (((-128_i32) * (5)) + (3)),
        (((-128_i32) * (4)) - (4)),
        (((-128_i32) * (4)) + (4)),
        (((-128_i32) * (3)) - (5)),
        (((-128_i32) * (3)) + (5)),
        (((-128_i32) * (2)) - (5)),
        (((-128_i32) * (2)) + (5)),
        (((-128_i32) * (1)) - (6)),
        (((-128_i32) * (1)) + (6)),
        -6_i32,
        6,
        (((128) * (1)) - (6)),
        (((128) * (1)) + (6)),
        (((128) * (2)) - (5)),
        (((128) * (2)) + (5)),
        (((128) * (3)) - (5)),
        (((128) * (3)) + (5)),
        (((128) * (4)) - (4)),
        (((128) * (4)) + (4)),
        (((128) * (5)) - (3)),
        (((128) * (5)) - (2)),
        (((128) * (5)) + (2)),
        (((128) * (5)) + (3)),
        (((128) * (6)) - (1)),
        (((128) * (6)) + (0)),
        (((128) * (6)) + (1)),
        (((-128_i32) * (7)) - (1)),
        (((-128_i32) * (7)) + (0)),
        (((-128_i32) * (7)) + (1)),
        (((-128_i32) * (6)) - (3)),
        (((-128_i32) * (6)) - (2)),
        (((-128_i32) * (6)) + (2)),
        (((-128_i32) * (6)) + (3)),
        (((-128_i32) * (5)) - (5)),
        (((-128_i32) * (5)) - (4)),
        (((-128_i32) * (5)) + (4)),
        (((-128_i32) * (5)) + (5)),
        (((-128_i32) * (4)) - (5)),
        (((-128_i32) * (4)) + (5)),
        (((-128_i32) * (3)) - (6)),
        (((-128_i32) * (3)) + (6)),
        (((-128_i32) * (2)) - (6)),
        (((-128_i32) * (2)) + (6)),
        (((-128_i32) * (1)) - (7)),
        (((-128_i32) * (1)) + (7)),
        -7_i32,
        7,
        (((128) * (1)) - (7)),
        (((128) * (1)) + (7)),
        (((128) * (2)) - (6)),
        (((128) * (2)) + (6)),
        (((128) * (3)) - (6)),
        (((128) * (3)) + (6)),
        (((128) * (4)) - (5)),
        (((128) * (4)) + (5)),
        (((128) * (5)) - (5)),
        (((128) * (5)) - (4)),
        (((128) * (5)) + (4)),
        (((128) * (5)) + (5)),
        (((128) * (6)) - (3)),
        (((128) * (6)) - (2)),
        (((128) * (6)) + (2)),
        (((128) * (6)) + (3)),
        (((128) * (7)) - (1)),
        (((128) * (7)) + (0)),
        (((128) * (7)) + (1)),
        (((-128_i32) * (8)) - (1)),
        (((-128_i32) * (8)) + (0)),
        (((-128_i32) * (8)) + (1)),
        (((-128_i32) * (7)) - (3)),
        (((-128_i32) * (7)) - (2)),
        (((-128_i32) * (7)) + (2)),
        (((-128_i32) * (7)) + (3)),
        (((-128_i32) * (6)) - (5)),
        (((-128_i32) * (6)) - (4)),
        (((-128_i32) * (6)) + (4)),
        (((-128_i32) * (6)) + (5)),
        (((-128_i32) * (5)) - (6)),
        (((-128_i32) * (5)) + (6)),
        (((-128_i32) * (4)) - (6)),
        (((-128_i32) * (4)) + (6)),
        (((-128_i32) * (3)) - (7)),
        (((-128_i32) * (3)) + (7)),
        (((-128_i32) * (2)) - (7)),
        (((-128_i32) * (2)) + (7)),
        (((-128_i32) * (1)) - (8)),
        (((-128_i32) * (1)) + (8)),
        -8_i32,
        8,
        (((128) * (1)) - (8)),
        (((128) * (1)) + (8)),
        (((128) * (2)) - (7)),
        (((128) * (2)) + (7)),
        (((128) * (3)) - (7)),
        (((128) * (3)) + (7)),
        (((128) * (4)) - (6)),
        (((128) * (4)) + (6)),
        (((128) * (5)) - (6)),
        (((128) * (5)) + (6)),
        (((128) * (6)) - (5)),
        (((128) * (6)) - (4)),
        (((128) * (6)) + (4)),
        (((128) * (6)) + (5)),
        (((128) * (7)) - (3)),
        (((128) * (7)) - (2)),
        (((128) * (7)) + (2)),
        (((128) * (7)) + (3)),
        (((128) * (8)) - (1)),
        (((128) * (8)) + (0)),
        (((128) * (8)) + (1)),
        (((-128_i32) * (9)) - (1)),
        (((-128_i32) * (9)) + (0)),
        (((-128_i32) * (9)) + (1)),
        (((-128_i32) * (8)) - (3)),
        (((-128_i32) * (8)) - (2)),
        (((-128_i32) * (8)) + (2)),
        (((-128_i32) * (8)) + (3)),
        (((-128_i32) * (7)) - (5)),
        (((-128_i32) * (7)) - (4)),
        (((-128_i32) * (7)) + (4)),
        (((-128_i32) * (7)) + (5)),
        (((-128_i32) * (6)) - (6)),
        (((-128_i32) * (6)) + (6)),
        (((-128_i32) * (5)) - (7)),
        (((-128_i32) * (5)) + (7)),
        (((-128_i32) * (4)) - (7)),
        (((-128_i32) * (4)) + (7)),
        (((-128_i32) * (3)) - (8)),
        (((-128_i32) * (3)) + (8)),
        (((-128_i32) * (2)) - (8)),
        (((-128_i32) * (2)) + (8)),
        (((-128_i32) * (1)) - (9)),
        (((-128_i32) * (1)) + (9)),
        -9_i32,
        9,
        (((128) * (1)) - (9)),
        (((128) * (1)) + (9)),
        (((128) * (2)) - (8)),
        (((128) * (2)) + (8)),
        (((128) * (3)) - (8)),
        (((128) * (3)) + (8)),
        (((128) * (4)) - (7)),
        (((128) * (4)) + (7)),
        (((128) * (5)) - (7)),
        (((128) * (5)) + (7)),
        (((128) * (6)) - (6)),
        (((128) * (6)) + (6)),
        (((128) * (7)) - (5)),
        (((128) * (7)) - (4)),
        (((128) * (7)) + (4)),
        (((128) * (7)) + (5)),
        (((128) * (8)) - (3)),
        (((128) * (8)) - (2)),
        (((128) * (8)) + (2)),
        (((128) * (8)) + (3)),
        (((128) * (9)) - (1)),
        (((128) * (9)) + (0)),
        (((128) * (9)) + (1)),
        (((-128_i32) * (10)) - (1)),
        (((-128_i32) * (10)) + (0)),
        (((-128_i32) * (10)) + (1)),
        (((-128_i32) * (9)) - (3)),
        (((-128_i32) * (9)) - (2)),
        (((-128_i32) * (9)) + (2)),
        (((-128_i32) * (9)) + (3)),
        (((-128_i32) * (8)) - (5)),
        (((-128_i32) * (8)) - (4)),
        (((-128_i32) * (8)) + (4)),
        (((-128_i32) * (8)) + (5)),
        (((-128_i32) * (7)) - (7)),
        (((-128_i32) * (7)) - (6)),
        (((-128_i32) * (7)) + (6)),
        (((-128_i32) * (7)) + (7)),
        (((-128_i32) * (6)) - (7)),
        (((-128_i32) * (6)) + (7)),
        (((-128_i32) * (5)) - (8)),
        (((-128_i32) * (5)) + (8)),
        (((-128_i32) * (4)) - (8)),
        (((-128_i32) * (4)) + (8)),
        (((-128_i32) * (3)) - (9)),
        (((-128_i32) * (3)) + (9)),
        (((-128_i32) * (2)) - (9)),
        (((-128_i32) * (2)) + (9)),
        (((-128_i32) * (1)) - (10)),
        (((-128_i32) * (1)) + (10)),
        -10_i32,
        10,
        (((128) * (1)) - (10)),
        (((128) * (1)) + (10)),
        (((128) * (2)) - (9)),
        (((128) * (2)) + (9)),
        (((128) * (3)) - (9)),
        (((128) * (3)) + (9)),
        (((128) * (4)) - (8)),
        (((128) * (4)) + (8)),
        (((128) * (5)) - (8)),
        (((128) * (5)) + (8)),
        (((128) * (6)) - (7)),
        (((128) * (6)) + (7)),
        (((128) * (7)) - (7)),
        (((128) * (7)) - (6)),
        (((128) * (7)) + (6)),
        (((128) * (7)) + (7)),
        (((128) * (8)) - (5)),
        (((128) * (8)) - (4)),
        (((128) * (8)) + (4)),
        (((128) * (8)) + (5)),
        (((128) * (9)) - (3)),
        (((128) * (9)) - (2)),
        (((128) * (9)) + (2)),
        (((128) * (9)) + (3)),
        (((128) * (10)) - (1)),
        (((128) * (10)) + (0)),
        (((128) * (10)) + (1)),
    ]

    })
}

/// The static, initialised exactly once.
pub static RadiusOffset_33: std::sync::OnceLock<RadiusOffset_33_SyncCell<[i32; 309]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RadiusOffset_33_get() -> &'static [i32; 309] {
    &RadiusOffset_33.get_or_init(|| unsafe { __static_init_RadiusOffset_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RadiusOffset_33_get_mut() -> &'static mut [i32; 309] {
    let cell = RadiusOffset_33.get_or_init(|| unsafe { __static_init_RadiusOffset_33() });
    &mut (*(cell as *const RadiusOffset_33_SyncCell<[i32; 309]> as *mut RadiusOffset_33_SyncCell<[i32; 309]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RadiusCount_32_SyncCell<T>(T);
impl<T> std::ops::Deref for RadiusCount_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RadiusCount_32_SyncCell<T> {}
unsafe impl<T> Send for RadiusCount_32_SyncCell<T> {}

unsafe fn __static_init_RadiusCount_32() -> RadiusCount_32_SyncCell<[i32; 11]> {
    RadiusCount_32_SyncCell(unsafe {  [1, 9, 21, 37, 61, 89, 121, 161, 205, 253, 309] 
    })
}

/// The static, initialised exactly once.
pub static RadiusCount_32: std::sync::OnceLock<RadiusCount_32_SyncCell<[i32; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RadiusCount_32_get() -> &'static [i32; 11] {
    &RadiusCount_32.get_or_init(|| unsafe { __static_init_RadiusCount_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RadiusCount_32_get_mut() -> &'static mut [i32; 11] {
    let cell = RadiusCount_32.get_or_init(|| unsafe { __static_init_RadiusCount_32() });
    &mut (*(cell as *const RadiusCount_32_SyncCell<[i32; 11]> as *mut RadiusCount_32_SyncCell<[i32; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlubCell_36_SyncCell<T>(T);
impl<T> std::ops::Deref for BlubCell_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlubCell_36_SyncCell<T> {}
unsafe impl<T> Send for BlubCell_36_SyncCell<T> {}

unsafe fn __static_init_BlubCell_36() -> BlubCell_36_SyncCell<*mut CellClass> {
    BlubCell_36_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BlubCell_36: std::sync::OnceLock<BlubCell_36_SyncCell<*mut CellClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlubCell_36_get() -> &'static *mut CellClass {
    &BlubCell_36.get_or_init(|| unsafe { __static_init_BlubCell_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlubCell_36_get_mut() -> &'static mut *mut CellClass {
    let cell = BlubCell_36.get_or_init(|| unsafe { __static_init_BlubCell_36() });
    &mut (*(cell as *const BlubCell_36_SyncCell<*mut CellClass> as *mut BlubCell_36_SyncCell<*mut CellClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offsets_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _offsets_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offsets_39_SyncCell<T> {}
unsafe impl<T> Send for _offsets_39_SyncCell<T> {}

unsafe fn __static_init__offsets_39() -> _offsets_39_SyncCell<[i32; 9]> {
    _offsets_39_SyncCell(unsafe { 
    [
        0,
        -1_i32,
        1,
        -128_i32,
        128,
        ((128) - (1)),
        ((128) + (1)),
        -((128) - (1)),
        -((128) + (1)),
    ]

    })
}

/// The static, initialised exactly once.
pub static _offsets_39: std::sync::OnceLock<_offsets_39_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offsets_39_get() -> &'static [i32; 9] {
    &_offsets_39.get_or_init(|| unsafe { __static_init__offsets_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offsets_39_get_mut() -> &'static mut [i32; 9] {
    let cell = _offsets_39.get_or_init(|| unsafe { __static_init__offsets_39() });
    &mut (*(cell as *const _offsets_39_SyncCell<[i32; 9]> as *mut _offsets_39_SyncCell<[i32; 9]>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellUpdateStruct {
    pub Type: *const TemplateTypeClass,
    pub Cell: i16,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MAX_UPDATES_40_SyncCell<T>(T);
impl<T> std::ops::Deref for MAX_UPDATES_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MAX_UPDATES_40_SyncCell<T> {}
unsafe impl<T> Send for MAX_UPDATES_40_SyncCell<T> {}

unsafe fn __static_init_MAX_UPDATES_40() -> MAX_UPDATES_40_SyncCell<i32> {
    MAX_UPDATES_40_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static MAX_UPDATES_40: std::sync::OnceLock<MAX_UPDATES_40_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MAX_UPDATES_40_get() -> &'static i32 {
    &MAX_UPDATES_40.get_or_init(|| unsafe { __static_init_MAX_UPDATES_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MAX_UPDATES_40_get_mut() -> &'static mut i32 {
    let cell = MAX_UPDATES_40.get_or_init(|| unsafe { __static_init_MAX_UPDATES_40() });
    &mut (*(cell as *const MAX_UPDATES_40_SyncCell<i32> as *mut MAX_UPDATES_40_SyncCell<i32>)).0
}
pub unsafe fn Add_Cell_Update_41(
    mut updates: *mut CellUpdateStruct,
    mut count: *mut i32,
    mut type_: TemplateType,
    mut cell: i16,
) {
    {
        let __p: *mut TemplateClass = Box::leak(Box::new(std::mem::zeroed()));
        TemplateClass::construct(__p, type_, cell);
        __p
    };
    ();
    if ((*count) < (*MAX_UPDATES_40_get_mut())) {
        (*updates.offset((*count) as isize)).Type = (unsafe {
            TemplateTypeList::Ptr(
                &raw const (*TemplateTypes_get_mut()),
                (type_ as i32),
            )
        })
        .cast_const();
        (*updates.offset((*count) as isize)).Cell = cell;
        (*count).postfix_inc();
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *RadiusOffset_33_get();
    *RadiusCount_32_get();
    *BlubCell_36_get();
    *MAX_UPDATES_40_get();
}

// Stable globals (patch_map_output).
pub static mut Map: MouseClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Map_get_mut() -> &'static mut MouseClass { &mut *&raw mut Map }
pub static mut Rule: RulesClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Rule_get_mut() -> &'static mut RulesClass { &mut *&raw mut Rule }
pub static mut Session: SessionClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Session_get_mut() -> &'static mut SessionClass { &mut *&raw mut Session }
pub static mut Scen: ScenarioClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Scen_get_mut() -> &'static mut ScenarioClass { &mut *&raw mut Scen }
pub static mut Special: SpecialClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Special_get_mut() -> &'static mut SpecialClass { &mut *&raw mut Special }
pub static mut PlayerPtr: *mut HouseClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_get_mut() -> &'static mut *mut HouseClass { &mut *&raw mut PlayerPtr }
pub static mut Frame: i32 = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Frame_get_mut() -> &'static mut i32 { &mut *&raw mut Frame }
pub static mut NewINIFormat: i32 = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn NewINIFormat_get_mut() -> &'static mut i32 { &mut *&raw mut NewINIFormat }
pub static mut Debug_Force_Crash: bool = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_get_mut() -> &'static mut bool { &mut *&raw mut Debug_Force_Crash }
pub static mut Aircraft: AircraftList = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Aircraft_get_mut() -> &'static mut AircraftList { &mut *&raw mut Aircraft }
pub static mut TemplateTypes: TemplateTypeList = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn TemplateTypes_get_mut() -> &'static mut TemplateTypeList { &mut *&raw mut TemplateTypes }
pub static mut MapTriggers: TriggerList = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn MapTriggers_get_mut() -> &'static mut TriggerList { &mut *&raw mut MapTriggers }
pub static mut Layer: [LayerClass; 4] = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Layer_get_mut() -> &'static mut [LayerClass; 4] { &mut *&raw mut Layer }
