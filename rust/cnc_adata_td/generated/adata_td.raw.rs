extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn _makepath_0(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_1(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_1(___dest, ext, ___n)
        });
    }
}
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_NAPALM1: AnimType = 8;
pub const AnimType_ANIM_NAPALM2: AnimType = 9;
pub const AnimType_ANIM_NAPALM3: AnimType = 10;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 11;
pub const AnimType_ANIM_PIFF: AnimType = 12;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 13;
pub const AnimType_ANIM_FLAME_N: AnimType = 14;
pub const AnimType_ANIM_FLAME_NE: AnimType = 15;
pub const AnimType_ANIM_FLAME_E: AnimType = 16;
pub const AnimType_ANIM_FLAME_SE: AnimType = 17;
pub const AnimType_ANIM_FLAME_S: AnimType = 18;
pub const AnimType_ANIM_FLAME_SW: AnimType = 19;
pub const AnimType_ANIM_FLAME_W: AnimType = 20;
pub const AnimType_ANIM_FLAME_NW: AnimType = 21;
pub const AnimType_ANIM_CHEM_N: AnimType = 22;
pub const AnimType_ANIM_CHEM_NE: AnimType = 23;
pub const AnimType_ANIM_CHEM_E: AnimType = 24;
pub const AnimType_ANIM_CHEM_SE: AnimType = 25;
pub const AnimType_ANIM_CHEM_S: AnimType = 26;
pub const AnimType_ANIM_CHEM_SW: AnimType = 27;
pub const AnimType_ANIM_CHEM_W: AnimType = 28;
pub const AnimType_ANIM_CHEM_NW: AnimType = 29;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 30;
pub const AnimType_ANIM_FIRE_MED: AnimType = 31;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 32;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 33;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 34;
pub const AnimType_ANIM_SMOKE_M: AnimType = 35;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 36;
pub const AnimType_ANIM_BURN_MED: AnimType = 37;
pub const AnimType_ANIM_BURN_BIG: AnimType = 38;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 39;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 40;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 41;
pub const AnimType_ANIM_SAM_N: AnimType = 42;
pub const AnimType_ANIM_SAM_NE: AnimType = 43;
pub const AnimType_ANIM_SAM_E: AnimType = 44;
pub const AnimType_ANIM_SAM_SE: AnimType = 45;
pub const AnimType_ANIM_SAM_S: AnimType = 46;
pub const AnimType_ANIM_SAM_SW: AnimType = 47;
pub const AnimType_ANIM_SAM_W: AnimType = 48;
pub const AnimType_ANIM_SAM_NW: AnimType = 49;
pub const AnimType_ANIM_GUN_N: AnimType = 50;
pub const AnimType_ANIM_GUN_NE: AnimType = 51;
pub const AnimType_ANIM_GUN_E: AnimType = 52;
pub const AnimType_ANIM_GUN_SE: AnimType = 53;
pub const AnimType_ANIM_GUN_S: AnimType = 54;
pub const AnimType_ANIM_GUN_SW: AnimType = 55;
pub const AnimType_ANIM_GUN_W: AnimType = 56;
pub const AnimType_ANIM_GUN_NW: AnimType = 57;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 58;
pub const AnimType_ANIM_ION_CANNON: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 61;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 62;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 63;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 64;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 65;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 66;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 67;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 68;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 69;
pub const AnimType_ANIM_ATOM_DOOR: AnimType = 70;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 71;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 72;
pub const AnimType_ANIM_TRIC_DIE: AnimType = 73;
pub const AnimType_ANIM_TREX_DIE: AnimType = 74;
pub const AnimType_ANIM_STEG_DIE: AnimType = 75;
pub const AnimType_ANIM_RAPT_DIE: AnimType = 76;
pub const AnimType_ANIM_CHEM_BALL: AnimType = 77;
pub const AnimType_ANIM_FLAG: AnimType = 78;
pub const AnimType_ANIM_BEACON: AnimType = 79;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 80;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 81;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 82;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 83;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_COUNT: AnimType = 85;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type VocType = libc::c_char;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_RAMBO_PRESENT: VocType = 0;
pub const VocType_VOC_RAMBO_CMON: VocType = 1;
pub const VocType_VOC_RAMBO_UGOTIT: VocType = 2;
pub const VocType_VOC_RAMBO_COMIN: VocType = 3;
pub const VocType_VOC_RAMBO_LAUGH: VocType = 4;
pub const VocType_VOC_RAMBO_LEFTY: VocType = 5;
pub const VocType_VOC_RAMBO_NOPROB: VocType = 6;
pub const VocType_VOC_RAMBO_ONIT: VocType = 7;
pub const VocType_VOC_RAMBO_YELL: VocType = 8;
pub const VocType_VOC_RAMBO_ROCK: VocType = 9;
pub const VocType_VOC_RAMBO_TUFF: VocType = 10;
pub const VocType_VOC_RAMBO_YEA: VocType = 11;
pub const VocType_VOC_RAMBO_YES: VocType = 12;
pub const VocType_VOC_RAMBO_YO: VocType = 13;
pub const VocType_VOC_GIRL_OKAY: VocType = 14;
pub const VocType_VOC_GIRL_YEAH: VocType = 15;
pub const VocType_VOC_GUY_OKAY: VocType = 16;
pub const VocType_VOC_GUY_YEAH: VocType = 17;
pub const VocType_VOC_2DANGER: VocType = 18;
pub const VocType_VOC_ACKNOWL: VocType = 19;
pub const VocType_VOC_AFFIRM: VocType = 20;
pub const VocType_VOC_AWAIT: VocType = 21;
pub const VocType_VOC_MOVEOUT: VocType = 22;
pub const VocType_VOC_NEGATIVE: VocType = 23;
pub const VocType_VOC_NO_PROB: VocType = 24;
pub const VocType_VOC_READY: VocType = 25;
pub const VocType_VOC_REPORT: VocType = 26;
pub const VocType_VOC_RIGHT_AWAY: VocType = 27;
pub const VocType_VOC_ROGER: VocType = 28;
pub const VocType_VOC_UGOTIT: VocType = 29;
pub const VocType_VOC_UNIT: VocType = 30;
pub const VocType_VOC_VEHIC: VocType = 31;
pub const VocType_VOC_YESSIR: VocType = 32;
pub const VocType_VOC_BAZOOKA: VocType = 33;
pub const VocType_VOC_BLEEP: VocType = 34;
pub const VocType_VOC_BOMB1: VocType = 35;
pub const VocType_VOC_BUTTON: VocType = 36;
pub const VocType_VOC_RADAR_ON: VocType = 37;
pub const VocType_VOC_CONSTRUCTION: VocType = 38;
pub const VocType_VOC_CRUMBLE: VocType = 39;
pub const VocType_VOC_FLAMER1: VocType = 40;
pub const VocType_VOC_RIFLE: VocType = 41;
pub const VocType_VOC_M60: VocType = 42;
pub const VocType_VOC_GUN20: VocType = 43;
pub const VocType_VOC_M60A: VocType = 44;
pub const VocType_VOC_MINI: VocType = 45;
pub const VocType_VOC_RELOAD: VocType = 46;
pub const VocType_VOC_SLAM: VocType = 47;
pub const VocType_VOC_HVYGUN10: VocType = 48;
pub const VocType_VOC_ION_CANNON: VocType = 49;
pub const VocType_VOC_MGUN11: VocType = 50;
pub const VocType_VOC_MGUN2: VocType = 51;
pub const VocType_VOC_NUKE_FIRE: VocType = 52;
pub const VocType_VOC_NUKE_EXPLODE: VocType = 53;
pub const VocType_VOC_LASER: VocType = 54;
pub const VocType_VOC_LASER_POWER: VocType = 55;
pub const VocType_VOC_RADAR_OFF: VocType = 56;
pub const VocType_VOC_SNIPER: VocType = 57;
pub const VocType_VOC_ROCKET1: VocType = 58;
pub const VocType_VOC_ROCKET2: VocType = 59;
pub const VocType_VOC_MOTOR: VocType = 60;
pub const VocType_VOC_SCOLD: VocType = 61;
pub const VocType_VOC_SIDEBAR_OPEN: VocType = 62;
pub const VocType_VOC_SIDEBAR_CLOSE: VocType = 63;
pub const VocType_VOC_SQUISH2: VocType = 64;
pub const VocType_VOC_TANK1: VocType = 65;
pub const VocType_VOC_TANK2: VocType = 66;
pub const VocType_VOC_TANK3: VocType = 67;
pub const VocType_VOC_TANK4: VocType = 68;
pub const VocType_VOC_UP: VocType = 69;
pub const VocType_VOC_DOWN: VocType = 70;
pub const VocType_VOC_TARGET: VocType = 71;
pub const VocType_VOC_SONAR: VocType = 72;
pub const VocType_VOC_TOSS: VocType = 73;
pub const VocType_VOC_CLOAK: VocType = 74;
pub const VocType_VOC_BURN: VocType = 75;
pub const VocType_VOC_TURRET: VocType = 76;
pub const VocType_VOC_XPLOBIG4: VocType = 77;
pub const VocType_VOC_XPLOBIG6: VocType = 78;
pub const VocType_VOC_XPLOBIG7: VocType = 79;
pub const VocType_VOC_XPLODE: VocType = 80;
pub const VocType_VOC_XPLOS: VocType = 81;
pub const VocType_VOC_XPLOSML2: VocType = 82;
pub const VocType_VOC_SCREAM1: VocType = 83;
pub const VocType_VOC_SCREAM3: VocType = 84;
pub const VocType_VOC_SCREAM4: VocType = 85;
pub const VocType_VOC_SCREAM5: VocType = 86;
pub const VocType_VOC_SCREAM6: VocType = 87;
pub const VocType_VOC_SCREAM7: VocType = 88;
pub const VocType_VOC_SCREAM10: VocType = 89;
pub const VocType_VOC_SCREAM11: VocType = 90;
pub const VocType_VOC_SCREAM12: VocType = 91;
pub const VocType_VOC_YELL1: VocType = 92;
pub const VocType_VOC_YES: VocType = 93;
pub const VocType_VOC_COMMANDER: VocType = 94;
pub const VocType_VOC_HELLO: VocType = 95;
pub const VocType_VOC_HMMM: VocType = 96;
pub const VocType_VOC_EXCELLENT3: VocType = 97;
pub const VocType_VOC_OF_COURSE: VocType = 98;
pub const VocType_VOC_YESYES: VocType = 99;
pub const VocType_VOC_QUIP1: VocType = 100;
pub const VocType_VOC_THANKS: VocType = 101;
pub const VocType_VOC_CASHTURN: VocType = 102;
pub const VocType_VOC_BLEEPY3: VocType = 103;
pub const VocType_VOC_DINOMOUT: VocType = 104;
pub const VocType_VOC_DINOYES: VocType = 105;
pub const VocType_VOC_DINOATK1: VocType = 106;
pub const VocType_VOC_DINODIE1: VocType = 107;
pub const VocType_VOC_BEACON: VocType = 108;
pub const VocType_VOC_COUNT: VocType = 109;
pub const VocType_VOC_BUILD_SELECT: VocType = 71;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Data: *const u8,
    pub DataSize: i32,
    pub Position: i32,
    pub OpenFlag: i32,
    pub Rights: i32,
}
impl FileClass {
    pub unsafe fn Is_Open(this: *const Self) -> i32 {
        return ((*this).OpenFlag);
    }
    pub unsafe fn Open(this: *mut Self, mut rights: i32) -> i32 {
        (*this).Rights = rights;
        (*this).Position = 0;
        (*this).OpenFlag = 1;
        return (1);
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).DataSize) - ((*this).Position));
        if ((avail) < (0)) {
            avail = 0;
        }
        if ((size) > (avail)) {
            size = avail;
        }
        if ((size) > (0)) && (!((*this).Data).is_null()) {
            {
                let mut __tmp_0 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const ::libc::c_void) };
                let mut __tmp_1 = { (size as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                }
                buffer
            };
        }
        (*this).Position += size;
        return (size);
    }
    pub unsafe fn Seek(this: *mut Self, mut pos: i32, mut dir: i32) -> i32 {
        if ((dir) == (::libc::SEEK_SET)) {
            (*this).Position = pos;
        } else if ((dir) == (::libc::SEEK_END)) {
            (*this).Position = (((*this).DataSize) + (pos));
        } else {
            (*this).Position += pos;
        }
        if (((*this).Position) < (0)) {
            (*this).Position = 0;
        }
        return ((*this).Position);
    }
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return ((*this).DataSize);
    }
    pub unsafe fn Close(this: *mut Self) -> i32 {
        (*this).OpenFlag = 0;
        return (0);
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null());
        (&raw mut (*this).DataSize).write(0);
        (&raw mut (*this).Position).write(0);
        (&raw mut (*this).OpenFlag).write(0);
        (&raw mut (*this).Rights).write(0);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct RawFileClass {
    pub Filename: *const libc::c_char,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Filename).write(filename);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        return (0);
    }
}
impl DefaultConstructibleUnsafe for RawFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Filename).write(std::ptr::null());
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RawFileClass = <RawFileClass>::zero_init();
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
pub struct MixFileClass {}
impl MixFileClass {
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
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_2(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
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
pub struct ObjectTypeClass {
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut fullname: i32,
        mut name: *const libc::c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFlammable = (is_flammable as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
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
pub struct AnimTypeClass {
    pub IsNormalized: u32,
    pub IsGroundLayer: u32,
    pub IsTranslucent: u32,
    pub IsWhiteTrans: u32,
    pub IsFlameThrower: u32,
    pub IsScorcher: u32,
    pub IsCraterForming: u32,
    pub IsSticky: u32,
    pub Type: AnimType,
    pub Size: i32,
    pub Biggest: i32,
    pub Damage: u32,
    pub Delay: u8,
    pub Start: i32,
    pub LoopStart: i32,
    pub LoopEnd: i32,
    pub Stages: i32,
    pub Loops: libc::c_char,
    pub Sound: VocType,
    pub ChainTo: AnimType,
    pub VirtualStages: i32,
    pub VirtualScale: i32,
    pub VirtualAnim: AnimType,
}
impl AnimTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut anim: AnimType,
        mut name: *const libc::c_char,
        mut size: i32,
        mut biggest: i32,
        mut isnormal: bool,
        mut iswhitetrans: bool,
        mut isscorcher: bool,
        mut iscrater: bool,
        mut issticky: bool,
        mut ground: bool,
        mut istrans: bool,
        mut isflame: bool,
        mut damage: u32,
        mut delaytime: i32,
        mut start: i32,
        mut loopstart: i32,
        mut loopend: i32,
        mut stages: i32,
        mut loops: i32,
        mut sound: VocType,
        mut chainto: AnimType,
        mut virtualstages: i32,
        mut virtualscale: i32,
        mut virtualanim: AnimType,
    ) {
        (&raw mut (*this).IsNormalized).write(0_u32);
        (&raw mut (*this).IsGroundLayer).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsWhiteTrans).write(0_u32);
        (&raw mut (*this).IsFlameThrower).write(0_u32);
        (&raw mut (*this).IsScorcher).write(0_u32);
        (&raw mut (*this).IsCraterForming).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Biggest).write(0_i32);
        (&raw mut (*this).Damage).write(0_u32);
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Start).write(0_i32);
        (&raw mut (*this).LoopStart).write(0_i32);
        (&raw mut (*this).LoopEnd).write(0_i32);
        (&raw mut (*this).Stages).write(0_i32);
        (&raw mut (*this).Loops).write((0 as libc::c_char));
        (&raw mut (*this).Sound).write((0 as libc::c_char));
        (&raw mut (*this).ChainTo).write((0 as libc::c_char));
        (&raw mut (*this).VirtualStages).write(0_i32);
        (&raw mut (*this).VirtualScale).write(0_i32);
        (&raw mut (*this).VirtualAnim).write((0 as libc::c_char));
        (*this).Biggest = biggest;
        (*this).ChainTo = chainto;
        (*this).Damage = damage;
        (*this).Delay = (delaytime as u8);
        (*this).IsCraterForming = (iscrater as u32);
        (*this).IsFlameThrower = (isflame as u32);
        (*this).IsGroundLayer = (ground as u32);
        (*this).IsNormalized = (isnormal as u32);
        (*this).IsScorcher = (isscorcher as u32);
        (*this).IsSticky = (issticky as u32);
        (*this).IsTranslucent = (istrans as u32);
        (*this).IsWhiteTrans = (iswhitetrans as u32);
        (*this).LoopEnd = loopend;
        (*this).LoopStart = loopstart;
        (*this).Loops = (loops as libc::c_char);
        (*this).Size = size;
        (*this).Sound = sound;
        (*this).Stages = stages;
        (*this).Start = start;
        (*this).Type = anim;
        (*this).VirtualStages = virtualstages;
        (*this).VirtualScale = virtualscale;
        (*this).VirtualAnim = virtualanim;
    }
    pub unsafe fn As_Reference(mut type_: AnimType) -> *const AnimTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_3))[(type_) as usize]);
    }
    pub unsafe fn Init(mut _a0: TheaterType) {}
}
pub static mut TricDie_4: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_TRIC_DIE,
                c"TRIC".as_ptr(),
                32,
                4,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                0_u32,
                2,
                176,
                0,
                0,
                20,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut TRexDie_5: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_TREX_DIE,
                c"TREX".as_ptr(),
                48,
                4,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                0_u32,
                2,
                144,
                0,
                0,
                40,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut StegDie_6: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_STEG_DIE,
                c"STEG".as_ptr(),
                33,
                4,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                0_u32,
                2,
                176,
                0,
                0,
                22,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut RaptDie_7: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_RAPT_DIE,
                c"RAPT".as_ptr(),
                24,
                4,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                0_u32,
                2,
                144,
                0,
                0,
                40,
                0,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SAMN_8: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMNW_9: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMW_10: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMSW_11: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMS_12: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMSE_13: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAME_14: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut SAMNE_15: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut LZSmoke_16: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_LZ_SMOKE,
                c"SMOKLAND".as_ptr(),
                32,
                72,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                0_u32,
                1,
                0,
                72,
                91,
                -1_i32,
                127,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut BurnSmall_17: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                false,
                false,
                8_u32,
                1,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut BurnMed_18: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                false,
                false,
                16_u32,
                1,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut BurnBig_19: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_BURN_BIG,
                c"BURN-L".as_ptr(),
                23,
                13,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                24_u32,
                1,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OnFireSmall_20: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                false,
                false,
                8_u32,
                1,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_SMOKE_M,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OnFireMed_21: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                false,
                false,
                16_u32,
                1,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_ON_FIRE_SMALL,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OnFireBig_22: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_ON_FIRE_BIG,
                c"BURN-L".as_ptr(),
                23,
                13,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                24_u32,
                1,
                0,
                30,
                62,
                -1_i32,
                4,
                VocType_VOC_NONE,
                AnimType_ANIM_ON_FIRE_MED,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameN_23: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_N,
                c"FLAME-N".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameNW_24: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_NW,
                c"FLAME-NW".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameW_25: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_W,
                c"FLAME-W".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameSW_26: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_SW,
                c"FLAME-SW".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameS_27: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_S,
                c"FLAME-S".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameSE_28: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_SE,
                c"FLAME-SE".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameE_29: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_E,
                c"FLAME-E".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FlameNE_30: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FLAME_NE,
                c"FLAME-NE".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ChemN_31: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_CHEM_N,
            c"CHEM-N".as_ptr(),
            0,
            9,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut ChemNW_32: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CHEM_NW,
                c"CHEM-NW".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ChemW_33: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_CHEM_W,
            c"CHEM-W".as_ptr(),
            0,
            9,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut ChemSW_34: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CHEM_SW,
                c"CHEM-SW".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ChemS_35: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_CHEM_S,
            c"CHEM-S".as_ptr(),
            0,
            9,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut ChemSE_36: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CHEM_SE,
                c"CHEM-SE".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ChemE_37: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_CHEM_E,
            c"CHEM-E".as_ptr(),
            0,
            9,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut ChemNE_38: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CHEM_NE,
                c"CHEM-NE".as_ptr(),
                0,
                9,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Grenade_39: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_GRENADE,
                c"VEH-HIT2".as_ptr(),
                21,
                1,
                true,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_GUN20,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut FBall1_40: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FBALL1,
                c"FBALL1".as_ptr(),
                67,
                6,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_XPLOS,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Frag1_41: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_FRAG1,
            c"FRAG1".as_ptr(),
            45,
            3,
            true,
            false,
            false,
            true,
            true,
            true,
            false,
            false,
            0_u32,
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            1,
            VocType_VOC_XPLOBIG4,
            AnimType_ANIM_NONE,
            29,
            256,
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut Frag3_42: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_FRAG2,
            c"FRAG3".as_ptr(),
            41,
            3,
            true,
            false,
            false,
            true,
            false,
            true,
            false,
            false,
            0_u32,
            1,
            0,
            0,
            -1_i32,
            -1_i32,
            1,
            VocType_VOC_XPLOBIG6,
            AnimType_ANIM_NONE,
            29,
            256,
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut VehHit1_43: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_VEH_HIT1,
                c"VEH-HIT1".as_ptr(),
                30,
                4,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_XPLOS,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut VehHit2_44: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_VEH_HIT2,
                c"VEH-HIT2".as_ptr(),
                21,
                1,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_XPLOS,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut VehHit3_45: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_VEH_HIT3,
                c"VEH-HIT3".as_ptr(),
                19,
                3,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_XPLOS,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ArtExp1_46: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_ART_EXP1,
                c"ART-EXP1".as_ptr(),
                41,
                1,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_XPLOSML2,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Napalm1_47: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_NAPALM1,
                c"NAPALM1".as_ptr(),
                21,
                5,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FLAMER1,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Napalm2_48: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_NAPALM2,
                c"NAPALM2".as_ptr(),
                41,
                5,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FLAMER1,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Napalm3_49: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_NAPALM3,
                c"NAPALM3".as_ptr(),
                78,
                5,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FLAMER1,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SmokePuff_50: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_SMOKE_PUFF,
                c"SMOKEY".as_ptr(),
                24,
                2,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Piff_51: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_PIFF,
            c"PIFF".as_ptr(),
            13,
            1,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut PiffPiff_52: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_PIFFPIFF,
                c"PIFFPIFF".as_ptr(),
                20,
                2,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire3_53: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            true,
            false,
            false,
            8_u32,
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
            AnimType_ANIM_FIRE_SMALL_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire3Virtual_54: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire1_55: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_FIRE_MED2,
            c"FIRE1".as_ptr(),
            23,
            0,
            false,
            false,
            true,
            false,
            false,
            true,
            false,
            false,
            16_u32,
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
            AnimType_ANIM_FIRE_MED2_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire1Virtual_56: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FIRE_MED2_VIRTUAL,
                c"FIRE1".as_ptr(),
                23,
                0,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire4_57: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            true,
            false,
            false,
            8_u32,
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
            AnimType_ANIM_FIRE_TINY_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire4Virtual_58: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                false,
                false,
                0_u32,
                1,
                0,
                10,
                21,
                29,
                3,
                VocType_VOC_NONE,
                AnimType_ANIM_NONE,
                30,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Fire2_59: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_FIRE_MED,
            c"FIRE2".as_ptr(),
            23,
            0,
            false,
            false,
            true,
            false,
            false,
            true,
            false,
            false,
            16_u32,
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
            AnimType_ANIM_FIRE_MED_VIRTUAL,
        );
        __v
    }
});
pub static mut Fire2Virtual_60: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_FIRE_MED_VIRTUAL,
                c"FIRE2".as_ptr(),
                23,
                0,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut OilFieldBurn_61: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_OILFIELD_BURN,
                c"FLMSPT".as_ptr(),
                42,
                58,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Gunfire_62: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                true,
                true,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut SmokeM_63: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_SMOKE_M,
                c"SMOKE_M".as_ptr(),
                28,
                30,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut GUNN_64: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNNW_65: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNW_66: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNSW_67: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNS_68: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNSE_69: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNE_70: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut GUNNE_71: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut IonCannon_72: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_ION_CANNON,
                c"IONSFX".as_ptr(),
                48,
                11,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                0,
                15,
                0,
                VocType_VOC_ION_CANNON,
                AnimType_ANIM_ART_EXP1,
                32,
                512,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut AtomBomb_73: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_ATOM_BLAST,
                c"ATOMSFX".as_ptr(),
                72,
                19,
                false,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                0,
                -1_i32,
                0,
                VocType_VOC_NUKE_EXPLODE,
                AnimType_ANIM_NONE,
                75,
                768,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut AtomDoor_74: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_ATOM_DOOR,
                c"ATOMDOOR".as_ptr(),
                48,
                19,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CDeviator_75: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_DEVIATOR,
                c"DEVIATOR".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CDollar_76: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_DOLLAR,
                c"DOLLAR".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CEarth_77: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_EARTH,
                c"EARTH".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CEmpulse_78: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_EMPULSE,
                c"EMPULSE".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CInvun_79: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_INVUN,
                c"INVUN".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CMine_80: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
            &raw mut __v,
            AnimType_ANIM_CRATE_MINE,
            c"MINE".as_ptr(),
            48,
            0,
            true,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut CRapid_81: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_RAPID,
                c"RAPID".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CStealth_82: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_STEALTH,
                c"STEALTH2".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut CMissile_83: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CRATE_MISSILE,
                c"MISSILE2".as_ptr(),
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut MoveFlash_84: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_MOVE_FLASH,
                c"MOVEFLSH".as_ptr(),
                24,
                0,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ChemBall_85: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_CHEM_BALL,
                c"CHEMBALL".as_ptr(),
                21,
                5,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                0_u32,
                1,
                0,
                0,
                -1_i32,
                -1_i32,
                1,
                VocType_VOC_FLAMER1,
                AnimType_ANIM_NONE,
                -1_i32,
                256,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut Flag_86: std::cell::LazyCell<AnimTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
        AnimTypeClass::construct(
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
            0_u32,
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
            AnimType_ANIM_NONE,
        );
        __v
    }
});
pub static mut Beacon_87: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
                &raw mut __v,
                AnimType_ANIM_BEACON,
                c"MOVEFLSH".as_ptr(),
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
                0_u32,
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
                AnimType_ANIM_BEACON_VIRTUAL,
            );
            __v
        }
    });
pub static mut BeaconVirtual_88: std::cell::LazyCell<AnimTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
            AnimTypeClass::construct(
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
                0_u32,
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
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
static mut Pointers_3: std::cell::LazyCell<[*const AnimTypeClass; 85]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FBall1_40))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Grenade_39))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Frag1_41))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Frag3_42))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut VehHit1_43))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut VehHit2_44))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut VehHit3_45))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ArtExp1_46))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Napalm1_47))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Napalm2_48))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Napalm3_49))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SmokePuff_50))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Piff_51))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut PiffPiff_52))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameN_23))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameNE_30))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameE_29))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameSE_28))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameS_27))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameSW_26))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameW_25))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlameNW_24))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemN_31))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemNE_38))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemE_37))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemSE_36))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemS_35))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemSW_34))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemW_33))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemNW_32))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire3_53))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire2_59))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire1_55))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire4_57))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Gunfire_62))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SmokeM_63))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BurnSmall_17))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BurnMed_18))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BurnBig_19))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut OnFireSmall_20))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut OnFireMed_21))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut OnFireBig_22))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMN_8))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMNE_15))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAME_14))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMSE_13))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMS_12))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMSW_11))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMW_10))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SAMNW_9))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNN_64))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNNE_71))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNE_70))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNSE_69))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNS_68))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNSW_67))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNW_66))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut GUNNW_65))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut LZSmoke_16))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut IonCannon_72))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut AtomBomb_73))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CDeviator_75))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CDollar_76))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CEarth_77))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CEmpulse_78))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CInvun_79))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CMine_80))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CRapid_81))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CStealth_82))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CMissile_83))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut AtomDoor_74))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MoveFlash_84))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut OilFieldBurn_61))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TricDie_4))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TRexDie_5))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut StegDie_6))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut RaptDie_7))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ChemBall_85))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Flag_86))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Beacon_87))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire3Virtual_54))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire2Virtual_60))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire1Virtual_56))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Fire4Virtual_58))
                as *const AnimTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut BeaconVirtual_88))
                as *const AnimTypeClass),
        ]
    });
impl AnimTypeClass {}
impl AnimTypeClass {
    pub unsafe fn One_Time() {
        let mut index: AnimType = (0 as libc::c_char);
        index = AnimType_ANIM_FIRST;
        'loop_: while ((index as i32) < (AnimType_ANIM_COUNT as i32)) {
            'for_body: {
                let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                (unsafe {
                    _makepath_0(
                        fullname.as_mut_ptr(),
                        std::ptr::null(),
                        std::ptr::null(),
                        (*(unsafe { AnimTypeClass::As_Reference(index) }))
                            .IniName
                            .as_ptr(),
                        c".SHP".as_ptr(),
                    )
                });
                object_unsafe!(
                    file,
                    RawFileClass::construct_1((fullname.as_mut_ptr()).cast_const())
                );
                if ((unsafe { RawFileClass::Is_Available(&raw mut file, 0) }) != 0) {
                    (*(&raw const (*(unsafe { AnimTypeClass::As_Reference(index) })).ImageData)
                        .cast_mut()) = (unsafe { Load_Alloc_Data_89(&mut file) }).cast_const();
                } else {
                    (*(&raw const (*(unsafe { AnimTypeClass::As_Reference(index) })).ImageData)
                        .cast_mut()) =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
            }
            index = (((index as i32) + (1)) as AnimType);
        }
        (*(&raw const (*(unsafe { AnimTypeClass::As_Reference(AnimType_ANIM_BEACON_VIRTUAL) }))
            .ImageData)
            .cast_mut()) =
            (*(unsafe { AnimTypeClass::As_Reference(AnimType_ANIM_BEACON) })).ImageData;
    }
}
pub unsafe fn Load_Alloc_Data_89(file: *mut FileClass) -> *mut ::libc::c_void {
    let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });
    let mut ptr: *mut libc::c_char = Box::leak(
        (0..(size as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    if !(ptr).is_null() {
        (unsafe { FileClass::Read(&raw mut (*file), (ptr as *mut ::libc::c_void), size) });
    }
    return (ptr as *mut ::libc::c_void);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TricDie_4);
    std::cell::LazyCell::force(&*&raw const TRexDie_5);
    std::cell::LazyCell::force(&*&raw const StegDie_6);
    std::cell::LazyCell::force(&*&raw const RaptDie_7);
    std::cell::LazyCell::force(&*&raw const SAMN_8);
    std::cell::LazyCell::force(&*&raw const SAMNW_9);
    std::cell::LazyCell::force(&*&raw const SAMW_10);
    std::cell::LazyCell::force(&*&raw const SAMSW_11);
    std::cell::LazyCell::force(&*&raw const SAMS_12);
    std::cell::LazyCell::force(&*&raw const SAMSE_13);
    std::cell::LazyCell::force(&*&raw const SAME_14);
    std::cell::LazyCell::force(&*&raw const SAMNE_15);
    std::cell::LazyCell::force(&*&raw const LZSmoke_16);
    std::cell::LazyCell::force(&*&raw const BurnSmall_17);
    std::cell::LazyCell::force(&*&raw const BurnMed_18);
    std::cell::LazyCell::force(&*&raw const BurnBig_19);
    std::cell::LazyCell::force(&*&raw const OnFireSmall_20);
    std::cell::LazyCell::force(&*&raw const OnFireMed_21);
    std::cell::LazyCell::force(&*&raw const OnFireBig_22);
    std::cell::LazyCell::force(&*&raw const FlameN_23);
    std::cell::LazyCell::force(&*&raw const FlameNW_24);
    std::cell::LazyCell::force(&*&raw const FlameW_25);
    std::cell::LazyCell::force(&*&raw const FlameSW_26);
    std::cell::LazyCell::force(&*&raw const FlameS_27);
    std::cell::LazyCell::force(&*&raw const FlameSE_28);
    std::cell::LazyCell::force(&*&raw const FlameE_29);
    std::cell::LazyCell::force(&*&raw const FlameNE_30);
    std::cell::LazyCell::force(&*&raw const ChemN_31);
    std::cell::LazyCell::force(&*&raw const ChemNW_32);
    std::cell::LazyCell::force(&*&raw const ChemW_33);
    std::cell::LazyCell::force(&*&raw const ChemSW_34);
    std::cell::LazyCell::force(&*&raw const ChemS_35);
    std::cell::LazyCell::force(&*&raw const ChemSE_36);
    std::cell::LazyCell::force(&*&raw const ChemE_37);
    std::cell::LazyCell::force(&*&raw const ChemNE_38);
    std::cell::LazyCell::force(&*&raw const Grenade_39);
    std::cell::LazyCell::force(&*&raw const FBall1_40);
    std::cell::LazyCell::force(&*&raw const Frag1_41);
    std::cell::LazyCell::force(&*&raw const Frag3_42);
    std::cell::LazyCell::force(&*&raw const VehHit1_43);
    std::cell::LazyCell::force(&*&raw const VehHit2_44);
    std::cell::LazyCell::force(&*&raw const VehHit3_45);
    std::cell::LazyCell::force(&*&raw const ArtExp1_46);
    std::cell::LazyCell::force(&*&raw const Napalm1_47);
    std::cell::LazyCell::force(&*&raw const Napalm2_48);
    std::cell::LazyCell::force(&*&raw const Napalm3_49);
    std::cell::LazyCell::force(&*&raw const SmokePuff_50);
    std::cell::LazyCell::force(&*&raw const Piff_51);
    std::cell::LazyCell::force(&*&raw const PiffPiff_52);
    std::cell::LazyCell::force(&*&raw const Fire3_53);
    std::cell::LazyCell::force(&*&raw const Fire3Virtual_54);
    std::cell::LazyCell::force(&*&raw const Fire1_55);
    std::cell::LazyCell::force(&*&raw const Fire1Virtual_56);
    std::cell::LazyCell::force(&*&raw const Fire4_57);
    std::cell::LazyCell::force(&*&raw const Fire4Virtual_58);
    std::cell::LazyCell::force(&*&raw const Fire2_59);
    std::cell::LazyCell::force(&*&raw const Fire2Virtual_60);
    std::cell::LazyCell::force(&*&raw const OilFieldBurn_61);
    std::cell::LazyCell::force(&*&raw const Gunfire_62);
    std::cell::LazyCell::force(&*&raw const SmokeM_63);
    std::cell::LazyCell::force(&*&raw const GUNN_64);
    std::cell::LazyCell::force(&*&raw const GUNNW_65);
    std::cell::LazyCell::force(&*&raw const GUNW_66);
    std::cell::LazyCell::force(&*&raw const GUNSW_67);
    std::cell::LazyCell::force(&*&raw const GUNS_68);
    std::cell::LazyCell::force(&*&raw const GUNSE_69);
    std::cell::LazyCell::force(&*&raw const GUNE_70);
    std::cell::LazyCell::force(&*&raw const GUNNE_71);
    std::cell::LazyCell::force(&*&raw const IonCannon_72);
    std::cell::LazyCell::force(&*&raw const AtomBomb_73);
    std::cell::LazyCell::force(&*&raw const AtomDoor_74);
    std::cell::LazyCell::force(&*&raw const CDeviator_75);
    std::cell::LazyCell::force(&*&raw const CDollar_76);
    std::cell::LazyCell::force(&*&raw const CEarth_77);
    std::cell::LazyCell::force(&*&raw const CEmpulse_78);
    std::cell::LazyCell::force(&*&raw const CInvun_79);
    std::cell::LazyCell::force(&*&raw const CMine_80);
    std::cell::LazyCell::force(&*&raw const CRapid_81);
    std::cell::LazyCell::force(&*&raw const CStealth_82);
    std::cell::LazyCell::force(&*&raw const CMissile_83);
    std::cell::LazyCell::force(&*&raw const MoveFlash_84);
    std::cell::LazyCell::force(&*&raw const ChemBall_85);
    std::cell::LazyCell::force(&*&raw const Flag_86);
    std::cell::LazyCell::force(&*&raw const Beacon_87);
    std::cell::LazyCell::force(&*&raw const BeaconVirtual_88);
    std::cell::LazyCell::force(&*&raw const Pointers_3);
}
