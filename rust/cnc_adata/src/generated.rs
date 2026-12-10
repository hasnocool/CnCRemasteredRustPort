use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
pub type AnimType = c_char;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_2_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_2_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_2_SyncCell<T> {}

unsafe fn __static_init_PRECISION_2() -> PRECISION_2_SyncCell<u32> {
    PRECISION_2_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_2: std::sync::OnceLock<PRECISION_2_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_2_get() -> &'static u32 {
    &PRECISION_2.get_or_init(|| unsafe { __static_init_PRECISION_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_2_get_mut() -> &'static mut u32 {
    let cell = PRECISION_2.get_or_init(|| unsafe { __static_init_PRECISION_2() });
    &mut (*(cell as *const PRECISION_2_SyncCell<u32> as *mut PRECISION_2_SyncCell<u32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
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
                ((*PRECISION_2_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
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
pub unsafe fn _makepath_3(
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
pub type anon_5 = u32;
pub const anon_5_ANIM_HEAP_CAPACITY: anon_5 = 128;
pub const anon_5_ANIM_HEAP_SLOT: anon_5 = 1024;
#[repr(C)]
#[derive(Copy, Clone)]
pub union AnimHeapStorage {
    pub Bytes: [u8; 131072],
    pub Alignment: *mut c_void,
}
impl Default for AnimHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub unsafe fn construct_2(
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
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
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
        mut ini: *const c_char,
    ) {
        AbstractTypeClass::construct_2(this.cast(), rtti, id, name, ini);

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
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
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
pub struct AnimTypeClass {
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
    pub VirtualName: *const c_char,
    pub VirtualAnim: AnimType,
}
impl AnimTypeClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut anim: AnimType,
        mut name: *const c_char,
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
        mut virtualname: *const c_char,
        mut virtualanim: AnimType,
    ) {
        ObjectTypeClass::construct_2(
            this.cast(),
            RTTIType_RTTI_ANIMTYPE,
            anim as i32,
            true,
            true,
            false,
            false,
            true,
            true,
            false,
            0,
            name,
        );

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
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Biggest).write(0_i32);
        
        (&raw mut (*this).Delay).write(0_i32);
        (&raw mut (*this).Start).write(0_i32);
        (&raw mut (*this).LoopStart).write(0_i32);
        (&raw mut (*this).LoopEnd).write(0_i32);
        (&raw mut (*this).Stages).write(0_i32);
        (&raw mut (*this).Loops).write(0_i32);
        (&raw mut (*this).Sound).write(0_i16);
        (&raw mut (*this).ChainTo).write((0 as c_char));
        (&raw mut (*this).VirtualStages).write(0_i32);
        (&raw mut (*this).VirtualScale).write(0_i32);
        (&raw mut (*this).VirtualName).write(std::ptr::null());
        (&raw mut (*this).VirtualAnim).write((0 as c_char));
    }
pub unsafe fn operator_new_5(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Create_And_Place(this: *const Self, mut _a0: i16, mut _a1: HousesType) -> bool {
        return false;
    }
pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
pub unsafe fn operator_new_4(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*AnimTypes_6_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*AnimTypes_6_get_mut()),
                (pointer as *mut AnimTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *FBall1_29_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *FireBallFade_39_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Frag1_30_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *VehHit1_31_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *VehHit2_32_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *VehHit3_33_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *ArtExp1_34_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Napalm1_35_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Napalm2_36_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Napalm3_37_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SmokePuff_38_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Piff_40_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *PiffPiff_41_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire3_42_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire2_48_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire1_44_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire4_46_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Gunfire_51_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SmokeM_52_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *BurnSmall_21_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *BurnMed_22_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *BurnBig_23_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *OnFireSmall_24_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *OnFireMed_25_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *OnFireBig_26_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMN_12_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMNE_19_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAME_18_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMSE_17_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMS_16_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMSW_15_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMW_14_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SAMNW_13_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNN_53_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNNE_60_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNE_59_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNSE_58_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNS_57_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNSW_56_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNW_55_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GUNNW_54_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *LZSmoke_20_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CDeviator_61_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CDollar_66_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CEarth_67_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CEmpulse_68_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CInvun_69_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CMine_70_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CRapid_71_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CStealth_72_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CMissile_78_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *MoveFlash_79_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *OilFieldBurn_50_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *ElectricDie_10_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Parachute_27_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *DogElectricDie_11_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Corpse1_80_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Corpse2_81_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Corpse3_82_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SputDoor_9_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *AtomBomb_8_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *ChronoBox_73_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *GPSBox_74_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *InvulBox_75_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *ParaBox_76_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *SonarBox_77_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Twinkle1_83_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Twinkle2_84_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Twinkle3_85_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Flak_86_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *WaterExp1_87_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *WaterExp2_88_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *WaterExp3_89_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CrateArmor_62_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CrateSpeed_63_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CrateFPower_64_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *CrateTQuake_65_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *ParaBomb_28_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *MineExp1_90_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Flag_91_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Beacon_92_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire3Virtual_43_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire2Virtual_49_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire1Virtual_45_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *Fire4Virtual_47_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*AnimTypes_6_get_mut()))
                as *mut AnimTypeClass;
            if !__p.is_null() {
                *__p = *BeaconVirtual_93_get_mut();
            }
        }
    }
pub unsafe fn One_Time() {
        {
            let mut index: i32 = (AnimType_ANIM_FIRST as i32);
            'loop_: while ((index) < (AnimType_ANIM_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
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
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_1_get_mut()) as i32))
        {
            {
                let mut index: i32 = (AnimType_ANIM_FIRST as i32);
                'loop_: while ((index) < (AnimType_ANIM_COUNT as i32)) {
                    'for_body: {
                        let anim: *const AnimTypeClass =
                            (unsafe { AnimTypeClass::As_Reference(((index) as AnimType)) });
                        if ((*anim).IsTheater != 0) {
                            let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                            (unsafe {
                                _makepath_3(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*anim).IniName.as_ptr(),
                                    (*Theaters_0_get_mut())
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
pub unsafe fn As_Reference(mut type_: AnimType) -> *mut AnimTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*AnimTypes_6_get_mut()),
                (type_ as i32),
            )
        }));
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AtomBomb_8_SyncCell<T>(T);
impl<T> std::ops::Deref for AtomBomb_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AtomBomb_8_SyncCell<T> {}
unsafe impl<T> Send for AtomBomb_8_SyncCell<T> {}

unsafe fn __static_init_AtomBomb_8() -> AtomBomb_8_SyncCell<AnimTypeClass> {
    AtomBomb_8_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static AtomBomb_8: std::sync::OnceLock<AtomBomb_8_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AtomBomb_8_get() -> &'static AnimTypeClass {
    &AtomBomb_8.get_or_init(|| unsafe { __static_init_AtomBomb_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AtomBomb_8_get_mut() -> &'static mut AnimTypeClass {
    let cell = AtomBomb_8.get_or_init(|| unsafe { __static_init_AtomBomb_8() });
    &mut (*(cell as *const AtomBomb_8_SyncCell<AnimTypeClass> as *mut AtomBomb_8_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SputDoor_9_SyncCell<T>(T);
impl<T> std::ops::Deref for SputDoor_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SputDoor_9_SyncCell<T> {}
unsafe impl<T> Send for SputDoor_9_SyncCell<T> {}

unsafe fn __static_init_SputDoor_9() -> SputDoor_9_SyncCell<AnimTypeClass> {
    SputDoor_9_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static SputDoor_9: std::sync::OnceLock<SputDoor_9_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SputDoor_9_get() -> &'static AnimTypeClass {
    &SputDoor_9.get_or_init(|| unsafe { __static_init_SputDoor_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SputDoor_9_get_mut() -> &'static mut AnimTypeClass {
    let cell = SputDoor_9.get_or_init(|| unsafe { __static_init_SputDoor_9() });
    &mut (*(cell as *const SputDoor_9_SyncCell<AnimTypeClass> as *mut SputDoor_9_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ElectricDie_10_SyncCell<T>(T);
impl<T> std::ops::Deref for ElectricDie_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ElectricDie_10_SyncCell<T> {}
unsafe impl<T> Send for ElectricDie_10_SyncCell<T> {}

unsafe fn __static_init_ElectricDie_10() -> ElectricDie_10_SyncCell<AnimTypeClass> {
    ElectricDie_10_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ElectricDie_10: std::sync::OnceLock<ElectricDie_10_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ElectricDie_10_get() -> &'static AnimTypeClass {
    &ElectricDie_10.get_or_init(|| unsafe { __static_init_ElectricDie_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ElectricDie_10_get_mut() -> &'static mut AnimTypeClass {
    let cell = ElectricDie_10.get_or_init(|| unsafe { __static_init_ElectricDie_10() });
    &mut (*(cell as *const ElectricDie_10_SyncCell<AnimTypeClass> as *mut ElectricDie_10_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DogElectricDie_11_SyncCell<T>(T);
impl<T> std::ops::Deref for DogElectricDie_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DogElectricDie_11_SyncCell<T> {}
unsafe impl<T> Send for DogElectricDie_11_SyncCell<T> {}

unsafe fn __static_init_DogElectricDie_11() -> DogElectricDie_11_SyncCell<AnimTypeClass> {
    DogElectricDie_11_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static DogElectricDie_11: std::sync::OnceLock<DogElectricDie_11_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DogElectricDie_11_get() -> &'static AnimTypeClass {
    &DogElectricDie_11.get_or_init(|| unsafe { __static_init_DogElectricDie_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DogElectricDie_11_get_mut() -> &'static mut AnimTypeClass {
    let cell = DogElectricDie_11.get_or_init(|| unsafe { __static_init_DogElectricDie_11() });
    &mut (*(cell as *const DogElectricDie_11_SyncCell<AnimTypeClass> as *mut DogElectricDie_11_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMN_12_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMN_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMN_12_SyncCell<T> {}
unsafe impl<T> Send for SAMN_12_SyncCell<T> {}

unsafe fn __static_init_SAMN_12() -> SAMN_12_SyncCell<AnimTypeClass> {
    SAMN_12_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMN_12: std::sync::OnceLock<SAMN_12_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMN_12_get() -> &'static AnimTypeClass {
    &SAMN_12.get_or_init(|| unsafe { __static_init_SAMN_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMN_12_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMN_12.get_or_init(|| unsafe { __static_init_SAMN_12() });
    &mut (*(cell as *const SAMN_12_SyncCell<AnimTypeClass> as *mut SAMN_12_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMNW_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMNW_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMNW_13_SyncCell<T> {}
unsafe impl<T> Send for SAMNW_13_SyncCell<T> {}

unsafe fn __static_init_SAMNW_13() -> SAMNW_13_SyncCell<AnimTypeClass> {
    SAMNW_13_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMNW_13: std::sync::OnceLock<SAMNW_13_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMNW_13_get() -> &'static AnimTypeClass {
    &SAMNW_13.get_or_init(|| unsafe { __static_init_SAMNW_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMNW_13_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMNW_13.get_or_init(|| unsafe { __static_init_SAMNW_13() });
    &mut (*(cell as *const SAMNW_13_SyncCell<AnimTypeClass> as *mut SAMNW_13_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMW_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMW_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMW_14_SyncCell<T> {}
unsafe impl<T> Send for SAMW_14_SyncCell<T> {}

unsafe fn __static_init_SAMW_14() -> SAMW_14_SyncCell<AnimTypeClass> {
    SAMW_14_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMW_14: std::sync::OnceLock<SAMW_14_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMW_14_get() -> &'static AnimTypeClass {
    &SAMW_14.get_or_init(|| unsafe { __static_init_SAMW_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMW_14_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMW_14.get_or_init(|| unsafe { __static_init_SAMW_14() });
    &mut (*(cell as *const SAMW_14_SyncCell<AnimTypeClass> as *mut SAMW_14_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMSW_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMSW_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMSW_15_SyncCell<T> {}
unsafe impl<T> Send for SAMSW_15_SyncCell<T> {}

unsafe fn __static_init_SAMSW_15() -> SAMSW_15_SyncCell<AnimTypeClass> {
    SAMSW_15_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMSW_15: std::sync::OnceLock<SAMSW_15_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMSW_15_get() -> &'static AnimTypeClass {
    &SAMSW_15.get_or_init(|| unsafe { __static_init_SAMSW_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMSW_15_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMSW_15.get_or_init(|| unsafe { __static_init_SAMSW_15() });
    &mut (*(cell as *const SAMSW_15_SyncCell<AnimTypeClass> as *mut SAMSW_15_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMS_16_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMS_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMS_16_SyncCell<T> {}
unsafe impl<T> Send for SAMS_16_SyncCell<T> {}

unsafe fn __static_init_SAMS_16() -> SAMS_16_SyncCell<AnimTypeClass> {
    SAMS_16_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMS_16: std::sync::OnceLock<SAMS_16_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMS_16_get() -> &'static AnimTypeClass {
    &SAMS_16.get_or_init(|| unsafe { __static_init_SAMS_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMS_16_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMS_16.get_or_init(|| unsafe { __static_init_SAMS_16() });
    &mut (*(cell as *const SAMS_16_SyncCell<AnimTypeClass> as *mut SAMS_16_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMSE_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMSE_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMSE_17_SyncCell<T> {}
unsafe impl<T> Send for SAMSE_17_SyncCell<T> {}

unsafe fn __static_init_SAMSE_17() -> SAMSE_17_SyncCell<AnimTypeClass> {
    SAMSE_17_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMSE_17: std::sync::OnceLock<SAMSE_17_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMSE_17_get() -> &'static AnimTypeClass {
    &SAMSE_17.get_or_init(|| unsafe { __static_init_SAMSE_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMSE_17_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMSE_17.get_or_init(|| unsafe { __static_init_SAMSE_17() });
    &mut (*(cell as *const SAMSE_17_SyncCell<AnimTypeClass> as *mut SAMSE_17_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAME_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SAME_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAME_18_SyncCell<T> {}
unsafe impl<T> Send for SAME_18_SyncCell<T> {}

unsafe fn __static_init_SAME_18() -> SAME_18_SyncCell<AnimTypeClass> {
    SAME_18_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAME_18: std::sync::OnceLock<SAME_18_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAME_18_get() -> &'static AnimTypeClass {
    &SAME_18.get_or_init(|| unsafe { __static_init_SAME_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAME_18_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAME_18.get_or_init(|| unsafe { __static_init_SAME_18() });
    &mut (*(cell as *const SAME_18_SyncCell<AnimTypeClass> as *mut SAME_18_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMNE_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMNE_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMNE_19_SyncCell<T> {}
unsafe impl<T> Send for SAMNE_19_SyncCell<T> {}

unsafe fn __static_init_SAMNE_19() -> SAMNE_19_SyncCell<AnimTypeClass> {
    SAMNE_19_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMNE_19: std::sync::OnceLock<SAMNE_19_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMNE_19_get() -> &'static AnimTypeClass {
    &SAMNE_19.get_or_init(|| unsafe { __static_init_SAMNE_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMNE_19_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMNE_19.get_or_init(|| unsafe { __static_init_SAMNE_19() });
    &mut (*(cell as *const SAMNE_19_SyncCell<AnimTypeClass> as *mut SAMNE_19_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LZSmoke_20_SyncCell<T>(T);
impl<T> std::ops::Deref for LZSmoke_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LZSmoke_20_SyncCell<T> {}
unsafe impl<T> Send for LZSmoke_20_SyncCell<T> {}

unsafe fn __static_init_LZSmoke_20() -> LZSmoke_20_SyncCell<AnimTypeClass> {
    LZSmoke_20_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static LZSmoke_20: std::sync::OnceLock<LZSmoke_20_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LZSmoke_20_get() -> &'static AnimTypeClass {
    &LZSmoke_20.get_or_init(|| unsafe { __static_init_LZSmoke_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LZSmoke_20_get_mut() -> &'static mut AnimTypeClass {
    let cell = LZSmoke_20.get_or_init(|| unsafe { __static_init_LZSmoke_20() });
    &mut (*(cell as *const LZSmoke_20_SyncCell<AnimTypeClass> as *mut LZSmoke_20_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BurnSmall_21_SyncCell<T>(T);
impl<T> std::ops::Deref for BurnSmall_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BurnSmall_21_SyncCell<T> {}
unsafe impl<T> Send for BurnSmall_21_SyncCell<T> {}

unsafe fn __static_init_BurnSmall_21() -> BurnSmall_21_SyncCell<AnimTypeClass> {
    BurnSmall_21_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BurnSmall_21: std::sync::OnceLock<BurnSmall_21_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BurnSmall_21_get() -> &'static AnimTypeClass {
    &BurnSmall_21.get_or_init(|| unsafe { __static_init_BurnSmall_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BurnSmall_21_get_mut() -> &'static mut AnimTypeClass {
    let cell = BurnSmall_21.get_or_init(|| unsafe { __static_init_BurnSmall_21() });
    &mut (*(cell as *const BurnSmall_21_SyncCell<AnimTypeClass> as *mut BurnSmall_21_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BurnMed_22_SyncCell<T>(T);
impl<T> std::ops::Deref for BurnMed_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BurnMed_22_SyncCell<T> {}
unsafe impl<T> Send for BurnMed_22_SyncCell<T> {}

unsafe fn __static_init_BurnMed_22() -> BurnMed_22_SyncCell<AnimTypeClass> {
    BurnMed_22_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BurnMed_22: std::sync::OnceLock<BurnMed_22_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BurnMed_22_get() -> &'static AnimTypeClass {
    &BurnMed_22.get_or_init(|| unsafe { __static_init_BurnMed_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BurnMed_22_get_mut() -> &'static mut AnimTypeClass {
    let cell = BurnMed_22.get_or_init(|| unsafe { __static_init_BurnMed_22() });
    &mut (*(cell as *const BurnMed_22_SyncCell<AnimTypeClass> as *mut BurnMed_22_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BurnBig_23_SyncCell<T>(T);
impl<T> std::ops::Deref for BurnBig_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BurnBig_23_SyncCell<T> {}
unsafe impl<T> Send for BurnBig_23_SyncCell<T> {}

unsafe fn __static_init_BurnBig_23() -> BurnBig_23_SyncCell<AnimTypeClass> {
    BurnBig_23_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BurnBig_23: std::sync::OnceLock<BurnBig_23_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BurnBig_23_get() -> &'static AnimTypeClass {
    &BurnBig_23.get_or_init(|| unsafe { __static_init_BurnBig_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BurnBig_23_get_mut() -> &'static mut AnimTypeClass {
    let cell = BurnBig_23.get_or_init(|| unsafe { __static_init_BurnBig_23() });
    &mut (*(cell as *const BurnBig_23_SyncCell<AnimTypeClass> as *mut BurnBig_23_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OnFireSmall_24_SyncCell<T>(T);
impl<T> std::ops::Deref for OnFireSmall_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OnFireSmall_24_SyncCell<T> {}
unsafe impl<T> Send for OnFireSmall_24_SyncCell<T> {}

unsafe fn __static_init_OnFireSmall_24() -> OnFireSmall_24_SyncCell<AnimTypeClass> {
    OnFireSmall_24_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OnFireSmall_24: std::sync::OnceLock<OnFireSmall_24_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OnFireSmall_24_get() -> &'static AnimTypeClass {
    &OnFireSmall_24.get_or_init(|| unsafe { __static_init_OnFireSmall_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OnFireSmall_24_get_mut() -> &'static mut AnimTypeClass {
    let cell = OnFireSmall_24.get_or_init(|| unsafe { __static_init_OnFireSmall_24() });
    &mut (*(cell as *const OnFireSmall_24_SyncCell<AnimTypeClass> as *mut OnFireSmall_24_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OnFireMed_25_SyncCell<T>(T);
impl<T> std::ops::Deref for OnFireMed_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OnFireMed_25_SyncCell<T> {}
unsafe impl<T> Send for OnFireMed_25_SyncCell<T> {}

unsafe fn __static_init_OnFireMed_25() -> OnFireMed_25_SyncCell<AnimTypeClass> {
    OnFireMed_25_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OnFireMed_25: std::sync::OnceLock<OnFireMed_25_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OnFireMed_25_get() -> &'static AnimTypeClass {
    &OnFireMed_25.get_or_init(|| unsafe { __static_init_OnFireMed_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OnFireMed_25_get_mut() -> &'static mut AnimTypeClass {
    let cell = OnFireMed_25.get_or_init(|| unsafe { __static_init_OnFireMed_25() });
    &mut (*(cell as *const OnFireMed_25_SyncCell<AnimTypeClass> as *mut OnFireMed_25_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OnFireBig_26_SyncCell<T>(T);
impl<T> std::ops::Deref for OnFireBig_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OnFireBig_26_SyncCell<T> {}
unsafe impl<T> Send for OnFireBig_26_SyncCell<T> {}

unsafe fn __static_init_OnFireBig_26() -> OnFireBig_26_SyncCell<AnimTypeClass> {
    OnFireBig_26_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OnFireBig_26: std::sync::OnceLock<OnFireBig_26_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OnFireBig_26_get() -> &'static AnimTypeClass {
    &OnFireBig_26.get_or_init(|| unsafe { __static_init_OnFireBig_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OnFireBig_26_get_mut() -> &'static mut AnimTypeClass {
    let cell = OnFireBig_26.get_or_init(|| unsafe { __static_init_OnFireBig_26() });
    &mut (*(cell as *const OnFireBig_26_SyncCell<AnimTypeClass> as *mut OnFireBig_26_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Parachute_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Parachute_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Parachute_27_SyncCell<T> {}
unsafe impl<T> Send for Parachute_27_SyncCell<T> {}

unsafe fn __static_init_Parachute_27() -> Parachute_27_SyncCell<AnimTypeClass> {
    Parachute_27_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Parachute_27: std::sync::OnceLock<Parachute_27_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Parachute_27_get() -> &'static AnimTypeClass {
    &Parachute_27.get_or_init(|| unsafe { __static_init_Parachute_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Parachute_27_get_mut() -> &'static mut AnimTypeClass {
    let cell = Parachute_27.get_or_init(|| unsafe { __static_init_Parachute_27() });
    &mut (*(cell as *const Parachute_27_SyncCell<AnimTypeClass> as *mut Parachute_27_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ParaBomb_28_SyncCell<T>(T);
impl<T> std::ops::Deref for ParaBomb_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ParaBomb_28_SyncCell<T> {}
unsafe impl<T> Send for ParaBomb_28_SyncCell<T> {}

unsafe fn __static_init_ParaBomb_28() -> ParaBomb_28_SyncCell<AnimTypeClass> {
    ParaBomb_28_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ParaBomb_28: std::sync::OnceLock<ParaBomb_28_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ParaBomb_28_get() -> &'static AnimTypeClass {
    &ParaBomb_28.get_or_init(|| unsafe { __static_init_ParaBomb_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ParaBomb_28_get_mut() -> &'static mut AnimTypeClass {
    let cell = ParaBomb_28.get_or_init(|| unsafe { __static_init_ParaBomb_28() });
    &mut (*(cell as *const ParaBomb_28_SyncCell<AnimTypeClass> as *mut ParaBomb_28_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FBall1_29_SyncCell<T>(T);
impl<T> std::ops::Deref for FBall1_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FBall1_29_SyncCell<T> {}
unsafe impl<T> Send for FBall1_29_SyncCell<T> {}

unsafe fn __static_init_FBall1_29() -> FBall1_29_SyncCell<AnimTypeClass> {
    FBall1_29_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FBall1_29: std::sync::OnceLock<FBall1_29_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FBall1_29_get() -> &'static AnimTypeClass {
    &FBall1_29.get_or_init(|| unsafe { __static_init_FBall1_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FBall1_29_get_mut() -> &'static mut AnimTypeClass {
    let cell = FBall1_29.get_or_init(|| unsafe { __static_init_FBall1_29() });
    &mut (*(cell as *const FBall1_29_SyncCell<AnimTypeClass> as *mut FBall1_29_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frag1_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Frag1_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frag1_30_SyncCell<T> {}
unsafe impl<T> Send for Frag1_30_SyncCell<T> {}

unsafe fn __static_init_Frag1_30() -> Frag1_30_SyncCell<AnimTypeClass> {
    Frag1_30_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Frag1_30: std::sync::OnceLock<Frag1_30_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frag1_30_get() -> &'static AnimTypeClass {
    &Frag1_30.get_or_init(|| unsafe { __static_init_Frag1_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frag1_30_get_mut() -> &'static mut AnimTypeClass {
    let cell = Frag1_30.get_or_init(|| unsafe { __static_init_Frag1_30() });
    &mut (*(cell as *const Frag1_30_SyncCell<AnimTypeClass> as *mut Frag1_30_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VehHit1_31_SyncCell<T>(T);
impl<T> std::ops::Deref for VehHit1_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VehHit1_31_SyncCell<T> {}
unsafe impl<T> Send for VehHit1_31_SyncCell<T> {}

unsafe fn __static_init_VehHit1_31() -> VehHit1_31_SyncCell<AnimTypeClass> {
    VehHit1_31_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static VehHit1_31: std::sync::OnceLock<VehHit1_31_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VehHit1_31_get() -> &'static AnimTypeClass {
    &VehHit1_31.get_or_init(|| unsafe { __static_init_VehHit1_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VehHit1_31_get_mut() -> &'static mut AnimTypeClass {
    let cell = VehHit1_31.get_or_init(|| unsafe { __static_init_VehHit1_31() });
    &mut (*(cell as *const VehHit1_31_SyncCell<AnimTypeClass> as *mut VehHit1_31_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VehHit2_32_SyncCell<T>(T);
impl<T> std::ops::Deref for VehHit2_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VehHit2_32_SyncCell<T> {}
unsafe impl<T> Send for VehHit2_32_SyncCell<T> {}

unsafe fn __static_init_VehHit2_32() -> VehHit2_32_SyncCell<AnimTypeClass> {
    VehHit2_32_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static VehHit2_32: std::sync::OnceLock<VehHit2_32_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VehHit2_32_get() -> &'static AnimTypeClass {
    &VehHit2_32.get_or_init(|| unsafe { __static_init_VehHit2_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VehHit2_32_get_mut() -> &'static mut AnimTypeClass {
    let cell = VehHit2_32.get_or_init(|| unsafe { __static_init_VehHit2_32() });
    &mut (*(cell as *const VehHit2_32_SyncCell<AnimTypeClass> as *mut VehHit2_32_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VehHit3_33_SyncCell<T>(T);
impl<T> std::ops::Deref for VehHit3_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VehHit3_33_SyncCell<T> {}
unsafe impl<T> Send for VehHit3_33_SyncCell<T> {}

unsafe fn __static_init_VehHit3_33() -> VehHit3_33_SyncCell<AnimTypeClass> {
    VehHit3_33_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static VehHit3_33: std::sync::OnceLock<VehHit3_33_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VehHit3_33_get() -> &'static AnimTypeClass {
    &VehHit3_33.get_or_init(|| unsafe { __static_init_VehHit3_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VehHit3_33_get_mut() -> &'static mut AnimTypeClass {
    let cell = VehHit3_33.get_or_init(|| unsafe { __static_init_VehHit3_33() });
    &mut (*(cell as *const VehHit3_33_SyncCell<AnimTypeClass> as *mut VehHit3_33_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ArtExp1_34_SyncCell<T>(T);
impl<T> std::ops::Deref for ArtExp1_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ArtExp1_34_SyncCell<T> {}
unsafe impl<T> Send for ArtExp1_34_SyncCell<T> {}

unsafe fn __static_init_ArtExp1_34() -> ArtExp1_34_SyncCell<AnimTypeClass> {
    ArtExp1_34_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ArtExp1_34: std::sync::OnceLock<ArtExp1_34_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ArtExp1_34_get() -> &'static AnimTypeClass {
    &ArtExp1_34.get_or_init(|| unsafe { __static_init_ArtExp1_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ArtExp1_34_get_mut() -> &'static mut AnimTypeClass {
    let cell = ArtExp1_34.get_or_init(|| unsafe { __static_init_ArtExp1_34() });
    &mut (*(cell as *const ArtExp1_34_SyncCell<AnimTypeClass> as *mut ArtExp1_34_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Napalm1_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Napalm1_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Napalm1_35_SyncCell<T> {}
unsafe impl<T> Send for Napalm1_35_SyncCell<T> {}

unsafe fn __static_init_Napalm1_35() -> Napalm1_35_SyncCell<AnimTypeClass> {
    Napalm1_35_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Napalm1_35: std::sync::OnceLock<Napalm1_35_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Napalm1_35_get() -> &'static AnimTypeClass {
    &Napalm1_35.get_or_init(|| unsafe { __static_init_Napalm1_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Napalm1_35_get_mut() -> &'static mut AnimTypeClass {
    let cell = Napalm1_35.get_or_init(|| unsafe { __static_init_Napalm1_35() });
    &mut (*(cell as *const Napalm1_35_SyncCell<AnimTypeClass> as *mut Napalm1_35_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Napalm2_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Napalm2_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Napalm2_36_SyncCell<T> {}
unsafe impl<T> Send for Napalm2_36_SyncCell<T> {}

unsafe fn __static_init_Napalm2_36() -> Napalm2_36_SyncCell<AnimTypeClass> {
    Napalm2_36_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Napalm2_36: std::sync::OnceLock<Napalm2_36_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Napalm2_36_get() -> &'static AnimTypeClass {
    &Napalm2_36.get_or_init(|| unsafe { __static_init_Napalm2_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Napalm2_36_get_mut() -> &'static mut AnimTypeClass {
    let cell = Napalm2_36.get_or_init(|| unsafe { __static_init_Napalm2_36() });
    &mut (*(cell as *const Napalm2_36_SyncCell<AnimTypeClass> as *mut Napalm2_36_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Napalm3_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Napalm3_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Napalm3_37_SyncCell<T> {}
unsafe impl<T> Send for Napalm3_37_SyncCell<T> {}

unsafe fn __static_init_Napalm3_37() -> Napalm3_37_SyncCell<AnimTypeClass> {
    Napalm3_37_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Napalm3_37: std::sync::OnceLock<Napalm3_37_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Napalm3_37_get() -> &'static AnimTypeClass {
    &Napalm3_37.get_or_init(|| unsafe { __static_init_Napalm3_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Napalm3_37_get_mut() -> &'static mut AnimTypeClass {
    let cell = Napalm3_37.get_or_init(|| unsafe { __static_init_Napalm3_37() });
    &mut (*(cell as *const Napalm3_37_SyncCell<AnimTypeClass> as *mut Napalm3_37_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmokePuff_38_SyncCell<T>(T);
impl<T> std::ops::Deref for SmokePuff_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmokePuff_38_SyncCell<T> {}
unsafe impl<T> Send for SmokePuff_38_SyncCell<T> {}

unsafe fn __static_init_SmokePuff_38() -> SmokePuff_38_SyncCell<AnimTypeClass> {
    SmokePuff_38_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static SmokePuff_38: std::sync::OnceLock<SmokePuff_38_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmokePuff_38_get() -> &'static AnimTypeClass {
    &SmokePuff_38.get_or_init(|| unsafe { __static_init_SmokePuff_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmokePuff_38_get_mut() -> &'static mut AnimTypeClass {
    let cell = SmokePuff_38.get_or_init(|| unsafe { __static_init_SmokePuff_38() });
    &mut (*(cell as *const SmokePuff_38_SyncCell<AnimTypeClass> as *mut SmokePuff_38_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FireBallFade_39_SyncCell<T>(T);
impl<T> std::ops::Deref for FireBallFade_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FireBallFade_39_SyncCell<T> {}
unsafe impl<T> Send for FireBallFade_39_SyncCell<T> {}

unsafe fn __static_init_FireBallFade_39() -> FireBallFade_39_SyncCell<AnimTypeClass> {
    FireBallFade_39_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FireBallFade_39: std::sync::OnceLock<FireBallFade_39_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FireBallFade_39_get() -> &'static AnimTypeClass {
    &FireBallFade_39.get_or_init(|| unsafe { __static_init_FireBallFade_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FireBallFade_39_get_mut() -> &'static mut AnimTypeClass {
    let cell = FireBallFade_39.get_or_init(|| unsafe { __static_init_FireBallFade_39() });
    &mut (*(cell as *const FireBallFade_39_SyncCell<AnimTypeClass> as *mut FireBallFade_39_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Piff_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Piff_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Piff_40_SyncCell<T> {}
unsafe impl<T> Send for Piff_40_SyncCell<T> {}

unsafe fn __static_init_Piff_40() -> Piff_40_SyncCell<AnimTypeClass> {
    Piff_40_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Piff_40: std::sync::OnceLock<Piff_40_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Piff_40_get() -> &'static AnimTypeClass {
    &Piff_40.get_or_init(|| unsafe { __static_init_Piff_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Piff_40_get_mut() -> &'static mut AnimTypeClass {
    let cell = Piff_40.get_or_init(|| unsafe { __static_init_Piff_40() });
    &mut (*(cell as *const Piff_40_SyncCell<AnimTypeClass> as *mut Piff_40_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PiffPiff_41_SyncCell<T>(T);
impl<T> std::ops::Deref for PiffPiff_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PiffPiff_41_SyncCell<T> {}
unsafe impl<T> Send for PiffPiff_41_SyncCell<T> {}

unsafe fn __static_init_PiffPiff_41() -> PiffPiff_41_SyncCell<AnimTypeClass> {
    PiffPiff_41_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static PiffPiff_41: std::sync::OnceLock<PiffPiff_41_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PiffPiff_41_get() -> &'static AnimTypeClass {
    &PiffPiff_41.get_or_init(|| unsafe { __static_init_PiffPiff_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PiffPiff_41_get_mut() -> &'static mut AnimTypeClass {
    let cell = PiffPiff_41.get_or_init(|| unsafe { __static_init_PiffPiff_41() });
    &mut (*(cell as *const PiffPiff_41_SyncCell<AnimTypeClass> as *mut PiffPiff_41_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire3_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire3_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire3_42_SyncCell<T> {}
unsafe impl<T> Send for Fire3_42_SyncCell<T> {}

unsafe fn __static_init_Fire3_42() -> Fire3_42_SyncCell<AnimTypeClass> {
    Fire3_42_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire3_42: std::sync::OnceLock<Fire3_42_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire3_42_get() -> &'static AnimTypeClass {
    &Fire3_42.get_or_init(|| unsafe { __static_init_Fire3_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire3_42_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire3_42.get_or_init(|| unsafe { __static_init_Fire3_42() });
    &mut (*(cell as *const Fire3_42_SyncCell<AnimTypeClass> as *mut Fire3_42_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire3Virtual_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire3Virtual_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire3Virtual_43_SyncCell<T> {}
unsafe impl<T> Send for Fire3Virtual_43_SyncCell<T> {}

unsafe fn __static_init_Fire3Virtual_43() -> Fire3Virtual_43_SyncCell<AnimTypeClass> {
    Fire3Virtual_43_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire3Virtual_43: std::sync::OnceLock<Fire3Virtual_43_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire3Virtual_43_get() -> &'static AnimTypeClass {
    &Fire3Virtual_43.get_or_init(|| unsafe { __static_init_Fire3Virtual_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire3Virtual_43_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire3Virtual_43.get_or_init(|| unsafe { __static_init_Fire3Virtual_43() });
    &mut (*(cell as *const Fire3Virtual_43_SyncCell<AnimTypeClass> as *mut Fire3Virtual_43_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire1_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire1_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire1_44_SyncCell<T> {}
unsafe impl<T> Send for Fire1_44_SyncCell<T> {}

unsafe fn __static_init_Fire1_44() -> Fire1_44_SyncCell<AnimTypeClass> {
    Fire1_44_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire1_44: std::sync::OnceLock<Fire1_44_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire1_44_get() -> &'static AnimTypeClass {
    &Fire1_44.get_or_init(|| unsafe { __static_init_Fire1_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire1_44_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire1_44.get_or_init(|| unsafe { __static_init_Fire1_44() });
    &mut (*(cell as *const Fire1_44_SyncCell<AnimTypeClass> as *mut Fire1_44_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire1Virtual_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire1Virtual_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire1Virtual_45_SyncCell<T> {}
unsafe impl<T> Send for Fire1Virtual_45_SyncCell<T> {}

unsafe fn __static_init_Fire1Virtual_45() -> Fire1Virtual_45_SyncCell<AnimTypeClass> {
    Fire1Virtual_45_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire1Virtual_45: std::sync::OnceLock<Fire1Virtual_45_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire1Virtual_45_get() -> &'static AnimTypeClass {
    &Fire1Virtual_45.get_or_init(|| unsafe { __static_init_Fire1Virtual_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire1Virtual_45_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire1Virtual_45.get_or_init(|| unsafe { __static_init_Fire1Virtual_45() });
    &mut (*(cell as *const Fire1Virtual_45_SyncCell<AnimTypeClass> as *mut Fire1Virtual_45_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire4_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire4_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire4_46_SyncCell<T> {}
unsafe impl<T> Send for Fire4_46_SyncCell<T> {}

unsafe fn __static_init_Fire4_46() -> Fire4_46_SyncCell<AnimTypeClass> {
    Fire4_46_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire4_46: std::sync::OnceLock<Fire4_46_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire4_46_get() -> &'static AnimTypeClass {
    &Fire4_46.get_or_init(|| unsafe { __static_init_Fire4_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire4_46_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire4_46.get_or_init(|| unsafe { __static_init_Fire4_46() });
    &mut (*(cell as *const Fire4_46_SyncCell<AnimTypeClass> as *mut Fire4_46_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire4Virtual_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire4Virtual_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire4Virtual_47_SyncCell<T> {}
unsafe impl<T> Send for Fire4Virtual_47_SyncCell<T> {}

unsafe fn __static_init_Fire4Virtual_47() -> Fire4Virtual_47_SyncCell<AnimTypeClass> {
    Fire4Virtual_47_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire4Virtual_47: std::sync::OnceLock<Fire4Virtual_47_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire4Virtual_47_get() -> &'static AnimTypeClass {
    &Fire4Virtual_47.get_or_init(|| unsafe { __static_init_Fire4Virtual_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire4Virtual_47_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire4Virtual_47.get_or_init(|| unsafe { __static_init_Fire4Virtual_47() });
    &mut (*(cell as *const Fire4Virtual_47_SyncCell<AnimTypeClass> as *mut Fire4Virtual_47_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire2_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire2_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire2_48_SyncCell<T> {}
unsafe impl<T> Send for Fire2_48_SyncCell<T> {}

unsafe fn __static_init_Fire2_48() -> Fire2_48_SyncCell<AnimTypeClass> {
    Fire2_48_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire2_48: std::sync::OnceLock<Fire2_48_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire2_48_get() -> &'static AnimTypeClass {
    &Fire2_48.get_or_init(|| unsafe { __static_init_Fire2_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire2_48_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire2_48.get_or_init(|| unsafe { __static_init_Fire2_48() });
    &mut (*(cell as *const Fire2_48_SyncCell<AnimTypeClass> as *mut Fire2_48_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire2Virtual_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire2Virtual_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire2Virtual_49_SyncCell<T> {}
unsafe impl<T> Send for Fire2Virtual_49_SyncCell<T> {}

unsafe fn __static_init_Fire2Virtual_49() -> Fire2Virtual_49_SyncCell<AnimTypeClass> {
    Fire2Virtual_49_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire2Virtual_49: std::sync::OnceLock<Fire2Virtual_49_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire2Virtual_49_get() -> &'static AnimTypeClass {
    &Fire2Virtual_49.get_or_init(|| unsafe { __static_init_Fire2Virtual_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire2Virtual_49_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire2Virtual_49.get_or_init(|| unsafe { __static_init_Fire2Virtual_49() });
    &mut (*(cell as *const Fire2Virtual_49_SyncCell<AnimTypeClass> as *mut Fire2Virtual_49_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OilFieldBurn_50_SyncCell<T>(T);
impl<T> std::ops::Deref for OilFieldBurn_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OilFieldBurn_50_SyncCell<T> {}
unsafe impl<T> Send for OilFieldBurn_50_SyncCell<T> {}

unsafe fn __static_init_OilFieldBurn_50() -> OilFieldBurn_50_SyncCell<AnimTypeClass> {
    OilFieldBurn_50_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OilFieldBurn_50: std::sync::OnceLock<OilFieldBurn_50_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OilFieldBurn_50_get() -> &'static AnimTypeClass {
    &OilFieldBurn_50.get_or_init(|| unsafe { __static_init_OilFieldBurn_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OilFieldBurn_50_get_mut() -> &'static mut AnimTypeClass {
    let cell = OilFieldBurn_50.get_or_init(|| unsafe { __static_init_OilFieldBurn_50() });
    &mut (*(cell as *const OilFieldBurn_50_SyncCell<AnimTypeClass> as *mut OilFieldBurn_50_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gunfire_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Gunfire_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gunfire_51_SyncCell<T> {}
unsafe impl<T> Send for Gunfire_51_SyncCell<T> {}

unsafe fn __static_init_Gunfire_51() -> Gunfire_51_SyncCell<AnimTypeClass> {
    Gunfire_51_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Gunfire_51: std::sync::OnceLock<Gunfire_51_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gunfire_51_get() -> &'static AnimTypeClass {
    &Gunfire_51.get_or_init(|| unsafe { __static_init_Gunfire_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gunfire_51_get_mut() -> &'static mut AnimTypeClass {
    let cell = Gunfire_51.get_or_init(|| unsafe { __static_init_Gunfire_51() });
    &mut (*(cell as *const Gunfire_51_SyncCell<AnimTypeClass> as *mut Gunfire_51_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmokeM_52_SyncCell<T>(T);
impl<T> std::ops::Deref for SmokeM_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmokeM_52_SyncCell<T> {}
unsafe impl<T> Send for SmokeM_52_SyncCell<T> {}

unsafe fn __static_init_SmokeM_52() -> SmokeM_52_SyncCell<AnimTypeClass> {
    SmokeM_52_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static SmokeM_52: std::sync::OnceLock<SmokeM_52_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmokeM_52_get() -> &'static AnimTypeClass {
    &SmokeM_52.get_or_init(|| unsafe { __static_init_SmokeM_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmokeM_52_get_mut() -> &'static mut AnimTypeClass {
    let cell = SmokeM_52.get_or_init(|| unsafe { __static_init_SmokeM_52() });
    &mut (*(cell as *const SmokeM_52_SyncCell<AnimTypeClass> as *mut SmokeM_52_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNN_53_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNN_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNN_53_SyncCell<T> {}
unsafe impl<T> Send for GUNN_53_SyncCell<T> {}

unsafe fn __static_init_GUNN_53() -> GUNN_53_SyncCell<AnimTypeClass> {
    GUNN_53_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNN_53: std::sync::OnceLock<GUNN_53_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNN_53_get() -> &'static AnimTypeClass {
    &GUNN_53.get_or_init(|| unsafe { __static_init_GUNN_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNN_53_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNN_53.get_or_init(|| unsafe { __static_init_GUNN_53() });
    &mut (*(cell as *const GUNN_53_SyncCell<AnimTypeClass> as *mut GUNN_53_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNNW_54_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNNW_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNNW_54_SyncCell<T> {}
unsafe impl<T> Send for GUNNW_54_SyncCell<T> {}

unsafe fn __static_init_GUNNW_54() -> GUNNW_54_SyncCell<AnimTypeClass> {
    GUNNW_54_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNNW_54: std::sync::OnceLock<GUNNW_54_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNNW_54_get() -> &'static AnimTypeClass {
    &GUNNW_54.get_or_init(|| unsafe { __static_init_GUNNW_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNNW_54_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNNW_54.get_or_init(|| unsafe { __static_init_GUNNW_54() });
    &mut (*(cell as *const GUNNW_54_SyncCell<AnimTypeClass> as *mut GUNNW_54_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNW_55_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNW_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNW_55_SyncCell<T> {}
unsafe impl<T> Send for GUNW_55_SyncCell<T> {}

unsafe fn __static_init_GUNW_55() -> GUNW_55_SyncCell<AnimTypeClass> {
    GUNW_55_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNW_55: std::sync::OnceLock<GUNW_55_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNW_55_get() -> &'static AnimTypeClass {
    &GUNW_55.get_or_init(|| unsafe { __static_init_GUNW_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNW_55_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNW_55.get_or_init(|| unsafe { __static_init_GUNW_55() });
    &mut (*(cell as *const GUNW_55_SyncCell<AnimTypeClass> as *mut GUNW_55_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNSW_56_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNSW_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNSW_56_SyncCell<T> {}
unsafe impl<T> Send for GUNSW_56_SyncCell<T> {}

unsafe fn __static_init_GUNSW_56() -> GUNSW_56_SyncCell<AnimTypeClass> {
    GUNSW_56_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNSW_56: std::sync::OnceLock<GUNSW_56_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNSW_56_get() -> &'static AnimTypeClass {
    &GUNSW_56.get_or_init(|| unsafe { __static_init_GUNSW_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNSW_56_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNSW_56.get_or_init(|| unsafe { __static_init_GUNSW_56() });
    &mut (*(cell as *const GUNSW_56_SyncCell<AnimTypeClass> as *mut GUNSW_56_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNS_57_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNS_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNS_57_SyncCell<T> {}
unsafe impl<T> Send for GUNS_57_SyncCell<T> {}

unsafe fn __static_init_GUNS_57() -> GUNS_57_SyncCell<AnimTypeClass> {
    GUNS_57_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNS_57: std::sync::OnceLock<GUNS_57_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNS_57_get() -> &'static AnimTypeClass {
    &GUNS_57.get_or_init(|| unsafe { __static_init_GUNS_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNS_57_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNS_57.get_or_init(|| unsafe { __static_init_GUNS_57() });
    &mut (*(cell as *const GUNS_57_SyncCell<AnimTypeClass> as *mut GUNS_57_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNSE_58_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNSE_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNSE_58_SyncCell<T> {}
unsafe impl<T> Send for GUNSE_58_SyncCell<T> {}

unsafe fn __static_init_GUNSE_58() -> GUNSE_58_SyncCell<AnimTypeClass> {
    GUNSE_58_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNSE_58: std::sync::OnceLock<GUNSE_58_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNSE_58_get() -> &'static AnimTypeClass {
    &GUNSE_58.get_or_init(|| unsafe { __static_init_GUNSE_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNSE_58_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNSE_58.get_or_init(|| unsafe { __static_init_GUNSE_58() });
    &mut (*(cell as *const GUNSE_58_SyncCell<AnimTypeClass> as *mut GUNSE_58_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNE_59_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNE_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNE_59_SyncCell<T> {}
unsafe impl<T> Send for GUNE_59_SyncCell<T> {}

unsafe fn __static_init_GUNE_59() -> GUNE_59_SyncCell<AnimTypeClass> {
    GUNE_59_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNE_59: std::sync::OnceLock<GUNE_59_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNE_59_get() -> &'static AnimTypeClass {
    &GUNE_59.get_or_init(|| unsafe { __static_init_GUNE_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNE_59_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNE_59.get_or_init(|| unsafe { __static_init_GUNE_59() });
    &mut (*(cell as *const GUNE_59_SyncCell<AnimTypeClass> as *mut GUNE_59_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNNE_60_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNNE_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNNE_60_SyncCell<T> {}
unsafe impl<T> Send for GUNNE_60_SyncCell<T> {}

unsafe fn __static_init_GUNNE_60() -> GUNNE_60_SyncCell<AnimTypeClass> {
    GUNNE_60_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNNE_60: std::sync::OnceLock<GUNNE_60_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNNE_60_get() -> &'static AnimTypeClass {
    &GUNNE_60.get_or_init(|| unsafe { __static_init_GUNNE_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNNE_60_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNNE_60.get_or_init(|| unsafe { __static_init_GUNNE_60() });
    &mut (*(cell as *const GUNNE_60_SyncCell<AnimTypeClass> as *mut GUNNE_60_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDeviator_61_SyncCell<T>(T);
impl<T> std::ops::Deref for CDeviator_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDeviator_61_SyncCell<T> {}
unsafe impl<T> Send for CDeviator_61_SyncCell<T> {}

unsafe fn __static_init_CDeviator_61() -> CDeviator_61_SyncCell<AnimTypeClass> {
    CDeviator_61_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CDeviator_61: std::sync::OnceLock<CDeviator_61_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDeviator_61_get() -> &'static AnimTypeClass {
    &CDeviator_61.get_or_init(|| unsafe { __static_init_CDeviator_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDeviator_61_get_mut() -> &'static mut AnimTypeClass {
    let cell = CDeviator_61.get_or_init(|| unsafe { __static_init_CDeviator_61() });
    &mut (*(cell as *const CDeviator_61_SyncCell<AnimTypeClass> as *mut CDeviator_61_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateArmor_62_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateArmor_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateArmor_62_SyncCell<T> {}
unsafe impl<T> Send for CrateArmor_62_SyncCell<T> {}

unsafe fn __static_init_CrateArmor_62() -> CrateArmor_62_SyncCell<AnimTypeClass> {
    CrateArmor_62_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CrateArmor_62: std::sync::OnceLock<CrateArmor_62_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateArmor_62_get() -> &'static AnimTypeClass {
    &CrateArmor_62.get_or_init(|| unsafe { __static_init_CrateArmor_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateArmor_62_get_mut() -> &'static mut AnimTypeClass {
    let cell = CrateArmor_62.get_or_init(|| unsafe { __static_init_CrateArmor_62() });
    &mut (*(cell as *const CrateArmor_62_SyncCell<AnimTypeClass> as *mut CrateArmor_62_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateSpeed_63_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateSpeed_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateSpeed_63_SyncCell<T> {}
unsafe impl<T> Send for CrateSpeed_63_SyncCell<T> {}

unsafe fn __static_init_CrateSpeed_63() -> CrateSpeed_63_SyncCell<AnimTypeClass> {
    CrateSpeed_63_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CrateSpeed_63: std::sync::OnceLock<CrateSpeed_63_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateSpeed_63_get() -> &'static AnimTypeClass {
    &CrateSpeed_63.get_or_init(|| unsafe { __static_init_CrateSpeed_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateSpeed_63_get_mut() -> &'static mut AnimTypeClass {
    let cell = CrateSpeed_63.get_or_init(|| unsafe { __static_init_CrateSpeed_63() });
    &mut (*(cell as *const CrateSpeed_63_SyncCell<AnimTypeClass> as *mut CrateSpeed_63_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateFPower_64_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateFPower_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateFPower_64_SyncCell<T> {}
unsafe impl<T> Send for CrateFPower_64_SyncCell<T> {}

unsafe fn __static_init_CrateFPower_64() -> CrateFPower_64_SyncCell<AnimTypeClass> {
    CrateFPower_64_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CrateFPower_64: std::sync::OnceLock<CrateFPower_64_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateFPower_64_get() -> &'static AnimTypeClass {
    &CrateFPower_64.get_or_init(|| unsafe { __static_init_CrateFPower_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateFPower_64_get_mut() -> &'static mut AnimTypeClass {
    let cell = CrateFPower_64.get_or_init(|| unsafe { __static_init_CrateFPower_64() });
    &mut (*(cell as *const CrateFPower_64_SyncCell<AnimTypeClass> as *mut CrateFPower_64_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateTQuake_65_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateTQuake_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateTQuake_65_SyncCell<T> {}
unsafe impl<T> Send for CrateTQuake_65_SyncCell<T> {}

unsafe fn __static_init_CrateTQuake_65() -> CrateTQuake_65_SyncCell<AnimTypeClass> {
    CrateTQuake_65_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CrateTQuake_65: std::sync::OnceLock<CrateTQuake_65_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateTQuake_65_get() -> &'static AnimTypeClass {
    &CrateTQuake_65.get_or_init(|| unsafe { __static_init_CrateTQuake_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateTQuake_65_get_mut() -> &'static mut AnimTypeClass {
    let cell = CrateTQuake_65.get_or_init(|| unsafe { __static_init_CrateTQuake_65() });
    &mut (*(cell as *const CrateTQuake_65_SyncCell<AnimTypeClass> as *mut CrateTQuake_65_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDollar_66_SyncCell<T>(T);
impl<T> std::ops::Deref for CDollar_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDollar_66_SyncCell<T> {}
unsafe impl<T> Send for CDollar_66_SyncCell<T> {}

unsafe fn __static_init_CDollar_66() -> CDollar_66_SyncCell<AnimTypeClass> {
    CDollar_66_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CDollar_66: std::sync::OnceLock<CDollar_66_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDollar_66_get() -> &'static AnimTypeClass {
    &CDollar_66.get_or_init(|| unsafe { __static_init_CDollar_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDollar_66_get_mut() -> &'static mut AnimTypeClass {
    let cell = CDollar_66.get_or_init(|| unsafe { __static_init_CDollar_66() });
    &mut (*(cell as *const CDollar_66_SyncCell<AnimTypeClass> as *mut CDollar_66_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CEarth_67_SyncCell<T>(T);
impl<T> std::ops::Deref for CEarth_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CEarth_67_SyncCell<T> {}
unsafe impl<T> Send for CEarth_67_SyncCell<T> {}

unsafe fn __static_init_CEarth_67() -> CEarth_67_SyncCell<AnimTypeClass> {
    CEarth_67_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CEarth_67: std::sync::OnceLock<CEarth_67_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CEarth_67_get() -> &'static AnimTypeClass {
    &CEarth_67.get_or_init(|| unsafe { __static_init_CEarth_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CEarth_67_get_mut() -> &'static mut AnimTypeClass {
    let cell = CEarth_67.get_or_init(|| unsafe { __static_init_CEarth_67() });
    &mut (*(cell as *const CEarth_67_SyncCell<AnimTypeClass> as *mut CEarth_67_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CEmpulse_68_SyncCell<T>(T);
impl<T> std::ops::Deref for CEmpulse_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CEmpulse_68_SyncCell<T> {}
unsafe impl<T> Send for CEmpulse_68_SyncCell<T> {}

unsafe fn __static_init_CEmpulse_68() -> CEmpulse_68_SyncCell<AnimTypeClass> {
    CEmpulse_68_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CEmpulse_68: std::sync::OnceLock<CEmpulse_68_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CEmpulse_68_get() -> &'static AnimTypeClass {
    &CEmpulse_68.get_or_init(|| unsafe { __static_init_CEmpulse_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CEmpulse_68_get_mut() -> &'static mut AnimTypeClass {
    let cell = CEmpulse_68.get_or_init(|| unsafe { __static_init_CEmpulse_68() });
    &mut (*(cell as *const CEmpulse_68_SyncCell<AnimTypeClass> as *mut CEmpulse_68_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CInvun_69_SyncCell<T>(T);
impl<T> std::ops::Deref for CInvun_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CInvun_69_SyncCell<T> {}
unsafe impl<T> Send for CInvun_69_SyncCell<T> {}

unsafe fn __static_init_CInvun_69() -> CInvun_69_SyncCell<AnimTypeClass> {
    CInvun_69_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CInvun_69: std::sync::OnceLock<CInvun_69_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CInvun_69_get() -> &'static AnimTypeClass {
    &CInvun_69.get_or_init(|| unsafe { __static_init_CInvun_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CInvun_69_get_mut() -> &'static mut AnimTypeClass {
    let cell = CInvun_69.get_or_init(|| unsafe { __static_init_CInvun_69() });
    &mut (*(cell as *const CInvun_69_SyncCell<AnimTypeClass> as *mut CInvun_69_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CMine_70_SyncCell<T>(T);
impl<T> std::ops::Deref for CMine_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CMine_70_SyncCell<T> {}
unsafe impl<T> Send for CMine_70_SyncCell<T> {}

unsafe fn __static_init_CMine_70() -> CMine_70_SyncCell<AnimTypeClass> {
    CMine_70_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static CMine_70: std::sync::OnceLock<CMine_70_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CMine_70_get() -> &'static AnimTypeClass {
    &CMine_70.get_or_init(|| unsafe { __static_init_CMine_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CMine_70_get_mut() -> &'static mut AnimTypeClass {
    let cell = CMine_70.get_or_init(|| unsafe { __static_init_CMine_70() });
    &mut (*(cell as *const CMine_70_SyncCell<AnimTypeClass> as *mut CMine_70_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CRapid_71_SyncCell<T>(T);
impl<T> std::ops::Deref for CRapid_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CRapid_71_SyncCell<T> {}
unsafe impl<T> Send for CRapid_71_SyncCell<T> {}

unsafe fn __static_init_CRapid_71() -> CRapid_71_SyncCell<AnimTypeClass> {
    CRapid_71_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CRapid_71: std::sync::OnceLock<CRapid_71_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CRapid_71_get() -> &'static AnimTypeClass {
    &CRapid_71.get_or_init(|| unsafe { __static_init_CRapid_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CRapid_71_get_mut() -> &'static mut AnimTypeClass {
    let cell = CRapid_71.get_or_init(|| unsafe { __static_init_CRapid_71() });
    &mut (*(cell as *const CRapid_71_SyncCell<AnimTypeClass> as *mut CRapid_71_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CStealth_72_SyncCell<T>(T);
impl<T> std::ops::Deref for CStealth_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CStealth_72_SyncCell<T> {}
unsafe impl<T> Send for CStealth_72_SyncCell<T> {}

unsafe fn __static_init_CStealth_72() -> CStealth_72_SyncCell<AnimTypeClass> {
    CStealth_72_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CStealth_72: std::sync::OnceLock<CStealth_72_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CStealth_72_get() -> &'static AnimTypeClass {
    &CStealth_72.get_or_init(|| unsafe { __static_init_CStealth_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CStealth_72_get_mut() -> &'static mut AnimTypeClass {
    let cell = CStealth_72.get_or_init(|| unsafe { __static_init_CStealth_72() });
    &mut (*(cell as *const CStealth_72_SyncCell<AnimTypeClass> as *mut CStealth_72_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronoBox_73_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronoBox_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronoBox_73_SyncCell<T> {}
unsafe impl<T> Send for ChronoBox_73_SyncCell<T> {}

unsafe fn __static_init_ChronoBox_73() -> ChronoBox_73_SyncCell<AnimTypeClass> {
    ChronoBox_73_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ChronoBox_73: std::sync::OnceLock<ChronoBox_73_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronoBox_73_get() -> &'static AnimTypeClass {
    &ChronoBox_73.get_or_init(|| unsafe { __static_init_ChronoBox_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronoBox_73_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChronoBox_73.get_or_init(|| unsafe { __static_init_ChronoBox_73() });
    &mut (*(cell as *const ChronoBox_73_SyncCell<AnimTypeClass> as *mut ChronoBox_73_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GPSBox_74_SyncCell<T>(T);
impl<T> std::ops::Deref for GPSBox_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GPSBox_74_SyncCell<T> {}
unsafe impl<T> Send for GPSBox_74_SyncCell<T> {}

unsafe fn __static_init_GPSBox_74() -> GPSBox_74_SyncCell<AnimTypeClass> {
    GPSBox_74_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static GPSBox_74: std::sync::OnceLock<GPSBox_74_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GPSBox_74_get() -> &'static AnimTypeClass {
    &GPSBox_74.get_or_init(|| unsafe { __static_init_GPSBox_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GPSBox_74_get_mut() -> &'static mut AnimTypeClass {
    let cell = GPSBox_74.get_or_init(|| unsafe { __static_init_GPSBox_74() });
    &mut (*(cell as *const GPSBox_74_SyncCell<AnimTypeClass> as *mut GPSBox_74_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InvulBox_75_SyncCell<T>(T);
impl<T> std::ops::Deref for InvulBox_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InvulBox_75_SyncCell<T> {}
unsafe impl<T> Send for InvulBox_75_SyncCell<T> {}

unsafe fn __static_init_InvulBox_75() -> InvulBox_75_SyncCell<AnimTypeClass> {
    InvulBox_75_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static InvulBox_75: std::sync::OnceLock<InvulBox_75_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InvulBox_75_get() -> &'static AnimTypeClass {
    &InvulBox_75.get_or_init(|| unsafe { __static_init_InvulBox_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InvulBox_75_get_mut() -> &'static mut AnimTypeClass {
    let cell = InvulBox_75.get_or_init(|| unsafe { __static_init_InvulBox_75() });
    &mut (*(cell as *const InvulBox_75_SyncCell<AnimTypeClass> as *mut InvulBox_75_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ParaBox_76_SyncCell<T>(T);
impl<T> std::ops::Deref for ParaBox_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ParaBox_76_SyncCell<T> {}
unsafe impl<T> Send for ParaBox_76_SyncCell<T> {}

unsafe fn __static_init_ParaBox_76() -> ParaBox_76_SyncCell<AnimTypeClass> {
    ParaBox_76_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ParaBox_76: std::sync::OnceLock<ParaBox_76_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ParaBox_76_get() -> &'static AnimTypeClass {
    &ParaBox_76.get_or_init(|| unsafe { __static_init_ParaBox_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ParaBox_76_get_mut() -> &'static mut AnimTypeClass {
    let cell = ParaBox_76.get_or_init(|| unsafe { __static_init_ParaBox_76() });
    &mut (*(cell as *const ParaBox_76_SyncCell<AnimTypeClass> as *mut ParaBox_76_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SonarBox_77_SyncCell<T>(T);
impl<T> std::ops::Deref for SonarBox_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SonarBox_77_SyncCell<T> {}
unsafe impl<T> Send for SonarBox_77_SyncCell<T> {}

unsafe fn __static_init_SonarBox_77() -> SonarBox_77_SyncCell<AnimTypeClass> {
    SonarBox_77_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static SonarBox_77: std::sync::OnceLock<SonarBox_77_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SonarBox_77_get() -> &'static AnimTypeClass {
    &SonarBox_77.get_or_init(|| unsafe { __static_init_SonarBox_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SonarBox_77_get_mut() -> &'static mut AnimTypeClass {
    let cell = SonarBox_77.get_or_init(|| unsafe { __static_init_SonarBox_77() });
    &mut (*(cell as *const SonarBox_77_SyncCell<AnimTypeClass> as *mut SonarBox_77_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CMissile_78_SyncCell<T>(T);
impl<T> std::ops::Deref for CMissile_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CMissile_78_SyncCell<T> {}
unsafe impl<T> Send for CMissile_78_SyncCell<T> {}

unsafe fn __static_init_CMissile_78() -> CMissile_78_SyncCell<AnimTypeClass> {
    CMissile_78_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CMissile_78: std::sync::OnceLock<CMissile_78_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CMissile_78_get() -> &'static AnimTypeClass {
    &CMissile_78.get_or_init(|| unsafe { __static_init_CMissile_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CMissile_78_get_mut() -> &'static mut AnimTypeClass {
    let cell = CMissile_78.get_or_init(|| unsafe { __static_init_CMissile_78() });
    &mut (*(cell as *const CMissile_78_SyncCell<AnimTypeClass> as *mut CMissile_78_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoveFlash_79_SyncCell<T>(T);
impl<T> std::ops::Deref for MoveFlash_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoveFlash_79_SyncCell<T> {}
unsafe impl<T> Send for MoveFlash_79_SyncCell<T> {}

unsafe fn __static_init_MoveFlash_79() -> MoveFlash_79_SyncCell<AnimTypeClass> {
    MoveFlash_79_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static MoveFlash_79: std::sync::OnceLock<MoveFlash_79_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoveFlash_79_get() -> &'static AnimTypeClass {
    &MoveFlash_79.get_or_init(|| unsafe { __static_init_MoveFlash_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoveFlash_79_get_mut() -> &'static mut AnimTypeClass {
    let cell = MoveFlash_79.get_or_init(|| unsafe { __static_init_MoveFlash_79() });
    &mut (*(cell as *const MoveFlash_79_SyncCell<AnimTypeClass> as *mut MoveFlash_79_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Corpse1_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Corpse1_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Corpse1_80_SyncCell<T> {}
unsafe impl<T> Send for Corpse1_80_SyncCell<T> {}

unsafe fn __static_init_Corpse1_80() -> Corpse1_80_SyncCell<AnimTypeClass> {
    Corpse1_80_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Corpse1_80: std::sync::OnceLock<Corpse1_80_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Corpse1_80_get() -> &'static AnimTypeClass {
    &Corpse1_80.get_or_init(|| unsafe { __static_init_Corpse1_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Corpse1_80_get_mut() -> &'static mut AnimTypeClass {
    let cell = Corpse1_80.get_or_init(|| unsafe { __static_init_Corpse1_80() });
    &mut (*(cell as *const Corpse1_80_SyncCell<AnimTypeClass> as *mut Corpse1_80_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Corpse2_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Corpse2_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Corpse2_81_SyncCell<T> {}
unsafe impl<T> Send for Corpse2_81_SyncCell<T> {}

unsafe fn __static_init_Corpse2_81() -> Corpse2_81_SyncCell<AnimTypeClass> {
    Corpse2_81_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Corpse2_81: std::sync::OnceLock<Corpse2_81_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Corpse2_81_get() -> &'static AnimTypeClass {
    &Corpse2_81.get_or_init(|| unsafe { __static_init_Corpse2_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Corpse2_81_get_mut() -> &'static mut AnimTypeClass {
    let cell = Corpse2_81.get_or_init(|| unsafe { __static_init_Corpse2_81() });
    &mut (*(cell as *const Corpse2_81_SyncCell<AnimTypeClass> as *mut Corpse2_81_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Corpse3_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Corpse3_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Corpse3_82_SyncCell<T> {}
unsafe impl<T> Send for Corpse3_82_SyncCell<T> {}

unsafe fn __static_init_Corpse3_82() -> Corpse3_82_SyncCell<AnimTypeClass> {
    Corpse3_82_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Corpse3_82: std::sync::OnceLock<Corpse3_82_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Corpse3_82_get() -> &'static AnimTypeClass {
    &Corpse3_82.get_or_init(|| unsafe { __static_init_Corpse3_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Corpse3_82_get_mut() -> &'static mut AnimTypeClass {
    let cell = Corpse3_82.get_or_init(|| unsafe { __static_init_Corpse3_82() });
    &mut (*(cell as *const Corpse3_82_SyncCell<AnimTypeClass> as *mut Corpse3_82_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Twinkle1_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Twinkle1_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Twinkle1_83_SyncCell<T> {}
unsafe impl<T> Send for Twinkle1_83_SyncCell<T> {}

unsafe fn __static_init_Twinkle1_83() -> Twinkle1_83_SyncCell<AnimTypeClass> {
    Twinkle1_83_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Twinkle1_83: std::sync::OnceLock<Twinkle1_83_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Twinkle1_83_get() -> &'static AnimTypeClass {
    &Twinkle1_83.get_or_init(|| unsafe { __static_init_Twinkle1_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Twinkle1_83_get_mut() -> &'static mut AnimTypeClass {
    let cell = Twinkle1_83.get_or_init(|| unsafe { __static_init_Twinkle1_83() });
    &mut (*(cell as *const Twinkle1_83_SyncCell<AnimTypeClass> as *mut Twinkle1_83_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Twinkle2_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Twinkle2_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Twinkle2_84_SyncCell<T> {}
unsafe impl<T> Send for Twinkle2_84_SyncCell<T> {}

unsafe fn __static_init_Twinkle2_84() -> Twinkle2_84_SyncCell<AnimTypeClass> {
    Twinkle2_84_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Twinkle2_84: std::sync::OnceLock<Twinkle2_84_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Twinkle2_84_get() -> &'static AnimTypeClass {
    &Twinkle2_84.get_or_init(|| unsafe { __static_init_Twinkle2_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Twinkle2_84_get_mut() -> &'static mut AnimTypeClass {
    let cell = Twinkle2_84.get_or_init(|| unsafe { __static_init_Twinkle2_84() });
    &mut (*(cell as *const Twinkle2_84_SyncCell<AnimTypeClass> as *mut Twinkle2_84_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Twinkle3_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Twinkle3_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Twinkle3_85_SyncCell<T> {}
unsafe impl<T> Send for Twinkle3_85_SyncCell<T> {}

unsafe fn __static_init_Twinkle3_85() -> Twinkle3_85_SyncCell<AnimTypeClass> {
    Twinkle3_85_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Twinkle3_85: std::sync::OnceLock<Twinkle3_85_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Twinkle3_85_get() -> &'static AnimTypeClass {
    &Twinkle3_85.get_or_init(|| unsafe { __static_init_Twinkle3_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Twinkle3_85_get_mut() -> &'static mut AnimTypeClass {
    let cell = Twinkle3_85.get_or_init(|| unsafe { __static_init_Twinkle3_85() });
    &mut (*(cell as *const Twinkle3_85_SyncCell<AnimTypeClass> as *mut Twinkle3_85_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Flak_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Flak_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Flak_86_SyncCell<T> {}
unsafe impl<T> Send for Flak_86_SyncCell<T> {}

unsafe fn __static_init_Flak_86() -> Flak_86_SyncCell<AnimTypeClass> {
    Flak_86_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Flak_86: std::sync::OnceLock<Flak_86_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Flak_86_get() -> &'static AnimTypeClass {
    &Flak_86.get_or_init(|| unsafe { __static_init_Flak_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Flak_86_get_mut() -> &'static mut AnimTypeClass {
    let cell = Flak_86.get_or_init(|| unsafe { __static_init_Flak_86() });
    &mut (*(cell as *const Flak_86_SyncCell<AnimTypeClass> as *mut Flak_86_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaterExp1_87_SyncCell<T>(T);
impl<T> std::ops::Deref for WaterExp1_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaterExp1_87_SyncCell<T> {}
unsafe impl<T> Send for WaterExp1_87_SyncCell<T> {}

unsafe fn __static_init_WaterExp1_87() -> WaterExp1_87_SyncCell<AnimTypeClass> {
    WaterExp1_87_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static WaterExp1_87: std::sync::OnceLock<WaterExp1_87_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaterExp1_87_get() -> &'static AnimTypeClass {
    &WaterExp1_87.get_or_init(|| unsafe { __static_init_WaterExp1_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaterExp1_87_get_mut() -> &'static mut AnimTypeClass {
    let cell = WaterExp1_87.get_or_init(|| unsafe { __static_init_WaterExp1_87() });
    &mut (*(cell as *const WaterExp1_87_SyncCell<AnimTypeClass> as *mut WaterExp1_87_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaterExp2_88_SyncCell<T>(T);
impl<T> std::ops::Deref for WaterExp2_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaterExp2_88_SyncCell<T> {}
unsafe impl<T> Send for WaterExp2_88_SyncCell<T> {}

unsafe fn __static_init_WaterExp2_88() -> WaterExp2_88_SyncCell<AnimTypeClass> {
    WaterExp2_88_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static WaterExp2_88: std::sync::OnceLock<WaterExp2_88_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaterExp2_88_get() -> &'static AnimTypeClass {
    &WaterExp2_88.get_or_init(|| unsafe { __static_init_WaterExp2_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaterExp2_88_get_mut() -> &'static mut AnimTypeClass {
    let cell = WaterExp2_88.get_or_init(|| unsafe { __static_init_WaterExp2_88() });
    &mut (*(cell as *const WaterExp2_88_SyncCell<AnimTypeClass> as *mut WaterExp2_88_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaterExp3_89_SyncCell<T>(T);
impl<T> std::ops::Deref for WaterExp3_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaterExp3_89_SyncCell<T> {}
unsafe impl<T> Send for WaterExp3_89_SyncCell<T> {}

unsafe fn __static_init_WaterExp3_89() -> WaterExp3_89_SyncCell<AnimTypeClass> {
    WaterExp3_89_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static WaterExp3_89: std::sync::OnceLock<WaterExp3_89_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaterExp3_89_get() -> &'static AnimTypeClass {
    &WaterExp3_89.get_or_init(|| unsafe { __static_init_WaterExp3_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaterExp3_89_get_mut() -> &'static mut AnimTypeClass {
    let cell = WaterExp3_89.get_or_init(|| unsafe { __static_init_WaterExp3_89() });
    &mut (*(cell as *const WaterExp3_89_SyncCell<AnimTypeClass> as *mut WaterExp3_89_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MineExp1_90_SyncCell<T>(T);
impl<T> std::ops::Deref for MineExp1_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MineExp1_90_SyncCell<T> {}
unsafe impl<T> Send for MineExp1_90_SyncCell<T> {}

unsafe fn __static_init_MineExp1_90() -> MineExp1_90_SyncCell<AnimTypeClass> {
    MineExp1_90_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static MineExp1_90: std::sync::OnceLock<MineExp1_90_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MineExp1_90_get() -> &'static AnimTypeClass {
    &MineExp1_90.get_or_init(|| unsafe { __static_init_MineExp1_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MineExp1_90_get_mut() -> &'static mut AnimTypeClass {
    let cell = MineExp1_90.get_or_init(|| unsafe { __static_init_MineExp1_90() });
    &mut (*(cell as *const MineExp1_90_SyncCell<AnimTypeClass> as *mut MineExp1_90_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Flag_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Flag_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Flag_91_SyncCell<T> {}
unsafe impl<T> Send for Flag_91_SyncCell<T> {}

unsafe fn __static_init_Flag_91() -> Flag_91_SyncCell<AnimTypeClass> {
    Flag_91_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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
                let mut __v: fixed = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Flag_91: std::sync::OnceLock<Flag_91_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Flag_91_get() -> &'static AnimTypeClass {
    &Flag_91.get_or_init(|| unsafe { __static_init_Flag_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Flag_91_get_mut() -> &'static mut AnimTypeClass {
    let cell = Flag_91.get_or_init(|| unsafe { __static_init_Flag_91() });
    &mut (*(cell as *const Flag_91_SyncCell<AnimTypeClass> as *mut Flag_91_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Beacon_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Beacon_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Beacon_92_SyncCell<T> {}
unsafe impl<T> Send for Beacon_92_SyncCell<T> {}

unsafe fn __static_init_Beacon_92() -> Beacon_92_SyncCell<AnimTypeClass> {
    Beacon_92_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Beacon_92: std::sync::OnceLock<Beacon_92_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Beacon_92_get() -> &'static AnimTypeClass {
    &Beacon_92.get_or_init(|| unsafe { __static_init_Beacon_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Beacon_92_get_mut() -> &'static mut AnimTypeClass {
    let cell = Beacon_92.get_or_init(|| unsafe { __static_init_Beacon_92() });
    &mut (*(cell as *const Beacon_92_SyncCell<AnimTypeClass> as *mut Beacon_92_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BeaconVirtual_93_SyncCell<T>(T);
impl<T> std::ops::Deref for BeaconVirtual_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BeaconVirtual_93_SyncCell<T> {}
unsafe impl<T> Send for BeaconVirtual_93_SyncCell<T> {}

unsafe fn __static_init_BeaconVirtual_93() -> BeaconVirtual_93_SyncCell<AnimTypeClass> {
    BeaconVirtual_93_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
                    let mut __v: fixed = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BeaconVirtual_93: std::sync::OnceLock<BeaconVirtual_93_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BeaconVirtual_93_get() -> &'static AnimTypeClass {
    &BeaconVirtual_93.get_or_init(|| unsafe { __static_init_BeaconVirtual_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BeaconVirtual_93_get_mut() -> &'static mut AnimTypeClass {
    let cell = BeaconVirtual_93.get_or_init(|| unsafe { __static_init_BeaconVirtual_93() });
    &mut (*(cell as *const BeaconVirtual_93_SyncCell<AnimTypeClass> as *mut BeaconVirtual_93_SyncCell<AnimTypeClass>)).0
}

pub unsafe fn Anim_Name_94(mut anim: AnimType) -> *const c_char {
    if ((anim as i32) == (AnimType_ANIM_NONE as i32)) {
        return (c"").as_ptr();
    }
    return (((*(unsafe { AnimTypeClass::As_Reference(anim) })).IniName).as_mut_ptr()).cast_const();
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTypes_6_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTypes_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTypes_6_SyncCell<T> {}
unsafe impl<T> Send for AnimTypes_6_SyncCell<T> {}

unsafe fn __static_init_AnimTypes_6() -> AnimTypes_6_SyncCell<TFixedIHeapClass> {
    AnimTypes_6_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AnimTypes_6: std::sync::OnceLock<AnimTypes_6_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_6_get() -> &'static TFixedIHeapClass {
    &AnimTypes_6.get_or_init(|| unsafe { __static_init_AnimTypes_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTypes_6_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = AnimTypes_6.get_or_init(|| unsafe { __static_init_AnimTypes_6() });
    &mut (*(cell as *const AnimTypes_6_SyncCell<TFixedIHeapClass> as *mut AnimTypes_6_SyncCell<TFixedIHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_0_SyncCell<T> {}
unsafe impl<T> Send for Theaters_0_SyncCell<T> {}

unsafe fn __static_init_Theaters_0() -> Theaters_0_SyncCell<[TheaterDataType; 3]> {
    Theaters_0_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_0: std::sync::OnceLock<Theaters_0_SyncCell<[TheaterDataType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get() -> &'static [TheaterDataType; 3] {
    &Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() });
    &mut (*(cell as *const Theaters_0_SyncCell<[TheaterDataType; 3]> as *mut Theaters_0_SyncCell<[TheaterDataType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_1_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_1_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_1_SyncCell<T> {}

unsafe fn __static_init_LastTheater_1() -> LastTheater_1_SyncCell<TheaterType> {
    LastTheater_1_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_1: std::sync::OnceLock<LastTheater_1_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_1_get() -> &'static TheaterType {
    &LastTheater_1.get_or_init(|| unsafe { __static_init_LastTheater_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_1_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_1.get_or_init(|| unsafe { __static_init_LastTheater_1() });
    &mut (*(cell as *const LastTheater_1_SyncCell<TheaterType> as *mut LastTheater_1_SyncCell<TheaterType>)).0
}
#[derive(Clone, Copy, Default)]
pub struct ObjectClass;
#[derive(Clone, Copy, Default)]
pub struct Rect;
#[derive(Clone, Copy, Default)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_2_get();
    *AtomBomb_8_get();
    *SputDoor_9_get();
    *ElectricDie_10_get();
    *DogElectricDie_11_get();
    *SAMN_12_get();
    *SAMNW_13_get();
    *SAMW_14_get();
    *SAMSW_15_get();
    *SAMS_16_get();
    *SAMSE_17_get();
    *SAME_18_get();
    *SAMNE_19_get();
    *LZSmoke_20_get();
    *BurnSmall_21_get();
    *BurnMed_22_get();
    *BurnBig_23_get();
    *OnFireSmall_24_get();
    *OnFireMed_25_get();
    *OnFireBig_26_get();
    *Parachute_27_get();
    *ParaBomb_28_get();
    *FBall1_29_get();
    *Frag1_30_get();
    *VehHit1_31_get();
    *VehHit2_32_get();
    *VehHit3_33_get();
    *ArtExp1_34_get();
    *Napalm1_35_get();
    *Napalm2_36_get();
    *Napalm3_37_get();
    *SmokePuff_38_get();
    *FireBallFade_39_get();
    *Piff_40_get();
    *PiffPiff_41_get();
    *Fire3_42_get();
    *Fire3Virtual_43_get();
    *Fire1_44_get();
    *Fire1Virtual_45_get();
    *Fire4_46_get();
    *Fire4Virtual_47_get();
    *Fire2_48_get();
    *Fire2Virtual_49_get();
    *OilFieldBurn_50_get();
    *Gunfire_51_get();
    *SmokeM_52_get();
    *GUNN_53_get();
    *GUNNW_54_get();
    *GUNW_55_get();
    *GUNSW_56_get();
    *GUNS_57_get();
    *GUNSE_58_get();
    *GUNE_59_get();
    *GUNNE_60_get();
    *CDeviator_61_get();
    *CrateArmor_62_get();
    *CrateSpeed_63_get();
    *CrateFPower_64_get();
    *CrateTQuake_65_get();
    *CDollar_66_get();
    *CEarth_67_get();
    *CEmpulse_68_get();
    *CInvun_69_get();
    *CMine_70_get();
    *CRapid_71_get();
    *CStealth_72_get();
    *ChronoBox_73_get();
    *GPSBox_74_get();
    *InvulBox_75_get();
    *ParaBox_76_get();
    *SonarBox_77_get();
    *CMissile_78_get();
    *MoveFlash_79_get();
    *Corpse1_80_get();
    *Corpse2_81_get();
    *Corpse3_82_get();
    *Twinkle1_83_get();
    *Twinkle2_84_get();
    *Twinkle3_85_get();
    *Flak_86_get();
    *WaterExp1_87_get();
    *WaterExp2_88_get();
    *WaterExp3_89_get();
    *MineExp1_90_get();
    *Flag_91_get();
    *Beacon_92_get();
    *BeaconVirtual_93_get();
    *AnimTypes_6_get();
    *Theaters_0_get();
    *LastTheater_1_get();
}
