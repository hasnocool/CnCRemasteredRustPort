use std::ffi::{c_char};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
pub type BulletType = c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_SNIPER: BulletType = 0;
pub const BulletType_BULLET_BULLET: BulletType = 1;
pub const BulletType_BULLET_APDS: BulletType = 2;
pub const BulletType_BULLET_HE: BulletType = 3;
pub const BulletType_BULLET_SSM: BulletType = 4;
pub const BulletType_BULLET_SSM2: BulletType = 5;
pub const BulletType_BULLET_SAM: BulletType = 6;
pub const BulletType_BULLET_TOW: BulletType = 7;
pub const BulletType_BULLET_FLAME: BulletType = 8;
pub const BulletType_BULLET_CHEMSPRAY: BulletType = 9;
pub const BulletType_BULLET_NAPALM: BulletType = 10;
pub const BulletType_BULLET_GRENADE: BulletType = 11;
pub const BulletType_BULLET_LASER: BulletType = 12;
pub const BulletType_BULLET_NUKE_UP: BulletType = 13;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 14;
pub const BulletType_BULLET_HONEST_JOHN: BulletType = 15;
pub const BulletType_BULLET_SPREADFIRE: BulletType = 16;
pub const BulletType_BULLET_HEADBUTT: BulletType = 17;
pub const BulletType_BULLET_TREXBITE: BulletType = 18;
pub const BulletType_BULLET_COUNT: BulletType = 19;
pub type FireErrorType = u8;
pub const FireErrorType_FIRE_OK: FireErrorType = 0;
pub const FireErrorType_FIRE_AMMO: FireErrorType = 1;
pub const FireErrorType_FIRE_FACING: FireErrorType = 2;
pub const FireErrorType_FIRE_REARM: FireErrorType = 3;
pub const FireErrorType_FIRE_ROTATING: FireErrorType = 4;
pub const FireErrorType_FIRE_ILLEGAL: FireErrorType = 5;
pub const FireErrorType_FIRE_CANT: FireErrorType = 6;
pub const FireErrorType_FIRE_MOVING: FireErrorType = 7;
pub const FireErrorType_FIRE_RANGE: FireErrorType = 8;
pub const FireErrorType_FIRE_CLOAKED: FireErrorType = 9;
pub const FireErrorType_FIRE_BUSY: FireErrorType = 10;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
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
pub type DirType = u8;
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
pub const DirType_DIR_MAX: DirType = 254;
pub unsafe fn operator_add_0(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) + (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_add_1(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) + (f2)) & (255)) as DirType);
}
pub unsafe fn operator_sub_2(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) - (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_sub_3(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) - (f2)) & (255)) as DirType);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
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
pub unsafe fn Dir_Facing_8(mut facing: DirType) -> FacingType {
    return ((((((unsafe {
        let _f1: DirType = facing;
        operator_add_1(_f1, 16)
    }) as u8) as i32)
        & (255))
        >> (5)) as FacingType);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pixel2Lepton_9_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_9_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_9() -> Pixel2Lepton_9_SyncCell<[u8; 24]> {
    Pixel2Lepton_9_SyncCell(unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]

    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_9: std::sync::OnceLock<Pixel2Lepton_9_SyncCell<[u8; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_9_get() -> &'static [u8; 24] {
    &Pixel2Lepton_9.get_or_init(|| unsafe { __static_init_Pixel2Lepton_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_9_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_9.get_or_init(|| unsafe { __static_init_Pixel2Lepton_9() });
    &mut (*(cell as *const Pixel2Lepton_9_SyncCell<[u8; 24]> as *mut Pixel2Lepton_9_SyncCell<[u8; 24]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32_10_SyncCell<T> {}
unsafe impl<T> Send for Facing32_10_SyncCell<T> {}

unsafe fn __static_init_Facing32_10() -> Facing32_10_SyncCell<[u8; 256]> {
    Facing32_10_SyncCell(unsafe {
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
        12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
        13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8,
        15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
        16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8,
        17_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8, 19_u8,
        19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 21_u8, 21_u8,
        21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8, 23_u8, 23_u8, 23_u8,
        23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8, 24_u8, 24_u8, 24_u8, 25_u8,
        25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8,
        27_u8, 27_u8, 27_u8, 27_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8,
        29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
        30_u8, 30_u8, 30_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static Facing32_10: std::sync::OnceLock<Facing32_10_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32_10_get() -> &'static [u8; 256] {
    &Facing32_10.get_or_init(|| unsafe { __static_init_Facing32_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32_10_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32_10.get_or_init(|| unsafe { __static_init_Facing32_10() });
    &mut (*(cell as *const Facing32_10_SyncCell<[u8; 256]> as *mut Facing32_10_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Facing_To_32_11(mut facing: DirType) -> i32 {
    return ((*Facing32_10_get_mut())[(facing) as usize]
        as i32);
}
pub unsafe fn Fixed_To_Cardinal_12(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Desired_Facing256_13(
    mut srcx: i32,
    mut srcy: i32,
    mut dstx: i32,
    mut dsty: i32,
) -> DirType {
    let mut composite: i32 = 0;
    let mut xdiff: i32 = ((dstx) - (srcx));
    if ((xdiff) < (0)) {
        composite |= 192;
        xdiff = -xdiff;
    }
    let mut ydiff: i32 = ((srcy) - (dsty));
    if ((ydiff) < (0)) {
        composite ^= 64;
        ydiff = -ydiff;
    }
    if ((xdiff) == (0)) && ((ydiff) == (0)) {
        return ((255) as DirType);
    }
    let mut bigger: u32 = 0_u32;
    let mut smaller: u32 = 0_u32;
    if ((xdiff) < (ydiff)) {
        smaller = (xdiff as u32);
        bigger = (ydiff as u32);
    } else {
        smaller = (ydiff as u32);
        bigger = (xdiff as u32);
    }
    let mut frac: i32 = ((((smaller).wrapping_mul((32_u32 as u32))).wrapping_div(bigger)) as i32);
    let mut adder: i32 = ((composite) & (64));
    if ((xdiff) > (ydiff)) {
        adder ^= 64;
    }
    if (adder != 0) {
        frac = (((adder) - (frac)) - (1));
    }
    composite += frac;
    return (((composite) & (255)) as DirType);
}
pub unsafe fn Direction_14(mut coord1: u32, mut coord2: u32) -> DirType {
    return (unsafe {
        let _srcx: i32 = (unsafe { Coord_X_6(coord1) });
        let _srcy: i32 = (unsafe { Coord_Y_7(coord1) });
        let _dstx: i32 = (unsafe { Coord_X_6(coord2) });
        let _dsty: i32 = (unsafe { Coord_Y_7(coord2) });
        Desired_Facing256_13(_srcx, _srcy, _dstx, _dsty)
    });
}
pub unsafe fn Move_Point_15(x: *mut i16, y: *mut i16, mut dir: DirType, mut distance: u16) {
    let mut prodx: i32 = ((((*CosTable_16_get_mut())
        [(dir) as usize] as i8) as i32)
        * (distance as i32));
    let mut prody: i32 = ((((*SinTable_17_get_mut())
        [(dir) as usize] as i8) as i32)
        * (distance as i32));
    (*x) = ((((*x) as i32) + (((((prodx) << (1)) >> (8)) as i16) as i32)) as i16);
    (*y) = ((((*y) as i32) - (((((prody) << (1)) >> (8)) as i16) as i32)) as i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_16_SyncCell<T> {}
unsafe impl<T> Send for CosTable_16_SyncCell<T> {}

unsafe fn __static_init_CosTable_16() -> CosTable_16_SyncCell<[u8; 256]> {
    CosTable_16_SyncCell(unsafe {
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
pub static CosTable_16: std::sync::OnceLock<CosTable_16_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_16_get() -> &'static [u8; 256] {
    &CosTable_16.get_or_init(|| unsafe { __static_init_CosTable_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_16_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_16.get_or_init(|| unsafe { __static_init_CosTable_16() });
    &mut (*(cell as *const CosTable_16_SyncCell<[u8; 256]> as *mut CosTable_16_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_17_SyncCell<T> {}
unsafe impl<T> Send for SinTable_17_SyncCell<T> {}

unsafe fn __static_init_SinTable_17() -> SinTable_17_SyncCell<[u8; 256]> {
    SinTable_17_SyncCell(unsafe {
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
pub static SinTable_17: std::sync::OnceLock<SinTable_17_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_17_get() -> &'static [u8; 256] {
    &SinTable_17.get_or_init(|| unsafe { __static_init_SinTable_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_17_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_17.get_or_init(|| unsafe { __static_init_SinTable_17() });
    &mut (*(cell as *const SinTable_17_SyncCell<[u8; 256]> as *mut SinTable_17_SyncCell<[u8; 256]>)).0
}
pub unsafe fn Coord_Move_18(mut start: u32, mut dir: DirType, mut distance: u16) -> u32 {
    let mut x: i16 = ((unsafe { Coord_X_6(start) }) as i16);
    let mut y: i16 = ((unsafe { Coord_Y_7(start) }) as i16);
    (unsafe { Move_Point_15(&mut x, &mut y, dir, distance) });
    return (unsafe { XY_Coord_5((x as i32), (y as i32)) });
}
#[repr(C)]
#[derive(Clone)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn operator_assign_3(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (unsafe { TCountDownTimerClass::Set(this, set) });
        return &mut (*this);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (crate::rec_frame());
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return ((*this).Started);
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return ((*this).DelayTime);
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((crate::rec_frame()) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FacingClass {
    pub CurrentFacing: DirType,
    pub DesiredFacing: DirType,
}
impl FacingClass {
    // `FACING.CPP`'s default constructor: both facings DIR_N. The normaliser
    // drops the cpp2rust default-constructor impl; restored here.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write(DirType_DIR_N);
        (&raw mut (*this).DesiredFacing).write(DirType_DIR_N);
    }
    pub unsafe fn construct_1(this: *mut Self, mut dir: DirType) {
        (&raw mut (*this).CurrentFacing).write(0_u8);
        (&raw mut (*this).DesiredFacing).write(0_u8);
        (*this).CurrentFacing = {
            (*this).DesiredFacing = dir;
            (*this).DesiredFacing
        };
    }
    pub unsafe fn to_DirType(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn operator_assign_4(this: *mut Self, mut facing: DirType) -> *mut FacingClass {
        (*this).CurrentFacing = facing;
        (*this).DesiredFacing = facing;
        return &mut (*this);
    }
    pub unsafe fn Current(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Desired(this: *const Self) -> DirType {
        return (*this).DesiredFacing;
    }
    pub unsafe fn Set_Desired(this: *mut Self, mut facing: DirType) -> i32 {
        if (((*this).DesiredFacing as i32) != (facing as i32)) {
            (*this).DesiredFacing = facing;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    pub unsafe fn Set_Current(this: *mut Self, mut facing: DirType) -> i32 {
        if (((*this).CurrentFacing as i32) != (facing as i32)) {
            (*this).CurrentFacing = facing;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    pub unsafe fn Set(this: *mut Self, mut facing: DirType) {
        (unsafe { FacingClass::Set_Current(this, facing) });
        (unsafe { FacingClass::Set_Desired(this, facing) });
    }
    pub unsafe fn Get(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Is_Rotating(this: *const Self) -> i32 {
        return ((((*this).DesiredFacing as i32) != ((*this).CurrentFacing as i32)) as i32);
    }
    pub unsafe fn Difference_12(this: *const Self) -> i32 {
        return (((((*((&(*this).DesiredFacing as *const DirType) as *mut u8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut u8)) as i32))
            as i8) as i32);
    }
    pub unsafe fn Difference_13(this: *const Self, mut facing: DirType) -> i32 {
        return (((((*((&mut facing as *mut DirType) as *mut i8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut i8)) as i32))
            as i8) as i32);
    }
    pub unsafe fn Rotation_Adjust(this: *mut Self, mut rate: i32) -> i32 {
        if ((unsafe { FacingClass::Is_Rotating((this).cast_const()) }) != 0) {
            rate = (if ((rate) < (127)) { (rate) } else { (127) });
            let mut oldfacing: DirType = (*this).CurrentFacing;
            let mut diff: i32 = (unsafe { FacingClass::Difference_12((this).cast_const()) });
            if ((if ((diff) < (0)) { -(diff) } else { (diff) }) < (rate)) {
                (*this).CurrentFacing = (*this).DesiredFacing;
            } else {
                if ((diff) < (0)) {
                    (*this).CurrentFacing = (unsafe {
                        let _f1: DirType = (*this).CurrentFacing;
                        operator_sub_2(_f1, ((rate) as DirType))
                    });
                } else {
                    (*this).CurrentFacing = (unsafe {
                        let _f1: DirType = (*this).CurrentFacing;
                        operator_add_0(_f1, ((rate) as DirType))
                    });
                }
            }
            return (((unsafe { Facing_To_32_11((*this).CurrentFacing) })
                != (unsafe { Facing_To_32_11(oldfacing) })) as i32);
        }
        return ((false) as i32);
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub Fires: BulletType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub IsHoming: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub Type: UnitType,
    pub IsTurretEquipped: u32,
    pub IsLockTurret: u32,
    pub IsRadarEquipped: u32,
    pub ROT: u8,
    pub TurretOffset: i8,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletClass {
    pub Dummy: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct DriveClass {
    pub Class: *const UnitTypeClass,
    pub Coord: u32,
    pub PrimaryFacing: FacingClass,
    pub TarCom: u16,
    pub NavCom: u16,
    pub IsRotating: u32,
    pub IsFiring: u32,
    pub IsSecondShot: u32,
    pub IsTurretLockedDown: u32,
}
impl DriveClass {
    // `turretstub.h`'s zeroing default constructor (Class null, facings
    // DIR_N, targets none, flags clear); restored here.
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Coord).write(0_u32);
        FacingClass::construct(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsSecondShot).write(0_u32);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Coord).write(0_u32);

        (&raw mut (*this).TarCom).write(0_u16);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsSecondShot).write(0_u32);
        (&raw mut (*this).IsTurretLockedDown).write(0_u32);
        (*this).Class = (unsafe { crate::rec_unit_type_ptr(classid) });
        (*this).Coord = 0_u32;
        (*this).PrimaryFacing = {
            let mut __v: FacingClass = std::mem::zeroed();
            FacingClass::construct_1(&raw mut __v, DirType_DIR_N);
            __v
        };
        (*this).TarCom = (0_u16);
        (*this).NavCom = (0_u16);
        (*this).IsRotating = 0_u32;
        (*this).IsFiring = 0_u32;
        (*this).IsSecondShot = 0_u32;
        (*this).IsTurretLockedDown = 0_u32;
        (unsafe { crate::rec_drive_construct(classid, house) });
    }
    pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (*(*this).Class).Type;
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Direction(this: *const Self, mut target: u16) -> DirType {
        return (unsafe {
            Direction_14(
                (unsafe { DriveClass::Center_Coord(this) }),
                (unsafe { crate::rec_as_coord(target) }),
            )
        });
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TurretClass {
    pub Class: *const UnitTypeClass,
    pub Coord: u32,
    pub PrimaryFacing: FacingClass,
    pub TarCom: u16,
    pub NavCom: u16,
    pub IsRotating: u32,
    pub IsFiring: u32,
    pub IsSecondShot: u32,
    pub IsTurretLockedDown: u32,

    pub Reload: TCountDownTimerClass,
    pub SecondaryFacing: FacingClass,
}
impl TurretClass {
pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        // `TurretClass::TurretClass(UnitType, HousesType) :
        // DriveClass(classid, house)` + body `Reload = 0;` (TURRET.CPP).
        DriveClass::construct_1(this as *mut DriveClass, classid, house);
        FacingClass::construct(&raw mut (*this).SecondaryFacing);
        TCountDownTimerClass::construct(&raw mut (*this).Reload, 0_i32);
        (unsafe { TCountDownTimerClass::operator_assign_3(&raw mut (*this).Reload, 0_i32) });
    }
    pub unsafe fn construct(this: *mut Self) {
        // The shipped `TurretClass(void)` is empty and implicitly
        // default-constructs the base and both members.
        DriveClass::construct(this as *mut DriveClass);
        FacingClass::construct(&raw mut (*this).SecondaryFacing);
        TCountDownTimerClass::construct(&raw mut (*this).Reload, 0_i32);
    }
pub unsafe fn Ok_To_Move(&mut self, mut dir: DirType) -> bool {
        if ((*self.Class).IsLockTurret != 0) {
            if (self.IsRotating != 0) {
                return (false);
            } else {
                if ((unsafe { FacingClass::Difference_13(&raw const self.SecondaryFacing, dir) })
                    != 0)
                {
                    (unsafe { FacingClass::Set_Desired(&raw mut self.SecondaryFacing, dir) });
                    return (false);
                }
            }
        }
        return (true);
    }
pub unsafe fn AI(&mut self) {
        (unsafe { crate::rec_drive_ai() });
        if ((*self.Class).IsRadarEquipped != 0) {
            (unsafe {
                let _facing: DirType = (unsafe {
                    let _f1: DirType =
                        (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
                    operator_add_1(_f1, 8)
                });
                FacingClass::Set(&raw mut self.SecondaryFacing, _facing)
            });
            (unsafe { crate::rec_drive_mark(MarkType_MARK_CHANGE) });
        } else {
            self.IsRotating = (false as u32);
            if ((*self.Class).IsTurretEquipped != 0) {
                if (self.IsTurretLockedDown != 0) {
                    (unsafe {
                        let _facing: DirType =
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
                        FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                    });
                }
                if ((unsafe { FacingClass::Is_Rotating(&raw const self.SecondaryFacing) }) != 0) {
                    if ((unsafe {
                        let _rate: i32 = (((*self.Class).ROT as i32) + (1));
                        FacingClass::Rotation_Adjust(&raw mut self.SecondaryFacing, _rate)
                    }) != 0)
                    {
                        (unsafe {
                            crate::rec_drive_mark(MarkType_MARK_CHANGE)
                        });
                    }
                    self.IsRotating =
                        ((unsafe { FacingClass::Is_Rotating(&raw const self.SecondaryFacing) })
                            as u32);
                } else {
                    if (!(self.IsTurretLockedDown != 0))
                        && (!(unsafe { crate::rec_target_legal(self.TarCom) }))
                    {
                        if !(unsafe { crate::rec_target_legal(self.NavCom) }) {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    FacingClass::Current(&raw const self.PrimaryFacing)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                        } else {
                            (unsafe {
                                let _facing: DirType = (unsafe {
                                    let _target: u16 = self.NavCom;
                                    DriveClass::Direction(((self as *mut TurretClass) as *const DriveClass), _target)
                                });
                                FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                            });
                        }
                    }
                }
            }
        }
    }
pub unsafe fn Fire_At(this: *mut Self, mut target: u16, mut which: i32) -> *mut BulletClass {
        let mut bullet: *mut BulletClass = std::ptr::null_mut();
        let mut weapon: *const WeaponTypeClass = if ((which) == (0)) {
            (crate::weapon_ptr(((*(*this).Class).Primary) as usize))
        } else {
            (crate::weapon_ptr(((*(*this).Class).Secondary) as usize))
        };
        if (((unsafe { (*(this).cast_const()).Can_Fire(target, which) }) as i32)
            == (FireErrorType_FIRE_OK as i32))
        {
            bullet = (unsafe { crate::rec_drive_fire_at(target, which) });
            if !(bullet).is_null() {
                if (((unsafe { DriveClass::to_UnitType((&raw const (*this)) as *const DriveClass) }) as i32)
                    == (UnitType_UNIT_MSAM as i32))
                    && ((unsafe { TCountDownTimerClass::to_i32(&raw const (*this).Reload) }) == (0))
                {
                    (unsafe {
                        TCountDownTimerClass::operator_assign_3(
                            &raw mut (*this).Reload,
                            ((15) * (30)),
                        )
                    });
                }
            }
        }
        return (bullet);
    }
pub unsafe fn Can_Fire(&self, target: u16, which: i32) -> FireErrorType {
        let mut dir: DirType = 0_u8;
        let mut diff: i32 = 0_i32;
        let fire: FireErrorType = (unsafe {
            crate::rec_drive_can_fire(target, which)
        });
        if ((fire as i32) == (FireErrorType_FIRE_OK as i32)) {
            let weapon: *const WeaponTypeClass = if ((which) == (0)) {
                (crate::weapon_ptr(((*self.Class).Primary) as usize))
            } else {
                (crate::weapon_ptr(((*self.Class).Secondary) as usize))
            };
            if ((!((*self.Class).IsTurretEquipped != 0)) || ((*self.Class).IsLockTurret != 0))
                && (unsafe { crate::rec_target_legal(self.NavCom) })
            {
                return (FireErrorType_FIRE_MOVING);
            }
            if ((!(self.IsFiring != 0)) && (self.IsRotating != 0))
                && (!((*(unsafe { crate::bullet_type_ptr((*weapon).Fires) })).IsHoming != 0))
            {
                return (FireErrorType_FIRE_ROTATING);
            }
            dir = (unsafe { DriveClass::Direction(((self as *const TurretClass) as *const DriveClass), target) });
            if ((*self.Class).IsTurretEquipped != 0) {
                diff =
                    (unsafe { FacingClass::Difference_13(&raw const self.SecondaryFacing, dir) });
            } else {
                diff = (unsafe { FacingClass::Difference_13(&raw const self.PrimaryFacing, dir) });
            }
            diff = (if ((diff) < (0)) { -(diff) } else { (diff) });
            if (((*weapon).Fires as i32) == (BulletType_BULLET_FLAME as i32)) {
                if (((unsafe { Dir_Facing_8(dir) }) as i32)
                    == ((unsafe {
                        Dir_Facing_8(
                            (unsafe { FacingClass::to_DirType(&raw const self.PrimaryFacing) }),
                        )
                    }) as i32))
                {
                    diff = 0;
                }
            }
            if ((*(unsafe { crate::bullet_type_ptr((*weapon).Fires) })).IsHoming != 0) {
                diff >>= 2;
            }
            if ((diff) < (8)) {
                return (unsafe {
                    crate::rec_drive_can_fire(target, which)
                });
            }
            return (FireErrorType_FIRE_FACING);
        }
        return (fire);
    }
pub unsafe fn Fire_Data(&self, which: i32) -> FireDataType {
        let mut coord: u32 = (unsafe { DriveClass::Center_Coord(((self as *const TurretClass) as *const DriveClass)) });
        let mut dist: i32 = 0;
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (UnitType_UNIT_GUNBOAT as i32) => {
                    coord = (unsafe {
                        let _dir: DirType =
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
                        let _distance: u16 =
                            ((*Pixel2Lepton_9_get_mut())
                                [((*self.Class).TurretOffset) as usize]
                                as u16);
                        Coord_Move_18(coord, _dir, _distance)
                    });
                    dist = 96;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_ARTY as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 64_u16) });
                    dist = 96;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_FTANK as i32) => {
                    dist = 48;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_HTANK as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 64_u16) });
                    if ((which) == (0)) {
                        dist = 192;
                    } else {
                        dist = 8;
                    }
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_LTANK as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 32_u16) });
                    dist = 192;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MTANK as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 48_u16) });
                    dist = 192;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_APC as i32)
                    || __v == (UnitType_UNIT_JEEP as i32)
                    || __v == (UnitType_UNIT_BUGGY as i32) =>
                {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 48_u16) });
                    dist = 48;
                    break 'switch;
                }
                _ => {}
            }
        };
        return FireDataType {
            Center: coord,
            Distance: dist,
        };
    }
pub unsafe fn Fire_Coord(&self, which: i32) -> u32 {
        let mut coord: u32 = (unsafe { DriveClass::Center_Coord(((self as *const TurretClass) as *const DriveClass)) });
        let mut dist: i32 = 0;
        let mut lateral: i32 = 0;
        let mut dir: DirType = (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
        if ((*self.Class).IsTurretEquipped != 0) {
            dir = (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
        }
        'switch: {
            match { ((*self.Class).Type as i32) } {
                __v if __v == (UnitType_UNIT_GUNBOAT as i32) => {
                    coord = (unsafe {
                        let _dir: DirType =
                            (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
                        let _distance: u16 =
                            ((*Pixel2Lepton_9_get_mut())
                                [((*self.Class).TurretOffset) as usize]
                                as u16);
                        Coord_Move_18(coord, _dir, _distance)
                    });
                    dist = 96;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_ARTY as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 64_u16) });
                    dist = 96;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_FTANK as i32) => {
                    dist = 48;
                    if (self.IsSecondShot != 0) {
                        coord = (unsafe {
                            Coord_Move_18(
                                coord,
                                (unsafe {
                                    let _f1: DirType = dir;
                                    operator_add_0(_f1, DirType_DIR_E)
                                }),
                                32_u16,
                            )
                        });
                    } else {
                        coord = (unsafe {
                            Coord_Move_18(
                                coord,
                                (unsafe {
                                    let _f1: DirType = dir;
                                    operator_add_0(_f1, DirType_DIR_W)
                                }),
                                32_u16,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_HTANK as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 64_u16) });
                    if ((which) == (0)) {
                        dist = 192;
                        lateral = 40;
                    } else {
                        dist = 8;
                        lateral = 64;
                    }
                    if (self.IsSecondShot != 0) {
                        coord = (unsafe {
                            Coord_Move_18(
                                coord,
                                (unsafe {
                                    let _f1: DirType = dir;
                                    operator_add_0(_f1, DirType_DIR_E)
                                }),
                                (lateral as u16),
                            )
                        });
                    } else {
                        coord = (unsafe {
                            Coord_Move_18(
                                coord,
                                (unsafe {
                                    let _f1: DirType = dir;
                                    operator_add_0(_f1, DirType_DIR_W)
                                }),
                                (lateral as u16),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_LTANK as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 32_u16) });
                    dist = 192;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MTANK as i32) => {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 48_u16) });
                    dist = 192;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_APC as i32)
                    || __v == (UnitType_UNIT_JEEP as i32)
                    || __v == (UnitType_UNIT_BUGGY as i32) =>
                {
                    coord = (unsafe { Coord_Move_18(coord, DirType_DIR_N, 48_u16) });
                    dist = 48;
                    break 'switch;
                }
                _ => {}
            }
        };
        if (dist != 0) {
            coord = (unsafe { Coord_Move_18(coord, dir, (dist as u16)) });
        }
        return (coord);
    }
pub unsafe fn Unlimbo(&mut self, mut coord: u32, mut dir: DirType) -> bool {
        if (unsafe { crate::rec_drive_unlimbo(coord, dir) }) {
            (unsafe { FacingClass::operator_assign_4(&raw mut self.SecondaryFacing, dir) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Fire_Direction(&self) -> DirType {
        if ((*self.Class).IsTurretEquipped != 0) {
            if (((unsafe { DriveClass::to_UnitType((&raw const (*(self as *const TurretClass))) as *const DriveClass) })
                as i32)
                == (UnitType_UNIT_MSAM as i32))
            {
                let mut diff1: i32 = (unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_E)
                });
                let mut diff2: i32 = (unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_W)
                });
                diff1 = (if ((diff1) < (0)) { -(diff1) } else { (diff1) });
                diff2 = (if ((diff2) < (0)) { -(diff2) } else { (diff2) });
                let mut diff: i32 = (if ((diff1) < (diff2)) {
                    (diff1)
                } else {
                    (diff2)
                });
                let adj: i32 = ((unsafe {
                    Fixed_To_Cardinal_12(
                        ((if ((unsafe {
                            FacingClass::Difference_13(
                                &raw const self.SecondaryFacing,
                                DirType_DIR_N,
                            )
                        }) < (0))
                        {
                            -(unsafe {
                                FacingClass::Difference_13(
                                    &raw const self.SecondaryFacing,
                                    DirType_DIR_N,
                                )
                            })
                        } else {
                            (unsafe {
                                FacingClass::Difference_13(
                                    &raw const self.SecondaryFacing,
                                    DirType_DIR_N,
                                )
                            })
                        }) as u32),
                        (((64) - (diff)) as u32),
                    )
                }) as i32);
                if ((unsafe {
                    FacingClass::Difference_13(&raw const self.SecondaryFacing, DirType_DIR_N)
                }) < (0))
                {
                    return (unsafe {
                        let _f1: DirType =
                            (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) });
                        operator_sub_2(_f1, ((adj) as DirType))
                    });
                } else {
                    return (unsafe {
                        let _f1: DirType =
                            (unsafe { FacingClass::to_DirType(&raw const self.SecondaryFacing) });
                        operator_add_0(_f1, ((adj) as DirType))
                    });
                }
            }
            return (unsafe { FacingClass::Current(&raw const self.SecondaryFacing) });
        }
        return (unsafe { FacingClass::Current(&raw const self.PrimaryFacing) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *Pixel2Lepton_9_get();
    *Facing32_10_get();
}
