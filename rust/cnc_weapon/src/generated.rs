use std::ffi::{c_char, c_void};
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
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
pub const WarheadType_WARHEAD_COUNT: WarheadType = 8;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub type WeaponType = c_char;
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
pub type BulletType = c_char;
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
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_1_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_1_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_1_SyncCell<T> {}

unsafe fn __static_init_PRECISION_1() -> PRECISION_1_SyncCell<u32> {
    PRECISION_1_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_1: std::sync::OnceLock<PRECISION_1_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_1_get() -> &'static u32 {
    &PRECISION_1.get_or_init(|| unsafe { __static_init_PRECISION_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_1_get_mut() -> &'static mut u32 {
    let cell = PRECISION_1.get_or_init(|| unsafe { __static_init_PRECISION_1() });
    &mut (*(cell as *const PRECISION_1_SyncCell<u32> as *mut PRECISION_1_SyncCell<u32>)).0
}
#[repr(C)]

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
                ((*PRECISION_1_get_mut()) as u64),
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
    pub unsafe fn construct_3(this: *mut Self, mut ascii: *const c_char) {
        (&raw mut (*this).Raw).write(0_u32);
        if (ascii).is_null() {
            (*this).Raw = 0_u32;
            return;
        }
        let mut wholepart: *const c_char = ascii;
        'loop_: while ((unsafe { cnc_isspace(((*ascii) as i32)) }) != 0) {
            ascii.postfix_inc();
        }
        let mut tptr: *const c_char = ascii;
        'loop_: while ((unsafe { cnc_isdigit(((*tptr) as i32)) }) != 0) {
            tptr.postfix_inc();
        }
        if (((*tptr) as i32) == (('%' as c_char) as i32)) {
            (*this).Raw = (((((unsafe { cnc_atoi(ascii) }) as u64).wrapping_mul(
                ((*PRECISION_1_get_mut()) as u64),
            ))
            .wrapping_div((100_u64 as u64))) as u32);
        } else {
            (*this).Raw = 0_u32;
            if (!(wholepart).is_null()) && (((*wholepart) as i32) != (('.' as c_char) as i32))
            {
                (*this).Raw = ((((unsafe { cnc_atoi(wholepart) }) as u16) as u32) << (16));
            }
            let mut fracpart: *const c_char =
                (cnc_strchr(ascii, (('.' as c_char) as i32)) as *const c_char);
            if !(fracpart).is_null() {
                fracpart.postfix_inc();
            }
            if !(fracpart).is_null() {
                let mut frac: u32 = ((unsafe { cnc_atoi(fracpart) }) as u32);
                let mut len: i32 = 0;
                let mut base: u32 = 1_u32;
                let mut fptr: *const c_char = fracpart;
                'loop_: while ((unsafe { cnc_isdigit(((*fptr) as i32)) }) != 0) {
                    fptr.postfix_inc();
                    len.postfix_inc();
                    base = (base).wrapping_mul((10_u32 as u32));
                }
                (*this).Raw |= ((((frac as u64).wrapping_mul(
                    ((*PRECISION_1_get_mut()) as u64),
                ))
                .wrapping_div((base as u64))) as u32);
            }
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_1_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_1_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, mut rvalue: i32) -> i32 {
        let mut temp: fixed = unsafe { std::ptr::read(&(*this)) };
        (unsafe { fixed::operator_mul_assign(&raw mut temp, rvalue) });
        return ((unsafe { fixed::to_u32(&raw const temp) }) as i32);
    }
    pub unsafe fn operator_eq(this: *const Self, mut rvalue: i32) -> bool {
        return (((*this).Raw)
            == ((rvalue as u32)
                .wrapping_mul((*PRECISION_1_get_mut()))));
    }
    pub unsafe fn Raw_Bits(this: *const Self) -> u32 {
        return (*this).Raw;
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn stricmp_5(mut first: *const c_char, mut second: *const c_char) -> i32 {
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: i32 = (unsafe { cnc_tolower((((*first) as u8) as i32)) });
        let mut b: i32 = (unsafe { cnc_tolower((((*second) as u8) as i32)) });
        if ((a) != (b)) {
            return ((a) - (b));
        }
        first.postfix_inc();
        second.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*first) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*second) as u8) as i32)) }));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WarheadTypeClass {
    pub ID: i32,
    pub IniName: *const c_char,
    pub IsWallDestroyer: bool,
}
impl WarheadTypeClass {
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName);
    }
pub unsafe fn As_Pointer(mut weapon: WarheadType) -> *mut WarheadTypeClass {
        if ((weapon as i32) != (WarheadType_WARHEAD_NONE as i32)) {
            return (unsafe {
                WarheadHeap::Ptr(&raw const (*(unsafe { WarheadTable_8() })), (weapon as i32))
            });
        }
        return std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    pub ID: i32,
    pub IniName: *const c_char,
    pub IsAntiAircraft: u32,
    pub IsAntiGround: u32,
}
impl BulletTypeClass {
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName);
    }
pub unsafe fn As_Reference(mut type_: BulletType) -> *mut BulletTypeClass {
        return &mut (*(unsafe {
            BulletHeap::Ptr(&raw const (*(unsafe { BulletTable_10() })), (type_ as i32))
        }));
    }
}
pub type anon_7 = u32;
pub const anon_7_WARHEAD_HEAP_CAPACITY: anon_7 = 16;
pub const anon_7_WARHEAD_HEAP_SLOT: anon_7 = 64;
pub const anon_7_BULLET_HEAP_CAPACITY: anon_7 = 32;
pub const anon_7_BULLET_HEAP_SLOT: anon_7 = 64;
#[repr(C)]
#[derive(Copy, Clone)]
pub union WarheadHeapStorage {
    pub Bytes: [u8; 1024],
    pub Alignment: *mut c_void,
}
impl Default for WarheadHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union BulletHeapStorage {
    pub Bytes: [u8; 2048],
    pub Alignment: *mut c_void,
}
impl Default for BulletHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
                let mut __tmp_0 = { (pointer as *mut c_void) };
                let mut byte_0 = __tmp_0 as *mut u8;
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
impl Default for WarheadHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WarheadHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
                let mut __tmp_1 = { (pointer as *mut c_void) };
                let mut byte_0 = __tmp_1 as *mut u8;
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
impl Default for BulletHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn WarheadTable_8() -> *mut WarheadHeap {
    return &mut (*table_9_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct table_9_SyncCell<T>(T);
impl<T> std::ops::Deref for table_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for table_9_SyncCell<T> {}
unsafe impl<T> Send for table_9_SyncCell<T> {}

unsafe fn __static_init_table_9() -> table_9_SyncCell<WarheadHeap> {
    table_9_SyncCell(unsafe { 
    {
        let mut __v: WarheadHeap = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static table_9: std::sync::OnceLock<table_9_SyncCell<WarheadHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn table_9_get() -> &'static WarheadHeap {
    &table_9.get_or_init(|| unsafe { __static_init_table_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn table_9_get_mut() -> &'static mut WarheadHeap {
    let cell = table_9.get_or_init(|| unsafe { __static_init_table_9() });
    &mut (*(cell as *const table_9_SyncCell<WarheadHeap> as *mut table_9_SyncCell<WarheadHeap>)).0
}
pub unsafe fn BulletTable_10() -> *mut BulletHeap {
    return &mut (*table_11_get_mut());
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct table_11_SyncCell<T>(T);
impl<T> std::ops::Deref for table_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for table_11_SyncCell<T> {}
unsafe impl<T> Send for table_11_SyncCell<T> {}

unsafe fn __static_init_table_11() -> table_11_SyncCell<BulletHeap> {
    table_11_SyncCell(unsafe { 
    {
        let mut __v: BulletHeap = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static table_11: std::sync::OnceLock<table_11_SyncCell<BulletHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn table_11_get() -> &'static BulletHeap {
    &table_11.get_or_init(|| unsafe { __static_init_table_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn table_11_get_mut() -> &'static mut BulletHeap {
    let cell = table_11.get_or_init(|| unsafe { __static_init_table_11() });
    &mut (*(cell as *const table_11_SyncCell<BulletHeap> as *mut table_11_SyncCell<BulletHeap>)).0
}
pub type anon_12 = u32;
pub const anon_12_WEAPON_HEAP_CAPACITY: anon_12 = 64;
pub const anon_12_WEAPON_HEAP_SLOT: anon_12 = 128;
#[repr(C)]
#[derive(Copy, Clone)]
pub union WeaponHeapStorage {
    pub Bytes: [u8; 8192],
    pub Alignment: *mut c_void,
}
impl Default for WeaponHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone)]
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
            return ((((((pointer as *const c_char) as usize
                - ((*this).Storage.Bytes.as_ptr() as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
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
                    let mut __tmp_2 = { (pointer as *mut c_void) };
                    let mut byte_0 = __tmp_2 as *mut u8;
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ArmorName_13_SyncCell<T>(T);
impl<T> std::ops::Deref for ArmorName_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ArmorName_13_SyncCell<T> {}
unsafe impl<T> Send for ArmorName_13_SyncCell<T> {}

unsafe fn __static_init_ArmorName_13() -> ArmorName_13_SyncCell<[*const c_char; 5]> {
    ArmorName_13_SyncCell(unsafe { 
        [
            c"none".as_ptr(),
            c"wood".as_ptr(),
            c"light".as_ptr(),
            c"heavy".as_ptr(),
            c"concrete".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ArmorName_13: std::sync::OnceLock<ArmorName_13_SyncCell<[*const c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ArmorName_13_get() -> &'static [*const c_char; 5] {
    &ArmorName_13.get_or_init(|| unsafe { __static_init_ArmorName_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ArmorName_13_get_mut() -> &'static mut [*const c_char; 5] {
    let cell = ArmorName_13.get_or_init(|| unsafe { __static_init_ArmorName_13() });
    &mut (*(cell as *const ArmorName_13_SyncCell<[*const c_char; 5]> as *mut ArmorName_13_SyncCell<[*const c_char; 5]>)).0
}
pub type anon_14 = u32;
pub const anon_14_MAX_WEAPON_ENTRIES: anon_14 = 16;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass_WeaponIniEntry {
    pub Section: *const c_char,
    pub Name: *const c_char,
    pub Value: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_WeaponIniEntry; 16],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *const c_char,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section, section)) == (0))
                        && ((cnc_strcmp((*this).Entries[(index) as usize].Name, entry)) == (0))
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
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *const CCINIClass_WeaponIniEntry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section, section)) == (0)) {
                        if ((entry).is_null())
                            || ((cnc_strcmp((*this).Entries[(index) as usize].Name, entry))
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
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Get_Int(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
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
    pub unsafe fn Parse_Hex(mut text: *const c_char, mut count: i32) -> i32 {
        let mut value: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) && ((*text.offset((index) as isize)) != 0) {
                'for_body: {
                    let mut digit: c_char = (*text.offset((index) as isize));
                    let mut number: i32 = 0_i32;
                    if ((digit as i32) >= (('0' as c_char) as i32))
                        && ((digit as i32) <= (('9' as c_char) as i32))
                    {
                        number = ((digit as i32) - (('0' as c_char) as i32));
                    } else if ((digit as i32) >= (('a' as c_char) as i32))
                        && ((digit as i32) <= (('f' as c_char) as i32))
                    {
                        number = (((digit as i32) - (('a' as c_char) as i32)) + (10));
                    } else if ((digit as i32) >= (('A' as c_char) as i32))
                        && ((digit as i32) <= (('F' as c_char) as i32))
                    {
                        number = (((digit as i32) - (('A' as c_char) as i32)) + (10));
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
    pub unsafe fn Parse_Int(mut text: *const c_char) -> i32 {
        if (((*text) as i32) == (('$' as c_char) as i32)) {
            return (unsafe { CCINIClass::Parse_Hex(text.offset((1) as isize), 64) });
        }
        let mut length: i32 = ((cnc_strlen(text)) as i32);
        if ((length) > (0))
            && ((((*text.offset(((length) - (1)) as isize)) as i32)
                == (('h' as c_char) as i32))
                || (((*text.offset(((length) - (1)) as isize)) as i32)
                    == (('H' as c_char) as i32)))
        {
            return (unsafe { CCINIClass::Parse_Hex(text, ((length) - (1))) });
        }
        return (unsafe { cnc_atoi(text) });
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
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
                    __v if __v == (('Y' as c_char) as i32)
                        || __v == (('y' as c_char) as i32)
                        || __v == (('T' as c_char) as i32)
                        || __v == (('t' as c_char) as i32)
                        || __v == (('1' as c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as c_char) as i32)
                        || __v == (('n' as c_char) as i32)
                        || __v == (('F' as c_char) as i32)
                        || __v == (('f' as c_char) as i32)
                        || __v == (('0' as c_char) as i32) =>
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
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *const c_char,
        mut buffer: *mut c_char,
        mut size: i32,
    ) -> i32 {
        if ((section).is_null()) || ((entry).is_null()) {
            if (!((buffer).is_null())) && ((size) > (0)) {
                (*buffer.offset((0) as isize)) = ('\0' as c_char);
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
            (*buffer.offset((0) as isize)) = ('\0' as c_char);
            return (0);
        } else if (((buffer).cast_const()) == (defvalue)) {
            return ((cnc_strlen((buffer).cast_const())) as i32);
        } else {
            (unsafe { cnc_strncpy(buffer, defvalue, (size as usize)) });
            (*buffer.offset(((size) - (1)) as isize)) = ('\0' as c_char);
            let mut first: i32 = 0;
            'loop_: while ((*buffer.offset((first) as isize)) != 0)
                && ((unsafe { cnc_isspace(((*buffer.offset((first) as isize)) as i32)) }) != 0)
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
                (*buffer.offset((index) as isize)) = ('\0' as c_char);
            }
            let mut last: i32 = (((cnc_strlen((buffer).cast_const())) as i32) - (1));
            'loop_: while ((last) >= (0))
                && ((unsafe { cnc_isspace(((*buffer.offset((last) as isize)) as i32)) }) != 0)
            {
                (*buffer.offset((last) as isize)) = ('\0' as c_char);
                last.postfix_dec();
            }
            return ((cnc_strlen((buffer).cast_const())) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn Get_Fixed(
        this: *const Self,
        __return: *mut fixed,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: *mut fixed,
    ) {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        let mut retval: fixed = unsafe { std::ptr::read(defvalue) };
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
            CCINIClass::Get_String(this, section, entry, c"".as_ptr(), _buffer, _size)
        }) != 0)
        {
            (unsafe {
                let mut _rvalue: fixed = std::mem::zeroed();
                fixed::construct_3(&raw mut _rvalue, (buffer.as_mut_ptr()).cast_const());
                retval = _rvalue;
            });
        }
        std::ptr::write(__return, retval);;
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
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: MPHType,
    ) -> MPHType {
        let mut val: i32 = (unsafe {
            CCINIClass::Get_Int(this, section, entry, (((defvalue as i32) * (100)) / (256)))
        });
        return ((unsafe { CCINIClass::_Scale_To_256(val) }) as MPHType);
    }
    pub unsafe fn Get_Lepton(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: u16,
    ) -> u16 {
        let mut result: fixed = {
            let mut __v: fixed = std::mem::zeroed();
            (unsafe {
                let mut _defvalue: fixed = {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_4(&raw mut __v, (defvalue as i32), 256);
                    __v
                };
                CCINIClass::Get_Fixed(this, &raw mut __v, section, entry, &mut _defvalue)
            });
            __v
        };
        return ((unsafe { fixed::operator_mul(&raw const result, 256) }) as u16);
    }
    pub unsafe fn Voc_From_Name(mut name: *const c_char) -> VocType {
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
                            (*Names_16_get_mut())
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
    pub unsafe fn Voc_Name(mut voc: VocType) -> *const c_char {
        if ((voc as i32) == (VocType_VOC_NONE as i32)) {
            return (c"none").as_ptr();
        }
        return ((*Names_17_get_mut())[(voc as i32) as usize]);
    }
    pub unsafe fn Anim_Name(mut anim: AnimType) -> *const c_char {
        if ((anim as i32) == (AnimType_ANIM_NONE as i32)) {
            return (c"").as_ptr();
        }
        return (c"").as_ptr();
    }
    pub unsafe fn Anim_From_Name(mut name: *const c_char) -> AnimType {
        return (AnimType_ANIM_NONE);
    }
    pub unsafe fn Get_VocType(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: VocType,
    ) -> VocType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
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
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: AnimType,
    ) -> AnimType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        (unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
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
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: WarheadType,
    ) -> WarheadType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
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
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: BulletType,
    ) -> BulletType {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        if ((unsafe {
            let _buffer: *mut c_char = buffer.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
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
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Names_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Names_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Names_16_SyncCell<T> {}
unsafe impl<T> Send for Names_16_SyncCell<T> {}

unsafe fn __static_init_Names_16() -> Names_16_SyncCell<[*const c_char; 6]> {
    Names_16_SyncCell(unsafe { 
        [
            c"GIRLOKAY".as_ptr(),
            c"GIRLYEAH".as_ptr(),
            c"GUYOKAY1".as_ptr(),
            c"GUYYEAH1".as_ptr(),
            c"MINELAY1".as_ptr(),
            c"ACKNO".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Names_16: std::sync::OnceLock<Names_16_SyncCell<[*const c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Names_16_get() -> &'static [*const c_char; 6] {
    &Names_16.get_or_init(|| unsafe { __static_init_Names_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Names_16_get_mut() -> &'static mut [*const c_char; 6] {
    let cell = Names_16.get_or_init(|| unsafe { __static_init_Names_16() });
    &mut (*(cell as *const Names_16_SyncCell<[*const c_char; 6]> as *mut Names_16_SyncCell<[*const c_char; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Names_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Names_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Names_17_SyncCell<T> {}
unsafe impl<T> Send for Names_17_SyncCell<T> {}

unsafe fn __static_init_Names_17() -> Names_17_SyncCell<[*const c_char; 6]> {
    Names_17_SyncCell(unsafe { 
        [
            c"GIRLOKAY".as_ptr(),
            c"GIRLYEAH".as_ptr(),
            c"GUYOKAY1".as_ptr(),
            c"GUYYEAH1".as_ptr(),
            c"MINELAY1".as_ptr(),
            c"ACKNO".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Names_17: std::sync::OnceLock<Names_17_SyncCell<[*const c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Names_17_get() -> &'static [*const c_char; 6] {
    &Names_17.get_or_init(|| unsafe { __static_init_Names_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Names_17_get_mut() -> &'static mut [*const c_char; 6] {
    let cell = Names_17.get_or_init(|| unsafe { __static_init_Names_17() });
    &mut (*(cell as *const Names_17_SyncCell<[*const c_char; 6]> as *mut Names_17_SyncCell<[*const c_char; 6]>)).0
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct NoInitClass {}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct WeaponTypeClass {
    pub ID: i32,
    pub IniName: *const c_char,
    pub IsTurboBoosted: u8,
    pub IsSupressed: u8,
    pub IsCamera: u8,
    pub IsElectric: u8,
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
pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).ID).write(
            (unsafe {
                WeaponHeap::ID(
                    &raw const (*Weapons_18_get_mut()),
                    (this).cast_const(),
                )
            }),
        );
        (&raw mut (*this).IniName).write(name);
        (&raw mut (*this).IsSupressed).write((false as u8));
        (&raw mut (*this).IsCamera).write((false as u8));
        (&raw mut (*this).IsElectric).write((false as u8));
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
        (&raw mut (*this).IsTurboBoosted).write(0_u8);
        (&raw mut (*this).IsSupressed).write(0_u8);
        (&raw mut (*this).IsCamera).write(0_u8);
        (&raw mut (*this).IsElectric).write(0_u8);
        (&raw mut (*this).Burst).write(0_i32);
        (&raw mut (*this).Bullet).write(std::ptr::null());
        (&raw mut (*this).Attack).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).WarheadPtr).write(std::ptr::null());
        (&raw mut (*this).ROF).write(0_i32);
        (&raw mut (*this).Range).write(0_u16);
        (&raw mut (*this).Sound).write(0_i16);
        (&raw mut (*this).Anim).write((0 as c_char));
    }
pub unsafe fn operator_new_5(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn operator_new_4(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            WeaponHeap::Alloc(&raw mut (*Weapons_18_get_mut()))
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            WeaponHeap::Free(
                &raw mut (*Weapons_18_get_mut()),
                (pointer as *mut WeaponTypeClass),
            )
        });
    }
pub unsafe fn As_Pointer(mut weapon: WeaponType) -> *mut WeaponTypeClass {
        if ((weapon as i32) != (WeaponType_WEAPON_NONE as i32)) {
            return (unsafe {
                WeaponHeap::Ptr(
                    &raw const (*Weapons_18_get_mut()),
                    (weapon as i32),
                )
            });
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { WeaponTypeClass::Name((this).cast_const()) }),
                std::ptr::null(),
            )
        }) {
            (*this).IsSupressed = ((unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: bool = ((*this).IsSupressed != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Supress".as_ptr(), _defvalue)
            }) as u8);
            (*this).Burst = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: i32 = (*this).Burst;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Burst".as_ptr(), _defvalue)
            });
            (*this).Attack = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: i32 = (*this).Attack;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"Damage".as_ptr(), _defvalue)
            });
            (*this).MaxSpeed = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: MPHType = (*this).MaxSpeed;
                CCINIClass::Get_MPHType(&raw const (*ini), _section, c"Speed".as_ptr(), _defvalue)
            });
            (*this).ROF = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: i32 = (*this).ROF;
                CCINIClass::Get_Int(&raw const (*ini), _section, c"ROF".as_ptr(), _defvalue)
            });
            (*this).Range = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: u16 = (*this).Range;
                CCINIClass::Get_Lepton(&raw const (*ini), _section, c"Range".as_ptr(), _defvalue)
            });
            (*this).Sound = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: VocType = (*this).Sound;
                CCINIClass::Get_VocType(&raw const (*ini), _section, c"Report".as_ptr(), _defvalue)
            });
            (*this).Anim = (unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: AnimType = (*this).Anim;
                CCINIClass::Get_AnimType(&raw const (*ini), _section, c"Anim".as_ptr(), _defvalue)
            });
            (*this).IsCamera = ((unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: bool = ((*this).IsCamera != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Camera".as_ptr(), _defvalue)
            }) as u8);
            (*this).IsElectric = ((unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: bool = ((*this).IsElectric != 0);
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Charges".as_ptr(), _defvalue)
            }) as u8);
            (*this).IsTurboBoosted = ((unsafe {
                let _section: *const c_char =
                    (unsafe { WeaponTypeClass::Name((this).cast_const()) });
                let mut _defvalue: bool = ((*this).IsTurboBoosted != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"TurboBoost".as_ptr(),
                    _defvalue,
                )
            }) as u8);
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
pub unsafe fn Is_Wall_Destroyer(this: *const Self) -> bool {
        if (!(((*this).WarheadPtr).is_null())) && ((*(*this).WarheadPtr).IsWallDestroyer) {
            return (true);
        }
        return (false);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Weapons_18_SyncCell<T> {}
unsafe impl<T> Send for Weapons_18_SyncCell<T> {}

unsafe fn __static_init_Weapons_18() -> Weapons_18_SyncCell<WeaponHeap> {
    Weapons_18_SyncCell(<WeaponHeap as Default>::default())
}
/// The static, initialised exactly once.
pub static Weapons_18: std::sync::OnceLock<Weapons_18_SyncCell<WeaponHeap>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_18_get() -> &'static WeaponHeap {
    &Weapons_18.get_or_init(|| unsafe { __static_init_Weapons_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_18_get_mut() -> &'static mut WeaponHeap {
    let cell = Weapons_18.get_or_init(|| unsafe { __static_init_Weapons_18() });
    &mut (*(cell as *const Weapons_18_SyncCell<WeaponHeap> as *mut Weapons_18_SyncCell<WeaponHeap>)).0
}

pub unsafe fn Weapon_From_Name_19(mut name: *const c_char) -> WeaponType {
    if !(!(name).is_null()) {
        return (WeaponType_WEAPON_NONE);
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                WeaponHeap::Count(
                    &raw const (*Weapons_18_get_mut()),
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
                                        &raw const (*Weapons_18_get_mut()),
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
                            &raw const (*Weapons_18_get_mut()),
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
pub unsafe fn Armor_From_Name_20(mut name: *const c_char) -> ArmorType {
    if !(!(name).is_null()) {
        return (ArmorType_ARMOR_NONE);
    }
    {
        let mut index: ArmorType = ArmorType_ARMOR_FIRST;
        'loop_: while ((index as i32) < (ArmorType_ARMOR_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_5(
                        (*ArmorName_13_get_mut())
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

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_1_get();
    *ArmorName_13_get();
    let _ = Weapons_18_get();
}

// ---------------------------------------------------------------------------
// The shipped destructor. The normaliser strips the generated
// `DestructibleUnsafe` impl, so `~WeaponTypeClass` (`WEAPON.CPP:105-111`) is
// restored here: the three pointer members are set to NULL.
// ---------------------------------------------------------------------------

impl WeaponTypeClass {
    /// `~WeaponTypeClass`: `IniName = NULL; Bullet = NULL; WarheadPtr = NULL;`
    /// (`WEAPON.CPP:105-111`).
    pub unsafe fn destructor(&mut self) {
        self.IniName = std::ptr::null();
        self.Bullet = std::ptr::null();
        self.WarheadPtr = std::ptr::null();
    }
}

impl Default for WeaponHeap {
    fn default() -> Self {
        Self {
            Storage: WeaponHeapStorage::default(),
            FreeFlag: [false; 64],
            ActivePointers: [std::ptr::null_mut(); 64],
            ActiveCount: 0,
            Size: anon_12_WEAPON_HEAP_SLOT as i32,
        }
    }
}
