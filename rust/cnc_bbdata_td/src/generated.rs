use std::ffi::{c_char, c_void};
pub unsafe fn _makepath_0(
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
pub const BulletType_BULLET_FIRST: BulletType = 0;
pub type WarheadType = c_char;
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
#[derive(Copy, Clone)]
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
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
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
                    { ((*this).Data.offset(((*this).Position) as isize) as *const c_void) };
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
        if ((dir) == (0 /* SEEK_SET */)) {
            (*this).Position = pos;
        } else if ((dir) == (2 /* SEEK_END */)) {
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
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RawFileClass {
    // `WWFILE.H`, the flattened `FileClass` prefix.

    pub Data: *const u8,
    pub DataSize: i32,
    pub Position: i32,
    pub OpenFlag: i32,
    pub Rights: i32,
    pub Filename: *const c_char,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Filename).write(filename);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        return (0);
    }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RawFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
impl MixFileClass {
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.

    pub IniName: [c_char; 9],
    pub Name: i32,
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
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
        mut name: *const c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        AbstractTypeClass::construct(this.cast(), fullname, name);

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
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {
    // `TYPE.H:232-365`, the flattened base prefix.

    pub IniName: [c_char; 9],
    pub Name: i32,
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
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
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
        mut ininame: *const c_char,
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
        ObjectTypeClass::construct(
            this.cast(),
            true,
            false,
            false,
            true,
            false,
            false,
            true,
            true,
            0,
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );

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
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).Warhead).write((0 as c_char));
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
        return &(*(*Pointers_3_get_mut())[(type_) as usize]);
    }
pub unsafe fn One_Time() {
        let mut index: BulletType = (0 as c_char);
        index = BulletType_BULLET_FIRST;
        'loop_: while ((index as i32) < (BulletType_BULLET_COUNT as i32)) {
            'for_body: {
                let bullet: *const BulletTypeClass =
                    (unsafe { BulletTypeClass::As_Reference(index) });
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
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
                    let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct_1(&raw mut file, (fullname.as_mut_ptr()).cast_const());
                    if ((unsafe { RawFileClass::Is_Available(&raw mut file, 0) }) != 0) {
                        (*(&raw const (*bullet).ImageData).cast_mut()) =
                            (unsafe { Load_Alloc_Data_23((&raw mut file).cast()) }).cast_const();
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassSniper_4_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassSniper_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassSniper_4_SyncCell<T> {}
unsafe impl<T> Send for ClassSniper_4_SyncCell<T> {}

unsafe fn __static_init_ClassSniper_4() -> ClassSniper_4_SyncCell<BulletTypeClass> {
    ClassSniper_4_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassSniper_4: std::sync::OnceLock<ClassSniper_4_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassSniper_4_get() -> &'static BulletTypeClass {
    &ClassSniper_4.get_or_init(|| unsafe { __static_init_ClassSniper_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassSniper_4_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassSniper_4.get_or_init(|| unsafe { __static_init_ClassSniper_4() });
    &mut (*(cell as *const ClassSniper_4_SyncCell<BulletTypeClass> as *mut ClassSniper_4_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassBullet_5_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassBullet_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassBullet_5_SyncCell<T> {}
unsafe impl<T> Send for ClassBullet_5_SyncCell<T> {}

unsafe fn __static_init_ClassBullet_5() -> ClassBullet_5_SyncCell<BulletTypeClass> {
    ClassBullet_5_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassBullet_5: std::sync::OnceLock<ClassBullet_5_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassBullet_5_get() -> &'static BulletTypeClass {
    &ClassBullet_5.get_or_init(|| unsafe { __static_init_ClassBullet_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassBullet_5_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassBullet_5.get_or_init(|| unsafe { __static_init_ClassBullet_5() });
    &mut (*(cell as *const ClassBullet_5_SyncCell<BulletTypeClass> as *mut ClassBullet_5_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassSpreadfire_6_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassSpreadfire_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassSpreadfire_6_SyncCell<T> {}
unsafe impl<T> Send for ClassSpreadfire_6_SyncCell<T> {}

unsafe fn __static_init_ClassSpreadfire_6() -> ClassSpreadfire_6_SyncCell<BulletTypeClass> {
    ClassSpreadfire_6_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassSpreadfire_6: std::sync::OnceLock<ClassSpreadfire_6_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassSpreadfire_6_get() -> &'static BulletTypeClass {
    &ClassSpreadfire_6.get_or_init(|| unsafe { __static_init_ClassSpreadfire_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassSpreadfire_6_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassSpreadfire_6.get_or_init(|| unsafe { __static_init_ClassSpreadfire_6() });
    &mut (*(cell as *const ClassSpreadfire_6_SyncCell<BulletTypeClass> as *mut ClassSpreadfire_6_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassAPDS_7_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassAPDS_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassAPDS_7_SyncCell<T> {}
unsafe impl<T> Send for ClassAPDS_7_SyncCell<T> {}

unsafe fn __static_init_ClassAPDS_7() -> ClassAPDS_7_SyncCell<BulletTypeClass> {
    ClassAPDS_7_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassAPDS_7: std::sync::OnceLock<ClassAPDS_7_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassAPDS_7_get() -> &'static BulletTypeClass {
    &ClassAPDS_7.get_or_init(|| unsafe { __static_init_ClassAPDS_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassAPDS_7_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassAPDS_7.get_or_init(|| unsafe { __static_init_ClassAPDS_7() });
    &mut (*(cell as *const ClassAPDS_7_SyncCell<BulletTypeClass> as *mut ClassAPDS_7_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Class120mm_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Class120mm_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Class120mm_8_SyncCell<T> {}
unsafe impl<T> Send for Class120mm_8_SyncCell<T> {}

unsafe fn __static_init_Class120mm_8() -> Class120mm_8_SyncCell<BulletTypeClass> {
    Class120mm_8_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Class120mm_8: std::sync::OnceLock<Class120mm_8_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Class120mm_8_get() -> &'static BulletTypeClass {
    &Class120mm_8.get_or_init(|| unsafe { __static_init_Class120mm_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Class120mm_8_get_mut() -> &'static mut BulletTypeClass {
    let cell = Class120mm_8.get_or_init(|| unsafe { __static_init_Class120mm_8() });
    &mut (*(cell as *const Class120mm_8_SyncCell<BulletTypeClass> as *mut Class120mm_8_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassMissile_9_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassMissile_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassMissile_9_SyncCell<T> {}
unsafe impl<T> Send for ClassMissile_9_SyncCell<T> {}

unsafe fn __static_init_ClassMissile_9() -> ClassMissile_9_SyncCell<BulletTypeClass> {
    ClassMissile_9_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassMissile_9: std::sync::OnceLock<ClassMissile_9_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassMissile_9_get() -> &'static BulletTypeClass {
    &ClassMissile_9.get_or_init(|| unsafe { __static_init_ClassMissile_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassMissile_9_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassMissile_9.get_or_init(|| unsafe { __static_init_ClassMissile_9() });
    &mut (*(cell as *const ClassMissile_9_SyncCell<BulletTypeClass> as *mut ClassMissile_9_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassMissile2_10_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassMissile2_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassMissile2_10_SyncCell<T> {}
unsafe impl<T> Send for ClassMissile2_10_SyncCell<T> {}

unsafe fn __static_init_ClassMissile2_10() -> ClassMissile2_10_SyncCell<BulletTypeClass> {
    ClassMissile2_10_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassMissile2_10: std::sync::OnceLock<ClassMissile2_10_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassMissile2_10_get() -> &'static BulletTypeClass {
    &ClassMissile2_10.get_or_init(|| unsafe { __static_init_ClassMissile2_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassMissile2_10_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassMissile2_10.get_or_init(|| unsafe { __static_init_ClassMissile2_10() });
    &mut (*(cell as *const ClassMissile2_10_SyncCell<BulletTypeClass> as *mut ClassMissile2_10_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassPatriot_11_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassPatriot_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassPatriot_11_SyncCell<T> {}
unsafe impl<T> Send for ClassPatriot_11_SyncCell<T> {}

unsafe fn __static_init_ClassPatriot_11() -> ClassPatriot_11_SyncCell<BulletTypeClass> {
    ClassPatriot_11_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassPatriot_11: std::sync::OnceLock<ClassPatriot_11_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassPatriot_11_get() -> &'static BulletTypeClass {
    &ClassPatriot_11.get_or_init(|| unsafe { __static_init_ClassPatriot_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassPatriot_11_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassPatriot_11.get_or_init(|| unsafe { __static_init_ClassPatriot_11() });
    &mut (*(cell as *const ClassPatriot_11_SyncCell<BulletTypeClass> as *mut ClassPatriot_11_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassDragon_12_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassDragon_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassDragon_12_SyncCell<T> {}
unsafe impl<T> Send for ClassDragon_12_SyncCell<T> {}

unsafe fn __static_init_ClassDragon_12() -> ClassDragon_12_SyncCell<BulletTypeClass> {
    ClassDragon_12_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassDragon_12: std::sync::OnceLock<ClassDragon_12_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassDragon_12_get() -> &'static BulletTypeClass {
    &ClassDragon_12.get_or_init(|| unsafe { __static_init_ClassDragon_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassDragon_12_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassDragon_12.get_or_init(|| unsafe { __static_init_ClassDragon_12() });
    &mut (*(cell as *const ClassDragon_12_SyncCell<BulletTypeClass> as *mut ClassDragon_12_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassFlame_13_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassFlame_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassFlame_13_SyncCell<T> {}
unsafe impl<T> Send for ClassFlame_13_SyncCell<T> {}

unsafe fn __static_init_ClassFlame_13() -> ClassFlame_13_SyncCell<BulletTypeClass> {
    ClassFlame_13_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassFlame_13: std::sync::OnceLock<ClassFlame_13_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassFlame_13_get() -> &'static BulletTypeClass {
    &ClassFlame_13.get_or_init(|| unsafe { __static_init_ClassFlame_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassFlame_13_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassFlame_13.get_or_init(|| unsafe { __static_init_ClassFlame_13() });
    &mut (*(cell as *const ClassFlame_13_SyncCell<BulletTypeClass> as *mut ClassFlame_13_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassChem_14_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassChem_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassChem_14_SyncCell<T> {}
unsafe impl<T> Send for ClassChem_14_SyncCell<T> {}

unsafe fn __static_init_ClassChem_14() -> ClassChem_14_SyncCell<BulletTypeClass> {
    ClassChem_14_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassChem_14: std::sync::OnceLock<ClassChem_14_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassChem_14_get() -> &'static BulletTypeClass {
    &ClassChem_14.get_or_init(|| unsafe { __static_init_ClassChem_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassChem_14_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassChem_14.get_or_init(|| unsafe { __static_init_ClassChem_14() });
    &mut (*(cell as *const ClassChem_14_SyncCell<BulletTypeClass> as *mut ClassChem_14_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassNapalm_15_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassNapalm_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassNapalm_15_SyncCell<T> {}
unsafe impl<T> Send for ClassNapalm_15_SyncCell<T> {}

unsafe fn __static_init_ClassNapalm_15() -> ClassNapalm_15_SyncCell<BulletTypeClass> {
    ClassNapalm_15_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassNapalm_15: std::sync::OnceLock<ClassNapalm_15_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassNapalm_15_get() -> &'static BulletTypeClass {
    &ClassNapalm_15.get_or_init(|| unsafe { __static_init_ClassNapalm_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassNapalm_15_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassNapalm_15.get_or_init(|| unsafe { __static_init_ClassNapalm_15() });
    &mut (*(cell as *const ClassNapalm_15_SyncCell<BulletTypeClass> as *mut ClassNapalm_15_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassGrenade_16_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassGrenade_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassGrenade_16_SyncCell<T> {}
unsafe impl<T> Send for ClassGrenade_16_SyncCell<T> {}

unsafe fn __static_init_ClassGrenade_16() -> ClassGrenade_16_SyncCell<BulletTypeClass> {
    ClassGrenade_16_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassGrenade_16: std::sync::OnceLock<ClassGrenade_16_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassGrenade_16_get() -> &'static BulletTypeClass {
    &ClassGrenade_16.get_or_init(|| unsafe { __static_init_ClassGrenade_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassGrenade_16_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassGrenade_16.get_or_init(|| unsafe { __static_init_ClassGrenade_16() });
    &mut (*(cell as *const ClassGrenade_16_SyncCell<BulletTypeClass> as *mut ClassGrenade_16_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassLaser_17_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassLaser_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassLaser_17_SyncCell<T> {}
unsafe impl<T> Send for ClassLaser_17_SyncCell<T> {}

unsafe fn __static_init_ClassLaser_17() -> ClassLaser_17_SyncCell<BulletTypeClass> {
    ClassLaser_17_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassLaser_17: std::sync::OnceLock<ClassLaser_17_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassLaser_17_get() -> &'static BulletTypeClass {
    &ClassLaser_17.get_or_init(|| unsafe { __static_init_ClassLaser_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassLaser_17_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassLaser_17.get_or_init(|| unsafe { __static_init_ClassLaser_17() });
    &mut (*(cell as *const ClassLaser_17_SyncCell<BulletTypeClass> as *mut ClassLaser_17_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassNukeUp_18_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassNukeUp_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassNukeUp_18_SyncCell<T> {}
unsafe impl<T> Send for ClassNukeUp_18_SyncCell<T> {}

unsafe fn __static_init_ClassNukeUp_18() -> ClassNukeUp_18_SyncCell<BulletTypeClass> {
    ClassNukeUp_18_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassNukeUp_18: std::sync::OnceLock<ClassNukeUp_18_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassNukeUp_18_get() -> &'static BulletTypeClass {
    &ClassNukeUp_18.get_or_init(|| unsafe { __static_init_ClassNukeUp_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassNukeUp_18_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassNukeUp_18.get_or_init(|| unsafe { __static_init_ClassNukeUp_18() });
    &mut (*(cell as *const ClassNukeUp_18_SyncCell<BulletTypeClass> as *mut ClassNukeUp_18_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassNukeDown_19_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassNukeDown_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassNukeDown_19_SyncCell<T> {}
unsafe impl<T> Send for ClassNukeDown_19_SyncCell<T> {}

unsafe fn __static_init_ClassNukeDown_19() -> ClassNukeDown_19_SyncCell<BulletTypeClass> {
    ClassNukeDown_19_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassNukeDown_19: std::sync::OnceLock<ClassNukeDown_19_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassNukeDown_19_get() -> &'static BulletTypeClass {
    &ClassNukeDown_19.get_or_init(|| unsafe { __static_init_ClassNukeDown_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassNukeDown_19_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassNukeDown_19.get_or_init(|| unsafe { __static_init_ClassNukeDown_19() });
    &mut (*(cell as *const ClassNukeDown_19_SyncCell<BulletTypeClass> as *mut ClassNukeDown_19_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHonestJohn_20_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHonestJohn_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHonestJohn_20_SyncCell<T> {}
unsafe impl<T> Send for ClassHonestJohn_20_SyncCell<T> {}

unsafe fn __static_init_ClassHonestJohn_20() -> ClassHonestJohn_20_SyncCell<BulletTypeClass> {
    ClassHonestJohn_20_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassHonestJohn_20: std::sync::OnceLock<ClassHonestJohn_20_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHonestJohn_20_get() -> &'static BulletTypeClass {
    &ClassHonestJohn_20.get_or_init(|| unsafe { __static_init_ClassHonestJohn_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHonestJohn_20_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassHonestJohn_20.get_or_init(|| unsafe { __static_init_ClassHonestJohn_20() });
    &mut (*(cell as *const ClassHonestJohn_20_SyncCell<BulletTypeClass> as *mut ClassHonestJohn_20_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassHeadButt_21_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassHeadButt_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassHeadButt_21_SyncCell<T> {}
unsafe impl<T> Send for ClassHeadButt_21_SyncCell<T> {}

unsafe fn __static_init_ClassHeadButt_21() -> ClassHeadButt_21_SyncCell<BulletTypeClass> {
    ClassHeadButt_21_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassHeadButt_21: std::sync::OnceLock<ClassHeadButt_21_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassHeadButt_21_get() -> &'static BulletTypeClass {
    &ClassHeadButt_21.get_or_init(|| unsafe { __static_init_ClassHeadButt_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassHeadButt_21_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassHeadButt_21.get_or_init(|| unsafe { __static_init_ClassHeadButt_21() });
    &mut (*(cell as *const ClassHeadButt_21_SyncCell<BulletTypeClass> as *mut ClassHeadButt_21_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTRexBite_22_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTRexBite_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTRexBite_22_SyncCell<T> {}
unsafe impl<T> Send for ClassTRexBite_22_SyncCell<T> {}

unsafe fn __static_init_ClassTRexBite_22() -> ClassTRexBite_22_SyncCell<BulletTypeClass> {
    ClassTRexBite_22_SyncCell(unsafe { 
        {
            let mut __v: BulletTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ClassTRexBite_22: std::sync::OnceLock<ClassTRexBite_22_SyncCell<BulletTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTRexBite_22_get() -> &'static BulletTypeClass {
    &ClassTRexBite_22.get_or_init(|| unsafe { __static_init_ClassTRexBite_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTRexBite_22_get_mut() -> &'static mut BulletTypeClass {
    let cell = ClassTRexBite_22.get_or_init(|| unsafe { __static_init_ClassTRexBite_22() });
    &mut (*(cell as *const ClassTRexBite_22_SyncCell<BulletTypeClass> as *mut ClassTRexBite_22_SyncCell<BulletTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_3_SyncCell<T> {}
unsafe impl<T> Send for Pointers_3_SyncCell<T> {}

unsafe fn __static_init_Pointers_3() -> Pointers_3_SyncCell<[*const BulletTypeClass; 19]> {
    Pointers_3_SyncCell(unsafe { 
        [
            (&raw const (*ClassSniper_4_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassBullet_5_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassAPDS_7_get_mut())
                as *const BulletTypeClass),
            (&raw const (*Class120mm_8_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassMissile_9_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassMissile2_10_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassPatriot_11_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassDragon_12_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassFlame_13_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassChem_14_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassNapalm_15_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassGrenade_16_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassLaser_17_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassNukeUp_18_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassNukeDown_19_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassHonestJohn_20_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassSpreadfire_6_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassHeadButt_21_get_mut())
                as *const BulletTypeClass),
            (&raw const (*ClassTRexBite_22_get_mut())
                as *const BulletTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_3: std::sync::OnceLock<Pointers_3_SyncCell<[*const BulletTypeClass; 19]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_3_get() -> &'static [*const BulletTypeClass; 19] {
    &Pointers_3.get_or_init(|| unsafe { __static_init_Pointers_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_3_get_mut() -> &'static mut [*const BulletTypeClass; 19] {
    let cell = Pointers_3.get_or_init(|| unsafe { __static_init_Pointers_3() });
    &mut (*(cell as *const Pointers_3_SyncCell<[*const BulletTypeClass; 19]> as *mut Pointers_3_SyncCell<[*const BulletTypeClass; 19]>)).0
}

pub unsafe fn Load_Alloc_Data_23(file: *mut FileClass) -> *mut c_void {
    let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });
    let mut ptr: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if !(ptr).is_null() {
        (unsafe { FileClass::Read(&raw mut (*file), (ptr as *mut c_void), size) });
    }
    return (ptr as *mut c_void);
}
pub unsafe fn __cpp2rust_init_globals() {
    let _ = ClassSniper_4_get();
    let _ = ClassBullet_5_get();
    let _ = ClassSpreadfire_6_get();
    let _ = ClassAPDS_7_get();
    let _ = Class120mm_8_get();
    let _ = ClassMissile_9_get();
    let _ = ClassMissile2_10_get();
    let _ = ClassPatriot_11_get();
    let _ = ClassDragon_12_get();
    let _ = ClassFlame_13_get();
    let _ = ClassChem_14_get();
    let _ = ClassNapalm_15_get();
    let _ = ClassGrenade_16_get();
    let _ = ClassLaser_17_get();
    let _ = ClassNukeUp_18_get();
    let _ = ClassNukeDown_19_get();
    let _ = ClassHonestJohn_20_get();
    let _ = ClassHeadButt_21_get();
    let _ = ClassTRexBite_22_get();
    let _ = Pointers_3_get();
}
