use std::ffi::{c_char, c_void};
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
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MissionType = c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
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
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_VERY_SLOW: MPHType = 5;
pub const MPHType_MPH_KINDA_SLOW: MPHType = 6;
pub const MPHType_MPH_SLOW: MPHType = 8;
pub const MPHType_MPH_SLOW_ISH: MPHType = 10;
pub const MPHType_MPH_MEDIUM_SLOW: MPHType = 12;
pub const MPHType_MPH_MEDIUM: MPHType = 18;
pub const MPHType_MPH_MEDIUM_FAST: MPHType = 30;
pub const MPHType_MPH_MEDIUM_FASTER: MPHType = 35;
pub const MPHType_MPH_FAST: MPHType = 40;
pub const MPHType_MPH_ROCKET: MPHType = 60;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
pub type VesselType = c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_COUNT: VesselType = 5;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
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
pub unsafe fn operator_inc_0(n: *mut VesselType) -> VesselType {
    (*n) = ((((*n) as i32) + (1)) as VesselType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut VesselType, mut _a1: i32) -> VesselType {
    let mut old: VesselType = (*n);
    (*n) = ((((*n) as i32) + (1)) as VesselType);
    return old;
}
pub unsafe fn operator_add_2(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) + (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_add_3(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) + (f2)) & (255)) as DirType);
}
pub unsafe fn Cell_Coord_4(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
pub unsafe fn Random_Pick_5(mut a: DirType, mut b: DirType) -> DirType {
    return ((((a as i32) + (b as i32)) / (2)) as DirType);
}
pub unsafe fn calcx_6(mut param1: i16, mut distance: i16) -> i32 {
    let mut value: i32 = (((param1 as i16) as i32) * (distance as i32));
    let mut shifted: u32 = ((value as u32) << (1));
    let mut chunk: i16 = ((((shifted) >> (8)) & (65535_u32)) as i16);
    return (chunk as i32);
}
pub unsafe fn calcy_7(mut param1: i16, mut distance: i16) -> i32 {
    return -(unsafe { calcx_6(param1, distance) });
}
pub unsafe fn Normal_Move_Point_8(x: *mut i16, y: *mut i16, mut dir: DirType, mut distance: u16) {
    let mut sin_table: *const c_char = ((&(*SinTable_10_get_mut())[(0) as usize] as *const u8) as *const u8
        as *const c_char);
    let mut cos_table: *const c_char =
        ((&(*CosTable_9_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *const c_char);
    {
        let mut __tmp_0 = (unsafe {
            calcx_6(
                ((*cos_table.offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_0) as i16
    };
    {
        let mut __tmp_1 = (unsafe {
            calcy_7(
                ((((*sin_table.offset((dir) as isize)) as i32) / (2)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_1) as i16
    };
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_9_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_9_SyncCell<T> {}
unsafe impl<T> Send for CosTable_9_SyncCell<T> {}

unsafe fn __static_init_CosTable_9() -> CosTable_9_SyncCell<[u8; 256]> {
    CosTable_9_SyncCell(unsafe { 
    [
        0_u8, 3_u8, 6_u8, 9_u8, 12_u8, 15_u8, 18_u8, 21_u8, 24_u8, 27_u8, 30_u8, 33_u8, 36_u8,
        39_u8, 42_u8, 45_u8, 48_u8, 51_u8, 54_u8, 57_u8, 59_u8, 62_u8, 65_u8, 67_u8, 70_u8, 73_u8,
        75_u8, 78_u8, 80_u8, 82_u8, 85_u8, 87_u8, 89_u8, 91_u8, 94_u8, 96_u8, 98_u8, 100_u8,
        101_u8, 103_u8, 105_u8, 107_u8, 108_u8, 110_u8, 111_u8, 113_u8, 114_u8, 116_u8, 117_u8,
        118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 123_u8, 124_u8, 125_u8, 125_u8, 126_u8,
        126_u8, 126_u8, 126_u8, 126_u8, 127_u8, 126_u8, 126_u8, 126_u8, 126_u8, 126_u8, 125_u8,
        125_u8, 124_u8, 123_u8, 123_u8, 122_u8, 121_u8, 120_u8, 119_u8, 118_u8, 117_u8, 116_u8,
        114_u8, 113_u8, 112_u8, 110_u8, 108_u8, 107_u8, 105_u8, 103_u8, 102_u8, 100_u8, 98_u8,
        96_u8, 94_u8, 91_u8, 89_u8, 87_u8, 85_u8, 82_u8, 80_u8, 78_u8, 75_u8, 73_u8, 70_u8, 67_u8,
        65_u8, 62_u8, 59_u8, 57_u8, 54_u8, 51_u8, 48_u8, 45_u8, 42_u8, 39_u8, 36_u8, 33_u8, 30_u8,
        27_u8, 24_u8, 21_u8, 18_u8, 15_u8, 12_u8, 9_u8, 6_u8, 3_u8, 0_u8, 253_u8, 250_u8, 247_u8,
        244_u8, 241_u8, 238_u8, 235_u8, 232_u8, 229_u8, 226_u8, 223_u8, 220_u8, 217_u8, 214_u8,
        211_u8, 208_u8, 205_u8, 202_u8, 199_u8, 197_u8, 194_u8, 191_u8, 189_u8, 186_u8, 183_u8,
        181_u8, 178_u8, 176_u8, 174_u8, 171_u8, 169_u8, 167_u8, 165_u8, 162_u8, 160_u8, 158_u8,
        156_u8, 154_u8, 153_u8, 151_u8, 149_u8, 148_u8, 146_u8, 145_u8, 143_u8, 142_u8, 140_u8,
        139_u8, 138_u8, 137_u8, 136_u8, 135_u8, 134_u8, 133_u8, 133_u8, 132_u8, 131_u8, 131_u8,
        130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8,
        131_u8, 131_u8, 132_u8, 133_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8,
        140_u8, 142_u8, 143_u8, 144_u8, 146_u8, 148_u8, 149_u8, 151_u8, 153_u8, 154_u8, 156_u8,
        158_u8, 160_u8, 162_u8, 165_u8, 167_u8, 169_u8, 171_u8, 174_u8, 176_u8, 178_u8, 181_u8,
        183_u8, 186_u8, 189_u8, 191_u8, 194_u8, 197_u8, 199_u8, 202_u8, 205_u8, 208_u8, 211_u8,
        214_u8, 217_u8, 220_u8, 223_u8, 226_u8, 229_u8, 232_u8, 235_u8, 238_u8, 241_u8, 244_u8,
        247_u8, 250_u8, 253_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static CosTable_9: std::sync::OnceLock<CosTable_9_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_9_get() -> &'static [u8; 256] {
    &CosTable_9.get_or_init(|| unsafe { __static_init_CosTable_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_9_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_9.get_or_init(|| unsafe { __static_init_CosTable_9() });
    &mut (*(cell as *const CosTable_9_SyncCell<[u8; 256]> as *mut CosTable_9_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_10_SyncCell<T> {}
unsafe impl<T> Send for SinTable_10_SyncCell<T> {}

unsafe fn __static_init_SinTable_10() -> SinTable_10_SyncCell<[u8; 256]> {
    SinTable_10_SyncCell(unsafe { 
    [
        127_u8, 126_u8, 126_u8, 126_u8, 126_u8, 126_u8, 125_u8, 125_u8, 124_u8, 123_u8, 123_u8,
        122_u8, 121_u8, 120_u8, 119_u8, 118_u8, 117_u8, 116_u8, 114_u8, 113_u8, 112_u8, 110_u8,
        108_u8, 107_u8, 105_u8, 103_u8, 102_u8, 100_u8, 98_u8, 96_u8, 94_u8, 91_u8, 89_u8, 87_u8,
        85_u8, 82_u8, 80_u8, 78_u8, 75_u8, 73_u8, 70_u8, 67_u8, 65_u8, 62_u8, 59_u8, 57_u8, 54_u8,
        51_u8, 48_u8, 45_u8, 42_u8, 39_u8, 36_u8, 33_u8, 30_u8, 27_u8, 24_u8, 21_u8, 18_u8, 15_u8,
        12_u8, 9_u8, 6_u8, 3_u8, 0_u8, 253_u8, 250_u8, 247_u8, 244_u8, 241_u8, 238_u8, 235_u8,
        232_u8, 229_u8, 226_u8, 223_u8, 220_u8, 217_u8, 214_u8, 211_u8, 208_u8, 205_u8, 202_u8,
        199_u8, 197_u8, 194_u8, 191_u8, 189_u8, 186_u8, 183_u8, 181_u8, 178_u8, 176_u8, 174_u8,
        171_u8, 169_u8, 167_u8, 165_u8, 162_u8, 160_u8, 158_u8, 156_u8, 154_u8, 153_u8, 151_u8,
        149_u8, 148_u8, 146_u8, 145_u8, 143_u8, 142_u8, 140_u8, 139_u8, 138_u8, 137_u8, 136_u8,
        135_u8, 134_u8, 133_u8, 133_u8, 132_u8, 131_u8, 131_u8, 130_u8, 130_u8, 130_u8, 130_u8,
        130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 131_u8, 131_u8, 132_u8, 133_u8,
        133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 142_u8, 143_u8, 144_u8,
        146_u8, 148_u8, 149_u8, 151_u8, 153_u8, 154_u8, 156_u8, 158_u8, 160_u8, 162_u8, 165_u8,
        167_u8, 169_u8, 171_u8, 174_u8, 176_u8, 178_u8, 181_u8, 183_u8, 186_u8, 189_u8, 191_u8,
        194_u8, 197_u8, 199_u8, 202_u8, 205_u8, 208_u8, 211_u8, 214_u8, 217_u8, 220_u8, 223_u8,
        226_u8, 229_u8, 232_u8, 235_u8, 238_u8, 241_u8, 244_u8, 247_u8, 250_u8, 253_u8, 0_u8, 3_u8,
        6_u8, 9_u8, 12_u8, 15_u8, 18_u8, 21_u8, 24_u8, 27_u8, 30_u8, 33_u8, 36_u8, 39_u8, 42_u8,
        45_u8, 48_u8, 51_u8, 54_u8, 57_u8, 59_u8, 62_u8, 65_u8, 67_u8, 70_u8, 73_u8, 75_u8, 78_u8,
        80_u8, 82_u8, 85_u8, 87_u8, 89_u8, 91_u8, 94_u8, 96_u8, 98_u8, 100_u8, 101_u8, 103_u8,
        105_u8, 107_u8, 108_u8, 110_u8, 111_u8, 113_u8, 114_u8, 116_u8, 117_u8, 118_u8, 119_u8,
        120_u8, 121_u8, 122_u8, 123_u8, 123_u8, 124_u8, 125_u8, 125_u8, 126_u8, 126_u8, 126_u8,
        126_u8, 126_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static SinTable_10: std::sync::OnceLock<SinTable_10_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_10_get() -> &'static [u8; 256] {
    &SinTable_10.get_or_init(|| unsafe { __static_init_SinTable_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_10_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_10.get_or_init(|| unsafe { __static_init_SinTable_10() });
    &mut (*(cell as *const SinTable_10_SyncCell<[u8; 256]> as *mut SinTable_10_SyncCell<[u8; 256]>)).0
}
pub unsafe fn _makepath_11(
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as c_char);
    (unsafe { cnc_strncat(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(cnc_strlen((path).cast_const()))).wrapping_sub(1_usize);
            cnc_strncat(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselClass {
    pub Type: VesselType,
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
}
pub type anon_13 = u32;
pub const anon_13_VESSEL_HEAP_CAPACITY: anon_13 = 32;
pub const anon_13_VESSEL_HEAP_SLOT: anon_13 = 768;
#[repr(C)]
#[derive(Copy, Clone)]
pub union VesselHeapStorage {
    pub Bytes: [u8; 24576],
    pub Alignment: *mut c_void,
}
impl Default for VesselHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: VesselHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut VesselTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut VesselTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut VesselTypeClass {
        if (((*this).ActiveCount) < (anon_13_VESSEL_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_13_VESSEL_HEAP_CAPACITY as i32)) {
                    'for_body: {
                        if !((*this).FreeFlag[(scan) as usize]) {
                            index = scan;
                            break 'loop_;
                        }
                    }
                    scan.postfix_inc();
                }
            }
            if ((index) != (-1_i32)) {
                (*this).ActiveCount.postfix_inc();
                (*this).FreeFlag[(index) as usize] = true;
                let mut pointer: *mut VesselTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<VesselTypeClass>() as i32)) as isize,
                    )) as *mut VesselTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut VesselTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<VesselTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_13_VESSEL_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    {
                        let mut slot: i32 = 0;
                        'loop_: while ((slot) < (oldcount)) {
                            'for_body: {
                                if (((*this).ActivePointers[(slot) as usize]) == (pointer)) {
                                    {
                                        let mut shift: i32 = slot;
                                        'loop__2: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body_2: {
                                                (*this).ActivePointers[(shift) as usize] = (*this)
                                                    .ActivePointers
                                                    [((shift) + (1)) as usize];
                                            }
                                            shift.postfix_inc();
                                        }
                                    }
                                    break 'loop_;
                                }
                            }
                            slot.postfix_inc();
                        }
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    // The flattened shipped base prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut is_sentient: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_footprint: bool,
        mut fullname: i32,
        mut name: *const c_char,
    ) {
        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);

        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((is_stealthy as u32));
        (&raw mut (*this).IsSelectable).write((is_selectable as u32));
        (&raw mut (*this).IsLegalTarget).write((is_legal_target as u32));
        (&raw mut (*this).IsInsignificant).write((is_insignificant as u32));
        (&raw mut (*this).IsImmune).write((is_immune as u32));
        (&raw mut (*this).IsSentient).write((is_sentient as u32));
        (&raw mut (*this).IsFootprint).write((is_footprint as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).DimensionData = std::ptr::null_mut();
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this.cast()) });
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    // The flattened shipped base prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub IsDoubleOwned: u32,
    pub IsInvisible: u32,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsRepairable: u32,
    pub IsCrew: u32,
    pub IsRemappable: u32,
    pub IsCloakable: u32,
    pub IsSelfHealing: u32,
    pub IsExploding: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
}
impl TechnoTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ininame: *const c_char,
        mut remap: RemapType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut secondaryoffset: i32,
        mut secondarylateral: i32,
        mut is_nominal: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_turret_equipped: bool,
        mut is_remappable: bool,
        mut is_footprint: bool,
        mut rotation: i32,
        mut speed: SpeedType,
        mut horizontaloffset: i32,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            rtti,
            id,
            true,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            is_footprint,
            name,
            ininame,
        );

        (&raw mut (*this).Remap).write(remap);
        (&raw mut (*this).IsDoubleOwned).write((false as u32));
        (&raw mut (*this).IsInvisible).write((false as u32));
        (&raw mut (*this).IsLeader).write((false as u32));
        (&raw mut (*this).IsScanner).write((false as u32));
        (&raw mut (*this).IsNominal).write((is_nominal as u32));
        (&raw mut (*this).IsTheater).write((is_theater as u32));
        (&raw mut (*this).IsTurretEquipped).write((is_turret_equipped as u32));
        (&raw mut (*this).IsRepairable).write((true as u32));
        (&raw mut (*this).IsCrew).write((false as u32));
        (&raw mut (*this).IsRemappable).write((is_remappable as u32));
        (&raw mut (*this).IsCloakable).write((false as u32));
        (&raw mut (*this).IsSelfHealing).write((false as u32));
        (&raw mut (*this).IsExploding).write((false as u32));
        (&raw mut (*this).MZone).write(MZoneType_MZONE_NORMAL);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0);
        (&raw mut (*this).SightRange).write(0);
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).Level).write((-1_i32 as u32));
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0);
        (&raw mut (*this).Reward).write(0);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Speed).write(speed);
        (&raw mut (*this).MaxAmmo).write(-1_i32);
        (&raw mut (*this).Ownable).write(0);
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Rotation).write(rotation);
        (&raw mut (*this).ROT).write(0);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null());
        (&raw mut (*this).HorizontalOffset).write(horizontaloffset);
        (&raw mut (*this).VerticalOffset).write(verticaloffset);
        (&raw mut (*this).PrimaryOffset).write(primaryoffset);
        (&raw mut (*this).PrimaryLateral).write(primarylateral);
        (&raw mut (*this).SecondaryOffset).write(secondaryoffset);
        (&raw mut (*this).SecondaryLateral).write(secondarylateral);
        (&raw mut (*this).Points).write(0);
    }
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return (*this).CameoData;
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VesselTypeClass {
    // The flattened shipped base prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
    pub Remap: RemapType,
    pub IsDoubleOwned: u32,
    pub IsInvisible: u32,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsRepairable: u32,
    pub IsCrew: u32,
    pub IsRemappable: u32,
    pub IsCloakable: u32,
    pub IsSelfHealing: u32,
    pub IsExploding: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub IsPieceOfEight: u32,
    pub Type: VesselType,
    pub TurretOffset: i8,
    pub Mission: MissionType,
    pub Explosion: AnimType,
    pub MaxSize: i32,
}
impl VesselTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut type_: VesselType,
        mut name: i32,
        mut ininame: *const c_char,
        mut exp: AnimType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut secondaryoffset: i32,
        mut secondarylateral: i32,
        mut is_eight: bool,
        mut is_nominal: bool,
        mut is_turret_equipped: bool,
        mut rotation: i32,
        mut toffset: i32,
    ) {
        TechnoTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_VESSELTYPE,
            type_ as i32,
            name,
            ininame,
            RemapType_REMAP_NORMAL,
            verticaloffset,
            primaryoffset,
            primarylateral,
            secondaryoffset,
            secondarylateral,
            is_nominal,
            false,
            true,
            true,
            false,
            false,
            false,
            is_turret_equipped,
            true,
            true,
            rotation,
            SpeedType_SPEED_FLOAT,
            0,
        );

        (&raw mut (*this).IsPieceOfEight).write((is_eight as u32));
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).TurretOffset).write((toffset as i8));
        (&raw mut (*this).Mission).write(MissionType_MISSION_GUARD);
        (&raw mut (*this).Explosion).write(exp);
        (&raw mut (*this).MaxSize).write(0);
        (*this).IsCrew = (false as u32);
        (*this).Speed = SpeedType_SPEED_FLOAT;
        (*this).IsScanner = (true as u32);
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*VesselTypes_14_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*VesselTypes_14_get_mut()),
                (pointer as *mut VesselTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*VesselTypes_14_get_mut()))
                as *mut VesselTypeClass;
            if !__p.is_null() {
                *__p = *VesselSubmarine_24_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*VesselTypes_14_get_mut()))
                as *mut VesselTypeClass;
            if !__p.is_null() {
                *__p = *VesselDestroyer_25_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*VesselTypes_14_get_mut()))
                as *mut VesselTypeClass;
            if !__p.is_null() {
                *__p = *VesselCruiser_26_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*VesselTypes_14_get_mut()))
                as *mut VesselTypeClass;
            if !__p.is_null() {
                *__p = *VesselTransport_27_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*VesselTypes_14_get_mut()))
                as *mut VesselTypeClass;
            if !__p.is_null() {
                *__p = *VesselPTBoat_28_get_mut();
            }
        }
    }
pub unsafe fn As_Reference(mut type_: VesselType) -> *mut VesselTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*VesselTypes_14_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let mut __p: *mut VesselClass = Box::leak(Box::new(std::mem::zeroed()));
            VesselClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut unit: *mut VesselClass = {
            let mut __p: *mut VesselClass = Box::leak(Box::new(std::mem::zeroed()));
            VesselClass::construct(__p, (*this).Type, house);
            __p
        };
        if !((unit).is_null()) {
            return (unsafe {
                VesselClass::Unlimbo(
                    &raw mut (*unit),
                    (unsafe { Cell_Coord_4(cell) }),
                    (unsafe { Random_Pick_5(DirType_DIR_N, DirType_DIR_MAX) }),
                )
            });
        }
        {
            let mut __p = unit;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (false);
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 48;
        (*height) = 48;
    }
pub unsafe fn One_Time() {
        {
            let mut index: VesselType = VesselType_VESSEL_FIRST;
            'loop_: while ((index as i32) < (VesselType_VESSEL_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    let uclass: *const VesselTypeClass =
                        (unsafe { VesselTypeClass::As_Reference(index) });
                    if (((*uclass).Level) != (-1_i32 as u32)) {
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([CrtArg::Str(unsafe {
                                    ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                                })]),
                            )
                        });
                        (unsafe {
                            _makepath_11(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (buffer.as_mut_ptr()).cast_const(),
                                c".SHP".as_ptr(),
                            )
                        });
                        (*(&raw const (*uclass).CameoData).cast_mut()) =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    }
                    (unsafe {
                        _makepath_11(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (unsafe { ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast()) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).ImageData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (*(&raw const (*uclass).MaxSize).cast_mut()) = 26;
                }
                (unsafe {
                    let _n: *mut VesselType = &mut index;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
    }
pub unsafe fn Turret_Adjust(this: *const Self, mut dir: DirType, x: *mut i32, y: *mut i32) {
        let mut xx: i16 = ((*x) as i16);
        let mut yy: i16 = ((*y) as i16);
        'switch: {
            match { ((*this).Type as i32) } {
                __v if __v == (VesselType_VESSEL_CA as i32) => {
                    (unsafe { Normal_Move_Point_8(&mut xx, &mut yy, dir, 22_u16) });
                    (*x) = (xx as i32);
                    (*y) = ((yy as i32) - (4));
                    break 'switch;
                }
                __v if __v == (VesselType_VESSEL_PT as i32) => {
                    (unsafe { Normal_Move_Point_8(&mut xx, &mut yy, dir, 14_u16) });
                    (*x) = (xx as i32);
                    (*y) = ((yy as i32) + (1));
                    break 'switch;
                }
                __v if __v == (VesselType_VESSEL_DD as i32) => {
                    (unsafe {
                        Normal_Move_Point_8(
                            &mut xx,
                            &mut yy,
                            (unsafe {
                                let _f1: DirType = dir;
                                operator_add_2(_f1, DirType_DIR_S)
                            }),
                            8_u16,
                        )
                    });
                    (*x) = (xx as i32);
                    (*y) = ((yy as i32) - (4));
                    break 'switch;
                }
                _ => {}
            }
        };
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (&(*_ship_30_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> VesselType {
        if !((name).is_null()) {
            {
                let mut classid: VesselType = VesselType_VESSEL_FIRST;
                'loop_: while ((classid as i32) < (VesselType_VESSEL_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_31(
                                ((*(unsafe { VesselTypeClass::As_Reference(classid) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (classid);
                        }
                    }
                    (unsafe {
                        let _n: *mut VesselType = &mut classid;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
        return (VesselType_VESSEL_NONE);
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return (unsafe { TechnoTypeClass::Max_Passengers(this.cast()) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselSubmarine_24_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselSubmarine_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselSubmarine_24_SyncCell<T> {}
unsafe impl<T> Send for VesselSubmarine_24_SyncCell<T> {}

unsafe fn __static_init_VesselSubmarine_24() -> VesselSubmarine_24_SyncCell<VesselTypeClass> {
    VesselSubmarine_24_SyncCell(unsafe { 
        {
            let mut __v: VesselTypeClass = std::mem::zeroed();
            VesselTypeClass::construct(
                &raw mut __v,
                VesselType_VESSEL_SS,
                379,
                c"SS".as_ptr(),
                AnimType_ANIM_FBALL1,
                0,
                0,
                0,
                0,
                0,
                false,
                true,
                false,
                8,
                14,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselSubmarine_24: std::sync::OnceLock<VesselSubmarine_24_SyncCell<VesselTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselSubmarine_24_get() -> &'static VesselTypeClass {
    &VesselSubmarine_24.get_or_init(|| unsafe { __static_init_VesselSubmarine_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselSubmarine_24_get_mut() -> &'static mut VesselTypeClass {
    let cell = VesselSubmarine_24.get_or_init(|| unsafe { __static_init_VesselSubmarine_24() });
    &mut (*(cell as *const VesselSubmarine_24_SyncCell<VesselTypeClass> as *mut VesselSubmarine_24_SyncCell<VesselTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselDestroyer_25_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselDestroyer_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselDestroyer_25_SyncCell<T> {}
unsafe impl<T> Send for VesselDestroyer_25_SyncCell<T> {}

unsafe fn __static_init_VesselDestroyer_25() -> VesselDestroyer_25_SyncCell<VesselTypeClass> {
    VesselDestroyer_25_SyncCell(unsafe { 
        {
            let mut __v: VesselTypeClass = std::mem::zeroed();
            VesselTypeClass::construct(
                &raw mut __v,
                VesselType_VESSEL_DD,
                380,
                c"DD".as_ptr(),
                AnimType_ANIM_FBALL1,
                0,
                0,
                0,
                0,
                0,
                false,
                true,
                true,
                8,
                14,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselDestroyer_25: std::sync::OnceLock<VesselDestroyer_25_SyncCell<VesselTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselDestroyer_25_get() -> &'static VesselTypeClass {
    &VesselDestroyer_25.get_or_init(|| unsafe { __static_init_VesselDestroyer_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselDestroyer_25_get_mut() -> &'static mut VesselTypeClass {
    let cell = VesselDestroyer_25.get_or_init(|| unsafe { __static_init_VesselDestroyer_25() });
    &mut (*(cell as *const VesselDestroyer_25_SyncCell<VesselTypeClass> as *mut VesselDestroyer_25_SyncCell<VesselTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselCruiser_26_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselCruiser_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselCruiser_26_SyncCell<T> {}
unsafe impl<T> Send for VesselCruiser_26_SyncCell<T> {}

unsafe fn __static_init_VesselCruiser_26() -> VesselCruiser_26_SyncCell<VesselTypeClass> {
    VesselCruiser_26_SyncCell(unsafe { 
        {
            let mut __v: VesselTypeClass = std::mem::zeroed();
            VesselTypeClass::construct(
                &raw mut __v,
                VesselType_VESSEL_CA,
                381,
                c"CA".as_ptr(),
                AnimType_ANIM_FBALL1,
                0,
                0,
                0,
                0,
                0,
                false,
                true,
                true,
                8,
                14,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselCruiser_26: std::sync::OnceLock<VesselCruiser_26_SyncCell<VesselTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselCruiser_26_get() -> &'static VesselTypeClass {
    &VesselCruiser_26.get_or_init(|| unsafe { __static_init_VesselCruiser_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselCruiser_26_get_mut() -> &'static mut VesselTypeClass {
    let cell = VesselCruiser_26.get_or_init(|| unsafe { __static_init_VesselCruiser_26() });
    &mut (*(cell as *const VesselCruiser_26_SyncCell<VesselTypeClass> as *mut VesselCruiser_26_SyncCell<VesselTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselTransport_27_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselTransport_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselTransport_27_SyncCell<T> {}
unsafe impl<T> Send for VesselTransport_27_SyncCell<T> {}

unsafe fn __static_init_VesselTransport_27() -> VesselTransport_27_SyncCell<VesselTypeClass> {
    VesselTransport_27_SyncCell(unsafe { 
        {
            let mut __v: VesselTypeClass = std::mem::zeroed();
            VesselTypeClass::construct(
                &raw mut __v,
                VesselType_VESSEL_TRANSPORT,
                382,
                c"LST".as_ptr(),
                AnimType_ANIM_FBALL1,
                0,
                0,
                0,
                0,
                0,
                false,
                true,
                false,
                0,
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselTransport_27: std::sync::OnceLock<VesselTransport_27_SyncCell<VesselTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselTransport_27_get() -> &'static VesselTypeClass {
    &VesselTransport_27.get_or_init(|| unsafe { __static_init_VesselTransport_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselTransport_27_get_mut() -> &'static mut VesselTypeClass {
    let cell = VesselTransport_27.get_or_init(|| unsafe { __static_init_VesselTransport_27() });
    &mut (*(cell as *const VesselTransport_27_SyncCell<VesselTypeClass> as *mut VesselTransport_27_SyncCell<VesselTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselPTBoat_28_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselPTBoat_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselPTBoat_28_SyncCell<T> {}
unsafe impl<T> Send for VesselPTBoat_28_SyncCell<T> {}

unsafe fn __static_init_VesselPTBoat_28() -> VesselPTBoat_28_SyncCell<VesselTypeClass> {
    VesselPTBoat_28_SyncCell(unsafe { 
        {
            let mut __v: VesselTypeClass = std::mem::zeroed();
            VesselTypeClass::construct(
                &raw mut __v,
                VesselType_VESSEL_PT,
                383,
                c"PT".as_ptr(),
                AnimType_ANIM_FBALL1,
                0,
                0,
                0,
                0,
                0,
                false,
                true,
                true,
                8,
                14,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselPTBoat_28: std::sync::OnceLock<VesselPTBoat_28_SyncCell<VesselTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselPTBoat_28_get() -> &'static VesselTypeClass {
    &VesselPTBoat_28.get_or_init(|| unsafe { __static_init_VesselPTBoat_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselPTBoat_28_get_mut() -> &'static mut VesselTypeClass {
    let cell = VesselPTBoat_28.get_or_init(|| unsafe { __static_init_VesselPTBoat_28() });
    &mut (*(cell as *const VesselPTBoat_28_SyncCell<VesselTypeClass> as *mut VesselPTBoat_28_SyncCell<VesselTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _ship_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _ship_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _ship_30_SyncCell<T> {}
unsafe impl<T> Send for _ship_30_SyncCell<T> {}

unsafe fn __static_init__ship_30() -> _ship_30_SyncCell<[i16; 17]> {
    _ship_30_SyncCell(unsafe { 
    [
        (-3_i32 as i16),
        (-2_i32 as i16),
        (-1_i32 as i16),
        1_i16,
        2_i16,
        3_i16,
        (-128_i32 as i16),
        (-((128) + (1)) as i16),
        (-((128) - (1)) as i16),
        (-((128) + (2)) as i16),
        (-((128) - (2)) as i16),
        (128 as i16),
        (((128) + (1)) as i16),
        (((128) - (1)) as i16),
        (((128) + (2)) as i16),
        (((128) - (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _ship_30: std::sync::OnceLock<_ship_30_SyncCell<[i16; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _ship_30_get() -> &'static [i16; 17] {
    &_ship_30.get_or_init(|| unsafe { __static_init__ship_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _ship_30_get_mut() -> &'static mut [i16; 17] {
    let cell = _ship_30.get_or_init(|| unsafe { __static_init__ship_30() });
    &mut (*(cell as *const _ship_30_SyncCell<[i16; 17]> as *mut _ship_30_SyncCell<[i16; 17]>)).0
}

impl VesselClass {
pub unsafe fn construct(this: *mut Self, mut type_: VesselType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*VdataCreateCalls_15_get_mut());
        if ((index) < (32)) {
            (*VdataCreateType_16_get_mut())
                [(index) as usize] = (type_ as i32);
            (*VdataCreateHouse_17_get_mut())
                [(index) as usize] = (house as i32);
        }
        (*VdataCreateCalls_15_get_mut()).postfix_inc();
    }
pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*VdataUnlimboCalls_18_get_mut());
        if ((index) < (32)) {
            (*VdataUnlimboType_19_get_mut())
                [(index) as usize] = ((*this).Type as i32);
            (*VdataUnlimboCoord_20_get_mut())
                [(index) as usize] = (pos as u32);
            (*VdataUnlimboDir_21_get_mut())
                [(index) as usize] = (dir as i32);
        }
        (*VdataUnlimboCalls_18_get_mut()).postfix_inc();
        return (true);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VesselTypes_14_SyncCell<T>(T);
impl<T> std::ops::Deref for VesselTypes_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VesselTypes_14_SyncCell<T> {}
unsafe impl<T> Send for VesselTypes_14_SyncCell<T> {}

unsafe fn __static_init_VesselTypes_14() -> VesselTypes_14_SyncCell<TFixedIHeapClass> {
    VesselTypes_14_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VesselTypes_14: std::sync::OnceLock<VesselTypes_14_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_14_get() -> &'static TFixedIHeapClass {
    &VesselTypes_14.get_or_init(|| unsafe { __static_init_VesselTypes_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VesselTypes_14_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = VesselTypes_14.get_or_init(|| unsafe { __static_init_VesselTypes_14() });
    &mut (*(cell as *const VesselTypes_14_SyncCell<TFixedIHeapClass> as *mut VesselTypes_14_SyncCell<TFixedIHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataCreateCalls_15_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataCreateCalls_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataCreateCalls_15_SyncCell<T> {}
unsafe impl<T> Send for VdataCreateCalls_15_SyncCell<T> {}

unsafe fn __static_init_VdataCreateCalls_15() -> VdataCreateCalls_15_SyncCell<i32> {
    VdataCreateCalls_15_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static VdataCreateCalls_15: std::sync::OnceLock<VdataCreateCalls_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataCreateCalls_15_get() -> &'static i32 {
    &VdataCreateCalls_15.get_or_init(|| unsafe { __static_init_VdataCreateCalls_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataCreateCalls_15_get_mut() -> &'static mut i32 {
    let cell = VdataCreateCalls_15.get_or_init(|| unsafe { __static_init_VdataCreateCalls_15() });
    &mut (*(cell as *const VdataCreateCalls_15_SyncCell<i32> as *mut VdataCreateCalls_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataCreateType_16_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataCreateType_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataCreateType_16_SyncCell<T> {}
unsafe impl<T> Send for VdataCreateType_16_SyncCell<T> {}

unsafe fn __static_init_VdataCreateType_16() -> VdataCreateType_16_SyncCell<[i32; 32]> {
    VdataCreateType_16_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static VdataCreateType_16: std::sync::OnceLock<VdataCreateType_16_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataCreateType_16_get() -> &'static [i32; 32] {
    &VdataCreateType_16.get_or_init(|| unsafe { __static_init_VdataCreateType_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataCreateType_16_get_mut() -> &'static mut [i32; 32] {
    let cell = VdataCreateType_16.get_or_init(|| unsafe { __static_init_VdataCreateType_16() });
    &mut (*(cell as *const VdataCreateType_16_SyncCell<[i32; 32]> as *mut VdataCreateType_16_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataCreateHouse_17_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataCreateHouse_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataCreateHouse_17_SyncCell<T> {}
unsafe impl<T> Send for VdataCreateHouse_17_SyncCell<T> {}

unsafe fn __static_init_VdataCreateHouse_17() -> VdataCreateHouse_17_SyncCell<[i32; 32]> {
    VdataCreateHouse_17_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static VdataCreateHouse_17: std::sync::OnceLock<VdataCreateHouse_17_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataCreateHouse_17_get() -> &'static [i32; 32] {
    &VdataCreateHouse_17.get_or_init(|| unsafe { __static_init_VdataCreateHouse_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataCreateHouse_17_get_mut() -> &'static mut [i32; 32] {
    let cell = VdataCreateHouse_17.get_or_init(|| unsafe { __static_init_VdataCreateHouse_17() });
    &mut (*(cell as *const VdataCreateHouse_17_SyncCell<[i32; 32]> as *mut VdataCreateHouse_17_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataUnlimboCalls_18_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataUnlimboCalls_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataUnlimboCalls_18_SyncCell<T> {}
unsafe impl<T> Send for VdataUnlimboCalls_18_SyncCell<T> {}

unsafe fn __static_init_VdataUnlimboCalls_18() -> VdataUnlimboCalls_18_SyncCell<i32> {
    VdataUnlimboCalls_18_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static VdataUnlimboCalls_18: std::sync::OnceLock<VdataUnlimboCalls_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboCalls_18_get() -> &'static i32 {
    &VdataUnlimboCalls_18.get_or_init(|| unsafe { __static_init_VdataUnlimboCalls_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboCalls_18_get_mut() -> &'static mut i32 {
    let cell = VdataUnlimboCalls_18.get_or_init(|| unsafe { __static_init_VdataUnlimboCalls_18() });
    &mut (*(cell as *const VdataUnlimboCalls_18_SyncCell<i32> as *mut VdataUnlimboCalls_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataUnlimboType_19_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataUnlimboType_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataUnlimboType_19_SyncCell<T> {}
unsafe impl<T> Send for VdataUnlimboType_19_SyncCell<T> {}

unsafe fn __static_init_VdataUnlimboType_19() -> VdataUnlimboType_19_SyncCell<[i32; 32]> {
    VdataUnlimboType_19_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static VdataUnlimboType_19: std::sync::OnceLock<VdataUnlimboType_19_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboType_19_get() -> &'static [i32; 32] {
    &VdataUnlimboType_19.get_or_init(|| unsafe { __static_init_VdataUnlimboType_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboType_19_get_mut() -> &'static mut [i32; 32] {
    let cell = VdataUnlimboType_19.get_or_init(|| unsafe { __static_init_VdataUnlimboType_19() });
    &mut (*(cell as *const VdataUnlimboType_19_SyncCell<[i32; 32]> as *mut VdataUnlimboType_19_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataUnlimboCoord_20_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataUnlimboCoord_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataUnlimboCoord_20_SyncCell<T> {}
unsafe impl<T> Send for VdataUnlimboCoord_20_SyncCell<T> {}

unsafe fn __static_init_VdataUnlimboCoord_20() -> VdataUnlimboCoord_20_SyncCell<[u32; 32]> {
    VdataUnlimboCoord_20_SyncCell(unsafe {  [0_u32; 32] 
    })
}

/// The static, initialised exactly once.
pub static VdataUnlimboCoord_20: std::sync::OnceLock<VdataUnlimboCoord_20_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboCoord_20_get() -> &'static [u32; 32] {
    &VdataUnlimboCoord_20.get_or_init(|| unsafe { __static_init_VdataUnlimboCoord_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboCoord_20_get_mut() -> &'static mut [u32; 32] {
    let cell = VdataUnlimboCoord_20.get_or_init(|| unsafe { __static_init_VdataUnlimboCoord_20() });
    &mut (*(cell as *const VdataUnlimboCoord_20_SyncCell<[u32; 32]> as *mut VdataUnlimboCoord_20_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataUnlimboDir_21_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataUnlimboDir_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataUnlimboDir_21_SyncCell<T> {}
unsafe impl<T> Send for VdataUnlimboDir_21_SyncCell<T> {}

unsafe fn __static_init_VdataUnlimboDir_21() -> VdataUnlimboDir_21_SyncCell<[i32; 32]> {
    VdataUnlimboDir_21_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static VdataUnlimboDir_21: std::sync::OnceLock<VdataUnlimboDir_21_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboDir_21_get() -> &'static [i32; 32] {
    &VdataUnlimboDir_21.get_or_init(|| unsafe { __static_init_VdataUnlimboDir_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataUnlimboDir_21_get_mut() -> &'static mut [i32; 32] {
    let cell = VdataUnlimboDir_21.get_or_init(|| unsafe { __static_init_VdataUnlimboDir_21() });
    &mut (*(cell as *const VdataUnlimboDir_21_SyncCell<[i32; 32]> as *mut VdataUnlimboDir_21_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VdataDeleteCalls_22_SyncCell<T>(T);
impl<T> std::ops::Deref for VdataDeleteCalls_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VdataDeleteCalls_22_SyncCell<T> {}
unsafe impl<T> Send for VdataDeleteCalls_22_SyncCell<T> {}

unsafe fn __static_init_VdataDeleteCalls_22() -> VdataDeleteCalls_22_SyncCell<i32> {
    VdataDeleteCalls_22_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static VdataDeleteCalls_22: std::sync::OnceLock<VdataDeleteCalls_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VdataDeleteCalls_22_get() -> &'static i32 {
    &VdataDeleteCalls_22.get_or_init(|| unsafe { __static_init_VdataDeleteCalls_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VdataDeleteCalls_22_get_mut() -> &'static mut i32 {
    let cell = VdataDeleteCalls_22.get_or_init(|| unsafe { __static_init_VdataDeleteCalls_22() });
    &mut (*(cell as *const VdataDeleteCalls_22_SyncCell<i32> as *mut VdataDeleteCalls_22_SyncCell<i32>)).0
}

pub unsafe fn stricmp_31(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*a) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default)]
pub struct WeaponTypeClass;
#[derive(Clone, Copy, Default)]
pub struct Rect;
pub unsafe fn __cpp2rust_init_globals() {
    *VesselSubmarine_24_get();
    *VesselDestroyer_25_get();
    *VesselCruiser_26_get();
    *VesselTransport_27_get();
    *VesselPTBoat_28_get();
    *VesselTypes_14_get();
    *VdataCreateCalls_15_get();
    *VdataCreateType_16_get();
    *VdataCreateHouse_17_get();
    *VdataUnlimboCalls_18_get();
    *VdataUnlimboType_19_get();
    *VdataUnlimboCoord_20_get();
    *VdataUnlimboDir_21_get();
    *VdataDeleteCalls_22_get();
}
