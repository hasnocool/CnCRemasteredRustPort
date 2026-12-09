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
pub type BulletType = libc::c_char;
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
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
pub type AnimType = i8;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_NAPALM2: AnimType = 9;
pub const AnimType_ANIM_NAPALM3: AnimType = 10;
pub const AnimType_ANIM_PIFF: AnimType = 12;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 13;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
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
pub struct BulletTypeClass {
    pub IsHigh: u32,
    pub IsArcing: u32,
    pub IsHoming: u32,
    pub IsDropping: u32,
    pub IsInvisible: u32,
    pub IsProximityArmed: u32,
    pub IsFlameEquipped: u32,
    pub IsFueled: u32,
    pub IsFaceless: u32,
    pub IsInaccurate: u32,
    pub IsTranslucent: u32,
    pub IsAntiAircraft: u32,
    pub Type: BulletType,
    pub MaxSpeed: MPHType,
    pub Warhead: WarheadType,
    pub Explosion: AnimType,
    pub ROT: u8,
    pub Arming: i32,
    pub Range: i32,
}
impl BulletTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: BulletType,
        mut ininame: *const libc::c_char,
        mut is_high: bool,
        mut is_homing: bool,
        mut is_arcing: bool,
        mut is_dropping: bool,
        mut is_invisible: bool,
        mut is_proximity_armed: bool,
        mut is_flame_equipped: bool,
        mut is_fueled: bool,
        mut is_faceless: bool,
        mut is_inaccurate: bool,
        mut is_translucent: bool,
        mut is_antiaircraft: bool,
        mut arming: i32,
        mut range: i32,
        mut maxspeed: MPHType,
        mut rot: u32,
        mut warhead: WarheadType,
        mut explosion: AnimType,
    ) {
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).IsArcing).write(0_u32);
        (&raw mut (*this).IsHoming).write(0_u32);
        (&raw mut (*this).IsDropping).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsProximityArmed).write(0_u32);
        (&raw mut (*this).IsFlameEquipped).write(0_u32);
        (&raw mut (*this).IsFueled).write(0_u32);
        (&raw mut (*this).IsFaceless).write(0_u32);
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsAntiAircraft).write(0_u32);
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).Warhead).write((0 as libc::c_char));
        (&raw mut (*this).Explosion).write(0_i8);
        (&raw mut (*this).ROT).write(0_u8);
        (&raw mut (*this).Arming).write(0_i32);
        (&raw mut (*this).Range).write(0_i32);
        (*this).Explosion = explosion;
        (*this).IsHigh = (is_high as u32);
        (*this).IsAntiAircraft = (is_antiaircraft as u32);
        (*this).IsTranslucent = (is_translucent as u32);
        (*this).IsArcing = (is_arcing as u32);
        (*this).IsHoming = (is_homing as u32);
        (*this).IsDropping = (is_dropping as u32);
        (*this).IsInvisible = (is_invisible as u32);
        (*this).IsProximityArmed = (is_proximity_armed as u32);
        (*this).IsFlameEquipped = (is_flame_equipped as u32);
        (*this).IsFueled = (is_fueled as u32);
        (*this).IsFaceless = (is_faceless as u32);
        (*this).IsInaccurate = (is_inaccurate as u32);
        (*this).Type = type_;
        (*this).Warhead = warhead;
        (*this).MaxSpeed = maxspeed;
        (*this).ROT = (rot as u8);
        (*this).Arming = arming;
        (*this).Range = range;
    }
    pub unsafe fn As_Reference(mut type_: BulletType) -> *const BulletTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_3))[(type_) as usize]);
    }
}
pub static mut ClassSniper_4: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_BULLET,
                c"50cal".as_ptr(),
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_LIGHT_SPEED,
                0_u32,
                WarheadType_WARHEAD_HOLLOW_POINT,
                AnimType_ANIM_PIFF,
            );
            __v
        }
    });
pub static mut ClassBullet_5: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_BULLET,
                c"50cal".as_ptr(),
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_LIGHT_SPEED,
                0_u32,
                WarheadType_WARHEAD_SA,
                AnimType_ANIM_PIFF,
            );
            __v
        }
    });
pub static mut ClassSpreadfire_6: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_SPREADFIRE,
                c"50cal".as_ptr(),
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_LIGHT_SPEED,
                0_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_PIFFPIFF,
            );
            __v
        }
    });
pub static mut ClassAPDS_7: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_APDS,
                c"120mm".as_ptr(),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_VERY_FAST,
                0_u32,
                WarheadType_WARHEAD_AP,
                AnimType_ANIM_VEH_HIT3,
            );
            __v
        }
    });
pub static mut Class120mm_8: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_HE,
                c"120mm".as_ptr(),
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                false,
                false,
                0,
                0,
                MPHType_MPH_MEDIUM_FAST,
                0_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_ART_EXP1,
            );
            __v
        }
    });
pub static mut ClassMissile_9: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_SSM,
                c"DRAGON".as_ptr(),
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                true,
                true,
                true,
                7,
                0,
                MPHType_MPH_ROCKET,
                5_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_FRAG1,
            );
            __v
        }
    });
pub static mut ClassMissile2_10: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_SSM2,
                c"DRAGON".as_ptr(),
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                true,
                true,
                true,
                9,
                0,
                MPHType_MPH_ROCKET,
                7_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_FRAG1,
            );
            __v
        }
    });
pub static mut ClassPatriot_11: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_SAM,
                c"MISSILE".as_ptr(),
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                true,
                0,
                0,
                MPHType_MPH_VERY_FAST,
                10_u32,
                WarheadType_WARHEAD_AP,
                AnimType_ANIM_VEH_HIT1,
            );
            __v
        }
    });
pub static mut ClassDragon_12: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_TOW,
                c"DRAGON".as_ptr(),
                true,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                true,
                true,
                3,
                0,
                MPHType_MPH_ROCKET,
                5_u32,
                WarheadType_WARHEAD_AP,
                AnimType_ANIM_VEH_HIT2,
            );
            __v
        }
    });
pub static mut ClassFlame_13: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_FLAME,
                c"FLAME".as_ptr(),
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                12,
                12,
                MPHType_MPH_FAST,
                0_u32,
                WarheadType_WARHEAD_FIRE,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ClassChem_14: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_CHEMSPRAY,
                c"FLAME".as_ptr(),
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                12,
                12,
                MPHType_MPH_FAST,
                0_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ClassNapalm_15: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_NAPALM,
                c"BOMBLET".as_ptr(),
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                24,
                24,
                MPHType_MPH_MEDIUM_SLOW,
                0_u32,
                WarheadType_WARHEAD_FIRE,
                AnimType_ANIM_NAPALM2,
            );
            __v
        }
    });
pub static mut ClassGrenade_16: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_GRENADE,
                c"BOMB".as_ptr(),
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                0,
                0,
                MPHType_MPH_MEDIUM_SLOW,
                0_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_VEH_HIT2,
            );
            __v
        }
    });
pub static mut ClassLaser_17: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_LASER,
                c"Laser".as_ptr(),
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_LIGHT_SPEED,
                0_u32,
                WarheadType_WARHEAD_LASER,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ClassNukeUp_18: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_NUKE_UP,
                c"ATOMICUP".as_ptr(),
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_VERY_FAST,
                0_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_FRAG1,
            );
            __v
        }
    });
pub static mut ClassNukeDown_19: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_NUKE_DOWN,
                c"ATOMICDN".as_ptr(),
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_VERY_FAST,
                0_u32,
                WarheadType_WARHEAD_HE,
                AnimType_ANIM_ATOM_BLAST,
            );
            __v
        }
    });
pub static mut ClassHonestJohn_20: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_HONEST_JOHN,
                c"MISSILE".as_ptr(),
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                10,
                0,
                MPHType_MPH_FAST,
                10_u32,
                WarheadType_WARHEAD_FIRE,
                AnimType_ANIM_NAPALM3,
            );
            __v
        }
    });
pub static mut ClassHeadButt_21: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_HEADBUTT,
                c"GORE".as_ptr(),
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_LIGHT_SPEED,
                0_u32,
                WarheadType_WARHEAD_HEADBUTT,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
pub static mut ClassTRexBite_22: std::cell::LazyCell<BulletTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
            BulletTypeClass::construct(
                &raw mut __v,
                BulletType_BULLET_TREXBITE,
                c"CHEW".as_ptr(),
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                0,
                0,
                MPHType_MPH_LIGHT_SPEED,
                0_u32,
                WarheadType_WARHEAD_FEEDME,
                AnimType_ANIM_NONE,
            );
            __v
        }
    });
static mut Pointers_3: std::cell::LazyCell<[*const BulletTypeClass; 19]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassSniper_4))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassBullet_5))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassAPDS_7))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Class120mm_8))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassMissile_9))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassMissile2_10))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassPatriot_11))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassDragon_12))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassFlame_13))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassChem_14))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassNapalm_15))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassGrenade_16))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassLaser_17))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassNukeUp_18))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassNukeDown_19))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHonestJohn_20))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassSpreadfire_6))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassHeadButt_21))
                as *const BulletTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTRexBite_22))
                as *const BulletTypeClass),
        ]
    });
impl BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn One_Time() {
        let mut index: BulletType = (0 as libc::c_char);
        index = BulletType_BULLET_FIRST;
        'loop_: while ((index as i32) < (BulletType_BULLET_COUNT as i32)) {
            'for_body: {
                let bullet: *const BulletTypeClass =
                    (unsafe { BulletTypeClass::As_Reference(index) });
                let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                if !((*bullet).IsInvisible != 0) {
                    (unsafe {
                        _makepath_0(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (*bullet).IniName.as_ptr(),
                            c".SHP".as_ptr(),
                        )
                    });
                    object_unsafe!(
                        file,
                        RawFileClass::construct_1((fullname.as_mut_ptr()).cast_const())
                    );
                    if ((unsafe { RawFileClass::Is_Available(&raw mut file, 0) }) != 0) {
                        (*(&raw const (*bullet).ImageData).cast_mut()) =
                            (unsafe { Load_Alloc_Data_23(&mut file) }).cast_const();
                    } else {
                        (*(&raw const (*bullet).ImageData).cast_mut()) = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
                    }
                }
            }
            index = (((index as i32) + (1)) as BulletType);
        }
    }
}
pub unsafe fn Load_Alloc_Data_23(file: *mut FileClass) -> *mut ::libc::c_void {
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
    std::cell::LazyCell::force(&*&raw const ClassSniper_4);
    std::cell::LazyCell::force(&*&raw const ClassBullet_5);
    std::cell::LazyCell::force(&*&raw const ClassSpreadfire_6);
    std::cell::LazyCell::force(&*&raw const ClassAPDS_7);
    std::cell::LazyCell::force(&*&raw const Class120mm_8);
    std::cell::LazyCell::force(&*&raw const ClassMissile_9);
    std::cell::LazyCell::force(&*&raw const ClassMissile2_10);
    std::cell::LazyCell::force(&*&raw const ClassPatriot_11);
    std::cell::LazyCell::force(&*&raw const ClassDragon_12);
    std::cell::LazyCell::force(&*&raw const ClassFlame_13);
    std::cell::LazyCell::force(&*&raw const ClassChem_14);
    std::cell::LazyCell::force(&*&raw const ClassNapalm_15);
    std::cell::LazyCell::force(&*&raw const ClassGrenade_16);
    std::cell::LazyCell::force(&*&raw const ClassLaser_17);
    std::cell::LazyCell::force(&*&raw const ClassNukeUp_18);
    std::cell::LazyCell::force(&*&raw const ClassNukeDown_19);
    std::cell::LazyCell::force(&*&raw const ClassHonestJohn_20);
    std::cell::LazyCell::force(&*&raw const ClassHeadButt_21);
    std::cell::LazyCell::force(&*&raw const ClassTRexBite_22);
    std::cell::LazyCell::force(&*&raw const Pointers_3);
}
