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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type AnimType = c_char;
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
pub type VocType = c_char;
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
    // `TYPE.H:232-264`, the flattened `AbstractTypeClass` prefix.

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
pub struct AnimTypeClass {
    // `TYPE.H:232-387`, the flattened base prefix.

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
    pub Loops: c_char,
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
        mut name: *const c_char,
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
            name,
            ArmorType_ARMOR_NONE,
            0,
        );

        (&raw mut (*this).IsNormalized).write(0_u32);
        (&raw mut (*this).IsGroundLayer).write(0_u32);
        (&raw mut (*this).IsTranslucent).write(0_u32);
        (&raw mut (*this).IsWhiteTrans).write(0_u32);
        (&raw mut (*this).IsFlameThrower).write(0_u32);
        (&raw mut (*this).IsScorcher).write(0_u32);
        (&raw mut (*this).IsCraterForming).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Biggest).write(0_i32);
        (&raw mut (*this).Damage).write(0_u32);
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Start).write(0_i32);
        (&raw mut (*this).LoopStart).write(0_i32);
        (&raw mut (*this).LoopEnd).write(0_i32);
        (&raw mut (*this).Stages).write(0_i32);
        (&raw mut (*this).Loops).write((0 as c_char));
        (&raw mut (*this).Sound).write((0 as c_char));
        (&raw mut (*this).ChainTo).write((0 as c_char));
        (&raw mut (*this).VirtualStages).write(0_i32);
        (&raw mut (*this).VirtualScale).write(0_i32);
        (&raw mut (*this).VirtualAnim).write((0 as c_char));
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
        (*this).Loops = (loops as c_char);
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
        return &(*(*Pointers_3_get_mut())[(type_) as usize]);
    }
pub unsafe fn Init(mut _a0: TheaterType) {}
pub unsafe fn One_Time() {
        let mut index: AnimType = (0 as c_char);
        index = AnimType_ANIM_FIRST;
        'loop_: while ((index as i32) < (AnimType_ANIM_COUNT as i32)) {
            'for_body: {
                let mut fullname: [c_char; 512] = [(0 as c_char); 512];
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
                let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct_1(&raw mut file, (fullname.as_mut_ptr()).cast_const());
                if ((unsafe { RawFileClass::Is_Available(&raw mut file, 0) }) != 0) {
                    (*(&raw const (*(unsafe { AnimTypeClass::As_Reference(index) })).ImageData)
                        .cast_mut()) = (unsafe { Load_Alloc_Data_89((&raw mut file).cast()) }).cast_const();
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TricDie_4_SyncCell<T>(T);
impl<T> std::ops::Deref for TricDie_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TricDie_4_SyncCell<T> {}
unsafe impl<T> Send for TricDie_4_SyncCell<T> {}

unsafe fn __static_init_TricDie_4() -> TricDie_4_SyncCell<AnimTypeClass> {
    TricDie_4_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static TricDie_4: std::sync::OnceLock<TricDie_4_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TricDie_4_get() -> &'static AnimTypeClass {
    &TricDie_4.get_or_init(|| unsafe { __static_init_TricDie_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TricDie_4_get_mut() -> &'static mut AnimTypeClass {
    let cell = TricDie_4.get_or_init(|| unsafe { __static_init_TricDie_4() });
    &mut (*(cell as *const TricDie_4_SyncCell<AnimTypeClass> as *mut TricDie_4_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TRexDie_5_SyncCell<T>(T);
impl<T> std::ops::Deref for TRexDie_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TRexDie_5_SyncCell<T> {}
unsafe impl<T> Send for TRexDie_5_SyncCell<T> {}

unsafe fn __static_init_TRexDie_5() -> TRexDie_5_SyncCell<AnimTypeClass> {
    TRexDie_5_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static TRexDie_5: std::sync::OnceLock<TRexDie_5_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TRexDie_5_get() -> &'static AnimTypeClass {
    &TRexDie_5.get_or_init(|| unsafe { __static_init_TRexDie_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TRexDie_5_get_mut() -> &'static mut AnimTypeClass {
    let cell = TRexDie_5.get_or_init(|| unsafe { __static_init_TRexDie_5() });
    &mut (*(cell as *const TRexDie_5_SyncCell<AnimTypeClass> as *mut TRexDie_5_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StegDie_6_SyncCell<T>(T);
impl<T> std::ops::Deref for StegDie_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StegDie_6_SyncCell<T> {}
unsafe impl<T> Send for StegDie_6_SyncCell<T> {}

unsafe fn __static_init_StegDie_6() -> StegDie_6_SyncCell<AnimTypeClass> {
    StegDie_6_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static StegDie_6: std::sync::OnceLock<StegDie_6_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StegDie_6_get() -> &'static AnimTypeClass {
    &StegDie_6.get_or_init(|| unsafe { __static_init_StegDie_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StegDie_6_get_mut() -> &'static mut AnimTypeClass {
    let cell = StegDie_6.get_or_init(|| unsafe { __static_init_StegDie_6() });
    &mut (*(cell as *const StegDie_6_SyncCell<AnimTypeClass> as *mut StegDie_6_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RaptDie_7_SyncCell<T>(T);
impl<T> std::ops::Deref for RaptDie_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RaptDie_7_SyncCell<T> {}
unsafe impl<T> Send for RaptDie_7_SyncCell<T> {}

unsafe fn __static_init_RaptDie_7() -> RaptDie_7_SyncCell<AnimTypeClass> {
    RaptDie_7_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static RaptDie_7: std::sync::OnceLock<RaptDie_7_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RaptDie_7_get() -> &'static AnimTypeClass {
    &RaptDie_7.get_or_init(|| unsafe { __static_init_RaptDie_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RaptDie_7_get_mut() -> &'static mut AnimTypeClass {
    let cell = RaptDie_7.get_or_init(|| unsafe { __static_init_RaptDie_7() });
    &mut (*(cell as *const RaptDie_7_SyncCell<AnimTypeClass> as *mut RaptDie_7_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMN_8_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMN_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMN_8_SyncCell<T> {}
unsafe impl<T> Send for SAMN_8_SyncCell<T> {}

unsafe fn __static_init_SAMN_8() -> SAMN_8_SyncCell<AnimTypeClass> {
    SAMN_8_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMN_8: std::sync::OnceLock<SAMN_8_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMN_8_get() -> &'static AnimTypeClass {
    &SAMN_8.get_or_init(|| unsafe { __static_init_SAMN_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMN_8_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMN_8.get_or_init(|| unsafe { __static_init_SAMN_8() });
    &mut (*(cell as *const SAMN_8_SyncCell<AnimTypeClass> as *mut SAMN_8_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMNW_9_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMNW_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMNW_9_SyncCell<T> {}
unsafe impl<T> Send for SAMNW_9_SyncCell<T> {}

unsafe fn __static_init_SAMNW_9() -> SAMNW_9_SyncCell<AnimTypeClass> {
    SAMNW_9_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMNW_9: std::sync::OnceLock<SAMNW_9_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMNW_9_get() -> &'static AnimTypeClass {
    &SAMNW_9.get_or_init(|| unsafe { __static_init_SAMNW_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMNW_9_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMNW_9.get_or_init(|| unsafe { __static_init_SAMNW_9() });
    &mut (*(cell as *const SAMNW_9_SyncCell<AnimTypeClass> as *mut SAMNW_9_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMW_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMW_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMW_10_SyncCell<T> {}
unsafe impl<T> Send for SAMW_10_SyncCell<T> {}

unsafe fn __static_init_SAMW_10() -> SAMW_10_SyncCell<AnimTypeClass> {
    SAMW_10_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMW_10: std::sync::OnceLock<SAMW_10_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMW_10_get() -> &'static AnimTypeClass {
    &SAMW_10.get_or_init(|| unsafe { __static_init_SAMW_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMW_10_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMW_10.get_or_init(|| unsafe { __static_init_SAMW_10() });
    &mut (*(cell as *const SAMW_10_SyncCell<AnimTypeClass> as *mut SAMW_10_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMSW_11_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMSW_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMSW_11_SyncCell<T> {}
unsafe impl<T> Send for SAMSW_11_SyncCell<T> {}

unsafe fn __static_init_SAMSW_11() -> SAMSW_11_SyncCell<AnimTypeClass> {
    SAMSW_11_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMSW_11: std::sync::OnceLock<SAMSW_11_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMSW_11_get() -> &'static AnimTypeClass {
    &SAMSW_11.get_or_init(|| unsafe { __static_init_SAMSW_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMSW_11_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMSW_11.get_or_init(|| unsafe { __static_init_SAMSW_11() });
    &mut (*(cell as *const SAMSW_11_SyncCell<AnimTypeClass> as *mut SAMSW_11_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMS_12_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMS_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMS_12_SyncCell<T> {}
unsafe impl<T> Send for SAMS_12_SyncCell<T> {}

unsafe fn __static_init_SAMS_12() -> SAMS_12_SyncCell<AnimTypeClass> {
    SAMS_12_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMS_12: std::sync::OnceLock<SAMS_12_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMS_12_get() -> &'static AnimTypeClass {
    &SAMS_12.get_or_init(|| unsafe { __static_init_SAMS_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMS_12_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMS_12.get_or_init(|| unsafe { __static_init_SAMS_12() });
    &mut (*(cell as *const SAMS_12_SyncCell<AnimTypeClass> as *mut SAMS_12_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMSE_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMSE_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMSE_13_SyncCell<T> {}
unsafe impl<T> Send for SAMSE_13_SyncCell<T> {}

unsafe fn __static_init_SAMSE_13() -> SAMSE_13_SyncCell<AnimTypeClass> {
    SAMSE_13_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMSE_13: std::sync::OnceLock<SAMSE_13_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMSE_13_get() -> &'static AnimTypeClass {
    &SAMSE_13.get_or_init(|| unsafe { __static_init_SAMSE_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMSE_13_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMSE_13.get_or_init(|| unsafe { __static_init_SAMSE_13() });
    &mut (*(cell as *const SAMSE_13_SyncCell<AnimTypeClass> as *mut SAMSE_13_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAME_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SAME_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAME_14_SyncCell<T> {}
unsafe impl<T> Send for SAME_14_SyncCell<T> {}

unsafe fn __static_init_SAME_14() -> SAME_14_SyncCell<AnimTypeClass> {
    SAME_14_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAME_14: std::sync::OnceLock<SAME_14_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAME_14_get() -> &'static AnimTypeClass {
    &SAME_14.get_or_init(|| unsafe { __static_init_SAME_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAME_14_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAME_14.get_or_init(|| unsafe { __static_init_SAME_14() });
    &mut (*(cell as *const SAME_14_SyncCell<AnimTypeClass> as *mut SAME_14_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SAMNE_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SAMNE_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SAMNE_15_SyncCell<T> {}
unsafe impl<T> Send for SAMNE_15_SyncCell<T> {}

unsafe fn __static_init_SAMNE_15() -> SAMNE_15_SyncCell<AnimTypeClass> {
    SAMNE_15_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static SAMNE_15: std::sync::OnceLock<SAMNE_15_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SAMNE_15_get() -> &'static AnimTypeClass {
    &SAMNE_15.get_or_init(|| unsafe { __static_init_SAMNE_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SAMNE_15_get_mut() -> &'static mut AnimTypeClass {
    let cell = SAMNE_15.get_or_init(|| unsafe { __static_init_SAMNE_15() });
    &mut (*(cell as *const SAMNE_15_SyncCell<AnimTypeClass> as *mut SAMNE_15_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LZSmoke_16_SyncCell<T>(T);
impl<T> std::ops::Deref for LZSmoke_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LZSmoke_16_SyncCell<T> {}
unsafe impl<T> Send for LZSmoke_16_SyncCell<T> {}

unsafe fn __static_init_LZSmoke_16() -> LZSmoke_16_SyncCell<AnimTypeClass> {
    LZSmoke_16_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static LZSmoke_16: std::sync::OnceLock<LZSmoke_16_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LZSmoke_16_get() -> &'static AnimTypeClass {
    &LZSmoke_16.get_or_init(|| unsafe { __static_init_LZSmoke_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LZSmoke_16_get_mut() -> &'static mut AnimTypeClass {
    let cell = LZSmoke_16.get_or_init(|| unsafe { __static_init_LZSmoke_16() });
    &mut (*(cell as *const LZSmoke_16_SyncCell<AnimTypeClass> as *mut LZSmoke_16_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BurnSmall_17_SyncCell<T>(T);
impl<T> std::ops::Deref for BurnSmall_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BurnSmall_17_SyncCell<T> {}
unsafe impl<T> Send for BurnSmall_17_SyncCell<T> {}

unsafe fn __static_init_BurnSmall_17() -> BurnSmall_17_SyncCell<AnimTypeClass> {
    BurnSmall_17_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BurnSmall_17: std::sync::OnceLock<BurnSmall_17_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BurnSmall_17_get() -> &'static AnimTypeClass {
    &BurnSmall_17.get_or_init(|| unsafe { __static_init_BurnSmall_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BurnSmall_17_get_mut() -> &'static mut AnimTypeClass {
    let cell = BurnSmall_17.get_or_init(|| unsafe { __static_init_BurnSmall_17() });
    &mut (*(cell as *const BurnSmall_17_SyncCell<AnimTypeClass> as *mut BurnSmall_17_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BurnMed_18_SyncCell<T>(T);
impl<T> std::ops::Deref for BurnMed_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BurnMed_18_SyncCell<T> {}
unsafe impl<T> Send for BurnMed_18_SyncCell<T> {}

unsafe fn __static_init_BurnMed_18() -> BurnMed_18_SyncCell<AnimTypeClass> {
    BurnMed_18_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BurnMed_18: std::sync::OnceLock<BurnMed_18_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BurnMed_18_get() -> &'static AnimTypeClass {
    &BurnMed_18.get_or_init(|| unsafe { __static_init_BurnMed_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BurnMed_18_get_mut() -> &'static mut AnimTypeClass {
    let cell = BurnMed_18.get_or_init(|| unsafe { __static_init_BurnMed_18() });
    &mut (*(cell as *const BurnMed_18_SyncCell<AnimTypeClass> as *mut BurnMed_18_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BurnBig_19_SyncCell<T>(T);
impl<T> std::ops::Deref for BurnBig_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BurnBig_19_SyncCell<T> {}
unsafe impl<T> Send for BurnBig_19_SyncCell<T> {}

unsafe fn __static_init_BurnBig_19() -> BurnBig_19_SyncCell<AnimTypeClass> {
    BurnBig_19_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BurnBig_19: std::sync::OnceLock<BurnBig_19_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BurnBig_19_get() -> &'static AnimTypeClass {
    &BurnBig_19.get_or_init(|| unsafe { __static_init_BurnBig_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BurnBig_19_get_mut() -> &'static mut AnimTypeClass {
    let cell = BurnBig_19.get_or_init(|| unsafe { __static_init_BurnBig_19() });
    &mut (*(cell as *const BurnBig_19_SyncCell<AnimTypeClass> as *mut BurnBig_19_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OnFireSmall_20_SyncCell<T>(T);
impl<T> std::ops::Deref for OnFireSmall_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OnFireSmall_20_SyncCell<T> {}
unsafe impl<T> Send for OnFireSmall_20_SyncCell<T> {}

unsafe fn __static_init_OnFireSmall_20() -> OnFireSmall_20_SyncCell<AnimTypeClass> {
    OnFireSmall_20_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OnFireSmall_20: std::sync::OnceLock<OnFireSmall_20_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OnFireSmall_20_get() -> &'static AnimTypeClass {
    &OnFireSmall_20.get_or_init(|| unsafe { __static_init_OnFireSmall_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OnFireSmall_20_get_mut() -> &'static mut AnimTypeClass {
    let cell = OnFireSmall_20.get_or_init(|| unsafe { __static_init_OnFireSmall_20() });
    &mut (*(cell as *const OnFireSmall_20_SyncCell<AnimTypeClass> as *mut OnFireSmall_20_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OnFireMed_21_SyncCell<T>(T);
impl<T> std::ops::Deref for OnFireMed_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OnFireMed_21_SyncCell<T> {}
unsafe impl<T> Send for OnFireMed_21_SyncCell<T> {}

unsafe fn __static_init_OnFireMed_21() -> OnFireMed_21_SyncCell<AnimTypeClass> {
    OnFireMed_21_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OnFireMed_21: std::sync::OnceLock<OnFireMed_21_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OnFireMed_21_get() -> &'static AnimTypeClass {
    &OnFireMed_21.get_or_init(|| unsafe { __static_init_OnFireMed_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OnFireMed_21_get_mut() -> &'static mut AnimTypeClass {
    let cell = OnFireMed_21.get_or_init(|| unsafe { __static_init_OnFireMed_21() });
    &mut (*(cell as *const OnFireMed_21_SyncCell<AnimTypeClass> as *mut OnFireMed_21_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OnFireBig_22_SyncCell<T>(T);
impl<T> std::ops::Deref for OnFireBig_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OnFireBig_22_SyncCell<T> {}
unsafe impl<T> Send for OnFireBig_22_SyncCell<T> {}

unsafe fn __static_init_OnFireBig_22() -> OnFireBig_22_SyncCell<AnimTypeClass> {
    OnFireBig_22_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OnFireBig_22: std::sync::OnceLock<OnFireBig_22_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OnFireBig_22_get() -> &'static AnimTypeClass {
    &OnFireBig_22.get_or_init(|| unsafe { __static_init_OnFireBig_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OnFireBig_22_get_mut() -> &'static mut AnimTypeClass {
    let cell = OnFireBig_22.get_or_init(|| unsafe { __static_init_OnFireBig_22() });
    &mut (*(cell as *const OnFireBig_22_SyncCell<AnimTypeClass> as *mut OnFireBig_22_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameN_23_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameN_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameN_23_SyncCell<T> {}
unsafe impl<T> Send for FlameN_23_SyncCell<T> {}

unsafe fn __static_init_FlameN_23() -> FlameN_23_SyncCell<AnimTypeClass> {
    FlameN_23_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameN_23: std::sync::OnceLock<FlameN_23_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameN_23_get() -> &'static AnimTypeClass {
    &FlameN_23.get_or_init(|| unsafe { __static_init_FlameN_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameN_23_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameN_23.get_or_init(|| unsafe { __static_init_FlameN_23() });
    &mut (*(cell as *const FlameN_23_SyncCell<AnimTypeClass> as *mut FlameN_23_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameNW_24_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameNW_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameNW_24_SyncCell<T> {}
unsafe impl<T> Send for FlameNW_24_SyncCell<T> {}

unsafe fn __static_init_FlameNW_24() -> FlameNW_24_SyncCell<AnimTypeClass> {
    FlameNW_24_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameNW_24: std::sync::OnceLock<FlameNW_24_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameNW_24_get() -> &'static AnimTypeClass {
    &FlameNW_24.get_or_init(|| unsafe { __static_init_FlameNW_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameNW_24_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameNW_24.get_or_init(|| unsafe { __static_init_FlameNW_24() });
    &mut (*(cell as *const FlameNW_24_SyncCell<AnimTypeClass> as *mut FlameNW_24_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameW_25_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameW_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameW_25_SyncCell<T> {}
unsafe impl<T> Send for FlameW_25_SyncCell<T> {}

unsafe fn __static_init_FlameW_25() -> FlameW_25_SyncCell<AnimTypeClass> {
    FlameW_25_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameW_25: std::sync::OnceLock<FlameW_25_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameW_25_get() -> &'static AnimTypeClass {
    &FlameW_25.get_or_init(|| unsafe { __static_init_FlameW_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameW_25_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameW_25.get_or_init(|| unsafe { __static_init_FlameW_25() });
    &mut (*(cell as *const FlameW_25_SyncCell<AnimTypeClass> as *mut FlameW_25_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameSW_26_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameSW_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameSW_26_SyncCell<T> {}
unsafe impl<T> Send for FlameSW_26_SyncCell<T> {}

unsafe fn __static_init_FlameSW_26() -> FlameSW_26_SyncCell<AnimTypeClass> {
    FlameSW_26_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameSW_26: std::sync::OnceLock<FlameSW_26_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameSW_26_get() -> &'static AnimTypeClass {
    &FlameSW_26.get_or_init(|| unsafe { __static_init_FlameSW_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameSW_26_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameSW_26.get_or_init(|| unsafe { __static_init_FlameSW_26() });
    &mut (*(cell as *const FlameSW_26_SyncCell<AnimTypeClass> as *mut FlameSW_26_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameS_27_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameS_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameS_27_SyncCell<T> {}
unsafe impl<T> Send for FlameS_27_SyncCell<T> {}

unsafe fn __static_init_FlameS_27() -> FlameS_27_SyncCell<AnimTypeClass> {
    FlameS_27_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameS_27: std::sync::OnceLock<FlameS_27_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameS_27_get() -> &'static AnimTypeClass {
    &FlameS_27.get_or_init(|| unsafe { __static_init_FlameS_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameS_27_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameS_27.get_or_init(|| unsafe { __static_init_FlameS_27() });
    &mut (*(cell as *const FlameS_27_SyncCell<AnimTypeClass> as *mut FlameS_27_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameSE_28_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameSE_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameSE_28_SyncCell<T> {}
unsafe impl<T> Send for FlameSE_28_SyncCell<T> {}

unsafe fn __static_init_FlameSE_28() -> FlameSE_28_SyncCell<AnimTypeClass> {
    FlameSE_28_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameSE_28: std::sync::OnceLock<FlameSE_28_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameSE_28_get() -> &'static AnimTypeClass {
    &FlameSE_28.get_or_init(|| unsafe { __static_init_FlameSE_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameSE_28_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameSE_28.get_or_init(|| unsafe { __static_init_FlameSE_28() });
    &mut (*(cell as *const FlameSE_28_SyncCell<AnimTypeClass> as *mut FlameSE_28_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameE_29_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameE_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameE_29_SyncCell<T> {}
unsafe impl<T> Send for FlameE_29_SyncCell<T> {}

unsafe fn __static_init_FlameE_29() -> FlameE_29_SyncCell<AnimTypeClass> {
    FlameE_29_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameE_29: std::sync::OnceLock<FlameE_29_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameE_29_get() -> &'static AnimTypeClass {
    &FlameE_29.get_or_init(|| unsafe { __static_init_FlameE_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameE_29_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameE_29.get_or_init(|| unsafe { __static_init_FlameE_29() });
    &mut (*(cell as *const FlameE_29_SyncCell<AnimTypeClass> as *mut FlameE_29_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlameNE_30_SyncCell<T>(T);
impl<T> std::ops::Deref for FlameNE_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlameNE_30_SyncCell<T> {}
unsafe impl<T> Send for FlameNE_30_SyncCell<T> {}

unsafe fn __static_init_FlameNE_30() -> FlameNE_30_SyncCell<AnimTypeClass> {
    FlameNE_30_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FlameNE_30: std::sync::OnceLock<FlameNE_30_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlameNE_30_get() -> &'static AnimTypeClass {
    &FlameNE_30.get_or_init(|| unsafe { __static_init_FlameNE_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlameNE_30_get_mut() -> &'static mut AnimTypeClass {
    let cell = FlameNE_30.get_or_init(|| unsafe { __static_init_FlameNE_30() });
    &mut (*(cell as *const FlameNE_30_SyncCell<AnimTypeClass> as *mut FlameNE_30_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemN_31_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemN_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemN_31_SyncCell<T> {}
unsafe impl<T> Send for ChemN_31_SyncCell<T> {}

unsafe fn __static_init_ChemN_31() -> ChemN_31_SyncCell<AnimTypeClass> {
    ChemN_31_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static ChemN_31: std::sync::OnceLock<ChemN_31_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemN_31_get() -> &'static AnimTypeClass {
    &ChemN_31.get_or_init(|| unsafe { __static_init_ChemN_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemN_31_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemN_31.get_or_init(|| unsafe { __static_init_ChemN_31() });
    &mut (*(cell as *const ChemN_31_SyncCell<AnimTypeClass> as *mut ChemN_31_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemNW_32_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemNW_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemNW_32_SyncCell<T> {}
unsafe impl<T> Send for ChemNW_32_SyncCell<T> {}

unsafe fn __static_init_ChemNW_32() -> ChemNW_32_SyncCell<AnimTypeClass> {
    ChemNW_32_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ChemNW_32: std::sync::OnceLock<ChemNW_32_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemNW_32_get() -> &'static AnimTypeClass {
    &ChemNW_32.get_or_init(|| unsafe { __static_init_ChemNW_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemNW_32_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemNW_32.get_or_init(|| unsafe { __static_init_ChemNW_32() });
    &mut (*(cell as *const ChemNW_32_SyncCell<AnimTypeClass> as *mut ChemNW_32_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemW_33_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemW_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemW_33_SyncCell<T> {}
unsafe impl<T> Send for ChemW_33_SyncCell<T> {}

unsafe fn __static_init_ChemW_33() -> ChemW_33_SyncCell<AnimTypeClass> {
    ChemW_33_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static ChemW_33: std::sync::OnceLock<ChemW_33_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemW_33_get() -> &'static AnimTypeClass {
    &ChemW_33.get_or_init(|| unsafe { __static_init_ChemW_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemW_33_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemW_33.get_or_init(|| unsafe { __static_init_ChemW_33() });
    &mut (*(cell as *const ChemW_33_SyncCell<AnimTypeClass> as *mut ChemW_33_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemSW_34_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemSW_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemSW_34_SyncCell<T> {}
unsafe impl<T> Send for ChemSW_34_SyncCell<T> {}

unsafe fn __static_init_ChemSW_34() -> ChemSW_34_SyncCell<AnimTypeClass> {
    ChemSW_34_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ChemSW_34: std::sync::OnceLock<ChemSW_34_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemSW_34_get() -> &'static AnimTypeClass {
    &ChemSW_34.get_or_init(|| unsafe { __static_init_ChemSW_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemSW_34_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemSW_34.get_or_init(|| unsafe { __static_init_ChemSW_34() });
    &mut (*(cell as *const ChemSW_34_SyncCell<AnimTypeClass> as *mut ChemSW_34_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemS_35_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemS_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemS_35_SyncCell<T> {}
unsafe impl<T> Send for ChemS_35_SyncCell<T> {}

unsafe fn __static_init_ChemS_35() -> ChemS_35_SyncCell<AnimTypeClass> {
    ChemS_35_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static ChemS_35: std::sync::OnceLock<ChemS_35_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemS_35_get() -> &'static AnimTypeClass {
    &ChemS_35.get_or_init(|| unsafe { __static_init_ChemS_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemS_35_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemS_35.get_or_init(|| unsafe { __static_init_ChemS_35() });
    &mut (*(cell as *const ChemS_35_SyncCell<AnimTypeClass> as *mut ChemS_35_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemSE_36_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemSE_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemSE_36_SyncCell<T> {}
unsafe impl<T> Send for ChemSE_36_SyncCell<T> {}

unsafe fn __static_init_ChemSE_36() -> ChemSE_36_SyncCell<AnimTypeClass> {
    ChemSE_36_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ChemSE_36: std::sync::OnceLock<ChemSE_36_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemSE_36_get() -> &'static AnimTypeClass {
    &ChemSE_36.get_or_init(|| unsafe { __static_init_ChemSE_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemSE_36_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemSE_36.get_or_init(|| unsafe { __static_init_ChemSE_36() });
    &mut (*(cell as *const ChemSE_36_SyncCell<AnimTypeClass> as *mut ChemSE_36_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemE_37_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemE_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemE_37_SyncCell<T> {}
unsafe impl<T> Send for ChemE_37_SyncCell<T> {}

unsafe fn __static_init_ChemE_37() -> ChemE_37_SyncCell<AnimTypeClass> {
    ChemE_37_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static ChemE_37: std::sync::OnceLock<ChemE_37_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemE_37_get() -> &'static AnimTypeClass {
    &ChemE_37.get_or_init(|| unsafe { __static_init_ChemE_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemE_37_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemE_37.get_or_init(|| unsafe { __static_init_ChemE_37() });
    &mut (*(cell as *const ChemE_37_SyncCell<AnimTypeClass> as *mut ChemE_37_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemNE_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemNE_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemNE_38_SyncCell<T> {}
unsafe impl<T> Send for ChemNE_38_SyncCell<T> {}

unsafe fn __static_init_ChemNE_38() -> ChemNE_38_SyncCell<AnimTypeClass> {
    ChemNE_38_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ChemNE_38: std::sync::OnceLock<ChemNE_38_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemNE_38_get() -> &'static AnimTypeClass {
    &ChemNE_38.get_or_init(|| unsafe { __static_init_ChemNE_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemNE_38_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemNE_38.get_or_init(|| unsafe { __static_init_ChemNE_38() });
    &mut (*(cell as *const ChemNE_38_SyncCell<AnimTypeClass> as *mut ChemNE_38_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Grenade_39_SyncCell<T>(T);
impl<T> std::ops::Deref for Grenade_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Grenade_39_SyncCell<T> {}
unsafe impl<T> Send for Grenade_39_SyncCell<T> {}

unsafe fn __static_init_Grenade_39() -> Grenade_39_SyncCell<AnimTypeClass> {
    Grenade_39_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Grenade_39: std::sync::OnceLock<Grenade_39_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Grenade_39_get() -> &'static AnimTypeClass {
    &Grenade_39.get_or_init(|| unsafe { __static_init_Grenade_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Grenade_39_get_mut() -> &'static mut AnimTypeClass {
    let cell = Grenade_39.get_or_init(|| unsafe { __static_init_Grenade_39() });
    &mut (*(cell as *const Grenade_39_SyncCell<AnimTypeClass> as *mut Grenade_39_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FBall1_40_SyncCell<T>(T);
impl<T> std::ops::Deref for FBall1_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FBall1_40_SyncCell<T> {}
unsafe impl<T> Send for FBall1_40_SyncCell<T> {}

unsafe fn __static_init_FBall1_40() -> FBall1_40_SyncCell<AnimTypeClass> {
    FBall1_40_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static FBall1_40: std::sync::OnceLock<FBall1_40_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FBall1_40_get() -> &'static AnimTypeClass {
    &FBall1_40.get_or_init(|| unsafe { __static_init_FBall1_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FBall1_40_get_mut() -> &'static mut AnimTypeClass {
    let cell = FBall1_40.get_or_init(|| unsafe { __static_init_FBall1_40() });
    &mut (*(cell as *const FBall1_40_SyncCell<AnimTypeClass> as *mut FBall1_40_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frag1_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Frag1_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frag1_41_SyncCell<T> {}
unsafe impl<T> Send for Frag1_41_SyncCell<T> {}

unsafe fn __static_init_Frag1_41() -> Frag1_41_SyncCell<AnimTypeClass> {
    Frag1_41_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Frag1_41: std::sync::OnceLock<Frag1_41_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frag1_41_get() -> &'static AnimTypeClass {
    &Frag1_41.get_or_init(|| unsafe { __static_init_Frag1_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frag1_41_get_mut() -> &'static mut AnimTypeClass {
    let cell = Frag1_41.get_or_init(|| unsafe { __static_init_Frag1_41() });
    &mut (*(cell as *const Frag1_41_SyncCell<AnimTypeClass> as *mut Frag1_41_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frag3_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Frag3_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frag3_42_SyncCell<T> {}
unsafe impl<T> Send for Frag3_42_SyncCell<T> {}

unsafe fn __static_init_Frag3_42() -> Frag3_42_SyncCell<AnimTypeClass> {
    Frag3_42_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Frag3_42: std::sync::OnceLock<Frag3_42_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frag3_42_get() -> &'static AnimTypeClass {
    &Frag3_42.get_or_init(|| unsafe { __static_init_Frag3_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frag3_42_get_mut() -> &'static mut AnimTypeClass {
    let cell = Frag3_42.get_or_init(|| unsafe { __static_init_Frag3_42() });
    &mut (*(cell as *const Frag3_42_SyncCell<AnimTypeClass> as *mut Frag3_42_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VehHit1_43_SyncCell<T>(T);
impl<T> std::ops::Deref for VehHit1_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VehHit1_43_SyncCell<T> {}
unsafe impl<T> Send for VehHit1_43_SyncCell<T> {}

unsafe fn __static_init_VehHit1_43() -> VehHit1_43_SyncCell<AnimTypeClass> {
    VehHit1_43_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static VehHit1_43: std::sync::OnceLock<VehHit1_43_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VehHit1_43_get() -> &'static AnimTypeClass {
    &VehHit1_43.get_or_init(|| unsafe { __static_init_VehHit1_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VehHit1_43_get_mut() -> &'static mut AnimTypeClass {
    let cell = VehHit1_43.get_or_init(|| unsafe { __static_init_VehHit1_43() });
    &mut (*(cell as *const VehHit1_43_SyncCell<AnimTypeClass> as *mut VehHit1_43_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VehHit2_44_SyncCell<T>(T);
impl<T> std::ops::Deref for VehHit2_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VehHit2_44_SyncCell<T> {}
unsafe impl<T> Send for VehHit2_44_SyncCell<T> {}

unsafe fn __static_init_VehHit2_44() -> VehHit2_44_SyncCell<AnimTypeClass> {
    VehHit2_44_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static VehHit2_44: std::sync::OnceLock<VehHit2_44_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VehHit2_44_get() -> &'static AnimTypeClass {
    &VehHit2_44.get_or_init(|| unsafe { __static_init_VehHit2_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VehHit2_44_get_mut() -> &'static mut AnimTypeClass {
    let cell = VehHit2_44.get_or_init(|| unsafe { __static_init_VehHit2_44() });
    &mut (*(cell as *const VehHit2_44_SyncCell<AnimTypeClass> as *mut VehHit2_44_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VehHit3_45_SyncCell<T>(T);
impl<T> std::ops::Deref for VehHit3_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VehHit3_45_SyncCell<T> {}
unsafe impl<T> Send for VehHit3_45_SyncCell<T> {}

unsafe fn __static_init_VehHit3_45() -> VehHit3_45_SyncCell<AnimTypeClass> {
    VehHit3_45_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static VehHit3_45: std::sync::OnceLock<VehHit3_45_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VehHit3_45_get() -> &'static AnimTypeClass {
    &VehHit3_45.get_or_init(|| unsafe { __static_init_VehHit3_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VehHit3_45_get_mut() -> &'static mut AnimTypeClass {
    let cell = VehHit3_45.get_or_init(|| unsafe { __static_init_VehHit3_45() });
    &mut (*(cell as *const VehHit3_45_SyncCell<AnimTypeClass> as *mut VehHit3_45_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ArtExp1_46_SyncCell<T>(T);
impl<T> std::ops::Deref for ArtExp1_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ArtExp1_46_SyncCell<T> {}
unsafe impl<T> Send for ArtExp1_46_SyncCell<T> {}

unsafe fn __static_init_ArtExp1_46() -> ArtExp1_46_SyncCell<AnimTypeClass> {
    ArtExp1_46_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ArtExp1_46: std::sync::OnceLock<ArtExp1_46_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ArtExp1_46_get() -> &'static AnimTypeClass {
    &ArtExp1_46.get_or_init(|| unsafe { __static_init_ArtExp1_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ArtExp1_46_get_mut() -> &'static mut AnimTypeClass {
    let cell = ArtExp1_46.get_or_init(|| unsafe { __static_init_ArtExp1_46() });
    &mut (*(cell as *const ArtExp1_46_SyncCell<AnimTypeClass> as *mut ArtExp1_46_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Napalm1_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Napalm1_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Napalm1_47_SyncCell<T> {}
unsafe impl<T> Send for Napalm1_47_SyncCell<T> {}

unsafe fn __static_init_Napalm1_47() -> Napalm1_47_SyncCell<AnimTypeClass> {
    Napalm1_47_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Napalm1_47: std::sync::OnceLock<Napalm1_47_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Napalm1_47_get() -> &'static AnimTypeClass {
    &Napalm1_47.get_or_init(|| unsafe { __static_init_Napalm1_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Napalm1_47_get_mut() -> &'static mut AnimTypeClass {
    let cell = Napalm1_47.get_or_init(|| unsafe { __static_init_Napalm1_47() });
    &mut (*(cell as *const Napalm1_47_SyncCell<AnimTypeClass> as *mut Napalm1_47_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Napalm2_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Napalm2_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Napalm2_48_SyncCell<T> {}
unsafe impl<T> Send for Napalm2_48_SyncCell<T> {}

unsafe fn __static_init_Napalm2_48() -> Napalm2_48_SyncCell<AnimTypeClass> {
    Napalm2_48_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Napalm2_48: std::sync::OnceLock<Napalm2_48_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Napalm2_48_get() -> &'static AnimTypeClass {
    &Napalm2_48.get_or_init(|| unsafe { __static_init_Napalm2_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Napalm2_48_get_mut() -> &'static mut AnimTypeClass {
    let cell = Napalm2_48.get_or_init(|| unsafe { __static_init_Napalm2_48() });
    &mut (*(cell as *const Napalm2_48_SyncCell<AnimTypeClass> as *mut Napalm2_48_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Napalm3_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Napalm3_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Napalm3_49_SyncCell<T> {}
unsafe impl<T> Send for Napalm3_49_SyncCell<T> {}

unsafe fn __static_init_Napalm3_49() -> Napalm3_49_SyncCell<AnimTypeClass> {
    Napalm3_49_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Napalm3_49: std::sync::OnceLock<Napalm3_49_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Napalm3_49_get() -> &'static AnimTypeClass {
    &Napalm3_49.get_or_init(|| unsafe { __static_init_Napalm3_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Napalm3_49_get_mut() -> &'static mut AnimTypeClass {
    let cell = Napalm3_49.get_or_init(|| unsafe { __static_init_Napalm3_49() });
    &mut (*(cell as *const Napalm3_49_SyncCell<AnimTypeClass> as *mut Napalm3_49_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmokePuff_50_SyncCell<T>(T);
impl<T> std::ops::Deref for SmokePuff_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmokePuff_50_SyncCell<T> {}
unsafe impl<T> Send for SmokePuff_50_SyncCell<T> {}

unsafe fn __static_init_SmokePuff_50() -> SmokePuff_50_SyncCell<AnimTypeClass> {
    SmokePuff_50_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static SmokePuff_50: std::sync::OnceLock<SmokePuff_50_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmokePuff_50_get() -> &'static AnimTypeClass {
    &SmokePuff_50.get_or_init(|| unsafe { __static_init_SmokePuff_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmokePuff_50_get_mut() -> &'static mut AnimTypeClass {
    let cell = SmokePuff_50.get_or_init(|| unsafe { __static_init_SmokePuff_50() });
    &mut (*(cell as *const SmokePuff_50_SyncCell<AnimTypeClass> as *mut SmokePuff_50_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Piff_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Piff_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Piff_51_SyncCell<T> {}
unsafe impl<T> Send for Piff_51_SyncCell<T> {}

unsafe fn __static_init_Piff_51() -> Piff_51_SyncCell<AnimTypeClass> {
    Piff_51_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Piff_51: std::sync::OnceLock<Piff_51_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Piff_51_get() -> &'static AnimTypeClass {
    &Piff_51.get_or_init(|| unsafe { __static_init_Piff_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Piff_51_get_mut() -> &'static mut AnimTypeClass {
    let cell = Piff_51.get_or_init(|| unsafe { __static_init_Piff_51() });
    &mut (*(cell as *const Piff_51_SyncCell<AnimTypeClass> as *mut Piff_51_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PiffPiff_52_SyncCell<T>(T);
impl<T> std::ops::Deref for PiffPiff_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PiffPiff_52_SyncCell<T> {}
unsafe impl<T> Send for PiffPiff_52_SyncCell<T> {}

unsafe fn __static_init_PiffPiff_52() -> PiffPiff_52_SyncCell<AnimTypeClass> {
    PiffPiff_52_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static PiffPiff_52: std::sync::OnceLock<PiffPiff_52_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PiffPiff_52_get() -> &'static AnimTypeClass {
    &PiffPiff_52.get_or_init(|| unsafe { __static_init_PiffPiff_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PiffPiff_52_get_mut() -> &'static mut AnimTypeClass {
    let cell = PiffPiff_52.get_or_init(|| unsafe { __static_init_PiffPiff_52() });
    &mut (*(cell as *const PiffPiff_52_SyncCell<AnimTypeClass> as *mut PiffPiff_52_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire3_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire3_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire3_53_SyncCell<T> {}
unsafe impl<T> Send for Fire3_53_SyncCell<T> {}

unsafe fn __static_init_Fire3_53() -> Fire3_53_SyncCell<AnimTypeClass> {
    Fire3_53_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire3_53: std::sync::OnceLock<Fire3_53_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire3_53_get() -> &'static AnimTypeClass {
    &Fire3_53.get_or_init(|| unsafe { __static_init_Fire3_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire3_53_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire3_53.get_or_init(|| unsafe { __static_init_Fire3_53() });
    &mut (*(cell as *const Fire3_53_SyncCell<AnimTypeClass> as *mut Fire3_53_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire3Virtual_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire3Virtual_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire3Virtual_54_SyncCell<T> {}
unsafe impl<T> Send for Fire3Virtual_54_SyncCell<T> {}

unsafe fn __static_init_Fire3Virtual_54() -> Fire3Virtual_54_SyncCell<AnimTypeClass> {
    Fire3Virtual_54_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire3Virtual_54: std::sync::OnceLock<Fire3Virtual_54_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire3Virtual_54_get() -> &'static AnimTypeClass {
    &Fire3Virtual_54.get_or_init(|| unsafe { __static_init_Fire3Virtual_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire3Virtual_54_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire3Virtual_54.get_or_init(|| unsafe { __static_init_Fire3Virtual_54() });
    &mut (*(cell as *const Fire3Virtual_54_SyncCell<AnimTypeClass> as *mut Fire3Virtual_54_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire1_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire1_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire1_55_SyncCell<T> {}
unsafe impl<T> Send for Fire1_55_SyncCell<T> {}

unsafe fn __static_init_Fire1_55() -> Fire1_55_SyncCell<AnimTypeClass> {
    Fire1_55_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire1_55: std::sync::OnceLock<Fire1_55_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire1_55_get() -> &'static AnimTypeClass {
    &Fire1_55.get_or_init(|| unsafe { __static_init_Fire1_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire1_55_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire1_55.get_or_init(|| unsafe { __static_init_Fire1_55() });
    &mut (*(cell as *const Fire1_55_SyncCell<AnimTypeClass> as *mut Fire1_55_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire1Virtual_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire1Virtual_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire1Virtual_56_SyncCell<T> {}
unsafe impl<T> Send for Fire1Virtual_56_SyncCell<T> {}

unsafe fn __static_init_Fire1Virtual_56() -> Fire1Virtual_56_SyncCell<AnimTypeClass> {
    Fire1Virtual_56_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire1Virtual_56: std::sync::OnceLock<Fire1Virtual_56_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire1Virtual_56_get() -> &'static AnimTypeClass {
    &Fire1Virtual_56.get_or_init(|| unsafe { __static_init_Fire1Virtual_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire1Virtual_56_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire1Virtual_56.get_or_init(|| unsafe { __static_init_Fire1Virtual_56() });
    &mut (*(cell as *const Fire1Virtual_56_SyncCell<AnimTypeClass> as *mut Fire1Virtual_56_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire4_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire4_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire4_57_SyncCell<T> {}
unsafe impl<T> Send for Fire4_57_SyncCell<T> {}

unsafe fn __static_init_Fire4_57() -> Fire4_57_SyncCell<AnimTypeClass> {
    Fire4_57_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire4_57: std::sync::OnceLock<Fire4_57_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire4_57_get() -> &'static AnimTypeClass {
    &Fire4_57.get_or_init(|| unsafe { __static_init_Fire4_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire4_57_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire4_57.get_or_init(|| unsafe { __static_init_Fire4_57() });
    &mut (*(cell as *const Fire4_57_SyncCell<AnimTypeClass> as *mut Fire4_57_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire4Virtual_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire4Virtual_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire4Virtual_58_SyncCell<T> {}
unsafe impl<T> Send for Fire4Virtual_58_SyncCell<T> {}

unsafe fn __static_init_Fire4Virtual_58() -> Fire4Virtual_58_SyncCell<AnimTypeClass> {
    Fire4Virtual_58_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire4Virtual_58: std::sync::OnceLock<Fire4Virtual_58_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire4Virtual_58_get() -> &'static AnimTypeClass {
    &Fire4Virtual_58.get_or_init(|| unsafe { __static_init_Fire4Virtual_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire4Virtual_58_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire4Virtual_58.get_or_init(|| unsafe { __static_init_Fire4Virtual_58() });
    &mut (*(cell as *const Fire4Virtual_58_SyncCell<AnimTypeClass> as *mut Fire4Virtual_58_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire2_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire2_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire2_59_SyncCell<T> {}
unsafe impl<T> Send for Fire2_59_SyncCell<T> {}

unsafe fn __static_init_Fire2_59() -> Fire2_59_SyncCell<AnimTypeClass> {
    Fire2_59_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Fire2_59: std::sync::OnceLock<Fire2_59_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire2_59_get() -> &'static AnimTypeClass {
    &Fire2_59.get_or_init(|| unsafe { __static_init_Fire2_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire2_59_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire2_59.get_or_init(|| unsafe { __static_init_Fire2_59() });
    &mut (*(cell as *const Fire2_59_SyncCell<AnimTypeClass> as *mut Fire2_59_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fire2Virtual_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Fire2Virtual_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fire2Virtual_60_SyncCell<T> {}
unsafe impl<T> Send for Fire2Virtual_60_SyncCell<T> {}

unsafe fn __static_init_Fire2Virtual_60() -> Fire2Virtual_60_SyncCell<AnimTypeClass> {
    Fire2Virtual_60_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Fire2Virtual_60: std::sync::OnceLock<Fire2Virtual_60_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fire2Virtual_60_get() -> &'static AnimTypeClass {
    &Fire2Virtual_60.get_or_init(|| unsafe { __static_init_Fire2Virtual_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fire2Virtual_60_get_mut() -> &'static mut AnimTypeClass {
    let cell = Fire2Virtual_60.get_or_init(|| unsafe { __static_init_Fire2Virtual_60() });
    &mut (*(cell as *const Fire2Virtual_60_SyncCell<AnimTypeClass> as *mut Fire2Virtual_60_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OilFieldBurn_61_SyncCell<T>(T);
impl<T> std::ops::Deref for OilFieldBurn_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OilFieldBurn_61_SyncCell<T> {}
unsafe impl<T> Send for OilFieldBurn_61_SyncCell<T> {}

unsafe fn __static_init_OilFieldBurn_61() -> OilFieldBurn_61_SyncCell<AnimTypeClass> {
    OilFieldBurn_61_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static OilFieldBurn_61: std::sync::OnceLock<OilFieldBurn_61_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OilFieldBurn_61_get() -> &'static AnimTypeClass {
    &OilFieldBurn_61.get_or_init(|| unsafe { __static_init_OilFieldBurn_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OilFieldBurn_61_get_mut() -> &'static mut AnimTypeClass {
    let cell = OilFieldBurn_61.get_or_init(|| unsafe { __static_init_OilFieldBurn_61() });
    &mut (*(cell as *const OilFieldBurn_61_SyncCell<AnimTypeClass> as *mut OilFieldBurn_61_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gunfire_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Gunfire_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gunfire_62_SyncCell<T> {}
unsafe impl<T> Send for Gunfire_62_SyncCell<T> {}

unsafe fn __static_init_Gunfire_62() -> Gunfire_62_SyncCell<AnimTypeClass> {
    Gunfire_62_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Gunfire_62: std::sync::OnceLock<Gunfire_62_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gunfire_62_get() -> &'static AnimTypeClass {
    &Gunfire_62.get_or_init(|| unsafe { __static_init_Gunfire_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gunfire_62_get_mut() -> &'static mut AnimTypeClass {
    let cell = Gunfire_62.get_or_init(|| unsafe { __static_init_Gunfire_62() });
    &mut (*(cell as *const Gunfire_62_SyncCell<AnimTypeClass> as *mut Gunfire_62_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmokeM_63_SyncCell<T>(T);
impl<T> std::ops::Deref for SmokeM_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmokeM_63_SyncCell<T> {}
unsafe impl<T> Send for SmokeM_63_SyncCell<T> {}

unsafe fn __static_init_SmokeM_63() -> SmokeM_63_SyncCell<AnimTypeClass> {
    SmokeM_63_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static SmokeM_63: std::sync::OnceLock<SmokeM_63_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmokeM_63_get() -> &'static AnimTypeClass {
    &SmokeM_63.get_or_init(|| unsafe { __static_init_SmokeM_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmokeM_63_get_mut() -> &'static mut AnimTypeClass {
    let cell = SmokeM_63.get_or_init(|| unsafe { __static_init_SmokeM_63() });
    &mut (*(cell as *const SmokeM_63_SyncCell<AnimTypeClass> as *mut SmokeM_63_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNN_64_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNN_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNN_64_SyncCell<T> {}
unsafe impl<T> Send for GUNN_64_SyncCell<T> {}

unsafe fn __static_init_GUNN_64() -> GUNN_64_SyncCell<AnimTypeClass> {
    GUNN_64_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNN_64: std::sync::OnceLock<GUNN_64_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNN_64_get() -> &'static AnimTypeClass {
    &GUNN_64.get_or_init(|| unsafe { __static_init_GUNN_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNN_64_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNN_64.get_or_init(|| unsafe { __static_init_GUNN_64() });
    &mut (*(cell as *const GUNN_64_SyncCell<AnimTypeClass> as *mut GUNN_64_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNNW_65_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNNW_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNNW_65_SyncCell<T> {}
unsafe impl<T> Send for GUNNW_65_SyncCell<T> {}

unsafe fn __static_init_GUNNW_65() -> GUNNW_65_SyncCell<AnimTypeClass> {
    GUNNW_65_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNNW_65: std::sync::OnceLock<GUNNW_65_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNNW_65_get() -> &'static AnimTypeClass {
    &GUNNW_65.get_or_init(|| unsafe { __static_init_GUNNW_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNNW_65_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNNW_65.get_or_init(|| unsafe { __static_init_GUNNW_65() });
    &mut (*(cell as *const GUNNW_65_SyncCell<AnimTypeClass> as *mut GUNNW_65_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNW_66_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNW_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNW_66_SyncCell<T> {}
unsafe impl<T> Send for GUNW_66_SyncCell<T> {}

unsafe fn __static_init_GUNW_66() -> GUNW_66_SyncCell<AnimTypeClass> {
    GUNW_66_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNW_66: std::sync::OnceLock<GUNW_66_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNW_66_get() -> &'static AnimTypeClass {
    &GUNW_66.get_or_init(|| unsafe { __static_init_GUNW_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNW_66_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNW_66.get_or_init(|| unsafe { __static_init_GUNW_66() });
    &mut (*(cell as *const GUNW_66_SyncCell<AnimTypeClass> as *mut GUNW_66_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNSW_67_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNSW_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNSW_67_SyncCell<T> {}
unsafe impl<T> Send for GUNSW_67_SyncCell<T> {}

unsafe fn __static_init_GUNSW_67() -> GUNSW_67_SyncCell<AnimTypeClass> {
    GUNSW_67_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNSW_67: std::sync::OnceLock<GUNSW_67_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNSW_67_get() -> &'static AnimTypeClass {
    &GUNSW_67.get_or_init(|| unsafe { __static_init_GUNSW_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNSW_67_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNSW_67.get_or_init(|| unsafe { __static_init_GUNSW_67() });
    &mut (*(cell as *const GUNSW_67_SyncCell<AnimTypeClass> as *mut GUNSW_67_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNS_68_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNS_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNS_68_SyncCell<T> {}
unsafe impl<T> Send for GUNS_68_SyncCell<T> {}

unsafe fn __static_init_GUNS_68() -> GUNS_68_SyncCell<AnimTypeClass> {
    GUNS_68_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNS_68: std::sync::OnceLock<GUNS_68_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNS_68_get() -> &'static AnimTypeClass {
    &GUNS_68.get_or_init(|| unsafe { __static_init_GUNS_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNS_68_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNS_68.get_or_init(|| unsafe { __static_init_GUNS_68() });
    &mut (*(cell as *const GUNS_68_SyncCell<AnimTypeClass> as *mut GUNS_68_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNSE_69_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNSE_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNSE_69_SyncCell<T> {}
unsafe impl<T> Send for GUNSE_69_SyncCell<T> {}

unsafe fn __static_init_GUNSE_69() -> GUNSE_69_SyncCell<AnimTypeClass> {
    GUNSE_69_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNSE_69: std::sync::OnceLock<GUNSE_69_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNSE_69_get() -> &'static AnimTypeClass {
    &GUNSE_69.get_or_init(|| unsafe { __static_init_GUNSE_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNSE_69_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNSE_69.get_or_init(|| unsafe { __static_init_GUNSE_69() });
    &mut (*(cell as *const GUNSE_69_SyncCell<AnimTypeClass> as *mut GUNSE_69_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNE_70_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNE_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNE_70_SyncCell<T> {}
unsafe impl<T> Send for GUNE_70_SyncCell<T> {}

unsafe fn __static_init_GUNE_70() -> GUNE_70_SyncCell<AnimTypeClass> {
    GUNE_70_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNE_70: std::sync::OnceLock<GUNE_70_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNE_70_get() -> &'static AnimTypeClass {
    &GUNE_70.get_or_init(|| unsafe { __static_init_GUNE_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNE_70_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNE_70.get_or_init(|| unsafe { __static_init_GUNE_70() });
    &mut (*(cell as *const GUNE_70_SyncCell<AnimTypeClass> as *mut GUNE_70_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GUNNE_71_SyncCell<T>(T);
impl<T> std::ops::Deref for GUNNE_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GUNNE_71_SyncCell<T> {}
unsafe impl<T> Send for GUNNE_71_SyncCell<T> {}

unsafe fn __static_init_GUNNE_71() -> GUNNE_71_SyncCell<AnimTypeClass> {
    GUNNE_71_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static GUNNE_71: std::sync::OnceLock<GUNNE_71_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GUNNE_71_get() -> &'static AnimTypeClass {
    &GUNNE_71.get_or_init(|| unsafe { __static_init_GUNNE_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GUNNE_71_get_mut() -> &'static mut AnimTypeClass {
    let cell = GUNNE_71.get_or_init(|| unsafe { __static_init_GUNNE_71() });
    &mut (*(cell as *const GUNNE_71_SyncCell<AnimTypeClass> as *mut GUNNE_71_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IonCannon_72_SyncCell<T>(T);
impl<T> std::ops::Deref for IonCannon_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IonCannon_72_SyncCell<T> {}
unsafe impl<T> Send for IonCannon_72_SyncCell<T> {}

unsafe fn __static_init_IonCannon_72() -> IonCannon_72_SyncCell<AnimTypeClass> {
    IonCannon_72_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static IonCannon_72: std::sync::OnceLock<IonCannon_72_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IonCannon_72_get() -> &'static AnimTypeClass {
    &IonCannon_72.get_or_init(|| unsafe { __static_init_IonCannon_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IonCannon_72_get_mut() -> &'static mut AnimTypeClass {
    let cell = IonCannon_72.get_or_init(|| unsafe { __static_init_IonCannon_72() });
    &mut (*(cell as *const IonCannon_72_SyncCell<AnimTypeClass> as *mut IonCannon_72_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AtomBomb_73_SyncCell<T>(T);
impl<T> std::ops::Deref for AtomBomb_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AtomBomb_73_SyncCell<T> {}
unsafe impl<T> Send for AtomBomb_73_SyncCell<T> {}

unsafe fn __static_init_AtomBomb_73() -> AtomBomb_73_SyncCell<AnimTypeClass> {
    AtomBomb_73_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static AtomBomb_73: std::sync::OnceLock<AtomBomb_73_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AtomBomb_73_get() -> &'static AnimTypeClass {
    &AtomBomb_73.get_or_init(|| unsafe { __static_init_AtomBomb_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AtomBomb_73_get_mut() -> &'static mut AnimTypeClass {
    let cell = AtomBomb_73.get_or_init(|| unsafe { __static_init_AtomBomb_73() });
    &mut (*(cell as *const AtomBomb_73_SyncCell<AnimTypeClass> as *mut AtomBomb_73_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AtomDoor_74_SyncCell<T>(T);
impl<T> std::ops::Deref for AtomDoor_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AtomDoor_74_SyncCell<T> {}
unsafe impl<T> Send for AtomDoor_74_SyncCell<T> {}

unsafe fn __static_init_AtomDoor_74() -> AtomDoor_74_SyncCell<AnimTypeClass> {
    AtomDoor_74_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static AtomDoor_74: std::sync::OnceLock<AtomDoor_74_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AtomDoor_74_get() -> &'static AnimTypeClass {
    &AtomDoor_74.get_or_init(|| unsafe { __static_init_AtomDoor_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AtomDoor_74_get_mut() -> &'static mut AnimTypeClass {
    let cell = AtomDoor_74.get_or_init(|| unsafe { __static_init_AtomDoor_74() });
    &mut (*(cell as *const AtomDoor_74_SyncCell<AnimTypeClass> as *mut AtomDoor_74_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDeviator_75_SyncCell<T>(T);
impl<T> std::ops::Deref for CDeviator_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDeviator_75_SyncCell<T> {}
unsafe impl<T> Send for CDeviator_75_SyncCell<T> {}

unsafe fn __static_init_CDeviator_75() -> CDeviator_75_SyncCell<AnimTypeClass> {
    CDeviator_75_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CDeviator_75: std::sync::OnceLock<CDeviator_75_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDeviator_75_get() -> &'static AnimTypeClass {
    &CDeviator_75.get_or_init(|| unsafe { __static_init_CDeviator_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDeviator_75_get_mut() -> &'static mut AnimTypeClass {
    let cell = CDeviator_75.get_or_init(|| unsafe { __static_init_CDeviator_75() });
    &mut (*(cell as *const CDeviator_75_SyncCell<AnimTypeClass> as *mut CDeviator_75_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDollar_76_SyncCell<T>(T);
impl<T> std::ops::Deref for CDollar_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDollar_76_SyncCell<T> {}
unsafe impl<T> Send for CDollar_76_SyncCell<T> {}

unsafe fn __static_init_CDollar_76() -> CDollar_76_SyncCell<AnimTypeClass> {
    CDollar_76_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CDollar_76: std::sync::OnceLock<CDollar_76_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDollar_76_get() -> &'static AnimTypeClass {
    &CDollar_76.get_or_init(|| unsafe { __static_init_CDollar_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDollar_76_get_mut() -> &'static mut AnimTypeClass {
    let cell = CDollar_76.get_or_init(|| unsafe { __static_init_CDollar_76() });
    &mut (*(cell as *const CDollar_76_SyncCell<AnimTypeClass> as *mut CDollar_76_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CEarth_77_SyncCell<T>(T);
impl<T> std::ops::Deref for CEarth_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CEarth_77_SyncCell<T> {}
unsafe impl<T> Send for CEarth_77_SyncCell<T> {}

unsafe fn __static_init_CEarth_77() -> CEarth_77_SyncCell<AnimTypeClass> {
    CEarth_77_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CEarth_77: std::sync::OnceLock<CEarth_77_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CEarth_77_get() -> &'static AnimTypeClass {
    &CEarth_77.get_or_init(|| unsafe { __static_init_CEarth_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CEarth_77_get_mut() -> &'static mut AnimTypeClass {
    let cell = CEarth_77.get_or_init(|| unsafe { __static_init_CEarth_77() });
    &mut (*(cell as *const CEarth_77_SyncCell<AnimTypeClass> as *mut CEarth_77_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CEmpulse_78_SyncCell<T>(T);
impl<T> std::ops::Deref for CEmpulse_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CEmpulse_78_SyncCell<T> {}
unsafe impl<T> Send for CEmpulse_78_SyncCell<T> {}

unsafe fn __static_init_CEmpulse_78() -> CEmpulse_78_SyncCell<AnimTypeClass> {
    CEmpulse_78_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CEmpulse_78: std::sync::OnceLock<CEmpulse_78_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CEmpulse_78_get() -> &'static AnimTypeClass {
    &CEmpulse_78.get_or_init(|| unsafe { __static_init_CEmpulse_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CEmpulse_78_get_mut() -> &'static mut AnimTypeClass {
    let cell = CEmpulse_78.get_or_init(|| unsafe { __static_init_CEmpulse_78() });
    &mut (*(cell as *const CEmpulse_78_SyncCell<AnimTypeClass> as *mut CEmpulse_78_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CInvun_79_SyncCell<T>(T);
impl<T> std::ops::Deref for CInvun_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CInvun_79_SyncCell<T> {}
unsafe impl<T> Send for CInvun_79_SyncCell<T> {}

unsafe fn __static_init_CInvun_79() -> CInvun_79_SyncCell<AnimTypeClass> {
    CInvun_79_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CInvun_79: std::sync::OnceLock<CInvun_79_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CInvun_79_get() -> &'static AnimTypeClass {
    &CInvun_79.get_or_init(|| unsafe { __static_init_CInvun_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CInvun_79_get_mut() -> &'static mut AnimTypeClass {
    let cell = CInvun_79.get_or_init(|| unsafe { __static_init_CInvun_79() });
    &mut (*(cell as *const CInvun_79_SyncCell<AnimTypeClass> as *mut CInvun_79_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CMine_80_SyncCell<T>(T);
impl<T> std::ops::Deref for CMine_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CMine_80_SyncCell<T> {}
unsafe impl<T> Send for CMine_80_SyncCell<T> {}

unsafe fn __static_init_CMine_80() -> CMine_80_SyncCell<AnimTypeClass> {
    CMine_80_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static CMine_80: std::sync::OnceLock<CMine_80_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CMine_80_get() -> &'static AnimTypeClass {
    &CMine_80.get_or_init(|| unsafe { __static_init_CMine_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CMine_80_get_mut() -> &'static mut AnimTypeClass {
    let cell = CMine_80.get_or_init(|| unsafe { __static_init_CMine_80() });
    &mut (*(cell as *const CMine_80_SyncCell<AnimTypeClass> as *mut CMine_80_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CRapid_81_SyncCell<T>(T);
impl<T> std::ops::Deref for CRapid_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CRapid_81_SyncCell<T> {}
unsafe impl<T> Send for CRapid_81_SyncCell<T> {}

unsafe fn __static_init_CRapid_81() -> CRapid_81_SyncCell<AnimTypeClass> {
    CRapid_81_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CRapid_81: std::sync::OnceLock<CRapid_81_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CRapid_81_get() -> &'static AnimTypeClass {
    &CRapid_81.get_or_init(|| unsafe { __static_init_CRapid_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CRapid_81_get_mut() -> &'static mut AnimTypeClass {
    let cell = CRapid_81.get_or_init(|| unsafe { __static_init_CRapid_81() });
    &mut (*(cell as *const CRapid_81_SyncCell<AnimTypeClass> as *mut CRapid_81_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CStealth_82_SyncCell<T>(T);
impl<T> std::ops::Deref for CStealth_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CStealth_82_SyncCell<T> {}
unsafe impl<T> Send for CStealth_82_SyncCell<T> {}

unsafe fn __static_init_CStealth_82() -> CStealth_82_SyncCell<AnimTypeClass> {
    CStealth_82_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CStealth_82: std::sync::OnceLock<CStealth_82_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CStealth_82_get() -> &'static AnimTypeClass {
    &CStealth_82.get_or_init(|| unsafe { __static_init_CStealth_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CStealth_82_get_mut() -> &'static mut AnimTypeClass {
    let cell = CStealth_82.get_or_init(|| unsafe { __static_init_CStealth_82() });
    &mut (*(cell as *const CStealth_82_SyncCell<AnimTypeClass> as *mut CStealth_82_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CMissile_83_SyncCell<T>(T);
impl<T> std::ops::Deref for CMissile_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CMissile_83_SyncCell<T> {}
unsafe impl<T> Send for CMissile_83_SyncCell<T> {}

unsafe fn __static_init_CMissile_83() -> CMissile_83_SyncCell<AnimTypeClass> {
    CMissile_83_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static CMissile_83: std::sync::OnceLock<CMissile_83_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CMissile_83_get() -> &'static AnimTypeClass {
    &CMissile_83.get_or_init(|| unsafe { __static_init_CMissile_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CMissile_83_get_mut() -> &'static mut AnimTypeClass {
    let cell = CMissile_83.get_or_init(|| unsafe { __static_init_CMissile_83() });
    &mut (*(cell as *const CMissile_83_SyncCell<AnimTypeClass> as *mut CMissile_83_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoveFlash_84_SyncCell<T>(T);
impl<T> std::ops::Deref for MoveFlash_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoveFlash_84_SyncCell<T> {}
unsafe impl<T> Send for MoveFlash_84_SyncCell<T> {}

unsafe fn __static_init_MoveFlash_84() -> MoveFlash_84_SyncCell<AnimTypeClass> {
    MoveFlash_84_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static MoveFlash_84: std::sync::OnceLock<MoveFlash_84_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoveFlash_84_get() -> &'static AnimTypeClass {
    &MoveFlash_84.get_or_init(|| unsafe { __static_init_MoveFlash_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoveFlash_84_get_mut() -> &'static mut AnimTypeClass {
    let cell = MoveFlash_84.get_or_init(|| unsafe { __static_init_MoveFlash_84() });
    &mut (*(cell as *const MoveFlash_84_SyncCell<AnimTypeClass> as *mut MoveFlash_84_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChemBall_85_SyncCell<T>(T);
impl<T> std::ops::Deref for ChemBall_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChemBall_85_SyncCell<T> {}
unsafe impl<T> Send for ChemBall_85_SyncCell<T> {}

unsafe fn __static_init_ChemBall_85() -> ChemBall_85_SyncCell<AnimTypeClass> {
    ChemBall_85_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static ChemBall_85: std::sync::OnceLock<ChemBall_85_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChemBall_85_get() -> &'static AnimTypeClass {
    &ChemBall_85.get_or_init(|| unsafe { __static_init_ChemBall_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChemBall_85_get_mut() -> &'static mut AnimTypeClass {
    let cell = ChemBall_85.get_or_init(|| unsafe { __static_init_ChemBall_85() });
    &mut (*(cell as *const ChemBall_85_SyncCell<AnimTypeClass> as *mut ChemBall_85_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Flag_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Flag_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Flag_86_SyncCell<T> {}
unsafe impl<T> Send for Flag_86_SyncCell<T> {}

unsafe fn __static_init_Flag_86() -> Flag_86_SyncCell<AnimTypeClass> {
    Flag_86_SyncCell(unsafe { 
    {
        let mut __v: AnimTypeClass = std::mem::zeroed();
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

    })
}

/// The static, initialised exactly once.
pub static Flag_86: std::sync::OnceLock<Flag_86_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Flag_86_get() -> &'static AnimTypeClass {
    &Flag_86.get_or_init(|| unsafe { __static_init_Flag_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Flag_86_get_mut() -> &'static mut AnimTypeClass {
    let cell = Flag_86.get_or_init(|| unsafe { __static_init_Flag_86() });
    &mut (*(cell as *const Flag_86_SyncCell<AnimTypeClass> as *mut Flag_86_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Beacon_87_SyncCell<T>(T);
impl<T> std::ops::Deref for Beacon_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Beacon_87_SyncCell<T> {}
unsafe impl<T> Send for Beacon_87_SyncCell<T> {}

unsafe fn __static_init_Beacon_87() -> Beacon_87_SyncCell<AnimTypeClass> {
    Beacon_87_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Beacon_87: std::sync::OnceLock<Beacon_87_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Beacon_87_get() -> &'static AnimTypeClass {
    &Beacon_87.get_or_init(|| unsafe { __static_init_Beacon_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Beacon_87_get_mut() -> &'static mut AnimTypeClass {
    let cell = Beacon_87.get_or_init(|| unsafe { __static_init_Beacon_87() });
    &mut (*(cell as *const Beacon_87_SyncCell<AnimTypeClass> as *mut Beacon_87_SyncCell<AnimTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BeaconVirtual_88_SyncCell<T>(T);
impl<T> std::ops::Deref for BeaconVirtual_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BeaconVirtual_88_SyncCell<T> {}
unsafe impl<T> Send for BeaconVirtual_88_SyncCell<T> {}

unsafe fn __static_init_BeaconVirtual_88() -> BeaconVirtual_88_SyncCell<AnimTypeClass> {
    BeaconVirtual_88_SyncCell(unsafe { 
        {
            let mut __v: AnimTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static BeaconVirtual_88: std::sync::OnceLock<BeaconVirtual_88_SyncCell<AnimTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BeaconVirtual_88_get() -> &'static AnimTypeClass {
    &BeaconVirtual_88.get_or_init(|| unsafe { __static_init_BeaconVirtual_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BeaconVirtual_88_get_mut() -> &'static mut AnimTypeClass {
    let cell = BeaconVirtual_88.get_or_init(|| unsafe { __static_init_BeaconVirtual_88() });
    &mut (*(cell as *const BeaconVirtual_88_SyncCell<AnimTypeClass> as *mut BeaconVirtual_88_SyncCell<AnimTypeClass>)).0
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

unsafe fn __static_init_Pointers_3() -> Pointers_3_SyncCell<[*const AnimTypeClass; 85]> {
    Pointers_3_SyncCell(unsafe { 
        [
            (&raw const (*FBall1_40_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Grenade_39_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Frag1_41_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Frag3_42_get_mut())
                as *const AnimTypeClass),
            (&raw const (*VehHit1_43_get_mut())
                as *const AnimTypeClass),
            (&raw const (*VehHit2_44_get_mut())
                as *const AnimTypeClass),
            (&raw const (*VehHit3_45_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ArtExp1_46_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Napalm1_47_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Napalm2_48_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Napalm3_49_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SmokePuff_50_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Piff_51_get_mut())
                as *const AnimTypeClass),
            (&raw const (*PiffPiff_52_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameN_23_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameNE_30_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameE_29_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameSE_28_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameS_27_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameSW_26_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameW_25_get_mut())
                as *const AnimTypeClass),
            (&raw const (*FlameNW_24_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemN_31_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemNE_38_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemE_37_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemSE_36_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemS_35_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemSW_34_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemW_33_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemNW_32_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire3_53_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire2_59_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire1_55_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire4_57_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Gunfire_62_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SmokeM_63_get_mut())
                as *const AnimTypeClass),
            (&raw const (*BurnSmall_17_get_mut())
                as *const AnimTypeClass),
            (&raw const (*BurnMed_18_get_mut())
                as *const AnimTypeClass),
            (&raw const (*BurnBig_19_get_mut())
                as *const AnimTypeClass),
            (&raw const (*OnFireSmall_20_get_mut())
                as *const AnimTypeClass),
            (&raw const (*OnFireMed_21_get_mut())
                as *const AnimTypeClass),
            (&raw const (*OnFireBig_22_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMN_8_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMNE_15_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAME_14_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMSE_13_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMS_12_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMSW_11_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMW_10_get_mut())
                as *const AnimTypeClass),
            (&raw const (*SAMNW_9_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNN_64_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNNE_71_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNE_70_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNSE_69_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNS_68_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNSW_67_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNW_66_get_mut())
                as *const AnimTypeClass),
            (&raw const (*GUNNW_65_get_mut())
                as *const AnimTypeClass),
            (&raw const (*LZSmoke_16_get_mut())
                as *const AnimTypeClass),
            (&raw const (*IonCannon_72_get_mut())
                as *const AnimTypeClass),
            (&raw const (*AtomBomb_73_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CDeviator_75_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CDollar_76_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CEarth_77_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CEmpulse_78_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CInvun_79_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CMine_80_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CRapid_81_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CStealth_82_get_mut())
                as *const AnimTypeClass),
            (&raw const (*CMissile_83_get_mut())
                as *const AnimTypeClass),
            (&raw const (*AtomDoor_74_get_mut())
                as *const AnimTypeClass),
            (&raw const (*MoveFlash_84_get_mut())
                as *const AnimTypeClass),
            (&raw const (*OilFieldBurn_61_get_mut())
                as *const AnimTypeClass),
            (&raw const (*TricDie_4_get_mut())
                as *const AnimTypeClass),
            (&raw const (*TRexDie_5_get_mut())
                as *const AnimTypeClass),
            (&raw const (*StegDie_6_get_mut())
                as *const AnimTypeClass),
            (&raw const (*RaptDie_7_get_mut())
                as *const AnimTypeClass),
            (&raw const (*ChemBall_85_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Flag_86_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Beacon_87_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire3Virtual_54_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire2Virtual_60_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire1Virtual_56_get_mut())
                as *const AnimTypeClass),
            (&raw const (*Fire4Virtual_58_get_mut())
                as *const AnimTypeClass),
            (&raw const (*BeaconVirtual_88_get_mut())
                as *const AnimTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_3: std::sync::OnceLock<Pointers_3_SyncCell<[*const AnimTypeClass; 85]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_3_get() -> &'static [*const AnimTypeClass; 85] {
    &Pointers_3.get_or_init(|| unsafe { __static_init_Pointers_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_3_get_mut() -> &'static mut [*const AnimTypeClass; 85] {
    let cell = Pointers_3.get_or_init(|| unsafe { __static_init_Pointers_3() });
    &mut (*(cell as *const Pointers_3_SyncCell<[*const AnimTypeClass; 85]> as *mut Pointers_3_SyncCell<[*const AnimTypeClass; 85]>)).0
}

pub unsafe fn Load_Alloc_Data_89(file: *mut FileClass) -> *mut c_void {
    let mut size: i32 = (unsafe { FileClass::Size(&raw mut (*file)) });
    let mut ptr: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if !(ptr).is_null() {
        (unsafe { FileClass::Read(&raw mut (*file), (ptr as *mut c_void), size) });
    }
    return (ptr as *mut c_void);
}
pub unsafe fn __cpp2rust_init_globals() {
    let _ = TricDie_4_get();
    let _ = TRexDie_5_get();
    let _ = StegDie_6_get();
    let _ = RaptDie_7_get();
    let _ = SAMN_8_get();
    let _ = SAMNW_9_get();
    let _ = SAMW_10_get();
    let _ = SAMSW_11_get();
    let _ = SAMS_12_get();
    let _ = SAMSE_13_get();
    let _ = SAME_14_get();
    let _ = SAMNE_15_get();
    let _ = LZSmoke_16_get();
    let _ = BurnSmall_17_get();
    let _ = BurnMed_18_get();
    let _ = BurnBig_19_get();
    let _ = OnFireSmall_20_get();
    let _ = OnFireMed_21_get();
    let _ = OnFireBig_22_get();
    let _ = FlameN_23_get();
    let _ = FlameNW_24_get();
    let _ = FlameW_25_get();
    let _ = FlameSW_26_get();
    let _ = FlameS_27_get();
    let _ = FlameSE_28_get();
    let _ = FlameE_29_get();
    let _ = FlameNE_30_get();
    let _ = ChemN_31_get();
    let _ = ChemNW_32_get();
    let _ = ChemW_33_get();
    let _ = ChemSW_34_get();
    let _ = ChemS_35_get();
    let _ = ChemSE_36_get();
    let _ = ChemE_37_get();
    let _ = ChemNE_38_get();
    let _ = Grenade_39_get();
    let _ = FBall1_40_get();
    let _ = Frag1_41_get();
    let _ = Frag3_42_get();
    let _ = VehHit1_43_get();
    let _ = VehHit2_44_get();
    let _ = VehHit3_45_get();
    let _ = ArtExp1_46_get();
    let _ = Napalm1_47_get();
    let _ = Napalm2_48_get();
    let _ = Napalm3_49_get();
    let _ = SmokePuff_50_get();
    let _ = Piff_51_get();
    let _ = PiffPiff_52_get();
    let _ = Fire3_53_get();
    let _ = Fire3Virtual_54_get();
    let _ = Fire1_55_get();
    let _ = Fire1Virtual_56_get();
    let _ = Fire4_57_get();
    let _ = Fire4Virtual_58_get();
    let _ = Fire2_59_get();
    let _ = Fire2Virtual_60_get();
    let _ = OilFieldBurn_61_get();
    let _ = Gunfire_62_get();
    let _ = SmokeM_63_get();
    let _ = GUNN_64_get();
    let _ = GUNNW_65_get();
    let _ = GUNW_66_get();
    let _ = GUNSW_67_get();
    let _ = GUNS_68_get();
    let _ = GUNSE_69_get();
    let _ = GUNE_70_get();
    let _ = GUNNE_71_get();
    let _ = IonCannon_72_get();
    let _ = AtomBomb_73_get();
    let _ = AtomDoor_74_get();
    let _ = CDeviator_75_get();
    let _ = CDollar_76_get();
    let _ = CEarth_77_get();
    let _ = CEmpulse_78_get();
    let _ = CInvun_79_get();
    let _ = CMine_80_get();
    let _ = CRapid_81_get();
    let _ = CStealth_82_get();
    let _ = CMissile_83_get();
    let _ = MoveFlash_84_get();
    let _ = ChemBall_85_get();
    let _ = Flag_86_get();
    let _ = Beacon_87_get();
    let _ = BeaconVirtual_88_get();
    let _ = Pointers_3_get();
}
