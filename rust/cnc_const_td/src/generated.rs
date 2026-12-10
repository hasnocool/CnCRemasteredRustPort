use std::ffi::c_char;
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
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub Fires: BulletType,
    pub Attack: u8,
    pub ROF: u8,
    pub Range: i32,
    pub Sound: VocType,
    pub Anim: AnimType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WarheadTypeClass {
    pub SpreadFactor: i32,
    pub IsWallDestroyer: bool,
    pub IsWoodDestroyer: bool,
    pub IsTiberiumDestroyer: bool,
    pub Modifier: [u32; 5],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GroundType {
    pub Color: i32,
    pub Cost: [u8; 7],
    pub Build: bool,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SourceName_0_SyncCell<T>(T);
impl<T> std::ops::Deref for SourceName_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for SourceName_0_SyncCell<T> {}
unsafe impl<T> Send for SourceName_0_SyncCell<T> {}

unsafe fn __static_init_SourceName_0() -> SourceName_0_SyncCell<[*const c_char; 11]> {
    SourceName_0_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static SourceName_0: std::sync::OnceLock<SourceName_0_SyncCell<[*const c_char; 11]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SourceName_0_get() -> &'static [*const c_char; 11] {
    &SourceName_0
        .get_or_init(|| unsafe { __static_init_SourceName_0() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SourceName_0_get_mut() -> &'static mut [*const c_char; 11] {
    let cell = SourceName_0.get_or_init(|| unsafe { __static_init_SourceName_0() });
    &mut (*(cell as *const SourceName_0_SyncCell<[*const c_char; 11]>
        as *mut SourceName_0_SyncCell<[*const c_char; 11]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StoppingCoordAbs_1_SyncCell<T>(T);
impl<T> std::ops::Deref for StoppingCoordAbs_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for StoppingCoordAbs_1_SyncCell<T> {}
unsafe impl<T> Send for StoppingCoordAbs_1_SyncCell<T> {}

unsafe fn __static_init_StoppingCoordAbs_1() -> StoppingCoordAbs_1_SyncCell<[u32; 5]> {
    StoppingCoordAbs_1_SyncCell(unsafe {
        [
            8388736_u32,
            4194368_u32,
            4194496_u32,
            12582976_u32,
            12583104_u32,
        ]
    })
}

/// The static, initialised exactly once.
pub static StoppingCoordAbs_1: std::sync::OnceLock<StoppingCoordAbs_1_SyncCell<[u32; 5]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StoppingCoordAbs_1_get() -> &'static [u32; 5] {
    &StoppingCoordAbs_1
        .get_or_init(|| unsafe { __static_init_StoppingCoordAbs_1() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StoppingCoordAbs_1_get_mut() -> &'static mut [u32; 5] {
    let cell = StoppingCoordAbs_1.get_or_init(|| unsafe { __static_init_StoppingCoordAbs_1() });
    &mut (*(cell as *const StoppingCoordAbs_1_SyncCell<[u32; 5]>
        as *mut StoppingCoordAbs_1_SyncCell<[u32; 5]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Weapons_2_SyncCell<T> {}
unsafe impl<T> Send for Weapons_2_SyncCell<T> {}

unsafe fn __static_init_Weapons_2() -> Weapons_2_SyncCell<[WeaponTypeClass; 25]> {
    Weapons_2_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static Weapons_2: std::sync::OnceLock<Weapons_2_SyncCell<[WeaponTypeClass; 25]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_2_get() -> &'static [WeaponTypeClass; 25] {
    &Weapons_2
        .get_or_init(|| unsafe { __static_init_Weapons_2() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_2_get_mut() -> &'static mut [WeaponTypeClass; 25] {
    let cell = Weapons_2.get_or_init(|| unsafe { __static_init_Weapons_2() });
    &mut (*(cell as *const Weapons_2_SyncCell<[WeaponTypeClass; 25]>
        as *mut Weapons_2_SyncCell<[WeaponTypeClass; 25]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Warheads_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Warheads_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Warheads_3_SyncCell<T> {}
unsafe impl<T> Send for Warheads_3_SyncCell<T> {}

unsafe fn __static_init_Warheads_3() -> Warheads_3_SyncCell<[WarheadTypeClass; 12]> {
    Warheads_3_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static Warheads_3: std::sync::OnceLock<Warheads_3_SyncCell<[WarheadTypeClass; 12]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Warheads_3_get() -> &'static [WarheadTypeClass; 12] {
    &Warheads_3
        .get_or_init(|| unsafe { __static_init_Warheads_3() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Warheads_3_get_mut() -> &'static mut [WarheadTypeClass; 12] {
    let cell = Warheads_3.get_or_init(|| unsafe { __static_init_Warheads_3() });
    &mut (*(cell as *const Warheads_3_SyncCell<[WarheadTypeClass; 12]>
        as *mut Warheads_3_SyncCell<[WarheadTypeClass; 12]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Pixel2Lepton_4_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_4_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_4() -> Pixel2Lepton_4_SyncCell<[u8; 24]> {
    Pixel2Lepton_4_SyncCell(unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_4: std::sync::OnceLock<Pixel2Lepton_4_SyncCell<[u8; 24]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_4_get() -> &'static [u8; 24] {
    &Pixel2Lepton_4
        .get_or_init(|| unsafe { __static_init_Pixel2Lepton_4() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_4_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_4.get_or_init(|| unsafe { __static_init_Pixel2Lepton_4() });
    &mut (*(cell as *const Pixel2Lepton_4_SyncCell<[u8; 24]>
        as *mut Pixel2Lepton_4_SyncCell<[u8; 24]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_5_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for AdjacentCell_5_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_5_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_5() -> AdjacentCell_5_SyncCell<[i16; 8]> {
    AdjacentCell_5_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_5: std::sync::OnceLock<AdjacentCell_5_SyncCell<[i16; 8]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_5_get() -> &'static [i16; 8] {
    &AdjacentCell_5
        .get_or_init(|| unsafe { __static_init_AdjacentCell_5() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_5_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_5.get_or_init(|| unsafe { __static_init_AdjacentCell_5() });
    &mut (*(cell as *const AdjacentCell_5_SyncCell<[i16; 8]>
        as *mut AdjacentCell_5_SyncCell<[i16; 8]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord_6_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for AdjacentCoord_6_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord_6_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord_6() -> AdjacentCoord_6_SyncCell<[u32; 8]> {
    AdjacentCoord_6_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static AdjacentCoord_6: std::sync::OnceLock<AdjacentCoord_6_SyncCell<[u32; 8]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_6_get() -> &'static [u32; 8] {
    &AdjacentCoord_6
        .get_or_init(|| unsafe { __static_init_AdjacentCoord_6() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_6_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord_6.get_or_init(|| unsafe { __static_init_AdjacentCoord_6() });
    &mut (*(cell as *const AdjacentCoord_6_SyncCell<[u32; 8]>
        as *mut AdjacentCoord_6_SyncCell<[u32; 8]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing8_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing8_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Facing8_7_SyncCell<T> {}
unsafe impl<T> Send for Facing8_7_SyncCell<T> {}

unsafe fn __static_init_Facing8_7() -> Facing8_7_SyncCell<[u8; 256]> {
    Facing8_7_SyncCell(unsafe {
        [
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8,
            4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8,
            6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8,
            6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Facing8_7: std::sync::OnceLock<Facing8_7_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing8_7_get() -> &'static [u8; 256] {
    &Facing8_7
        .get_or_init(|| unsafe { __static_init_Facing8_7() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing8_7_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing8_7.get_or_init(|| unsafe { __static_init_Facing8_7() });
    &mut (*(cell as *const Facing8_7_SyncCell<[u8; 256]> as *mut Facing8_7_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Facing32_8_SyncCell<T> {}
unsafe impl<T> Send for Facing32_8_SyncCell<T> {}

unsafe fn __static_init_Facing32_8() -> Facing32_8_SyncCell<[u8; 256]> {
    Facing32_8_SyncCell(unsafe {
        [
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
            3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8,
            5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8,
            9_u8, 9_u8, 9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8,
            11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8,
            12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8,
            14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
            15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
            16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 18_u8,
            18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8, 19_u8, 19_u8,
            19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
            21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8,
            22_u8, 22_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8,
            24_u8, 24_u8, 24_u8, 24_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8,
            26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8,
            27_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8,
            29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
            30_u8, 30_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static Facing32_8: std::sync::OnceLock<Facing32_8_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32_8_get() -> &'static [u8; 256] {
    &Facing32_8
        .get_or_init(|| unsafe { __static_init_Facing32_8() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32_8_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32_8.get_or_init(|| unsafe { __static_init_Facing32_8() });
    &mut (*(cell as *const Facing32_8_SyncCell<[u8; 256]> as *mut Facing32_8_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ground_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Ground_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Ground_9_SyncCell<T> {}
unsafe impl<T> Send for Ground_9_SyncCell<T> {}

unsafe fn __static_init_Ground_9() -> Ground_9_SyncCell<[GroundType; 7]> {
    Ground_9_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static Ground_9: std::sync::OnceLock<Ground_9_SyncCell<[GroundType; 7]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ground_9_get() -> &'static [GroundType; 7] {
    &Ground_9
        .get_or_init(|| unsafe { __static_init_Ground_9() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ground_9_get_mut() -> &'static mut [GroundType; 7] {
    let cell = Ground_9.get_or_init(|| unsafe { __static_init_Ground_9() });
    &mut (*(cell as *const Ground_9_SyncCell<[GroundType; 7]>
        as *mut Ground_9_SyncCell<[GroundType; 7]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Theaters_10_SyncCell<T> {}
unsafe impl<T> Send for Theaters_10_SyncCell<T> {}

unsafe fn __static_init_Theaters_10() -> Theaters_10_SyncCell<[TheaterDataType; 4]> {
    Theaters_10_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static Theaters_10: std::sync::OnceLock<Theaters_10_SyncCell<[TheaterDataType; 4]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_10_get() -> &'static [TheaterDataType; 4] {
    &Theaters_10
        .get_or_init(|| unsafe { __static_init_Theaters_10() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_10_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_10.get_or_init(|| unsafe { __static_init_Theaters_10() });
    &mut (*(cell as *const Theaters_10_SyncCell<[TheaterDataType; 4]>
        as *mut Theaters_10_SyncCell<[TheaterDataType; 4]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapGold_11_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapGold_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapGold_11_SyncCell<T> {}
unsafe impl<T> Send for RemapGold_11_SyncCell<T> {}

unsafe fn __static_init_RemapGold_11() -> RemapGold_11_SyncCell<[u8; 256]> {
    RemapGold_11_SyncCell(unsafe {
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
            175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8,
            186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapGold_11: std::sync::OnceLock<RemapGold_11_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapGold_11_get() -> &'static [u8; 256] {
    &RemapGold_11
        .get_or_init(|| unsafe { __static_init_RemapGold_11() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapGold_11_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapGold_11.get_or_init(|| unsafe { __static_init_RemapGold_11() });
    &mut (*(cell as *const RemapGold_11_SyncCell<[u8; 256]>
        as *mut RemapGold_11_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapRed_12_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapRed_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapRed_12_SyncCell<T> {}
unsafe impl<T> Send for RemapRed_12_SyncCell<T> {}

unsafe fn __static_init_RemapRed_12() -> RemapRed_12_SyncCell<[u8; 256]> {
    RemapRed_12_SyncCell(unsafe {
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
            175_u8, 127_u8, 126_u8, 125_u8, 124_u8, 122_u8, 46_u8, 120_u8, 47_u8, 125_u8, 124_u8,
            123_u8, 122_u8, 42_u8, 121_u8, 120_u8, 120_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapRed_12: std::sync::OnceLock<RemapRed_12_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapRed_12_get() -> &'static [u8; 256] {
    &RemapRed_12
        .get_or_init(|| unsafe { __static_init_RemapRed_12() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapRed_12_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapRed_12.get_or_init(|| unsafe { __static_init_RemapRed_12() });
    &mut (*(cell as *const RemapRed_12_SyncCell<[u8; 256]> as *mut RemapRed_12_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapBlue_13_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapBlue_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapBlue_13_SyncCell<T> {}
unsafe impl<T> Send for RemapBlue_13_SyncCell<T> {}

unsafe fn __static_init_RemapBlue_13() -> RemapBlue_13_SyncCell<[u8; 256]> {
    RemapBlue_13_SyncCell(unsafe {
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
            175_u8, 2_u8, 119_u8, 118_u8, 135_u8, 136_u8, 138_u8, 112_u8, 12_u8, 118_u8, 135_u8,
            136_u8, 137_u8, 138_u8, 139_u8, 114_u8, 112_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapBlue_13: std::sync::OnceLock<RemapBlue_13_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapBlue_13_get() -> &'static [u8; 256] {
    &RemapBlue_13
        .get_or_init(|| unsafe { __static_init_RemapBlue_13() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapBlue_13_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapBlue_13.get_or_init(|| unsafe { __static_init_RemapBlue_13() });
    &mut (*(cell as *const RemapBlue_13_SyncCell<[u8; 256]>
        as *mut RemapBlue_13_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapOrange_14_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapOrange_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapOrange_14_SyncCell<T> {}
unsafe impl<T> Send for RemapOrange_14_SyncCell<T> {}

unsafe fn __static_init_RemapOrange_14() -> RemapOrange_14_SyncCell<[u8; 256]> {
    RemapOrange_14_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static RemapOrange_14: std::sync::OnceLock<RemapOrange_14_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapOrange_14_get() -> &'static [u8; 256] {
    &RemapOrange_14
        .get_or_init(|| unsafe { __static_init_RemapOrange_14() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapOrange_14_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapOrange_14.get_or_init(|| unsafe { __static_init_RemapOrange_14() });
    &mut (*(cell as *const RemapOrange_14_SyncCell<[u8; 256]>
        as *mut RemapOrange_14_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapGreen_15_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapGreen_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapGreen_15_SyncCell<T> {}
unsafe impl<T> Send for RemapGreen_15_SyncCell<T> {}

unsafe fn __static_init_RemapGreen_15() -> RemapGreen_15_SyncCell<[u8; 256]> {
    RemapGreen_15_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static RemapGreen_15: std::sync::OnceLock<RemapGreen_15_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapGreen_15_get() -> &'static [u8; 256] {
    &RemapGreen_15
        .get_or_init(|| unsafe { __static_init_RemapGreen_15() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapGreen_15_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapGreen_15.get_or_init(|| unsafe { __static_init_RemapGreen_15() });
    &mut (*(cell as *const RemapGreen_15_SyncCell<[u8; 256]>
        as *mut RemapGreen_15_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapLtBlue_16_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapLtBlue_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapLtBlue_16_SyncCell<T> {}
unsafe impl<T> Send for RemapLtBlue_16_SyncCell<T> {}

unsafe fn __static_init_RemapLtBlue_16() -> RemapLtBlue_16_SyncCell<[u8; 256]> {
    RemapLtBlue_16_SyncCell(unsafe {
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
    })
}

/// The static, initialised exactly once.
pub static RemapLtBlue_16: std::sync::OnceLock<RemapLtBlue_16_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapLtBlue_16_get() -> &'static [u8; 256] {
    &RemapLtBlue_16
        .get_or_init(|| unsafe { __static_init_RemapLtBlue_16() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapLtBlue_16_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapLtBlue_16.get_or_init(|| unsafe { __static_init_RemapLtBlue_16() });
    &mut (*(cell as *const RemapLtBlue_16_SyncCell<[u8; 256]>
        as *mut RemapLtBlue_16_SyncCell<[u8; 256]>))
        .0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapNone_17_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapNone_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for RemapNone_17_SyncCell<T> {}
unsafe impl<T> Send for RemapNone_17_SyncCell<T> {}

unsafe fn __static_init_RemapNone_17() -> RemapNone_17_SyncCell<[u8; 256]> {
    RemapNone_17_SyncCell(unsafe {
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
            175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8,
            186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    })
}

/// The static, initialised exactly once.
pub static RemapNone_17: std::sync::OnceLock<RemapNone_17_SyncCell<[u8; 256]>> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapNone_17_get() -> &'static [u8; 256] {
    &RemapNone_17
        .get_or_init(|| unsafe { __static_init_RemapNone_17() })
        .0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapNone_17_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapNone_17.get_or_init(|| unsafe { __static_init_RemapNone_17() });
    &mut (*(cell as *const RemapNone_17_SyncCell<[u8; 256]>
        as *mut RemapNone_17_SyncCell<[u8; 256]>))
        .0
}
pub unsafe fn __cpp2rust_init_globals() {
    *SourceName_0_get();
    *StoppingCoordAbs_1_get();
    *Weapons_2_get();
    *Warheads_3_get();
    *Pixel2Lepton_4_get();
    *AdjacentCell_5_get();
    *AdjacentCoord_6_get();
    *Facing8_7_get();
    *Facing32_8_get();
    *Ground_9_get();
    *Theaters_10_get();
    *RemapGold_11_get();
    *RemapRed_12_get();
    *RemapBlue_13_get();
    *RemapOrange_14_get();
    *RemapGreen_15_get();
    *RemapLtBlue_16_get();
    *RemapNone_17_get();
}
