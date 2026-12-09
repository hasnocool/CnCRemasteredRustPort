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
pub type TerrainType = libc::c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_TREE3: TerrainType = 2;
pub const TerrainType_TERRAIN_TREE4: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE5: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE9: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 14;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 15;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 16;
pub const TerrainType_TERRAIN_TREE18: TerrainType = 17;
pub const TerrainType_TERRAIN_BLOSSOMTREE1: TerrainType = 18;
pub const TerrainType_TERRAIN_BLOSSOMTREE2: TerrainType = 19;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 20;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 21;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 22;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 23;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 24;
pub const TerrainType_TERRAIN_ROCK1: TerrainType = 25;
pub const TerrainType_TERRAIN_ROCK2: TerrainType = 26;
pub const TerrainType_TERRAIN_ROCK3: TerrainType = 27;
pub const TerrainType_TERRAIN_ROCK4: TerrainType = 28;
pub const TerrainType_TERRAIN_ROCK5: TerrainType = 29;
pub const TerrainType_TERRAIN_ROCK6: TerrainType = 30;
pub const TerrainType_TERRAIN_ROCK7: TerrainType = 31;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 32;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub unsafe fn operator_inc_0(n: *mut TerrainType) -> TerrainType {
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut TerrainType, mut _a1: i32) -> TerrainType {
    let mut old: TerrainType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
    return old;
}
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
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
pub unsafe fn _makepath_5(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_6(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_6(___dest, ext, ___n)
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainClass {
    pub Type: TerrainType,
    pub Cell: i16,
}
impl TerrainClass {}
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
            strncpy_15(___dest, ini, ___n)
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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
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
pub struct TerrainTypeClass {
    pub Type: TerrainType,
    pub IsDestroyable: u32,
    pub IsTransformable: u32,
    pub IsTiberiumSpawn: u32,
    pub FullName: i16,
    pub CenterBase: u32,
    pub Theater: u8,
    Occupy: *const i16,
    Overlap: *const i16,
}
impl TerrainTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut terrain: TerrainType,
        mut theater: i32,
        mut centerbase: u32,
        mut is_spawn: bool,
        mut is_destroyable: bool,
        mut is_transformable: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut ininame: *const libc::c_char,
        mut fullname: i32,
        mut strength: u16,
        mut armor: ArmorType,
        mut occupy: *const i16,
        mut overlap: *const i16,
    ) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).IsDestroyable).write(0_u32);
        (&raw mut (*this).IsTransformable).write(0_u32);
        (&raw mut (*this).IsTiberiumSpawn).write(0_u32);
        (&raw mut (*this).FullName).write(0_i16);
        (&raw mut (*this).CenterBase).write(0_u32);
        (&raw mut (*this).Theater).write(0_u8);
        (&raw mut (*this).Occupy).write(std::ptr::null());
        (&raw mut (*this).Overlap).write(std::ptr::null());
        (*this).CenterBase = centerbase;
        (*this).IsTiberiumSpawn = (is_spawn as u32);
        (*this).IsDestroyable = (is_destroyable as u32);
        (*this).IsTransformable = (is_transformable as u32);
        (*this).Theater = (theater as u8);
        (*this).Type = terrain;
        (*this).Occupy = occupy;
        (*this).Overlap = overlap;
    }
    pub unsafe fn As_Reference(mut type_: TerrainType) -> *const TerrainTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_16))[(type_) as usize]);
    }
    pub unsafe fn One_Time() {}
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (((coord as i64) & (4278255360_i64)) as u32);
    }
}
pub static mut _List1_17: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut _List000010_18: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(((64) + (1)) as i16), 32767_i16] });
pub static mut _List000011101000_19: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            64_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            (((64) * (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List00001_20: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [4_i16, 32767_i16] });
pub static mut _List000110_21: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [64_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut _List000111_22: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            64_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List001011100110_23: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            2_i16,
            64_i16,
            (((64) + (1)) as i16),
            (((64) + (2)) as i16),
            ((((64) * (2)) + (1)) as i16),
            ((((64) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List0010_24: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [64_i16, 32767_i16] });
pub static mut _List0011_25: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [64_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut _List001_26: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [2_i16, 32767_i16] });
pub static mut _List010110_27: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 64_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut _List01_28: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 32767_i16] });
pub static mut _List1001_29: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut _List101001_30: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 2_i16, (((64) + (2)) as i16), 32767_i16] });
pub static mut _List10_31: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut _List110000011001_32: std::cell::LazyCell<[i16; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            1_i16,
            (((64) + (3)) as i16),
            (((64) * (2)) as i16),
            ((((64) * (2)) + (3)) as i16),
            32767_i16,
        ]
    });
pub static mut _List110000_33: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut _List110001_34: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, (((64) + (2)) as i16), 32767_i16] });
pub static mut _List1100_35: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut _List110110_36: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [0_i16, 1_i16, 64_i16, (((64) + (1)) as i16), 32767_i16]
    });
pub static mut _List1101_37: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, (((64) + (1)) as i16), 32767_i16] });
pub static mut _List111000010110_38: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            1_i16,
            2_i16,
            (((64) + (3)) as i16),
            ((((64) * (2)) + (1)) as i16),
            ((((64) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List111001_39: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 2_i16, (((64) + (2)) as i16), 32767_i16] });
pub static mut _List111101_40: std::cell::LazyCell<[i16; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            1_i16,
            2_i16,
            64_i16,
            (((64) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List11110_41: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 2_i16, 3_i16, 32767_i16] });
pub static mut Tree1Class_42: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((11) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T01".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree2Class_43: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((11) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T02".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree3Class_44: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((12) * (256)) / (24)) + ((((45) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T03".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree4Class_45: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE4,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((8) * (256)) / (24)) + ((((9) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T04".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1_17)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Tree5Class_46: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE5,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((15) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T05".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree6Class_47: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE6,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((16) * (256)) / (24)) + ((((37) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T06".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree7Class_48: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE7,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((15) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T07".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree8Class_49: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE8,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                ((((((14) * (256)) / (24)) + ((((22) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T08".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_31)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List01_28)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree9Class_50: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE9,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((11) * (256)) / (24)) + ((((22) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T09".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_31)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List01_28)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree10Class_51: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE10,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((25) * (256)) / (24)) + ((((43) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T10".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_35)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree11Class_52: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE11,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((23) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T11".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_35)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree12Class_53: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE12,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((14) * (256)) / (24)) + ((((36) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T12".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree13Class_54: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE13,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((19) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T13".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1101_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree14Class_55: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE14,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((19) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T14".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_35)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree15Class_56: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE15,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((19) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T15".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_35)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree16Class_57: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE16,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((13) * (256)) / (24)) + ((((36) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T16".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree17Class_58: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE17,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((18) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T17".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree18Class_59: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE18,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((33) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                c"T18".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000010_18)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List111101_40)).as_ptr(),
            );
            __v
        }
    });
pub static mut Split1Class_60: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BLOSSOMTREE1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32))),
                ((((((18) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                c"SPLIT2".as_ptr(),
                635,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1101_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Split2Class_61: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BLOSSOMTREE2,
                ((((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                ((((((18) * (256)) / (24)) + ((((44) * (256)) / (24)) << (16))) as u64) as u32),
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                true,
                c"SPLIT3".as_ptr(),
                635,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1101_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump1Class_62: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((28) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC01".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000110_21)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110001_34)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump2Class_63: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((38) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC02".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List010110_27)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List101001_30)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump3Class_64: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((33) * (256)) / (24)) + ((((35) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC03".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110110_36)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List001_26)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump4Class_65: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP4,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((44) * (256)) / (24)) + ((((49) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC04".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000011101000_19)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List111000010110_38)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump5Class_66: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP5,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                ((((((49) * (256)) / (24)) + ((((58) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"TC05".as_ptr(),
                38,
                600_u16,
                ArmorType_ARMOR_WOOD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List001011100110_23)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110000011001_32)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock1Class_67: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK1,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((33) * (256)) / (24)) + ((((41) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK1".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List111001_39)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock2Class_68: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK2,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((24) * (256)) / (24)) + ((((23) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK2".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_35)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List001_26)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock3Class_69: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK3,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((20) * (256)) / (24)) + ((((39) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK3".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000110_21)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110001_34)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock4Class_70: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK4,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((12) * (256)) / (24)) + ((((20) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK4".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_31)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List01_28)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock5Class_71: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK5,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((17) * (256)) / (24)) + ((((19) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK5".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_31)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List01_28)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock6Class_72: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK6,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((28) * (256)) / (24)) + ((((40) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK6".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000111_22)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110000_33)).as_ptr(),
            );
            __v
        }
    });
pub static mut Rock7Class_73: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ROCK7,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                ((((((57) * (256)) / (24)) + ((((22) * (256)) / (24)) << (16))) as u64) as u32),
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                c"ROCK7".as_ptr(),
                28,
                1000_u16,
                ArmorType_ARMOR_STEEL,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List11110_41)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List00001_20)).as_ptr(),
            );
            __v
        }
    });
static mut Pointers_16: std::cell::LazyCell<[*const TerrainTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree1Class_42))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree2Class_43))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree3Class_44))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree4Class_45))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree5Class_46))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree6Class_47))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree7Class_48))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree8Class_49))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree9Class_50))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree10Class_51))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree11Class_52))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree12Class_53))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree13Class_54))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree14Class_55))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree15Class_56))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree16Class_57))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree17Class_58))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree18Class_59))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Split1Class_60))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Split2Class_61))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump1Class_62))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump2Class_63))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump3Class_64))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump4Class_65))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump5Class_66))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock1Class_67))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock2Class_68))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock3Class_69))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock4Class_70))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock5Class_71))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock6Class_72))
                as *const TerrainTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rock7Class_73))
                as *const TerrainTypeClass),
        ]
    });
impl TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_3)) as i32))
        {
            {
                let mut index: TerrainType = TerrainType_TERRAIN_FIRST;
                'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                    'for_body: {
                        let terrain: *const TerrainTypeClass =
                            (unsafe { TerrainTypeClass::As_Reference(index) });
                        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                        (*(&raw const (*terrain).ImageData).cast_mut()) = std::ptr::null();
                        if ((((*terrain).Theater as i32) & ((1) << (theater as i32))) != 0) {
                            (unsafe {
                                _makepath_5(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*terrain).IniName.as_ptr(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_2))
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*terrain).ImageData).cast_mut()) = (unsafe {
                                MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_4)) =
                                true;
                            if !((*terrain).RadarIcon).is_null() {
                                {
                                    let __p = ((*terrain).RadarIcon as *mut libc::c_char);
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(
                                            ::std::slice::from_raw_parts_mut(
                                                __p,
                                                libcc2rs::malloc_usable_size(
                                                    __p as *mut ::libc::c_void,
                                                ) / ::std::mem::size_of::<libc::c_char>(),
                                            ),
                                        ))
                                    }
                                };
                            }
                            (*(&raw const (*terrain).RadarIcon).cast_mut()) = (unsafe {
                                Get_Radar_Icon_74(
                                    (unsafe {
                                        ObjectTypeClass::Get_Image_Data(&raw const (*terrain))
                                    }),
                                    0,
                                    1,
                                    3,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_4)) =
                                false;
                        }
                    }
                    (unsafe {
                        let _n: *mut TerrainType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
}
impl TerrainTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> TerrainType {
        let mut index: TerrainType = (0 as libc::c_char);
        if !(name).is_null() {
            index = TerrainType_TERRAIN_FIRST;
            'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_75(
                            name,
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_16))
                                [(index) as usize])
                                .IniName
                                .as_ptr(),
                        )
                    }) == (0))
                    {
                        return (index);
                    }
                }
                (unsafe {
                    let _n: *mut TerrainType = &mut index;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
        return (TerrainType_TERRAIN_NONE);
    }
}
impl TerrainTypeClass {
    pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
            TerrainClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
impl TerrainTypeClass {
    pub unsafe fn Create_One_Of(
        this: *const Self,
        mut _a0: *mut TerrainTypeClass_HouseClass,
    ) -> *mut ObjectClass {
        return ({
            let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
            TerrainClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p
        });
    }
}
impl TerrainTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        if !((*this).Occupy).is_null() {
            return ((*this).Occupy);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_76))[(0) as usize]
            as *const i16);
    }
}
static mut _simple_76: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl TerrainTypeClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !((*this).Overlap).is_null() {
            return ((*this).Overlap);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_77))[(0) as usize]
            as *const i16);
    }
}
static mut _simple_77: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl TerrainClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(cell);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateCalls_12));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateType_13))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateCell_14))
                [(index) as usize] = (cell as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateCalls_12)).postfix_inc();
    }
}
pub static mut Theaters_2: std::cell::LazyCell<[TheaterDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut LastTheater_3: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut IsTheaterShape_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TdataRadarCalls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TdataRadarShape_8: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataRadarNum_9: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataRadarFrames_10: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataRadarZoom_11: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataCreateCalls_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TdataCreateType_13: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataCreateCell_14: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub unsafe fn Get_Radar_Icon_74(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarCalls_7));
    if ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarShape_8))[(index) as usize] =
            ((shapefile as usize) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarNum_9))[(index) as usize] =
            shapenum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarFrames_10))[(index) as usize] =
            frames;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarZoom_11))[(index) as usize] =
            zoomfactor;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarCalls_7)).postfix_inc();
    return std::ptr::null();
}
impl TerrainClass {}
pub unsafe fn stricmp_75(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_78((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_78((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_78((((*a) as u8) as i32)) })
        - (unsafe { tolower_78((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct TerrainTypeClass_HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _List1_17);
    std::cell::LazyCell::force(&*&raw const _List000010_18);
    std::cell::LazyCell::force(&*&raw const _List000011101000_19);
    std::cell::LazyCell::force(&*&raw const _List00001_20);
    std::cell::LazyCell::force(&*&raw const _List000110_21);
    std::cell::LazyCell::force(&*&raw const _List000111_22);
    std::cell::LazyCell::force(&*&raw const _List001011100110_23);
    std::cell::LazyCell::force(&*&raw const _List0010_24);
    std::cell::LazyCell::force(&*&raw const _List0011_25);
    std::cell::LazyCell::force(&*&raw const _List001_26);
    std::cell::LazyCell::force(&*&raw const _List010110_27);
    std::cell::LazyCell::force(&*&raw const _List01_28);
    std::cell::LazyCell::force(&*&raw const _List1001_29);
    std::cell::LazyCell::force(&*&raw const _List101001_30);
    std::cell::LazyCell::force(&*&raw const _List10_31);
    std::cell::LazyCell::force(&*&raw const _List110000011001_32);
    std::cell::LazyCell::force(&*&raw const _List110000_33);
    std::cell::LazyCell::force(&*&raw const _List110001_34);
    std::cell::LazyCell::force(&*&raw const _List1100_35);
    std::cell::LazyCell::force(&*&raw const _List110110_36);
    std::cell::LazyCell::force(&*&raw const _List1101_37);
    std::cell::LazyCell::force(&*&raw const _List111000010110_38);
    std::cell::LazyCell::force(&*&raw const _List111001_39);
    std::cell::LazyCell::force(&*&raw const _List111101_40);
    std::cell::LazyCell::force(&*&raw const _List11110_41);
    std::cell::LazyCell::force(&*&raw const Tree1Class_42);
    std::cell::LazyCell::force(&*&raw const Tree2Class_43);
    std::cell::LazyCell::force(&*&raw const Tree3Class_44);
    std::cell::LazyCell::force(&*&raw const Tree4Class_45);
    std::cell::LazyCell::force(&*&raw const Tree5Class_46);
    std::cell::LazyCell::force(&*&raw const Tree6Class_47);
    std::cell::LazyCell::force(&*&raw const Tree7Class_48);
    std::cell::LazyCell::force(&*&raw const Tree8Class_49);
    std::cell::LazyCell::force(&*&raw const Tree9Class_50);
    std::cell::LazyCell::force(&*&raw const Tree10Class_51);
    std::cell::LazyCell::force(&*&raw const Tree11Class_52);
    std::cell::LazyCell::force(&*&raw const Tree12Class_53);
    std::cell::LazyCell::force(&*&raw const Tree13Class_54);
    std::cell::LazyCell::force(&*&raw const Tree14Class_55);
    std::cell::LazyCell::force(&*&raw const Tree15Class_56);
    std::cell::LazyCell::force(&*&raw const Tree16Class_57);
    std::cell::LazyCell::force(&*&raw const Tree17Class_58);
    std::cell::LazyCell::force(&*&raw const Tree18Class_59);
    std::cell::LazyCell::force(&*&raw const Split1Class_60);
    std::cell::LazyCell::force(&*&raw const Split2Class_61);
    std::cell::LazyCell::force(&*&raw const Clump1Class_62);
    std::cell::LazyCell::force(&*&raw const Clump2Class_63);
    std::cell::LazyCell::force(&*&raw const Clump3Class_64);
    std::cell::LazyCell::force(&*&raw const Clump4Class_65);
    std::cell::LazyCell::force(&*&raw const Clump5Class_66);
    std::cell::LazyCell::force(&*&raw const Rock1Class_67);
    std::cell::LazyCell::force(&*&raw const Rock2Class_68);
    std::cell::LazyCell::force(&*&raw const Rock3Class_69);
    std::cell::LazyCell::force(&*&raw const Rock4Class_70);
    std::cell::LazyCell::force(&*&raw const Rock5Class_71);
    std::cell::LazyCell::force(&*&raw const Rock6Class_72);
    std::cell::LazyCell::force(&*&raw const Rock7Class_73);
    std::cell::LazyCell::force(&*&raw const Pointers_16);
    std::cell::LazyCell::force(&*&raw const Theaters_2);
    std::cell::LazyCell::force(&*&raw const LastTheater_3);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_4);
    std::cell::LazyCell::force(&*&raw const TdataRadarCalls_7);
    std::cell::LazyCell::force(&*&raw const TdataRadarShape_8);
    std::cell::LazyCell::force(&*&raw const TdataRadarNum_9);
    std::cell::LazyCell::force(&*&raw const TdataRadarFrames_10);
    std::cell::LazyCell::force(&*&raw const TdataRadarZoom_11);
    std::cell::LazyCell::force(&*&raw const TdataCreateCalls_12);
    std::cell::LazyCell::force(&*&raw const TdataCreateType_13);
    std::cell::LazyCell::force(&*&raw const TdataCreateCell_14);
}
