extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type BulletType = i8;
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
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub type AnimType = i8;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FLAME_N: AnimType = 14;
pub const AnimType_ANIM_CHEM_N: AnimType = 22;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 34;
pub const AnimType_ANIM_GUN_N: AnimType = 50;
pub type VocType = i8;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_BAZOOKA: VocType = 33;
pub const VocType_VOC_FLAMER1: VocType = 40;
pub const VocType_VOC_RIFLE: VocType = 41;
pub const VocType_VOC_MINI: VocType = 45;
pub const VocType_VOC_MGUN11: VocType = 50;
pub const VocType_VOC_MGUN2: VocType = 51;
pub const VocType_VOC_LASER: VocType = 54;
pub const VocType_VOC_SNIPER: VocType = 57;
pub const VocType_VOC_ROCKET1: VocType = 58;
pub const VocType_VOC_ROCKET2: VocType = 59;
pub const VocType_VOC_TANK1: VocType = 65;
pub const VocType_VOC_TANK2: VocType = 66;
pub const VocType_VOC_TANK3: VocType = 67;
pub const VocType_VOC_TANK4: VocType = 68;
pub const VocType_VOC_TOSS: VocType = 73;
pub const VocType_VOC_DINOATK1: VocType = 106;
pub type WarheadType = i8;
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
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
pub struct WeaponTypeClass {
    pub Fires: BulletType,
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
    pub Sound: VocType,
    pub Anim: AnimType,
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
pub struct WarheadTypeClass {
    pub SpreadFactor: i32,
    pub IsWallDestroyer: bool,
    pub IsWoodDestroyer: bool,
    pub IsTiberiumDestroyer: bool,
    pub Modifier: [u32; 5],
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
pub struct TheaterDataType {
    pub Name: [libc::c_char; 16],
    pub Root: [libc::c_char; 10],
    pub Suffix: [libc::c_char; 4],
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
pub struct GroundType {
    pub Color: i32,
    pub Cost: [u8; 7],
    pub Build: bool,
}
pub static mut SourceName_0: std::cell::LazyCell<[*const libc::c_char; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"North".as_ptr(),
            c"East".as_ptr(),
            c"South".as_ptr(),
            c"West".as_ptr(),
            c"Shipping".as_ptr(),
            c"Beach".as_ptr(),
            c"Air".as_ptr(),
            c"Visible".as_ptr(),
            c"EnemyBase".as_ptr(),
            c"HomeBase".as_ptr(),
            c"Ocean".as_ptr(),
        ]
    });
pub static mut StoppingCoordAbs_1: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            8388736_u32,
            4194368_u32,
            4194496_u32,
            12582976_u32,
            12583104_u32,
        ]
    });
pub static mut Weapons_2: std::cell::LazyCell<[WeaponTypeClass; 25]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            WeaponTypeClass {
                Fires: BulletType_BULLET_SNIPER,
                Attack: 125_u8,
                ROF: 40_u8,
                Range: 1408,
                Sound: VocType_VOC_SNIPER,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_SPREADFIRE,
                Attack: 25_u8,
                ROF: 50_u8,
                Range: 1024,
                Sound: VocType_VOC_MINI,
                Anim: AnimType_ANIM_GUN_N,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_BULLET,
                Attack: 1_u8,
                ROF: 7_u8,
                Range: 448,
                Sound: VocType_VOC_RIFLE,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_BULLET,
                Attack: 15_u8,
                ROF: 20_u8,
                Range: 512,
                Sound: VocType_VOC_MGUN2,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_TOW,
                Attack: 30_u8,
                ROF: 60_u8,
                Range: 1024,
                Sound: VocType_VOC_BAZOOKA,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_FLAME,
                Attack: 35_u8,
                ROF: 50_u8,
                Range: 512,
                Sound: VocType_VOC_FLAMER1,
                Anim: AnimType_ANIM_FLAME_N,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_FLAME,
                Attack: 50_u8,
                ROF: 50_u8,
                Range: 512,
                Sound: VocType_VOC_FLAMER1,
                Anim: AnimType_ANIM_FLAME_N,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_CHEMSPRAY,
                Attack: 80_u8,
                ROF: 70_u8,
                Range: 512,
                Sound: VocType_VOC_FLAMER1,
                Anim: AnimType_ANIM_CHEM_N,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_GRENADE,
                Attack: 50_u8,
                ROF: 60_u8,
                Range: 832,
                Sound: VocType_VOC_TOSS,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_APDS,
                Attack: 25_u8,
                ROF: 60_u8,
                Range: 1024,
                Sound: VocType_VOC_TANK2,
                Anim: AnimType_ANIM_MUZZLE_FLASH,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_APDS,
                Attack: 30_u8,
                ROF: 50_u8,
                Range: 1216,
                Sound: VocType_VOC_TANK3,
                Anim: AnimType_ANIM_MUZZLE_FLASH,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_APDS,
                Attack: 40_u8,
                ROF: 80_u8,
                Range: 1216,
                Sound: VocType_VOC_TANK4,
                Anim: AnimType_ANIM_MUZZLE_FLASH,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_APDS,
                Attack: 40_u8,
                ROF: 60_u8,
                Range: 1536,
                Sound: VocType_VOC_TANK4,
                Anim: AnimType_ANIM_MUZZLE_FLASH,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_SSM,
                Attack: 75_u8,
                ROF: 80_u8,
                Range: 1280,
                Sound: VocType_VOC_ROCKET1,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_SSM2,
                Attack: 75_u8,
                ROF: 80_u8,
                Range: 1536,
                Sound: VocType_VOC_ROCKET1,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_HE,
                Attack: 150_u8,
                ROF: 65_u8,
                Range: 1536,
                Sound: VocType_VOC_TANK1,
                Anim: AnimType_ANIM_MUZZLE_FLASH,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_BULLET,
                Attack: 15_u8,
                ROF: 30_u8,
                Range: 1024,
                Sound: VocType_VOC_MGUN11,
                Anim: AnimType_ANIM_GUN_N,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_SSM,
                Attack: 60_u8,
                ROF: 35_u8,
                Range: 1920,
                Sound: VocType_VOC_ROCKET2,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_SSM,
                Attack: 60_u8,
                ROF: 40_u8,
                Range: 1664,
                Sound: VocType_VOC_ROCKET2,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_NAPALM,
                Attack: 100_u8,
                ROF: 20_u8,
                Range: 1152,
                Sound: VocType_VOC_NONE,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_LASER,
                Attack: 200_u8,
                ROF: 90_u8,
                Range: 1920,
                Sound: VocType_VOC_LASER,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_SAM,
                Attack: 50_u8,
                ROF: 50_u8,
                Range: 1920,
                Sound: VocType_VOC_ROCKET2,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_HONEST_JOHN,
                Attack: 100_u8,
                ROF: 200_u8,
                Range: 2560,
                Sound: VocType_VOC_ROCKET1,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_HEADBUTT,
                Attack: 100_u8,
                ROF: 30_u8,
                Range: 384,
                Sound: VocType_VOC_DINOATK1,
                Anim: AnimType_ANIM_NONE,
            },
            WeaponTypeClass {
                Fires: BulletType_BULLET_TREXBITE,
                Attack: 155_u8,
                ROF: 30_u8,
                Range: 384,
                Sound: VocType_VOC_DINOATK1,
                Anim: AnimType_ANIM_NONE,
            },
        ]
    });
pub static mut Warheads_3: std::cell::LazyCell<[WarheadTypeClass; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            WarheadTypeClass {
                SpreadFactor: 2,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 128_u32, 144_u32, 64_u32, 64_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 6,
                IsWallDestroyer: true,
                IsWoodDestroyer: true,
                IsTiberiumDestroyer: true,
                Modifier: [224_u32, 192_u32, 144_u32, 64_u32, 256_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 6,
                IsWallDestroyer: true,
                IsWoodDestroyer: true,
                IsTiberiumDestroyer: false,
                Modifier: [64_u32, 192_u32, 192_u32, 256_u32, 128_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 8,
                IsWallDestroyer: false,
                IsWoodDestroyer: true,
                IsTiberiumDestroyer: true,
                Modifier: [224_u32, 256_u32, 176_u32, 64_u32, 128_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 4,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 256_u32, 256_u32, 256_u32, 256_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 7,
                IsWallDestroyer: true,
                IsWoodDestroyer: true,
                IsTiberiumDestroyer: true,
                Modifier: [256_u32, 256_u32, 192_u32, 192_u32, 192_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 4,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 32_u32, 32_u32, 16_u32, 16_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 4,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 32_u32, 32_u32, 16_u32, 16_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 4,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 8_u32, 8_u32, 8_u32, 8_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 255,
                IsWallDestroyer: false,
                IsWoodDestroyer: false,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 1_u32, 1_u32, 1_u32, 1_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 1,
                IsWallDestroyer: true,
                IsWoodDestroyer: true,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 192_u32, 128_u32, 32_u32, 8_u32],
            },
            WarheadTypeClass {
                SpreadFactor: 1,
                IsWallDestroyer: true,
                IsWoodDestroyer: true,
                IsTiberiumDestroyer: false,
                Modifier: [256_u32, 192_u32, 128_u32, 32_u32, 8_u32],
            },
        ]
    });
pub static mut Pixel2Lepton_4: std::cell::LazyCell<[u8; 24]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    });
pub static mut AdjacentCell_5: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (-(64) as i16),
            (-((64) - (1)) as i16),
            1_i16,
            (((64) + (1)) as i16),
            64_i16,
            (((64) - (1)) as i16),
            (-1_i32 as i16),
            (-((64) + (1)) as i16),
        ]
    });
pub static mut AdjacentCoord_6: std::cell::LazyCell<[u32; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            4278190080_u32,
            4278190336_u32,
            256_u32,
            16777472_u32,
            16777216_u32,
            16842496_u32,
            65280_u32,
            4278255360_u32,
        ]
    });
pub static mut Facing8_7: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
        1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
        1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
        4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
        4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8,
        6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8,
        6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8,
        7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8,
    ]
});
pub static mut Facing32_8: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
        12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
        13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8,
        15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
        16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8,
        17_u8, 17_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8,
        19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
        20_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8,
        22_u8, 22_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8,
        24_u8, 24_u8, 24_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8,
        26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8, 28_u8,
        28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8,
        29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8, 31_u8, 31_u8,
        31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
    ]
});
pub static mut Ground_9: std::cell::LazyCell<[GroundType; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            GroundType {
                Color: 66,
                Cost: [112_u8, 112_u8, 112_u8, 160_u8, 255_u8, 192_u8, 0_u8],
                Build: true,
            },
            GroundType {
                Color: 68,
                Cost: [192_u8, 160_u8, 160_u8, 160_u8, 255_u8, 192_u8, 0_u8],
                Build: true,
            },
            GroundType {
                Color: 11,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 255_u8, 192_u8, 255_u8],
                Build: false,
            },
            GroundType {
                Color: 13,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 255_u8, 0_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 13,
                Cost: [0_u8, 0_u8, 0_u8, 0_u8, 255_u8, 0_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 143,
                Cost: [112_u8, 112_u8, 112_u8, 160_u8, 255_u8, 192_u8, 0_u8],
                Build: false,
            },
            GroundType {
                Color: 66,
                Cost: [112_u8, 112_u8, 112_u8, 160_u8, 255_u8, 192_u8, 0_u8],
                Build: false,
            },
        ]
    });
pub static mut Theaters_10: std::cell::LazyCell<[TheaterDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"DESERT\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"DESERT\0\0\0\0"),
                Suffix: std::mem::transmute(*b"DES\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"JUNGLE\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"JUNGLE\0\0\0\0"),
                Suffix: std::mem::transmute(*b"JUN\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"WINTER\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"WINTER\0\0\0\0"),
                Suffix: std::mem::transmute(*b"WIN\0"),
            },
        ]
    });
pub static mut RemapGold_11: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapRed_12: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 127_u8, 126_u8, 125_u8, 124_u8, 122_u8,
        46_u8, 120_u8, 47_u8, 125_u8, 124_u8, 123_u8, 122_u8, 42_u8, 121_u8, 120_u8, 120_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapBlue_13: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 2_u8, 119_u8, 118_u8, 135_u8, 136_u8,
        138_u8, 112_u8, 12_u8, 118_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 114_u8, 112_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapOrange_14: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8, 119_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 130_u8,
            131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8,
            153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 163_u8,
            164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 24_u8, 25_u8, 26_u8, 27_u8, 29_u8, 31_u8, 46_u8, 47_u8, 26_u8, 27_u8, 28_u8,
            29_u8, 30_u8, 31_u8, 43_u8, 47_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8,
            198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8,
            209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8,
            220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8,
            231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8,
            242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8,
            253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut RemapGreen_15: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8, 119_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 130_u8,
            131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8,
            153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 163_u8,
            164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 5_u8, 165_u8, 166_u8, 167_u8, 159_u8, 142_u8, 140_u8, 199_u8, 166_u8, 167_u8,
            157_u8, 3_u8, 159_u8, 143_u8, 142_u8, 141_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut RemapLtBlue_16: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8, 119_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 130_u8,
            131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8,
            153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 163_u8,
            164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 161_u8, 200_u8, 201_u8, 202_u8, 204_u8, 205_u8, 206_u8, 12_u8, 201_u8, 202_u8,
            203_u8, 204_u8, 205_u8, 115_u8, 198_u8, 114_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut RemapNone_17: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const SourceName_0);
    std::cell::LazyCell::force(&*&raw const StoppingCoordAbs_1);
    std::cell::LazyCell::force(&*&raw const Weapons_2);
    std::cell::LazyCell::force(&*&raw const Warheads_3);
    std::cell::LazyCell::force(&*&raw const Pixel2Lepton_4);
    std::cell::LazyCell::force(&*&raw const AdjacentCell_5);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord_6);
    std::cell::LazyCell::force(&*&raw const Facing8_7);
    std::cell::LazyCell::force(&*&raw const Facing32_8);
    std::cell::LazyCell::force(&*&raw const Ground_9);
    std::cell::LazyCell::force(&*&raw const Theaters_10);
    std::cell::LazyCell::force(&*&raw const RemapGold_11);
    std::cell::LazyCell::force(&*&raw const RemapRed_12);
    std::cell::LazyCell::force(&*&raw const RemapBlue_13);
    std::cell::LazyCell::force(&*&raw const RemapOrange_14);
    std::cell::LazyCell::force(&*&raw const RemapGreen_15);
    std::cell::LazyCell::force(&*&raw const RemapLtBlue_16);
    std::cell::LazyCell::force(&*&raw const RemapNone_17);
}
