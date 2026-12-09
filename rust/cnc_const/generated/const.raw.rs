extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type AnimType = i8;
pub const AnimType_ANIM_NONE: AnimType = -1;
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
    pub Cost: [i32; 5],
    pub Build: bool,
}
pub static mut PlayCodes_0: std::cell::LazyCell<[u32; 5]> = std::cell::LazyCell::new(|| unsafe {
    [
        3766037869_u32,
        2416209615_u32,
        3287194150_u32,
        3979878776_u32,
        0_u32,
    ]
});
pub static mut CheatCodes_1: std::cell::LazyCell<[u32; 11]> = std::cell::LazyCell::new(|| unsafe {
    [
        2699209555_u32,
        5449363_u32,
        2111830052_u32,
        750112513_u32,
        3048617265_u32,
        3752575546_u32,
        1387371042_u32,
        3195603084_u32,
        2987830910_u32,
        235385363_u32,
        0_u32,
    ]
});
pub static mut EditorCodes_2: std::cell::LazyCell<[u32; 6]> = std::cell::LazyCell::new(|| unsafe {
    [
        2730529574_u32,
        529812403_u32,
        3725006157_u32,
        235385363_u32,
        380727473_u32,
        0_u32,
    ]
});
pub static mut Missions_3: std::cell::LazyCell<[*const libc::c_char; 23]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Sleep".as_ptr(),
            c"Attack".as_ptr(),
            c"Move".as_ptr(),
            c"QMove".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Sticky".as_ptr(),
            c"Enter".as_ptr(),
            c"Capture".as_ptr(),
            c"Harvest".as_ptr(),
            c"Area Guard".as_ptr(),
            c"Return".as_ptr(),
            c"Stop".as_ptr(),
            c"Ambush".as_ptr(),
            c"Hunt".as_ptr(),
            c"Unload".as_ptr(),
            c"Sabotage".as_ptr(),
            c"Construction".as_ptr(),
            c"Selling".as_ptr(),
            c"Repair".as_ptr(),
            c"Rescue".as_ptr(),
            c"Missile".as_ptr(),
            c"Harmless".as_ptr(),
        ]
    });
pub static mut SpecialWeaponHelp_4: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [465, 468, 507, 408, 409, 414, 423, 467] });
pub static mut SpecialWeaponFile_5: std::cell::LazyCell<[*const libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"SONR".as_ptr(),
            c"ATOM".as_ptr(),
            c"WARP".as_ptr(),
            c"PBMB".as_ptr(),
            c"PINF".as_ptr(),
            c"CAM".as_ptr(),
            c"INFX".as_ptr(),
            c"GPSS".as_ptr(),
        ]
    });
pub static mut QuarryName_6: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"N/A".as_ptr(),
            c"Anything".as_ptr(),
            c"Buildings - any".as_ptr(),
            c"Harvesters".as_ptr(),
            c"Infantry".as_ptr(),
            c"Vehicles - any".as_ptr(),
            c"Ships - any".as_ptr(),
            c"Factories".as_ptr(),
            c"Base Defenses".as_ptr(),
            c"Base Threats".as_ptr(),
            c"Power Facilities".as_ptr(),
            c"Fake Buildings".as_ptr(),
        ]
    });
pub static mut FormationName_7: std::cell::LazyCell<[*const libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"None".as_ptr(),
            c"Tight".as_ptr(),
            c"Loose".as_ptr(),
            c"Wedge North".as_ptr(),
            c"Wedge East".as_ptr(),
            c"Wedge South".as_ptr(),
            c"Wedge West".as_ptr(),
            c"Line N/S".as_ptr(),
            c"Line E/W".as_ptr(),
        ]
    });
pub static mut SourceName_8: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"North".as_ptr(),
            c"East".as_ptr(),
            c"South".as_ptr(),
            c"West".as_ptr(),
            c"Air".as_ptr(),
        ]
    });
pub static mut ArmorName_9: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"none".as_ptr(),
            c"wood".as_ptr(),
            c"light".as_ptr(),
            c"heavy".as_ptr(),
            c"concrete".as_ptr(),
        ]
    });
pub static mut __test___10: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        (c"alskdfjlasdfjkajsdfkja;sldjfklasj9awutreqjfnfdkvnldzlknvadsjgflkasdjfkajsdfas".as_ptr())
            .cast_mut()
    });
pub static mut VQName_11: std::cell::LazyCell<[*const libc::c_char; 124]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"AAGUN".as_ptr(),
            c"MIG".as_ptr(),
            c"SFROZEN".as_ptr(),
            c"AIRFIELD".as_ptr(),
            c"BATTLE".as_ptr(),
            c"BMAP".as_ptr(),
            c"BOMBRUN".as_ptr(),
            c"DPTHCHRG".as_ptr(),
            c"GRVESTNE".as_ptr(),
            c"MONTPASS".as_ptr(),
            c"MTNKFACT".as_ptr(),
            c"CRONTEST".as_ptr(),
            c"OILDRUM".as_ptr(),
            c"ALLIEND".as_ptr(),
            c"RADRRAID".as_ptr(),
            c"SHIPYARD".as_ptr(),
            c"SHORBOMB".as_ptr(),
            c"SITDUCK".as_ptr(),
            c"SLNTSRVC".as_ptr(),
            c"SNOWBASE".as_ptr(),
            c"EXECUTE".as_ptr(),
            c"REDINTRO".as_ptr(),
            c"NUKESTOK".as_ptr(),
            c"V2ROCKET".as_ptr(),
            c"SEARCH".as_ptr(),
            c"BINOC".as_ptr(),
            c"ELEVATOR".as_ptr(),
            c"FROZEN".as_ptr(),
            c"MCV".as_ptr(),
            c"SHIPSINK".as_ptr(),
            c"SOVMCV".as_ptr(),
            c"TRINITY".as_ptr(),
            c"ALLYMORF".as_ptr(),
            c"APCESCPE".as_ptr(),
            c"BRDGTILT".as_ptr(),
            c"CRONFAIL".as_ptr(),
            c"STRAFE".as_ptr(),
            c"DESTROYR".as_ptr(),
            c"DOUBLE".as_ptr(),
            c"FLARE".as_ptr(),
            c"SNSTRAFE".as_ptr(),
            c"LANDING".as_ptr(),
            c"ONTHPRWL".as_ptr(),
            c"OVERRUN".as_ptr(),
            c"SNOWBOMB".as_ptr(),
            c"SOVCEMET".as_ptr(),
            c"TAKE_OFF".as_ptr(),
            c"TESLA".as_ptr(),
            c"SOVIET8".as_ptr(),
            c"SPOTTER".as_ptr(),
            c"ALLY1".as_ptr(),
            c"ALLY2".as_ptr(),
            c"ALLY4".as_ptr(),
            c"SOVFINAL".as_ptr(),
            c"ASSESS".as_ptr(),
            c"SOVIET10".as_ptr(),
            c"DUD".as_ptr(),
            c"MCV_LAND".as_ptr(),
            c"MCVBRDGE".as_ptr(),
            c"PERISCOP".as_ptr(),
            c"SHORBOM1".as_ptr(),
            c"SHORBOM2".as_ptr(),
            c"SOVBATL".as_ptr(),
            c"SOVTSTAR".as_ptr(),
            c"AFTRMATH".as_ptr(),
            c"SOVIET11".as_ptr(),
            c"MASASSLT".as_ptr(),
            c"ENGLISH".as_ptr(),
            c"SOVIET1".as_ptr(),
            c"SOVIET2".as_ptr(),
            c"SOVIET3".as_ptr(),
            c"SOVIET4".as_ptr(),
            c"SOVIET5".as_ptr(),
            c"SOVIET6".as_ptr(),
            c"SOVIET7".as_ptr(),
            c"PROLOG".as_ptr(),
            c"AVERTED".as_ptr(),
            c"COUNTDWN".as_ptr(),
            c"MOVINGIN".as_ptr(),
            c"ALLY10".as_ptr(),
            c"ALLY12".as_ptr(),
            c"ALLY5".as_ptr(),
            c"ALLY6".as_ptr(),
            c"ALLY8".as_ptr(),
            c"TANYA1".as_ptr(),
            c"TANYA2".as_ptr(),
            c"ALLY10B".as_ptr(),
            c"ALLY11".as_ptr(),
            c"ALLY14".as_ptr(),
            c"ALLY9".as_ptr(),
            c"SPY".as_ptr(),
            c"TOOFAR".as_ptr(),
            c"SOVIET12".as_ptr(),
            c"SOVIET13".as_ptr(),
            c"SOVIET9".as_ptr(),
            c"BEACHEAD".as_ptr(),
            c"SOVIET14".as_ptr(),
            c"SIZZLE".as_ptr(),
            c"SIZZLE2".as_ptr(),
            c"ANTEND".as_ptr(),
            c"ANTINTRO".as_ptr(),
            c"RETALIATION_ALLIED1".as_ptr(),
            c"RETALIATION_ALLIED2".as_ptr(),
            c"RETALIATION_ALLIED3".as_ptr(),
            c"RETALIATION_ALLIED4".as_ptr(),
            c"RETALIATION_ALLIED5".as_ptr(),
            c"RETALIATION_ALLIED6".as_ptr(),
            c"RETALIATION_ALLIED7".as_ptr(),
            c"RETALIATION_ALLIED8".as_ptr(),
            c"RETALIATION_ALLIED9".as_ptr(),
            c"RETALIATION_ALLIED10".as_ptr(),
            c"RETALIATION_SOVIET1".as_ptr(),
            c"RETALIATION_SOVIET2".as_ptr(),
            c"RETALIATION_SOVIET3".as_ptr(),
            c"RETALIATION_SOVIET4".as_ptr(),
            c"RETALIATION_SOVIET5".as_ptr(),
            c"RETALIATION_SOVIET6".as_ptr(),
            c"RETALIATION_SOVIET7".as_ptr(),
            c"RETALIATION_SOVIET8".as_ptr(),
            c"RETALIATION_SOVIET9".as_ptr(),
            c"RETALIATION_SOVIET10".as_ptr(),
            c"RETALIATION_WINA".as_ptr(),
            c"RETALIATION_WINS".as_ptr(),
            c"RETALIATION_ANTS".as_ptr(),
        ]
    });
pub static mut StoppingCoordAbs_12: std::cell::LazyCell<[u32; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            8388736_u32,
            4194368_u32,
            4194496_u32,
            12582976_u32,
            12583104_u32,
        ]
    });
pub static mut Pixel2Lepton_13: std::cell::LazyCell<[u8; 24]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    });
pub static mut AdjacentCell_14: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (-(128) as i16),
            (-((128) - (1)) as i16),
            1_i16,
            (((128) + (1)) as i16),
            128_i16,
            (((128) - (1)) as i16),
            (-1_i32 as i16),
            (-((128) + (1)) as i16),
        ]
    });
pub static mut AdjacentCoord_15: std::cell::LazyCell<[u32; 8]> =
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
pub static mut CrateShares_16: std::cell::LazyCell<[i32; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [50, 20, 3, 1, 3, 5, 5, 20, 1, 1, 3, 10, 10, 10, 1, 1, 3, 5]
    });
pub static mut CrateAnims_17: std::cell::LazyCell<[AnimType; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
            AnimType_ANIM_NONE,
        ]
    });
pub static mut CrateData_18: std::cell::LazyCell<[i32; 18]> =
    std::cell::LazyCell::new(|| unsafe { [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] });
pub static mut CrateNames_19: std::cell::LazyCell<[*const libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Money".as_ptr(),
            c"Unit".as_ptr(),
            c"ParaBomb".as_ptr(),
            c"HealBase".as_ptr(),
            c"Cloak".as_ptr(),
            c"Explosion".as_ptr(),
            c"Napalm".as_ptr(),
            c"Squad".as_ptr(),
            c"Darkness".as_ptr(),
            c"Reveal".as_ptr(),
            c"Sonar".as_ptr(),
            c"Armor".as_ptr(),
            c"Speed".as_ptr(),
            c"Firepower".as_ptr(),
            c"ICBM".as_ptr(),
            c"TimeQuake".as_ptr(),
            c"Invulnerability".as_ptr(),
            c"ChronalVortex".as_ptr(),
        ]
    });
pub static mut Facing8_20: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
pub static mut Facing16_21: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
        1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8,
        4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8,
        6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8,
        7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8,
        8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8,
        9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
        11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8,
        12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8,
        13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
        13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8,
        14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
        15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8,
    ]
});
pub static mut Rotation16_22: std::cell::LazyCell<[i8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
            0_i8,
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-8_i32 as i8),
            (-7_i32 as i8),
            (-6_i32 as i8),
            (-5_i32 as i8),
            (-4_i32 as i8),
            (-3_i32 as i8),
            (-2_i32 as i8),
            (-1_i32 as i8),
        ]
    });
pub static mut Facing32_23: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
pub static mut GroundColor_24: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [141, 141, 172, 21, 21, 158, 141, 141, 174] });
pub static mut SnowColor_25: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [141, 141, 172, 21, 21, 158, 141, 141, 174] });
pub static mut Ground_26: std::cell::LazyCell<[GroundType; 9]> =
    std::cell::LazyCell::new(|| unsafe { [<GroundType>::default(); 9] });
pub static mut Theaters_27: std::cell::LazyCell<[TheaterDataType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: std::mem::transmute(*b"SNO\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: std::mem::transmute(*b"INT\0"),
            },
        ]
    });
pub static mut RemapCiv2_28: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 209_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        12_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 187_u8, 188_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        209_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 167_u8, 13_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapCiv4_29: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 187_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 118_u8, 110_u8, 119_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 188_u8, 207_u8, 208_u8, 209_u8, 182_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapCiv5_30: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 109_u8, 8_u8, 9_u8, 10_u8, 11_u8, 131_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 177_u8, 110_u8, 178_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 111_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 111_u8, 207_u8, 208_u8, 209_u8, 182_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapCiv6_31: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 120_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        238_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 236_u8, 206_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        111_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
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
pub static mut RemapCiv7_32: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        131_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 157_u8, 212_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        7_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 118_u8, 119_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapCiv8_33: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 182_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        131_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 215_u8, 7_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        182_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 198_u8, 199_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 111_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapCiv9_34: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        7_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8,
        27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8, 51_u8, 52_u8,
        53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8,
        66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8,
        79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8,
        92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8,
        104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8,
        115_u8, 116_u8, 117_u8, 163_u8, 165_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8,
        137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8,
        148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        200_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8,
        170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 111_u8, 13_u8, 189_u8, 190_u8, 191_u8,
        192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8,
        214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8,
        236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8,
        247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]
});
pub static mut RemapCiv10_35: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 137_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
            13_u8, 15_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
            25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 129_u8,
            131_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 137_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 163_u8, 165_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8,
            218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut RemapEmber_36: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 12_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8, 103_u8,
            103_u8, 103_u8, 103_u8,
        ]
    });
pub static mut Keys_37: std::cell::LazyCell<[libc::c_char; 73]> =
    std::cell::LazyCell::new(|| unsafe {
        std::mem::transmute(
            *b"[PublicKey]\n1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n\n\0",
        )
    });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PlayCodes_0);
    std::cell::LazyCell::force(&*&raw const CheatCodes_1);
    std::cell::LazyCell::force(&*&raw const EditorCodes_2);
    std::cell::LazyCell::force(&*&raw const Missions_3);
    std::cell::LazyCell::force(&*&raw const SpecialWeaponHelp_4);
    std::cell::LazyCell::force(&*&raw const SpecialWeaponFile_5);
    std::cell::LazyCell::force(&*&raw const QuarryName_6);
    std::cell::LazyCell::force(&*&raw const FormationName_7);
    std::cell::LazyCell::force(&*&raw const SourceName_8);
    std::cell::LazyCell::force(&*&raw const ArmorName_9);
    std::cell::LazyCell::force(&*&raw const __test___10);
    std::cell::LazyCell::force(&*&raw const VQName_11);
    std::cell::LazyCell::force(&*&raw const StoppingCoordAbs_12);
    std::cell::LazyCell::force(&*&raw const Pixel2Lepton_13);
    std::cell::LazyCell::force(&*&raw const AdjacentCell_14);
    std::cell::LazyCell::force(&*&raw const AdjacentCoord_15);
    std::cell::LazyCell::force(&*&raw const CrateShares_16);
    std::cell::LazyCell::force(&*&raw const CrateAnims_17);
    std::cell::LazyCell::force(&*&raw const CrateData_18);
    std::cell::LazyCell::force(&*&raw const CrateNames_19);
    std::cell::LazyCell::force(&*&raw const Facing8_20);
    std::cell::LazyCell::force(&*&raw const Facing16_21);
    std::cell::LazyCell::force(&*&raw const Rotation16_22);
    std::cell::LazyCell::force(&*&raw const Facing32_23);
    std::cell::LazyCell::force(&*&raw const GroundColor_24);
    std::cell::LazyCell::force(&*&raw const SnowColor_25);
    std::cell::LazyCell::force(&*&raw const Ground_26);
    std::cell::LazyCell::force(&*&raw const Theaters_27);
    std::cell::LazyCell::force(&*&raw const RemapCiv2_28);
    std::cell::LazyCell::force(&*&raw const RemapCiv4_29);
    std::cell::LazyCell::force(&*&raw const RemapCiv5_30);
    std::cell::LazyCell::force(&*&raw const RemapCiv6_31);
    std::cell::LazyCell::force(&*&raw const RemapCiv7_32);
    std::cell::LazyCell::force(&*&raw const RemapCiv8_33);
    std::cell::LazyCell::force(&*&raw const RemapCiv9_34);
    std::cell::LazyCell::force(&*&raw const RemapCiv10_35);
    std::cell::LazyCell::force(&*&raw const RemapEmber_36);
    std::cell::LazyCell::force(&*&raw const Keys_37);
}
