extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 8;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_COLT45: WeaponType = 0;
pub const WeaponType_WEAPON_ACK_ACK: WeaponType = 1;
pub const WeaponType_WEAPON_VULCAN: WeaponType = 2;
pub const WeaponType_WEAPON_MAVERICK: WeaponType = 3;
pub const WeaponType_WEAPON_CAMERA: WeaponType = 4;
pub const WeaponType_WEAPON_FIREBALL: WeaponType = 5;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 6;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 7;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 8;
pub const WeaponType_WEAPON_M16: WeaponType = 9;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 10;
pub const WeaponType_WEAPON_HELLFIRE: WeaponType = 11;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 12;
pub const WeaponType_WEAPON_75MM: WeaponType = 13;
pub const WeaponType_WEAPON_90MM: WeaponType = 14;
pub const WeaponType_WEAPON_105MM: WeaponType = 15;
pub const WeaponType_WEAPON_120MM: WeaponType = 16;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 17;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 18;
pub const WeaponType_WEAPON_155MM: WeaponType = 19;
pub const WeaponType_WEAPON_M60MG: WeaponType = 20;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 21;
pub const WeaponType_WEAPON_TESLA_ZAP: WeaponType = 22;
pub const WeaponType_WEAPON_NIKE: WeaponType = 23;
pub const WeaponType_WEAPON_8INCH: WeaponType = 24;
pub const WeaponType_WEAPON_STINGER: WeaponType = 25;
pub const WeaponType_WEAPON_TORPEDO: WeaponType = 26;
pub const WeaponType_WEAPON_2INCH: WeaponType = 27;
pub const WeaponType_WEAPON_DEPTH_CHARGE: WeaponType = 28;
pub const WeaponType_WEAPON_PARA_BOMB: WeaponType = 29;
pub const WeaponType_WEAPON_DOGJAW: WeaponType = 30;
pub const WeaponType_WEAPON_HEAL: WeaponType = 31;
pub const WeaponType_WEAPON_SCUD: WeaponType = 32;
pub const WeaponType_WEAPON_FLAMER: WeaponType = 33;
pub const WeaponType_WEAPON_REDEYE: WeaponType = 34;
pub const WeaponType_WEAPON_COUNT: WeaponType = 35;
pub const WeaponType_WEAPON_FIRST: WeaponType = 0;
pub type BulletType = libc::c_char;
pub const BulletType_BULLET_NONE: BulletType = -1;
pub const BulletType_BULLET_INVISIBLE: BulletType = 0;
pub const BulletType_BULLET_CANNON: BulletType = 1;
pub const BulletType_BULLET_ACK: BulletType = 2;
pub const BulletType_BULLET_TORPEDO: BulletType = 3;
pub const BulletType_BULLET_FROG: BulletType = 4;
pub const BulletType_BULLET_HEAT_SEEKER: BulletType = 5;
pub const BulletType_BULLET_LASER_GUIDED: BulletType = 6;
pub const BulletType_BULLET_LOBBED: BulletType = 7;
pub const BulletType_BULLET_BOMBLET: BulletType = 8;
pub const BulletType_BULLET_BALLISTIC: BulletType = 9;
pub const BulletType_BULLET_PARACHUTE: BulletType = 10;
pub const BulletType_BULLET_FIREBALL: BulletType = 11;
pub const BulletType_BULLET_DOG: BulletType = 12;
pub const BulletType_BULLET_CATAPULT: BulletType = 13;
pub const BulletType_BULLET_AAMISSILE: BulletType = 14;
pub const BulletType_BULLET_GPS_SATELLITE: BulletType = 15;
pub const BulletType_BULLET_NUKE_UP: BulletType = 16;
pub const BulletType_BULLET_NUKE_DOWN: BulletType = 17;
pub const BulletType_BULLET_COUNT: BulletType = 18;
pub const BulletType_BULLET_FIRST: BulletType = 0;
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
pub type ThreatType = u16;
pub const ThreatType_THREAT_NORMAL: ThreatType = 0;
pub const ThreatType_THREAT_RANGE: ThreatType = 1;
pub const ThreatType_THREAT_AREA: ThreatType = 2;
pub const ThreatType_THREAT_AIR: ThreatType = 4;
pub const ThreatType_THREAT_INFANTRY: ThreatType = 8;
pub const ThreatType_THREAT_VEHICLES: ThreatType = 16;
pub const ThreatType_THREAT_BUILDINGS: ThreatType = 32;
pub const ThreatType_THREAT_TIBERIUM: ThreatType = 64;
pub const ThreatType_THREAT_BOATS: ThreatType = 128;
pub const ThreatType_THREAT_CIVILIANS: ThreatType = 256;
pub const ThreatType_THREAT_CAPTURE: ThreatType = 512;
pub const ThreatType_THREAT_FAKES: ThreatType = 1024;
pub const ThreatType_THREAT_POWER: ThreatType = 2048;
pub const ThreatType_THREAT_FACTORIES: ThreatType = 4096;
pub const ThreatType_THREAT_BASE_DEFENSE: ThreatType = 8192;
pub unsafe fn operator_bitor_0(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub type VocType = i16;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_GIRL_OKAY: VocType = 0;
pub const VocType_VOC_GIRL_YEAH: VocType = 1;
pub const VocType_VOC_GUY_OKAY: VocType = 2;
pub const VocType_VOC_GUY_YEAH: VocType = 3;
pub const VocType_VOC_MINELAY1: VocType = 4;
pub const VocType_VOC_ACKNOWL: VocType = 5;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub static mut PRECISION_1: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_from(u32, construct_2, value)]
#[cpp_from(*const libc::c_char , construct_3, value)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_4(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (((value as u16) as u32) << (16));
    }
    pub unsafe fn construct_2(this: *mut Self, mut value: u32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (((value as u16) as u32) << (16));
    }
    pub unsafe fn construct_3(this: *mut Self, mut ascii: *const libc::c_char) {
        (&raw mut (*this).Raw).write(0_u32);
        if (ascii).is_null() {
            (*this).Raw = 0_u32;
            return;
        }
        let mut wholepart: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isspace_2(((*ascii) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const libc::c_char = ascii;
        'loop_: while ((unsafe { isdigit_3(((*tptr) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as libc::c_char) as i32)) {
            (*this).Raw = (((((unsafe { atoi_4(ascii) }) as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Raw = 0_u32;
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as libc::c_char) as i32))
            {
                (*this).Raw = ((((unsafe { atoi_4(wholepart) }) as u16) as u32) << (16));
            }
            let mut fracpart: *const libc::c_char =
                (libc::strchr(ascii, (('.' as libc::c_char) as i32)) as *const libc::c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { atoi_4(fracpart) }) as u32);
                let mut len: i32 = 0;
                let mut base: u32 = 1_u32;
                let mut fptr: *const libc::c_char = fracpart;
                'loop_: while ((unsafe { isdigit_3(((*fptr) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    len.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                (*this).Raw |= ((((frac as u64).wrapping_mul(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
                ))
                .wrapping_div((base as u64))) as u32);
            }
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32 {
        object_unsafe!(temp, fixed, &(*this));
        (unsafe { fixed::operator_mul_assign(&raw mut temp, rvalue) });
        return ((unsafe { fixed::to_u32(&raw const temp) }) as i32);
    }
    pub unsafe fn operator_eq(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw)
            == ((rvalue as u32)
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)))));
    }
    pub unsafe fn Raw_Bits(this: *const Self) -> u32 {
        return (*this).Raw;
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (*rvalue).Raw;
    }
}
impl CopyAssignableUnsafe for fixed {
    unsafe fn copy_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (*rvalue).Raw;
        return &mut (*this);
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
pub unsafe fn stricmp_5(mut first: *const libc::c_char, mut second: *const libc::c_char) -> i32 {
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: i32 = (unsafe { tolower_6((((*first) as u8) as i32)) });
        let mut b: i32 = (unsafe { tolower_6((((*second) as u8) as i32)) });
        if ((a) != (b)) {
            return ((a) - (b));
        }
        first.postfix_inc();
        second.postfix_inc();
    }
    return ((unsafe { tolower_6((((*first) as u8) as i32)) })
        - (unsafe { tolower_6((((*second) as u8) as i32)) }));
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
    pub ID: i32,
    pub IniName: *const libc::c_char,
    pub IsWallDestroyer: bool,
}
impl WarheadTypeClass {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName);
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
pub struct BulletTypeClass {
    pub ID: i32,
    pub IniName: *const libc::c_char,
    pub IsAntiAircraft: u32,
    pub IsAntiGround: u32,
}
impl BulletTypeClass {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName);
    }
}
pub type anon_7 = u32;
pub const anon_7_WARHEAD_HEAP_CAPACITY: anon_7 = 16;
pub const anon_7_WARHEAD_HEAP_SLOT: anon_7 = 64;
pub const anon_7_BULLET_HEAP_CAPACITY: anon_7 = 32;
pub const anon_7_BULLET_HEAP_SLOT: anon_7 = 64;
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
pub union WarheadHeapStorage {
    pub Bytes: [u8; 1024],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for WarheadHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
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
pub union BulletHeapStorage {
    pub Bytes: [u8; 2048],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for BulletHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WarheadHeap {
    Storage: WarheadHeapStorage,
    ActivePointers: [*mut WarheadTypeClass; 16],
    ActiveCount: i32,
}
impl WarheadHeap {
    pub unsafe fn Alloc(this: *mut Self) -> *mut WarheadTypeClass {
        if (((*this).ActiveCount) < (anon_7_WARHEAD_HEAP_CAPACITY as i32)) {
            let mut pointer: *mut WarheadTypeClass = (((*this)
                .Storage
                .Bytes
                .as_mut_ptr()
                .offset((((*this).ActiveCount) * (anon_7_WARHEAD_HEAP_SLOT as i32)) as isize))
                as *mut WarheadTypeClass);
            (*this).ActivePointers[((*this).ActiveCount) as usize] = pointer;
            (*this).ActiveCount.postfix_inc();
            {
                let mut __tmp_0 = { (pointer as *mut ::libc::c_void) };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in 0..(anon_7_WARHEAD_HEAP_SLOT as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
            return (pointer);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WarheadTypeClass {
        return (*this).ActivePointers[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
}
impl DefaultConstructibleUnsafe for WarheadHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<WarheadHeapStorage>::default());
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_7_WARHEAD_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl Default for WarheadHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WarheadHeap = <WarheadHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletHeap {
    Storage: BulletHeapStorage,
    ActivePointers: [*mut BulletTypeClass; 32],
    ActiveCount: i32,
}
impl BulletHeap {
    pub unsafe fn Alloc(this: *mut Self) -> *mut BulletTypeClass {
        if (((*this).ActiveCount) < (anon_7_BULLET_HEAP_CAPACITY as i32)) {
            let mut pointer: *mut BulletTypeClass = (((*this)
                .Storage
                .Bytes
                .as_mut_ptr()
                .offset((((*this).ActiveCount) * (anon_7_BULLET_HEAP_SLOT as i32)) as isize))
                as *mut BulletTypeClass);
            (*this).ActivePointers[((*this).ActiveCount) as usize] = pointer;
            (*this).ActiveCount.postfix_inc();
            {
                let mut __tmp_1 = { (pointer as *mut ::libc::c_void) };
                let byte_0 = __tmp_1 as *mut u8;
                for offset in 0..(anon_7_BULLET_HEAP_SLOT as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_1
            };
            return (pointer);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BulletTypeClass {
        return (*this).ActivePointers[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
}
impl DefaultConstructibleUnsafe for BulletHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<BulletHeapStorage>::default());
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 32]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_7_BULLET_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl Default for BulletHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletHeap = <BulletHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn WarheadTable_8() -> *mut WarheadHeap {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut table_9));
}
static mut table_9: std::cell::LazyCell<WarheadHeap> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: WarheadHeap = <WarheadHeap>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub unsafe fn BulletTable_10() -> *mut BulletHeap {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut table_11));
}
static mut table_11: std::cell::LazyCell<BulletHeap> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BulletHeap = <BulletHeap>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub type anon_12 = u32;
pub const anon_12_WEAPON_HEAP_CAPACITY: anon_12 = 64;
pub const anon_12_WEAPON_HEAP_SLOT: anon_12 = 128;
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
pub union WeaponHeapStorage {
    pub Bytes: [u8; 8192],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for WeaponHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct WeaponHeap {
    Storage: WeaponHeapStorage,
    FreeFlag: [bool; 64],
    ActivePointers: [*mut WeaponTypeClass; 64],
    ActiveCount: i32,
    Size: i32,
}
impl WeaponHeap {
    pub unsafe fn ID(this: *const Self, mut pointer: *const WeaponTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).Size != 0) {
            return ((((((pointer as *const libc::c_char) as usize
                - ((*this).Storage.Bytes.as_ptr() as *const libc::c_char) as usize)
                / ::std::mem::size_of::<libc::c_char>()) as i64)
                / ((*this).Size as i64)) as i32);
        }
        return (-1_i32);
    }
    pub unsafe fn Alloc(this: *mut Self) -> *mut WeaponTypeClass {
        if (((*this).ActiveCount) < (anon_12_WEAPON_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_12_WEAPON_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut WeaponTypeClass = (((*this)
                    .Storage
                    .Bytes
                    .as_mut_ptr()
                    .offset(((index) * ((*this).Size)) as isize))
                    as *mut WeaponTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                {
                    let mut __tmp_2 = { (pointer as *mut ::libc::c_void) };
                    let byte_0 = __tmp_2 as *mut u8;
                    for offset in 0..((*this).Size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    __tmp_2
                };
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut WeaponTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 =
                (unsafe { WeaponHeap::ID((this).cast_const(), (pointer).cast_const()) });
            if ((index) >= (0)) && ((index) < (anon_12_WEAPON_HEAP_CAPACITY as i32)) {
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
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut WeaponTypeClass {
        return (*this).ActivePointers[(index) as usize];
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Capacity(this: *const Self) -> i32 {
        return (anon_12_WEAPON_HEAP_CAPACITY as i32);
    }
}
impl DefaultConstructibleUnsafe for WeaponHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<WeaponHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 64]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        (&raw mut (*this).Size).write((anon_12_WEAPON_HEAP_SLOT as i32));
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_12_WEAPON_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = false;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl DestructibleUnsafe for WeaponHeap {
    unsafe fn destroy(this: *mut Self) {}
}
pub static mut ArmorName_13: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"none".as_ptr(),
            c"wood".as_ptr(),
            c"light".as_ptr(),
            c"heavy".as_ptr(),
            c"concrete".as_ptr(),
        ]
    });
pub type anon_14 = u32;
pub const anon_14_MAX_WEAPON_ENTRIES: anon_14 = 16;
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
pub struct CCINIClass_WeaponIniEntry {
    pub Section: *const libc::c_char,
    pub Name: *const libc::c_char,
    pub Value: *const libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_WeaponIniEntry; 16],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: *const libc::c_char,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section, section)) == (0))
                        && ((libc::strcmp((*this).Entries[(index) as usize].Name, entry)) == (0))
                    {
                        (*this).Entries[(index) as usize].Value = value;
                        return true;
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Count) >= (anon_14_MAX_WEAPON_ENTRIES as i32)) {
            return false;
        }
        (*this).Entries[((*this).Count) as usize].Section = section;
        (*this).Entries[((*this).Count) as usize].Name = entry;
        (*this).Entries[((*this).Count) as usize].Value = value;
        (*this).Count.postfix_inc();
        return true;
    }
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> *const CCINIClass_WeaponIniEntry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section, section)) == (0)) {
                        if ((entry).is_null())
                            || ((libc::strcmp((*this).Entries[(index) as usize].Name, entry))
                                == (0))
                        {
                            return (&(*this).Entries[(index) as usize]
                                as *const CCINIClass_WeaponIniEntry);
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *const CCINIClass_WeaponIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            defvalue = (unsafe { CCINIClass::Parse_Int((*entryptr).Value) });
        }
        return (defvalue);
    }
    pub unsafe fn Parse_Hex(mut text: *const libc::c_char, mut count: i32) -> i32 {
        let mut value: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) && ((*text.offset((index) as isize)) != 0) {
                'for_body: {
                    let mut digit: libc::c_char = (*text.offset((index) as isize));
                    let mut number: i32 = 0_i32;
                    if ((digit as i32) >= (('0' as libc::c_char) as i32))
                        && ((digit as i32) <= (('9' as libc::c_char) as i32))
                    {
                        number = ((digit as i32) - (('0' as libc::c_char) as i32));
                    } else if ((digit as i32) >= (('a' as libc::c_char) as i32))
                        && ((digit as i32) <= (('f' as libc::c_char) as i32))
                    {
                        number = (((digit as i32) - (('a' as libc::c_char) as i32)) + (10));
                    } else if ((digit as i32) >= (('A' as libc::c_char) as i32))
                        && ((digit as i32) <= (('F' as libc::c_char) as i32))
                    {
                        number = (((digit as i32) - (('A' as libc::c_char) as i32)) + (10));
                    } else {
                        break 'loop_;
                    }
                    value = (((value) * (16)) + (number));
                }
                index.postfix_inc();
            }
        }
        return (value);
    }
    pub unsafe fn Parse_Int(mut text: *const libc::c_char) -> i32 {
        if (((*text) as i32) == (('$' as libc::c_char) as i32)) {
            return (unsafe { CCINIClass::Parse_Hex(text.offset((1) as isize), 64) });
        }
        let mut length: i32 = ((libc::strlen(text)) as i32);
        if ((length) > (0))
            && ((((*text.offset(((length) - (1)) as isize)) as i32)
                == (('h' as libc::c_char) as i32))
                || (((*text.offset(((length) - (1)) as isize)) as i32)
                    == (('H' as libc::c_char) as i32)))
        {
            return (unsafe { CCINIClass::Parse_Hex(text, ((length) - (1))) });
        }
        return (unsafe { atoi_4(text) });
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: bool,
    ) -> bool {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *const CCINIClass_WeaponIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            'switch: {
                match { ((*(*entryptr).Value) as i32) } {
                    __v if __v == (('Y' as libc::c_char) as i32)
                        || __v == (('y' as libc::c_char) as i32)
                        || __v == (('T' as libc::c_char) as i32)
                        || __v == (('t' as libc::c_char) as i32)
                        || __v == (('1' as libc::c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as libc::c_char) as i32)
                        || __v == (('n' as libc::c_char) as i32)
                        || __v == (('F' as libc::c_char) as i32)
                        || __v == (('f' as libc::c_char) as i32)
                        || __v == (('0' as libc::c_char) as i32) =>
                    {
                        return (false);
                    }
                    _ => {}
                }
            };
        }
        return (defvalue);
    }
    pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            if (!((buffer).is_null())) && ((size) > (0)) {
                (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            }
            return (0);
        }
        let mut entryptr: *const CCINIClass_WeaponIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if !(entryptr).is_null() {
            if !((*entryptr).Value).is_null() {
                defvalue = (*entryptr).Value;
            }
        }
        if ((buffer).is_null()) || (!(size != 0)) {
            return (0);
        } else if (defvalue).is_null() {
            (*buffer.offset((0) as isize)) = ('\0' as libc::c_char);
            return (0);
        } else if (((buffer).cast_const()) == (defvalue)) {
            return ((libc::strlen((buffer).cast_const())) as i32);
        } else {
            (unsafe { strncpy_15(buffer, defvalue, (size as usize)) });
            (*buffer.offset(((size) - (1)) as isize)) = ('\0' as libc::c_char);
            let mut first: i32 = 0;
            'loop_: while ((*buffer.offset((first) as isize)) != 0)
                && ((unsafe { isspace_2(((*buffer.offset((first) as isize)) as i32)) }) != 0)
            {
                first.postfix_inc();
            }
            if (first != 0) {
                let mut index: i32 = 0;
                'loop_: while ((*buffer.offset(((first) + (index)) as isize)) != 0) {
                    (*buffer.offset((index) as isize)) =
                        (*buffer.offset(((first) + (index)) as isize));
                    index.postfix_inc();
                }
                (*buffer.offset((index) as isize)) = ('\0' as libc::c_char);
            }
            let mut last: i32 = (((libc::strlen((buffer).cast_const())) as i32) - (1));
            'loop_: while ((last) >= (0))
                && ((unsafe { isspace_2(((*buffer.offset((last) as isize)) as i32)) }) != 0)
            {
                (*buffer.offset((last) as isize)) = ('\0' as libc::c_char);
                last.postfix_dec();
            }
            return ((libc::strlen((buffer).cast_const())) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn Get_Fixed(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        defvalue: *mut fixed,
    ) {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        object_unsafe!(retval, fixed, defvalue);
        if ((unsafe {
            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            CCINIClass::Get_String(this, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                fixed::construct_3(&raw mut _rvalue, (buffer.as_mut_ptr()).cast_const());
                assign_unsafe!(retval = _rvalue)
            });
        }
        ConstructFromUnsafe::construct_from(__return, &(retval));
        return;
    }
    pub unsafe fn _Scale_To_256(mut val: i32) -> i32 {
        val = if ((val) < (100)) { val } else { 100 };
        val = if ((val) > (0)) { val } else { 0 };
        val = (((val) * (256)) / (100));
        val = if ((val) < (255)) { val } else { 255 };
        return (val);
    }
    pub unsafe fn Get_MPHType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: MPHType,
    ) -> MPHType {
        let mut val: i32 = (unsafe {
            CCINIClass::Get_Int(this, section, entry, (((defvalue as i32) * (100)) / (256)))
        });
        return ((unsafe { CCINIClass::_Scale_To_256(val) }) as MPHType);
    }
    pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: u16,
    ) -> u16 {
        let mut result: fixed = {
            let mut __v: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _defvalue: fixed = {
                    let mut __v: fixed = <fixed>::zero_init();
                    fixed::construct_4(&raw mut __v, (defvalue as i32), 256);
                    __v
                };
                CCINIClass::Get_Fixed(this, &raw mut __v, section, entry, &mut _defvalue)
            });
            __v
        };
        return ((unsafe { fixed::operator_mul(&raw const result, 256) }) as u16);
    }
    pub unsafe fn Voc_From_Name(mut name: *const libc::c_char) -> VocType {
        if (name).is_null() {
            return (VocType_VOC_NONE);
        }
        {
            let mut voc: i32 = 0;
            'loop_: while ((voc) < (6)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_5(
                            name,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Names_16))
                                [(voc) as usize],
                        )
                    }) == (0))
                    {
                        return ((voc) as VocType);
                    }
                }
                voc.postfix_inc();
            }
        }
        return (VocType_VOC_NONE);
    }
    pub unsafe fn Voc_Name(mut voc: VocType) -> *const libc::c_char {
        if ((voc as i32) == (VocType_VOC_NONE as i32)) {
            return (c"none").as_ptr();
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Names_17))[(voc as i32) as usize]);
    }
    pub unsafe fn Anim_Name(mut anim: AnimType) -> *const libc::c_char {
        if ((anim as i32) == (AnimType_ANIM_NONE as i32)) {
            return (c"").as_ptr();
        }
        return (c"").as_ptr();
    }
    pub unsafe fn Anim_From_Name(mut name: *const libc::c_char) -> AnimType {
        return (AnimType_ANIM_NONE);
    }
    pub unsafe fn Get_VocType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: VocType,
    ) -> VocType {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        (unsafe {
            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            CCINIClass::Get_String(
                this,
                section,
                entry,
                (unsafe { CCINIClass::Voc_Name(defvalue) }),
                _buffer,
                _size,
            )
        });
        return (unsafe { CCINIClass::Voc_From_Name((buffer.as_mut_ptr()).cast_const()) });
    }
    pub unsafe fn Get_AnimType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: AnimType,
    ) -> AnimType {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        (unsafe {
            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            CCINIClass::Get_String(
                this,
                section,
                entry,
                (unsafe { CCINIClass::Anim_Name(defvalue) }),
                _buffer,
                _size,
            )
        });
        return (unsafe { CCINIClass::Anim_From_Name((buffer.as_mut_ptr()).cast_const()) });
    }
    pub unsafe fn Get_WarheadType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: WarheadType,
    ) -> WarheadType {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        if ((unsafe {
            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            CCINIClass::Get_String(this, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            {
                let mut wh: WarheadType = WarheadType_WARHEAD_FIRST;
                'loop_: while ((wh as i32) < (WarheadType_WARHEAD_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_5(
                                (unsafe {
                                    WarheadTypeClass::Name(
                                        &raw const (*(unsafe { WarheadTypeClass::As_Pointer(wh) })
                                            .cast_const()),
                                    )
                                }),
                                (buffer.as_mut_ptr()).cast_const(),
                            )
                        }) == (0))
                        {
                            return (wh);
                        }
                    }
                    wh = (((wh as i32) + (1)) as WarheadType);
                }
            }
        }
        return (defvalue);
    }
    pub unsafe fn Get_BulletType(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: BulletType,
    ) -> BulletType {
        let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        if ((unsafe {
            let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
            CCINIClass::Get_String(this, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            {
                let mut proj: BulletType = BulletType_BULLET_FIRST;
                'loop_: while ((proj as i32) < (BulletType_BULLET_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_5(
                                (unsafe {
                                    BulletTypeClass::Name(
                                        &raw const (*(unsafe {
                                            BulletTypeClass::As_Reference(proj)
                                        })),
                                    )
                                }),
                                (buffer.as_mut_ptr()).cast_const(),
                            )
                        }) == (0))
                        {
                            return (proj);
                        }
                    }
                    proj = (((proj as i32) + (1)) as BulletType);
                }
            }
        }
        return (defvalue);
    }
}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Entries).write([<CCINIClass_WeaponIniEntry>::default(); 16]);
        (&raw mut (*this).Count).write(0);
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = <CCINIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut Names_16: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"GIRLOKAY".as_ptr(),
            c"GIRLYEAH".as_ptr(),
            c"GUYOKAY1".as_ptr(),
            c"GUYYEAH1".as_ptr(),
            c"MINELAY1".as_ptr(),
            c"ACKNO".as_ptr(),
        ]
    });
static mut Names_17: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"GIRLOKAY".as_ptr(),
            c"GIRLYEAH".as_ptr(),
            c"GUYOKAY1".as_ptr(),
            c"GUYYEAH1".as_ptr(),
            c"MINELAY1".as_ptr(),
            c"ACKNO".as_ptr(),
        ]
    });
impl WarheadTypeClass {
    pub unsafe fn As_Pointer(mut weapon: WarheadType) -> *mut WarheadTypeClass {
        if ((weapon as i32) != (WarheadType_WARHEAD_NONE as i32)) {
            return (unsafe {
                WarheadHeap::Ptr(&raw const (*(unsafe { WarheadTable_8() })), (weapon as i32))
            });
        }
        return std::ptr::null_mut();
    }
}
impl BulletTypeClass {
    pub unsafe fn As_Reference(mut type_: BulletType) -> *mut BulletTypeClass {
        return &mut (*(unsafe {
            BulletHeap::Ptr(&raw const (*(unsafe { BulletTable_10() })), (type_ as i32))
        }));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NoInitClass {}
impl DefaultConstructibleUnsafe for NoInitClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = <NoInitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(*const libc::c_char , construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
pub struct WeaponTypeClass {
    pub ID: i32,
    pub IniName: *const libc::c_char,
    pub IsTurboBoosted: u32,
    pub IsSupressed: u32,
    pub IsCamera: u32,
    pub IsElectric: u32,
    pub Burst: i32,
    pub Bullet: *const BulletTypeClass,
    pub Attack: i32,
    pub MaxSpeed: MPHType,
    pub WarheadPtr: *const WarheadTypeClass,
    pub ROF: i32,
    pub Range: u16,
    pub Sound: VocType,
    pub Anim: AnimType,
}
impl WeaponTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).ID).write(
            (unsafe {
                WeaponHeap::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18)),
                    (this).cast_const(),
                )
            }),
        );
        (&raw mut (*this).IniName).write(name);
        (&raw mut (*this).IsTurboBoosted).write(0_u32);
        (&raw mut (*this).IsSupressed).write((false as u32));
        (&raw mut (*this).IsCamera).write((false as u32));
        (&raw mut (*this).IsElectric).write((false as u32));
        (&raw mut (*this).Burst).write(1);
        (&raw mut (*this).Bullet).write(std::ptr::null());
        (&raw mut (*this).Attack).write(0);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).WarheadPtr).write(std::ptr::null());
        (&raw mut (*this).ROF).write(0);
        (&raw mut (*this).Range).write(0_u16);
        (&raw mut (*this).Sound).write(VocType_VOC_NONE);
        (&raw mut (*this).Anim).write(AnimType_ANIM_NONE);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write(std::ptr::null());
        (&raw mut (*this).IsTurboBoosted).write(0_u32);
        (&raw mut (*this).IsSupressed).write(0_u32);
        (&raw mut (*this).IsCamera).write(0_u32);
        (&raw mut (*this).IsElectric).write(0_u32);
        (&raw mut (*this).Burst).write(0_i32);
        (&raw mut (*this).Bullet).write(std::ptr::null());
        (&raw mut (*this).Attack).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).WarheadPtr).write(std::ptr::null());
        (&raw mut (*this).ROF).write(0_i32);
        (&raw mut (*this).Range).write(0_u16);
        (&raw mut (*this).Sound).write(0_i16);
        (&raw mut (*this).Anim).write((0 as libc::c_char));
    }
    pub unsafe fn operator_new_5(
        mut _a0: usize,
        mut ptr: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        return (ptr);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName);
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {}
    pub unsafe fn Decode_Pointers(this: *mut Self) {}
}
pub static mut Weapons_18: std::cell::LazyCell<WeaponHeap> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: WeaponHeap = <WeaponHeap>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18))
        });
        __static
    }
});
impl WeaponTypeClass {}
impl DestructibleUnsafe for WeaponTypeClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).IniName = std::ptr::null();
        (*this).Bullet = std::ptr::null();
        (*this).WarheadPtr = std::ptr::null();
    }
}
impl WeaponTypeClass {
    pub unsafe fn operator_new_4(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            WeaponHeap::Alloc(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18)))
        }) as *mut ::libc::c_void);
    }
}
impl WeaponTypeClass {
    pub unsafe fn operator_delete(mut pointer: *mut ::libc::c_void) {
        (unsafe {
            WeaponHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18)),
                (pointer as *mut WeaponTypeClass),
            )
        });
    }
}
impl WeaponTypeClass {
    pub unsafe fn As_Pointer(mut weapon: WeaponType) -> *mut WeaponTypeClass {
        if ((weapon as i32) != (WeaponType_WEAPON_NONE as i32)) {
            return (unsafe {
                WeaponHeap::Ptr(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18)),
                    (weapon as i32),
                )
            });
        }
        return std::ptr::null_mut();
    }
}
impl WeaponTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { WeaponTypeClass::Name((this).cast_const()) }),
                std::ptr::null(),
            )
        }) {
            (*this).IsSupressed = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsSupressed != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Supress".as_ptr(), _defvalue)
            }) as u32);
            (*this).Burst = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: i32 = (*this).Burst;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Burst".as_ptr(), _defvalue)
            });
            (*this).Attack = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: i32 = (*this).Attack;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Damage".as_ptr(), _defvalue)
            });
            (*this).MaxSpeed = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: MPHType = (*this).MaxSpeed;
                CCINIClass::Get_MPHType(&raw const (*ini), _section, c"Speed".as_ptr(), _defvalue)
            });
            (*this).ROF = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: i32 = (*this).ROF;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"ROF".as_ptr(), _defvalue)
            });
            (*this).Range = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: u16 = (*this).Range;
                CCINIClass::Get_Lepton(&raw const (*ini), _section, c"Range".as_ptr(), _defvalue)
            });
            (*this).Sound = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: VocType = (*this).Sound;
                CCINIClass::Get_VocType(&raw const (*ini), _section, c"Report".as_ptr(), _defvalue)
            });
            (*this).Anim = (unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: AnimType = (*this).Anim;
                CCINIClass::Get_AnimType(&raw const (*ini), _section, c"Anim".as_ptr(), _defvalue)
            });
            (*this).IsCamera = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsCamera != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Camera".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsElectric = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsElectric != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Charges".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsTurboBoosted = ((unsafe {
                let _section: *const libc::c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let _defvalue: bool = ((*this).IsTurboBoosted != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"TurboBoost".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            let mut wtype: WarheadType = if (!(((*this).WarheadPtr).is_null())) {
                (((*(*this).WarheadPtr).ID) as WarheadType)
            } else {
                WarheadType_WARHEAD_NONE
            };
            wtype = (unsafe {
                CCINIClass::Get_WarheadType(
                    &raw const (*ini),
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) }),
                    c"Warhead".as_ptr(),
                    wtype,
                )
            });
            if ((wtype as i32) != (WarheadType_WARHEAD_NONE as i32)) {
                (*this).WarheadPtr = (unsafe { WarheadTypeClass::As_Pointer(wtype) }).cast_const();
            } else {
                (*this).WarheadPtr = std::ptr::null();
            }
            let mut btype: BulletType = if (!(((*this).Bullet).is_null())) {
                (((*(*this).Bullet).ID) as BulletType)
            } else {
                BulletType_BULLET_NONE
            };
            btype = (unsafe {
                CCINIClass::Get_BulletType(
                    &raw const (*ini),
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) }),
                    c"Projectile".as_ptr(),
                    btype,
                )
            });
            if ((btype as i32) != (BulletType_BULLET_NONE as i32)) {
                (*this).Bullet = (unsafe { BulletTypeClass::As_Reference(btype) }).cast_const();
            } else {
                (*this).Bullet = std::ptr::null();
            }
            return (true);
        }
        return (false);
    }
}
pub unsafe fn Weapon_From_Name_19(mut name: *const libc::c_char) -> WeaponType {
    if !(!(name).is_null()) {
        return (WeaponType_WEAPON_NONE);
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                WeaponHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18)),
                )
            }))
        {
            'for_body: {
                if ((unsafe {
                    stricmp_5(
                        (unsafe {
                            WeaponTypeClass::Name(
                                &raw const (*(unsafe {
                                    WeaponHeap::Ptr(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Weapons_18,
                                        )),
                                        index,
                                    )
                                })
                                .cast_const()),
                            )
                        }),
                        name,
                    )
                }) == (0))
                {
                    return (((*(unsafe {
                        WeaponHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_18)),
                            index,
                        )
                    }))
                    .ID) as WeaponType);
                }
            }
            index.postfix_inc();
        }
    }
    return (WeaponType_WEAPON_NONE);
}
pub unsafe fn Armor_From_Name_20(mut name: *const libc::c_char) -> ArmorType {
    if !(!(name).is_null()) {
        return (ArmorType_ARMOR_NONE);
    }
    {
        let mut index: ArmorType = ArmorType_ARMOR_FIRST;
        'loop_: while ((index as i32) < (ArmorType_ARMOR_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_5(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ArmorName_13))
                            [(index) as usize],
                        name,
                    )
                }) == (0))
                {
                    return (index);
                }
            }
            index = (((index as i32) + (1)) as ArmorType);
        }
    }
    return (ArmorType_ARMOR_NONE);
}
impl WeaponTypeClass {
    pub unsafe fn Allowed_Threats(this: *const Self) -> ThreatType {
        let mut threat: ThreatType = ThreatType_THREAT_NORMAL;
        if ((*(*this).Bullet).IsAntiAircraft != 0) {
            threat = (unsafe {
                let _a: ThreatType = threat;
                operator_bitor_0(_a, ThreatType_THREAT_AIR)
            });
        }
        if ((*(*this).Bullet).IsAntiGround != 0) {
            threat = (unsafe {
                let _a: ThreatType = (unsafe {
                    let _a: ThreatType = (unsafe {
                        let _a: ThreatType = (unsafe {
                            let _a: ThreatType = threat;
                            operator_bitor_0(_a, ThreatType_THREAT_INFANTRY)
                        });
                        operator_bitor_0(_a, ThreatType_THREAT_VEHICLES)
                    });
                    operator_bitor_0(_a, ThreatType_THREAT_BOATS)
                });
                operator_bitor_0(_a, ThreatType_THREAT_BUILDINGS)
            });
        }
        return (threat);
    }
}
impl WeaponTypeClass {
    pub unsafe fn Is_Wall_Destroyer(this: *const Self) -> bool {
        if (!(((*this).WarheadPtr).is_null())) && ((*(*this).WarheadPtr).IsWallDestroyer) {
            return (true);
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_1);
    std::cell::LazyCell::force(&*&raw const ArmorName_13);
    std::cell::LazyCell::force(&*&raw const Weapons_18);
}
