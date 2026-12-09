extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
pub const AnimType_ANIM_NAPALM1: AnimType = 7;
pub const AnimType_ANIM_NAPALM2: AnimType = 8;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 10;
pub const AnimType_ANIM_PIFF: AnimType = 11;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 12;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 13;
pub const AnimType_ANIM_FIRE_MED: AnimType = 14;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 15;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 16;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 17;
pub const AnimType_ANIM_SMOKE_M: AnimType = 18;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 19;
pub const AnimType_ANIM_BURN_MED: AnimType = 20;
pub const AnimType_ANIM_BURN_BIG: AnimType = 21;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 22;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 23;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 24;
pub const AnimType_ANIM_SAM_N: AnimType = 25;
pub const AnimType_ANIM_SAM_NE: AnimType = 26;
pub const AnimType_ANIM_SAM_E: AnimType = 27;
pub const AnimType_ANIM_SAM_SE: AnimType = 28;
pub const AnimType_ANIM_SAM_S: AnimType = 29;
pub const AnimType_ANIM_SAM_SW: AnimType = 30;
pub const AnimType_ANIM_SAM_W: AnimType = 31;
pub const AnimType_ANIM_SAM_NW: AnimType = 32;
pub const AnimType_ANIM_GUN_N: AnimType = 33;
pub const AnimType_ANIM_GUN_NE: AnimType = 34;
pub const AnimType_ANIM_GUN_E: AnimType = 35;
pub const AnimType_ANIM_GUN_SE: AnimType = 36;
pub const AnimType_ANIM_GUN_S: AnimType = 37;
pub const AnimType_ANIM_GUN_SW: AnimType = 38;
pub const AnimType_ANIM_GUN_W: AnimType = 39;
pub const AnimType_ANIM_GUN_NW: AnimType = 40;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 41;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 42;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 43;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 44;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 45;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 46;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 47;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 48;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 49;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 50;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 51;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 52;
pub const AnimType_ANIM_ELECT_DIE: AnimType = 53;
pub const AnimType_ANIM_PARACHUTE: AnimType = 54;
pub const AnimType_ANIM_DOG_ELECT_DIE: AnimType = 55;
pub const AnimType_ANIM_CORPSE1: AnimType = 56;
pub const AnimType_ANIM_CORPSE2: AnimType = 57;
pub const AnimType_ANIM_CORPSE3: AnimType = 58;
pub const AnimType_ANIM_SPUTDOOR: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CHRONO_BOX: AnimType = 61;
pub const AnimType_ANIM_GPS_BOX: AnimType = 62;
pub const AnimType_ANIM_INVUL_BOX: AnimType = 63;
pub const AnimType_ANIM_PARA_BOX: AnimType = 64;
pub const AnimType_ANIM_SONAR_BOX: AnimType = 65;
pub const AnimType_ANIM_TWINKLE1: AnimType = 66;
pub const AnimType_ANIM_TWINKLE2: AnimType = 67;
pub const AnimType_ANIM_TWINKLE3: AnimType = 68;
pub const AnimType_ANIM_FLAK: AnimType = 69;
pub const AnimType_ANIM_WATER_EXP1: AnimType = 70;
pub const AnimType_ANIM_WATER_EXP2: AnimType = 71;
pub const AnimType_ANIM_WATER_EXP3: AnimType = 72;
pub const AnimType_ANIM_CRATE_ARMOR: AnimType = 73;
pub const AnimType_ANIM_CRATE_SPEED: AnimType = 74;
pub const AnimType_ANIM_CRATE_FPOWER: AnimType = 75;
pub const AnimType_ANIM_CRATE_TQUAKE: AnimType = 76;
pub const AnimType_ANIM_PARA_BOMB: AnimType = 77;
pub const AnimType_ANIM_MINE_EXP1: AnimType = 78;
pub const AnimType_ANIM_FLAG: AnimType = 79;
pub const AnimType_ANIM_BEACON: AnimType = 80;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 85;
pub const AnimType_ANIM_COUNT: AnimType = 86;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type VocType = i16;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_GIRL_OKAY: VocType = 0;
pub const VocType_VOC_GIRL_YEAH: VocType = 1;
pub const VocType_VOC_GUY_OKAY: VocType = 2;
pub const VocType_VOC_GUY_YEAH: VocType = 3;
pub const VocType_VOC_MINELAY1: VocType = 4;
pub const VocType_VOC_ACKNOWL: VocType = 5;
pub const VocType_VOC_AFFIRM: VocType = 6;
pub const VocType_VOC_AWAIT: VocType = 7;
pub const VocType_VOC_ENG_AFFIRM: VocType = 8;
pub const VocType_VOC_ENG_ENG: VocType = 9;
pub const VocType_VOC_NO_PROB: VocType = 10;
pub const VocType_VOC_READY: VocType = 11;
pub const VocType_VOC_REPORT: VocType = 12;
pub const VocType_VOC_RIGHT_AWAY: VocType = 13;
pub const VocType_VOC_ROGER: VocType = 14;
pub const VocType_VOC_UGOTIT: VocType = 15;
pub const VocType_VOC_VEHIC: VocType = 16;
pub const VocType_VOC_YESSIR: VocType = 17;
pub const VocType_VOC_SCREAM1: VocType = 18;
pub const VocType_VOC_SCREAM3: VocType = 19;
pub const VocType_VOC_SCREAM4: VocType = 20;
pub const VocType_VOC_SCREAM5: VocType = 21;
pub const VocType_VOC_SCREAM6: VocType = 22;
pub const VocType_VOC_SCREAM7: VocType = 23;
pub const VocType_VOC_SCREAM10: VocType = 24;
pub const VocType_VOC_SCREAM11: VocType = 25;
pub const VocType_VOC_YELL1: VocType = 26;
pub const VocType_VOC_CHRONO: VocType = 27;
pub const VocType_VOC_CANNON1: VocType = 28;
pub const VocType_VOC_CANNON2: VocType = 29;
pub const VocType_VOC_IRON1: VocType = 30;
pub const VocType_VOC_ENG_MOVEOUT: VocType = 31;
pub const VocType_VOC_SONAR: VocType = 32;
pub const VocType_VOC_SANDBAG: VocType = 33;
pub const VocType_VOC_MINEBLOW: VocType = 34;
pub const VocType_VOC_CHUTE1: VocType = 35;
pub const VocType_VOC_DOG_BARK: VocType = 36;
pub const VocType_VOC_DOG_WHINE: VocType = 37;
pub const VocType_VOC_DOG_GROWL2: VocType = 38;
pub const VocType_VOC_FIRE_LAUNCH: VocType = 39;
pub const VocType_VOC_FIRE_EXPLODE: VocType = 40;
pub const VocType_VOC_GRENADE_TOSS: VocType = 41;
pub const VocType_VOC_GUN_5: VocType = 42;
pub const VocType_VOC_GUN_7: VocType = 43;
pub const VocType_VOC_ENG_YES: VocType = 44;
pub const VocType_VOC_GUN_RIFLE: VocType = 45;
pub const VocType_VOC_HEAL: VocType = 46;
pub const VocType_VOC_DOOR: VocType = 47;
pub const VocType_VOC_INVULNERABLE: VocType = 48;
pub const VocType_VOC_KABOOM1: VocType = 49;
pub const VocType_VOC_KABOOM12: VocType = 50;
pub const VocType_VOC_KABOOM15: VocType = 51;
pub const VocType_VOC_SPLASH: VocType = 52;
pub const VocType_VOC_KABOOM22: VocType = 53;
pub const VocType_VOC_AACANON3: VocType = 54;
pub const VocType_VOC_TANYA_DIE: VocType = 55;
pub const VocType_VOC_GUN_5F: VocType = 56;
pub const VocType_VOC_MISSILE_1: VocType = 57;
pub const VocType_VOC_MISSILE_2: VocType = 58;
pub const VocType_VOC_MISSILE_3: VocType = 59;
pub const VocType_VOC_x6: VocType = 60;
pub const VocType_VOC_GUN_5R: VocType = 61;
pub const VocType_VOC_BEEP: VocType = 62;
pub const VocType_VOC_CLICK: VocType = 63;
pub const VocType_VOC_SILENCER: VocType = 64;
pub const VocType_VOC_CANNON6: VocType = 65;
pub const VocType_VOC_CANNON7: VocType = 66;
pub const VocType_VOC_TORPEDO: VocType = 67;
pub const VocType_VOC_CANNON8: VocType = 68;
pub const VocType_VOC_TESLA_POWER_UP: VocType = 69;
pub const VocType_VOC_TESLA_ZAP: VocType = 70;
pub const VocType_VOC_SQUISH: VocType = 71;
pub const VocType_VOC_SCOLD: VocType = 72;
pub const VocType_VOC_RADAR_ON: VocType = 73;
pub const VocType_VOC_RADAR_OFF: VocType = 74;
pub const VocType_VOC_PLACE_BUILDING_DOWN: VocType = 75;
pub const VocType_VOC_KABOOM30: VocType = 76;
pub const VocType_VOC_KABOOM25: VocType = 77;
pub const VocType_VOC_COUNT: VocType = 78;
pub const VocType_VOC_FIRST: VocType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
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
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
static mut PRECISION_2: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = ((value as u32) << (16));
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = ((value) << (16));
    }
    pub unsafe fn construct_3(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_2)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn _makepath_3(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_4(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_4(___dest, ext, ___n)
        });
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
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
    }
}
pub type anon_5 = u32;
pub const anon_5_ANIM_HEAP_CAPACITY: anon_5 = 128;
pub const anon_5_ANIM_HEAP_SLOT: anon_5 = 1024;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union AnimHeapStorage {
    pub Bytes: [u8; 131072],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for AnimHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass {
    Storage: AnimHeapStorage,
    FreeFlag: [bool; 128],
    ActivePointers: [*mut AnimTypeClass; 128],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AnimTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<AnimHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 128]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 128]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_5_ANIM_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = false;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const libc::c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 24]>();
            strncpy_7(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ObjectTypeClass {
    pub GraphicName: [libc::c_char; 256],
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
    pub ImageData: *const ::libc::c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct_2(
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
        mut name: i32,
        mut ini: *const libc::c_char,
    ) {
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { <ObjectTypeClass>::zero_init() }
    }
}
impl ObjectTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct AnimTypeClass {
    pub IsNormalized: u32,
    pub IsGroundLayer: u32,
    pub IsTranslucent: u32,
    pub IsWhiteTrans: u32,
    pub IsFlameThrower: u32,
    pub IsScorcher: u32,
    pub IsCraterForming: u32,
    pub IsSticky: u32,
    pub IsTheater: u32,
    pub Type: AnimType,
    pub Size: i32,
    pub Biggest: i32,
    pub Damage: fixed,
    pub Delay: i32,
    pub Start: i32,
    pub LoopStart: i32,
    pub LoopEnd: i32,
    pub Stages: i32,
    pub Loops: i32,
    pub Sound: VocType,
    pub ChainTo: AnimType,
    pub VirtualStages: i32,
    pub VirtualScale: i32,
    pub VirtualName: *const libc::c_char,
    pub VirtualAnim: AnimType,
}
impl AnimTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut anim: AnimType,
        mut name: *const libc::c_char,
        mut size: i32,
        mut biggest: i32,
        mut istheater: bool,
        mut isnormal: bool,
        mut iswhitetrans: bool,
        mut isscorcher: bool,
        mut iscrater: bool,
        mut issticky: bool,
        mut ground: bool,
        mut istrans: bool,
        mut isflame: bool,
        mut damage: fixed,
        mut delaytime: i32,
        mut start: i32,
        mut loopstart: i32,
        mut loopend: i32,
        mut stages: i32,
        mut loops: i32,
        mut soundid: VocType,
        mut chainto: AnimType,
        mut virtualstages: i32,
        mut virtualscale: i32,
        mut virtualname: *const libc::c_char,
        mut virtualanim: AnimType,
    ) {
        (&raw mut (*this).IsNormalized).write((isnormal as u32));
        (&raw mut (*this).IsGroundLayer).write((ground as u32));
        (&raw mut (*this).IsTranslucent).write((istrans as u32));
        (&raw mut (*this).IsWhiteTrans).write((iswhitetrans as u32));
        (&raw mut (*this).IsFlameThrower).write((isflame as u32));
        (&raw mut (*this).IsScorcher).write((isscorcher as u32));
        (&raw mut (*this).IsCraterForming).write((iscrater as u32));
        (&raw mut (*this).IsSticky).write((issticky as u32));
        (&raw mut (*this).IsTheater).write((istheater as u32));
        (&raw mut (*this).Type).write(anim);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).Biggest).write(biggest);
        (&raw mut (*this).Damage).write(damage);
        (&raw mut (*this).Delay).write(delaytime);
        (&raw mut (*this).Start).write(start);
        (&raw mut (*this).LoopStart).write(loopstart);
        (&raw mut (*this).LoopEnd).write(loopend);
        (&raw mut (*this).Stages).write(stages);
        (&raw mut (*this).Loops).write(loops);
        (&raw mut (*this).Sound).write(soundid);
        (&raw mut (*this).ChainTo).write(chainto);
        (&raw mut (*this).VirtualStages).write(virtualstages);
        (&raw mut (*this).VirtualScale).write(virtualscale);
        (&raw mut (*this).VirtualName).write(virtualname);
        (&raw mut (*this).VirtualAnim).write(virtualanim);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsNormalized).write(0_u32);
        (&raw mut (*this).IsGroundLayer).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsWhiteTrans).write(0_u32);
        (&raw mut (*this).IsFlameThrower).write(0_u32);
        (&raw mut (*this).IsScorcher).write(0_u32);
        (&raw mut (*this).IsCraterForming).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Biggest).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Damage);
        (&raw mut (*this).Delay).write(0_i32);
        (&raw mut (*this).Start).write(0_i32);
        (&raw mut (*this).LoopStart).write(0_i32);
        (&raw mut (*this).LoopEnd).write(0_i32);
        (&raw mut (*this).Stages).write(0_i32);
        (&raw mut (*this).Loops).write(0_i32);
        (&raw mut (*this).Sound).write(0_i16);
        (&raw mut (*this).ChainTo).write((0 as libc::c_char));
        (&raw mut (*this).VirtualStages).write(0_i32);
        (&raw mut (*this).VirtualScale).write(0_i32);
        (&raw mut (*this).VirtualName).write(std::ptr::null());
        (&raw mut (*this).VirtualAnim).write((0 as libc::c_char));
    }
    pub unsafe fn operator_new_5(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn Create_And_Place(this: *const Self, mut _a0: i16, mut _a1: HousesType) -> bool {
        return false;
    }
    pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Alloc(this: *mut Self) -> *mut AnimTypeClass {
        if (((*this).ActiveCount) < (anon_5_ANIM_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_5_ANIM_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut AnimTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<AnimTypeClass>() as i32)) as isize,
                    )) as *mut AnimTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut AnimTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<AnimTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_5_ANIM_HEAP_CAPACITY as i32)) {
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
                                        'loop_: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body: {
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
pub static mut AtomBomb_8: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_ATOM_BLAST,
                c"ATOMSFX".as_ptr(),
                72,
                19,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                75,
                768,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SputDoor_9: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_SPUTDOOR,
                c"SPUTDOOR".as_ptr(),
                42,
                1,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ElectricDie_10: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_ELECT_DIE,
                c"ELECTRO".as_ptr(),
                16,
                0,
                true,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                3,
                -1_i32,
                5,
                VocType_VOC_NONE,
                AnimType_ANIM_FIRE_MED,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut DogElectricDie_11: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_DOG_ELECT_DIE,
                c"ELECTDOG".as_ptr(),
                17,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                3,
                -1_i32,
                5,
                VocType_VOC_NONE,
                AnimType_ANIM_FIRE_MED,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SAMN_12: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_N,
            c"SAMFIRE".as_ptr(),
            55,
            4,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (0)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMNW_13: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_NW,
            c"SAMFIRE".as_ptr(),
            55,
            22,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (1)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMW_14: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_W,
            c"SAMFIRE".as_ptr(),
            55,
            40,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (2)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMSW_15: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_SW,
            c"SAMFIRE".as_ptr(),
            55,
            58,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (3)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMS_16: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_S,
            c"SAMFIRE".as_ptr(),
            55,
            76,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (4)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMSE_17: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_SE,
            c"SAMFIRE".as_ptr(),
            55,
            94,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (5)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAME_18: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_E,
            c"SAMFIRE".as_ptr(),
            55,
            112,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (6)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMNE_19: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_SAM_NE,
            c"SAMFIRE".as_ptr(),
            55,
            130,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            ((18) * (7)),
            0,
            0,
            18,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut LZSmoke_20: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_LZ_SMOKE,
                c"SMOKLAND".as_ptr(),
                32,
                72,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                72,
                91,
                -1_i32,
                127,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut BurnSmall_21: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_BURN_SMALL,
                c"BURN-S".as_ptr(),
                11,
                13,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_3(&raw mut __v, 1, 32);
                    __v
                },
                2,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut BurnMed_22: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_BURN_MED,
                c"BURN-M".as_ptr(),
                14,
                13,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_3(&raw mut __v, 1, 16);
                    __v
                },
                2,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut BurnBig_23: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_BURN_BIG,
                c"BURN-L".as_ptr(),
                23,
                13,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_3(&raw mut __v, 1, 10);
                    __v
                },
                2,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OnFireSmall_24: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_ON_FIRE_SMALL,
                c"BURN-S".as_ptr(),
                11,
                13,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_3(&raw mut __v, 1, 32);
                    __v
                },
                2,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_SMOKE_M,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OnFireMed_25: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_ON_FIRE_MED,
                c"BURN-M".as_ptr(),
                14,
                13,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_3(&raw mut __v, 1, 16);
                    __v
                },
                2,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_ON_FIRE_SMALL,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OnFireBig_26: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_ON_FIRE_BIG,
                c"BURN-L".as_ptr(),
                23,
                13,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_3(&raw mut __v, 1, 10);
                    __v
                },
                2,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_ON_FIRE_MED,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Parachute_27: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_PARACHUTE,
                c"PARACH".as_ptr(),
                32,
                15,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                4,
                0,
                7,
                -1_i32,
                -1_i32,
                15,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ParaBomb_28: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_PARA_BOMB,
                c"PARABOMB".as_ptr(),
                32,
                8,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                4,
                0,
                7,
                -1_i32,
                -1_i32,
                15,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FBall1_29: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_FBALL1,
                c"FBALL1".as_ptr(),
                67,
                6,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_KABOOM25,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Frag1_30: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FRAG1,
            c"FRAG1".as_ptr(),
            45,
            3,
            false,
            true,
            false,
            false,
            true,
            true,
            true,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            1,
            VocType_VOC_KABOOM30,
            AnimType_ANIM_NONE,
            29,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut VehHit1_31: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_VEH_HIT1,
                c"VEH-HIT1".as_ptr(),
                30,
                4,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_KABOOM25,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut VehHit2_32: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_VEH_HIT2,
                c"VEH-HIT2".as_ptr(),
                21,
                1,
                false,
                true,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_KABOOM12,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut VehHit3_33: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_VEH_HIT3,
                c"VEH-HIT3".as_ptr(),
                19,
                3,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_KABOOM12,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ArtExp1_34: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_ART_EXP1,
                c"ART-EXP1".as_ptr(),
                41,
                1,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_KABOOM22,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Napalm1_35: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_NAPALM1,
                c"NAPALM1".as_ptr(),
                21,
                5,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FIRE_EXPLODE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Napalm2_36: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_NAPALM2,
                c"NAPALM2".as_ptr(),
                41,
                5,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FIRE_EXPLODE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Napalm3_37: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_NAPALM3,
                c"NAPALM3".as_ptr(),
                78,
                5,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FIRE_LAUNCH,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SmokePuff_38: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_SMOKE_PUFF,
                c"SMOKEY".as_ptr(),
                24,
                2,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FireBallFade_39: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_FBALL_FADE,
                c"FB2".as_ptr(),
                24,
                1,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Piff_40: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_PIFF,
            c"PIFF".as_ptr(),
            13,
            1,
            false,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            1,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut PiffPiff_41: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_PIFFPIFF,
                c"PIFFPIFF".as_ptr(),
                20,
                2,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire3_42: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FIRE_SMALL,
            c"FIRE3".as_ptr(),
            23,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_3(&raw mut __v, 1, 32);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            2,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_FIRE_SMALL_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire3Virtual_43: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_FIRE_SMALL_VIRTUAL,
                c"FIRE3".as_ptr(),
                23,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                10,
                21,
                29,
                2,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire1_44: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FIRE_MED2,
            c"FIRE1".as_ptr(),
            23,
            0,
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_3(&raw mut __v, 1, 16);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            3,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_FIRE_MED2_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire1Virtual_45: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_FIRE_MED2_VIRTUAL,
                c"FIRE1".as_ptr(),
                23,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                10,
                21,
                29,
                3,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire4_46: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FIRE_TINY,
            c"FIRE4".as_ptr(),
            7,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_3(&raw mut __v, 1, 32);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            3,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_FIRE_TINY_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire4Virtual_47: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_FIRE_TINY_VIRTUAL,
                c"FIRE4".as_ptr(),
                7,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                10,
                21,
                29,
                3,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire2_48: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FIRE_MED,
            c"FIRE2".as_ptr(),
            23,
            0,
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_3(&raw mut __v, 1, 16);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            3,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_FIRE_MED_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire2Virtual_49: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_FIRE_MED_VIRTUAL,
                c"FIRE2".as_ptr(),
                23,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                10,
                21,
                29,
                3,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OilFieldBurn_50: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_OILFIELD_BURN,
                c"FLMSPT".as_ptr(),
                42,
                58,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                33,
                99,
                66,
                127,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Gunfire_51: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_MUZZLE_FLASH,
                c"GUNFIRE".as_ptr(),
                16,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                0,
                1,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                10,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SmokeM_52: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_SMOKE_M,
                c"SMOKE_M".as_ptr(),
                28,
                30,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                67,
                -1_i32,
                -1_i32,
                6,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                105,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut GUNN_53: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_N,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            0,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNNW_54: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_NW,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            6,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNW_55: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_W,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            12,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNSW_56: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_SW,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            18,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNS_57: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_S,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            24,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNSE_58: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_SE,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            30,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNE_59: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_E,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            36,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNNE_60: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_GUN_NE,
            c"MINIGUN".as_ptr(),
            18,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            42,
            0,
            0,
            6,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut CDeviator_61: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_DEVIATOR,
                c"DEVIATOR".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CrateArmor_62: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_ARMOR,
                c"ARMOR".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CrateSpeed_63: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_SPEED,
                c"SPEED".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CrateFPower_64: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_FPOWER,
                c"FPOWER".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CrateTQuake_65: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_TQUAKE,
                c"TQUAKE".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CDollar_66: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_DOLLAR,
                c"DOLLAR".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CEarth_67: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_EARTH,
                c"EARTH".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CEmpulse_68: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_EMPULSE,
                c"EMPULSE".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CInvun_69: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_INVUN,
                c"INVUN".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CMine_70: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_CRATE_MINE,
            c"MINE".as_ptr(),
            48,
            0,
            false,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            2,
            0,
            0,
            0,
            -1_i32,
            0,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut CRapid_71: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_RAPID,
                c"RAPID".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CStealth_72: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_STEALTH,
                c"STEALTH2".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ChronoBox_73: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CHRONO_BOX,
                c"CHRONBOX".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut GPSBox_74: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_GPS_BOX,
                c"GPSBOX".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut InvulBox_75: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_INVUL_BOX,
                c"INVULBOX".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ParaBox_76: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_PARA_BOX,
                c"PARABOX".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SonarBox_77: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_SONAR_BOX,
                c"SONARBOX".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CMissile_78: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CRATE_MISSILE,
                c"MISSILE2".as_ptr(),
                48,
                0,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                2,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut MoveFlash_79: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_MOVE_FLASH,
                c"MOVEFLSH".as_ptr(),
                24,
                0,
                true,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Corpse1_80: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CORPSE1,
                c"CORPSE1".as_ptr(),
                24,
                1,
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                15,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Corpse2_81: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CORPSE2,
                c"CORPSE2".as_ptr(),
                24,
                1,
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                15,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Corpse3_82: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_CORPSE3,
                c"CORPSE3".as_ptr(),
                24,
                1,
                true,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                15,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Twinkle1_83: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_TWINKLE1,
                c"TWINKLE1".as_ptr(),
                8,
                1,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Twinkle2_84: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_TWINKLE2,
                c"TWINKLE2".as_ptr(),
                8,
                1,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Twinkle3_85: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_TWINKLE3,
                c"TWINKLE3".as_ptr(),
                8,
                1,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Flak_86: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FLAK,
            c"FLAK".as_ptr(),
            8,
            7,
            false,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            1,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            17,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut WaterExp1_87: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_WATER_EXP1,
                c"H2O_EXP1".as_ptr(),
                64,
                3,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_SPLASH,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut WaterExp2_88: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_WATER_EXP2,
                c"H2O_EXP2".as_ptr(),
                40,
                3,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_SPLASH,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut WaterExp3_89: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_WATER_EXP3,
                c"H2O_EXP3".as_ptr(),
                32,
                3,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_SPLASH,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut MineExp1_90: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_MINE_EXP1,
                c"VEH-HIT2".as_ptr(),
                21,
                1,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_MINEBLOW,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Flag_91: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct_2(
            &raw mut __v,
            AnimType_ANIM_FLAG,
            c"FLAGFLY".as_ptr(),
            21,
            0,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            {
                let mut __v: fixed = <fixed>::zero_init();
                fixed::construct_1(&raw mut __v, 0);
                __v
            },
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            -1_i32,
            VocType_VOC_NONE,
            AnimType_ANIM_NONE,
            -1_i32,
            256,
            std::ptr::null(),
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut Beacon_92: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_BEACON,
                c"MOVEFLSH".as_ptr(),
                21,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                1,
                -1_i32,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_BEACON_VIRTUAL,
            );
            __v
        }
    });
pub static mut BeaconVirtual_93: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct_2(
                &raw mut __v,
                AnimType_ANIM_BEACON_VIRTUAL,
                c"BEACON".as_ptr(),
                21,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_1(&raw mut __v, 0);
                    __v
                },
                1,
                0,
                0,
                -1_i32,
                1,
                -1_i32,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                std::ptr::null(),
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
impl AnimTypeClass {}
impl AnimTypeClass {
    pub unsafe fn operator_new_4(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_6)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl AnimTypeClass {
    pub unsafe fn operator_delete(mut pointer: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_6)),
                (pointer as *mut AnimTypeClass),
            )
        });
    }
}
impl AnimTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FBall1_29)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FireBallFade_39)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Frag1_30)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut VehHit1_31)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut VehHit2_32)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut VehHit3_33)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ArtExp1_34)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Napalm1_35)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Napalm2_36)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Napalm3_37)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SmokePuff_38)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Piff_40)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PiffPiff_41)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire3_42)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire2_48)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire1_44)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire4_46)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Gunfire_51)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SmokeM_52)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BurnSmall_21)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BurnMed_22)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BurnBig_23)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut OnFireSmall_24)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut OnFireMed_25)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut OnFireBig_26)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMN_12)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMNE_19)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAME_18)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMSE_17)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMS_16)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMSW_15)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMW_14)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMNW_13)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNN_53)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNNE_60)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNE_59)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNSE_58)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNS_57)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNSW_56)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNW_55)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNNW_54)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut LZSmoke_20)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CDeviator_61)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CDollar_66)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CEarth_67)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CEmpulse_68)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CInvun_69)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CMine_70)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CRapid_71)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CStealth_72)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CMissile_78)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoveFlash_79)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut OilFieldBurn_50)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ElectricDie_10)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Parachute_27)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DogElectricDie_11)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Corpse1_80)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Corpse2_81)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Corpse3_82)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SputDoor_9)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AtomBomb_8)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronoBox_73)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPSBox_74)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InvulBox_75)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ParaBox_76)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SonarBox_77)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Twinkle1_83)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Twinkle2_84)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Twinkle3_85)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Flak_86)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WaterExp1_87)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WaterExp2_88)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WaterExp3_89)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateArmor_62)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateSpeed_63)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateFPower_64)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateTQuake_65)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ParaBomb_28)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MineExp1_90)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Flag_91)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Beacon_92)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire3Virtual_43)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire2Virtual_49)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire1Virtual_45)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire4Virtual_47)),
        )) as *mut AnimTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BeaconVirtual_93)),
        )) as *mut AnimTypeClass);
    }
}
impl AnimTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut index: i32 = (AnimType_ANIM_FIRST as i32);
            'loop_: while ((index) < (AnimType_ANIM_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    let anim: *const AnimTypeClass =
                        (unsafe { AnimTypeClass::As_Reference(((index) as AnimType)) });
                    if !((*anim).IsTheater != 0) {
                        (unsafe {
                            _makepath_3(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                ((*(unsafe {
                                    AnimTypeClass::As_Reference(((index) as AnimType))
                                }))
                                .IniName
                                .as_mut_ptr())
                                .cast_const(),
                                c".SHP".as_ptr(),
                            )
                        });
                        ((*(unsafe { AnimTypeClass::As_Reference(((index) as AnimType)) }))
                            .ImageData) =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_1)) as i32))
        {
            {
                let mut index: i32 = (AnimType_ANIM_FIRST as i32);
                'loop_: while ((index) < (AnimType_ANIM_COUNT as i32)) {
                    'for_body: {
                        let anim: *const AnimTypeClass =
                            (unsafe { AnimTypeClass::As_Reference(((index) as AnimType)) });
                        if ((*anim).IsTheater != 0) {
                            let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                            (unsafe {
                                _makepath_3(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*anim).IniName.as_ptr(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_0))
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*anim).ImageData).cast_mut()) =
                                (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                        }
                    }
                    index.postfix_inc();
                }
            }
            ((*(unsafe { AnimTypeClass::As_Reference(AnimType_ANIM_BEACON_VIRTUAL) })).ImageData) =
                (*(unsafe { AnimTypeClass::As_Reference(AnimType_ANIM_BEACON) })).ImageData;
        }
    }
}
pub unsafe fn Anim_Name_94(mut anim: AnimType) -> *const libc::c_char {
    if ((anim as i32) == (AnimType_ANIM_NONE as i32)) {
        return (c"").as_ptr();
    }
    return (((*(unsafe { AnimTypeClass::As_Reference(anim) })).IniName).as_mut_ptr()).cast_const();
}
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut AnimTypes_6)),
                (type_ as i32),
            )
        }));
    }
}
pub static mut AnimTypes_6: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Theaters_0: std::cell::LazyCell<[TheaterDataType; 3]> =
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
pub static mut LastTheater_1: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct ObjectClass;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_2);
    std::cell::LazyCell::force(&*&raw const AtomBomb_8);
    std::cell::LazyCell::force(&*&raw const SputDoor_9);
    std::cell::LazyCell::force(&*&raw const ElectricDie_10);
    std::cell::LazyCell::force(&*&raw const DogElectricDie_11);
    std::cell::LazyCell::force(&*&raw const SAMN_12);
    std::cell::LazyCell::force(&*&raw const SAMNW_13);
    std::cell::LazyCell::force(&*&raw const SAMW_14);
    std::cell::LazyCell::force(&*&raw const SAMSW_15);
    std::cell::LazyCell::force(&*&raw const SAMS_16);
    std::cell::LazyCell::force(&*&raw const SAMSE_17);
    std::cell::LazyCell::force(&*&raw const SAME_18);
    std::cell::LazyCell::force(&*&raw const SAMNE_19);
    std::cell::LazyCell::force(&*&raw const LZSmoke_20);
    std::cell::LazyCell::force(&*&raw const BurnSmall_21);
    std::cell::LazyCell::force(&*&raw const BurnMed_22);
    std::cell::LazyCell::force(&*&raw const BurnBig_23);
    std::cell::LazyCell::force(&*&raw const OnFireSmall_24);
    std::cell::LazyCell::force(&*&raw const OnFireMed_25);
    std::cell::LazyCell::force(&*&raw const OnFireBig_26);
    std::cell::LazyCell::force(&*&raw const Parachute_27);
    std::cell::LazyCell::force(&*&raw const ParaBomb_28);
    std::cell::LazyCell::force(&*&raw const FBall1_29);
    std::cell::LazyCell::force(&*&raw const Frag1_30);
    std::cell::LazyCell::force(&*&raw const VehHit1_31);
    std::cell::LazyCell::force(&*&raw const VehHit2_32);
    std::cell::LazyCell::force(&*&raw const VehHit3_33);
    std::cell::LazyCell::force(&*&raw const ArtExp1_34);
    std::cell::LazyCell::force(&*&raw const Napalm1_35);
    std::cell::LazyCell::force(&*&raw const Napalm2_36);
    std::cell::LazyCell::force(&*&raw const Napalm3_37);
    std::cell::LazyCell::force(&*&raw const SmokePuff_38);
    std::cell::LazyCell::force(&*&raw const FireBallFade_39);
    std::cell::LazyCell::force(&*&raw const Piff_40);
    std::cell::LazyCell::force(&*&raw const PiffPiff_41);
    std::cell::LazyCell::force(&*&raw const Fire3_42);
    std::cell::LazyCell::force(&*&raw const Fire3Virtual_43);
    std::cell::LazyCell::force(&*&raw const Fire1_44);
    std::cell::LazyCell::force(&*&raw const Fire1Virtual_45);
    std::cell::LazyCell::force(&*&raw const Fire4_46);
    std::cell::LazyCell::force(&*&raw const Fire4Virtual_47);
    std::cell::LazyCell::force(&*&raw const Fire2_48);
    std::cell::LazyCell::force(&*&raw const Fire2Virtual_49);
    std::cell::LazyCell::force(&*&raw const OilFieldBurn_50);
    std::cell::LazyCell::force(&*&raw const Gunfire_51);
    std::cell::LazyCell::force(&*&raw const SmokeM_52);
    std::cell::LazyCell::force(&*&raw const GUNN_53);
    std::cell::LazyCell::force(&*&raw const GUNNW_54);
    std::cell::LazyCell::force(&*&raw const GUNW_55);
    std::cell::LazyCell::force(&*&raw const GUNSW_56);
    std::cell::LazyCell::force(&*&raw const GUNS_57);
    std::cell::LazyCell::force(&*&raw const GUNSE_58);
    std::cell::LazyCell::force(&*&raw const GUNE_59);
    std::cell::LazyCell::force(&*&raw const GUNNE_60);
    std::cell::LazyCell::force(&*&raw const CDeviator_61);
    std::cell::LazyCell::force(&*&raw const CrateArmor_62);
    std::cell::LazyCell::force(&*&raw const CrateSpeed_63);
    std::cell::LazyCell::force(&*&raw const CrateFPower_64);
    std::cell::LazyCell::force(&*&raw const CrateTQuake_65);
    std::cell::LazyCell::force(&*&raw const CDollar_66);
    std::cell::LazyCell::force(&*&raw const CEarth_67);
    std::cell::LazyCell::force(&*&raw const CEmpulse_68);
    std::cell::LazyCell::force(&*&raw const CInvun_69);
    std::cell::LazyCell::force(&*&raw const CMine_70);
    std::cell::LazyCell::force(&*&raw const CRapid_71);
    std::cell::LazyCell::force(&*&raw const CStealth_72);
    std::cell::LazyCell::force(&*&raw const ChronoBox_73);
    std::cell::LazyCell::force(&*&raw const GPSBox_74);
    std::cell::LazyCell::force(&*&raw const InvulBox_75);
    std::cell::LazyCell::force(&*&raw const ParaBox_76);
    std::cell::LazyCell::force(&*&raw const SonarBox_77);
    std::cell::LazyCell::force(&*&raw const CMissile_78);
    std::cell::LazyCell::force(&*&raw const MoveFlash_79);
    std::cell::LazyCell::force(&*&raw const Corpse1_80);
    std::cell::LazyCell::force(&*&raw const Corpse2_81);
    std::cell::LazyCell::force(&*&raw const Corpse3_82);
    std::cell::LazyCell::force(&*&raw const Twinkle1_83);
    std::cell::LazyCell::force(&*&raw const Twinkle2_84);
    std::cell::LazyCell::force(&*&raw const Twinkle3_85);
    std::cell::LazyCell::force(&*&raw const Flak_86);
    std::cell::LazyCell::force(&*&raw const WaterExp1_87);
    std::cell::LazyCell::force(&*&raw const WaterExp2_88);
    std::cell::LazyCell::force(&*&raw const WaterExp3_89);
    std::cell::LazyCell::force(&*&raw const MineExp1_90);
    std::cell::LazyCell::force(&*&raw const Flag_91);
    std::cell::LazyCell::force(&*&raw const Beacon_92);
    std::cell::LazyCell::force(&*&raw const BeaconVirtual_93);
    std::cell::LazyCell::force(&*&raw const AnimTypes_6);
    std::cell::LazyCell::force(&*&raw const Theaters_0);
    std::cell::LazyCell::force(&*&raw const LastTheater_1);
}
