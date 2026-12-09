extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_WATER: TemplateType = 1;
pub const TemplateType_TEMPLATE_WATER2: TemplateType = 2;
pub const TemplateType_TEMPLATE_SHORE1: TemplateType = 3;
pub const TemplateType_TEMPLATE_SHORE2: TemplateType = 4;
pub const TemplateType_TEMPLATE_SHORE3: TemplateType = 5;
pub const TemplateType_TEMPLATE_SHORE4: TemplateType = 6;
pub const TemplateType_TEMPLATE_SHORE5: TemplateType = 7;
pub const TemplateType_TEMPLATE_SHORE11: TemplateType = 8;
pub const TemplateType_TEMPLATE_SHORE12: TemplateType = 9;
pub const TemplateType_TEMPLATE_SHORE13: TemplateType = 10;
pub const TemplateType_TEMPLATE_SHORE14: TemplateType = 11;
pub const TemplateType_TEMPLATE_SHORE15: TemplateType = 12;
pub const TemplateType_TEMPLATE_SLOPE1: TemplateType = 13;
pub const TemplateType_TEMPLATE_SLOPE2: TemplateType = 14;
pub const TemplateType_TEMPLATE_SLOPE3: TemplateType = 15;
pub const TemplateType_TEMPLATE_SLOPE4: TemplateType = 16;
pub const TemplateType_TEMPLATE_SLOPE5: TemplateType = 17;
pub const TemplateType_TEMPLATE_SLOPE6: TemplateType = 18;
pub const TemplateType_TEMPLATE_SLOPE7: TemplateType = 19;
pub const TemplateType_TEMPLATE_SLOPE8: TemplateType = 20;
pub const TemplateType_TEMPLATE_SLOPE9: TemplateType = 21;
pub const TemplateType_TEMPLATE_SLOPE10: TemplateType = 22;
pub const TemplateType_TEMPLATE_SLOPE11: TemplateType = 23;
pub const TemplateType_TEMPLATE_SLOPE12: TemplateType = 24;
pub const TemplateType_TEMPLATE_SLOPE13: TemplateType = 25;
pub const TemplateType_TEMPLATE_SLOPE14: TemplateType = 26;
pub const TemplateType_TEMPLATE_SLOPE15: TemplateType = 27;
pub const TemplateType_TEMPLATE_SLOPE16: TemplateType = 28;
pub const TemplateType_TEMPLATE_SLOPE17: TemplateType = 29;
pub const TemplateType_TEMPLATE_SLOPE18: TemplateType = 30;
pub const TemplateType_TEMPLATE_SLOPE19: TemplateType = 31;
pub const TemplateType_TEMPLATE_SLOPE20: TemplateType = 32;
pub const TemplateType_TEMPLATE_SLOPE21: TemplateType = 33;
pub const TemplateType_TEMPLATE_SLOPE22: TemplateType = 34;
pub const TemplateType_TEMPLATE_SLOPE23: TemplateType = 35;
pub const TemplateType_TEMPLATE_SLOPE24: TemplateType = 36;
pub const TemplateType_TEMPLATE_SLOPE25: TemplateType = 37;
pub const TemplateType_TEMPLATE_SLOPE26: TemplateType = 38;
pub const TemplateType_TEMPLATE_SLOPE27: TemplateType = 39;
pub const TemplateType_TEMPLATE_SLOPE28: TemplateType = 40;
pub const TemplateType_TEMPLATE_SLOPE29: TemplateType = 41;
pub const TemplateType_TEMPLATE_SLOPE30: TemplateType = 42;
pub const TemplateType_TEMPLATE_SLOPE31: TemplateType = 43;
pub const TemplateType_TEMPLATE_SLOPE32: TemplateType = 44;
pub const TemplateType_TEMPLATE_SLOPE33: TemplateType = 45;
pub const TemplateType_TEMPLATE_SLOPE34: TemplateType = 46;
pub const TemplateType_TEMPLATE_SLOPE35: TemplateType = 47;
pub const TemplateType_TEMPLATE_SLOPE36: TemplateType = 48;
pub const TemplateType_TEMPLATE_SLOPE37: TemplateType = 49;
pub const TemplateType_TEMPLATE_SLOPE38: TemplateType = 50;
pub const TemplateType_TEMPLATE_SHORE32: TemplateType = 51;
pub const TemplateType_TEMPLATE_SHORE33: TemplateType = 52;
pub const TemplateType_TEMPLATE_SHORE20: TemplateType = 53;
pub const TemplateType_TEMPLATE_SHORE21: TemplateType = 54;
pub const TemplateType_TEMPLATE_SHORE22: TemplateType = 55;
pub const TemplateType_TEMPLATE_SHORE23: TemplateType = 56;
pub const TemplateType_TEMPLATE_BRUSH1: TemplateType = 57;
pub const TemplateType_TEMPLATE_BRUSH2: TemplateType = 58;
pub const TemplateType_TEMPLATE_BRUSH3: TemplateType = 59;
pub const TemplateType_TEMPLATE_BRUSH4: TemplateType = 60;
pub const TemplateType_TEMPLATE_BRUSH5: TemplateType = 61;
pub const TemplateType_TEMPLATE_BRUSH6: TemplateType = 62;
pub const TemplateType_TEMPLATE_BRUSH7: TemplateType = 63;
pub const TemplateType_TEMPLATE_BRUSH8: TemplateType = 64;
pub const TemplateType_TEMPLATE_BRUSH9: TemplateType = 65;
pub const TemplateType_TEMPLATE_BRUSH10: TemplateType = 66;
pub const TemplateType_TEMPLATE_PATCH1: TemplateType = 67;
pub const TemplateType_TEMPLATE_PATCH2: TemplateType = 68;
pub const TemplateType_TEMPLATE_PATCH3: TemplateType = 69;
pub const TemplateType_TEMPLATE_PATCH4: TemplateType = 70;
pub const TemplateType_TEMPLATE_PATCH5: TemplateType = 71;
pub const TemplateType_TEMPLATE_PATCH6: TemplateType = 72;
pub const TemplateType_TEMPLATE_PATCH7: TemplateType = 73;
pub const TemplateType_TEMPLATE_PATCH8: TemplateType = 74;
pub const TemplateType_TEMPLATE_SHORE16: TemplateType = 75;
pub const TemplateType_TEMPLATE_SHORE17: TemplateType = 76;
pub const TemplateType_TEMPLATE_SHORE18: TemplateType = 77;
pub const TemplateType_TEMPLATE_SHORE19: TemplateType = 78;
pub const TemplateType_TEMPLATE_PATCH13: TemplateType = 79;
pub const TemplateType_TEMPLATE_PATCH14: TemplateType = 80;
pub const TemplateType_TEMPLATE_PATCH15: TemplateType = 81;
pub const TemplateType_TEMPLATE_BOULDER1: TemplateType = 82;
pub const TemplateType_TEMPLATE_BOULDER2: TemplateType = 83;
pub const TemplateType_TEMPLATE_BOULDER3: TemplateType = 84;
pub const TemplateType_TEMPLATE_BOULDER4: TemplateType = 85;
pub const TemplateType_TEMPLATE_BOULDER5: TemplateType = 86;
pub const TemplateType_TEMPLATE_BOULDER6: TemplateType = 87;
pub const TemplateType_TEMPLATE_SHORE6: TemplateType = 88;
pub const TemplateType_TEMPLATE_SHORE7: TemplateType = 89;
pub const TemplateType_TEMPLATE_SHORE8: TemplateType = 90;
pub const TemplateType_TEMPLATE_SHORE9: TemplateType = 91;
pub const TemplateType_TEMPLATE_SHORE10: TemplateType = 92;
pub const TemplateType_TEMPLATE_ROAD1: TemplateType = 93;
pub const TemplateType_TEMPLATE_ROAD2: TemplateType = 94;
pub const TemplateType_TEMPLATE_ROAD3: TemplateType = 95;
pub const TemplateType_TEMPLATE_ROAD4: TemplateType = 96;
pub const TemplateType_TEMPLATE_ROAD5: TemplateType = 97;
pub const TemplateType_TEMPLATE_ROAD6: TemplateType = 98;
pub const TemplateType_TEMPLATE_ROAD7: TemplateType = 99;
pub const TemplateType_TEMPLATE_ROAD8: TemplateType = 100;
pub const TemplateType_TEMPLATE_ROAD9: TemplateType = 101;
pub const TemplateType_TEMPLATE_ROAD10: TemplateType = 102;
pub const TemplateType_TEMPLATE_ROAD11: TemplateType = 103;
pub const TemplateType_TEMPLATE_ROAD12: TemplateType = 104;
pub const TemplateType_TEMPLATE_ROAD13: TemplateType = 105;
pub const TemplateType_TEMPLATE_ROAD14: TemplateType = 106;
pub const TemplateType_TEMPLATE_ROAD15: TemplateType = 107;
pub const TemplateType_TEMPLATE_ROAD16: TemplateType = 108;
pub const TemplateType_TEMPLATE_ROAD17: TemplateType = 109;
pub const TemplateType_TEMPLATE_ROAD18: TemplateType = 110;
pub const TemplateType_TEMPLATE_ROAD19: TemplateType = 111;
pub const TemplateType_TEMPLATE_ROAD20: TemplateType = 112;
pub const TemplateType_TEMPLATE_ROAD21: TemplateType = 113;
pub const TemplateType_TEMPLATE_ROAD22: TemplateType = 114;
pub const TemplateType_TEMPLATE_ROAD23: TemplateType = 115;
pub const TemplateType_TEMPLATE_ROAD24: TemplateType = 116;
pub const TemplateType_TEMPLATE_ROAD25: TemplateType = 117;
pub const TemplateType_TEMPLATE_ROAD26: TemplateType = 118;
pub const TemplateType_TEMPLATE_ROAD27: TemplateType = 119;
pub const TemplateType_TEMPLATE_ROAD28: TemplateType = 120;
pub const TemplateType_TEMPLATE_ROAD29: TemplateType = 121;
pub const TemplateType_TEMPLATE_ROAD30: TemplateType = 122;
pub const TemplateType_TEMPLATE_ROAD31: TemplateType = 123;
pub const TemplateType_TEMPLATE_ROAD32: TemplateType = 124;
pub const TemplateType_TEMPLATE_ROAD33: TemplateType = 125;
pub const TemplateType_TEMPLATE_ROAD34: TemplateType = 126;
pub const TemplateType_TEMPLATE_ROAD35: TemplateType = 127;
pub const TemplateType_TEMPLATE_ROAD36: TemplateType = 128;
pub const TemplateType_TEMPLATE_ROAD37: TemplateType = 129;
pub const TemplateType_TEMPLATE_ROAD38: TemplateType = 130;
pub const TemplateType_TEMPLATE_ROAD39: TemplateType = 131;
pub const TemplateType_TEMPLATE_ROAD40: TemplateType = 132;
pub const TemplateType_TEMPLATE_ROAD41: TemplateType = 133;
pub const TemplateType_TEMPLATE_ROAD42: TemplateType = 134;
pub const TemplateType_TEMPLATE_ROAD43: TemplateType = 135;
pub const TemplateType_TEMPLATE_RIVER1: TemplateType = 136;
pub const TemplateType_TEMPLATE_RIVER2: TemplateType = 137;
pub const TemplateType_TEMPLATE_RIVER3: TemplateType = 138;
pub const TemplateType_TEMPLATE_RIVER4: TemplateType = 139;
pub const TemplateType_TEMPLATE_RIVER5: TemplateType = 140;
pub const TemplateType_TEMPLATE_RIVER6: TemplateType = 141;
pub const TemplateType_TEMPLATE_RIVER7: TemplateType = 142;
pub const TemplateType_TEMPLATE_RIVER8: TemplateType = 143;
pub const TemplateType_TEMPLATE_RIVER9: TemplateType = 144;
pub const TemplateType_TEMPLATE_RIVER10: TemplateType = 145;
pub const TemplateType_TEMPLATE_RIVER11: TemplateType = 146;
pub const TemplateType_TEMPLATE_RIVER12: TemplateType = 147;
pub const TemplateType_TEMPLATE_RIVER13: TemplateType = 148;
pub const TemplateType_TEMPLATE_RIVER14: TemplateType = 149;
pub const TemplateType_TEMPLATE_RIVER15: TemplateType = 150;
pub const TemplateType_TEMPLATE_RIVER16: TemplateType = 151;
pub const TemplateType_TEMPLATE_RIVER17: TemplateType = 152;
pub const TemplateType_TEMPLATE_RIVER18: TemplateType = 153;
pub const TemplateType_TEMPLATE_RIVER19: TemplateType = 154;
pub const TemplateType_TEMPLATE_RIVER20: TemplateType = 155;
pub const TemplateType_TEMPLATE_RIVER21: TemplateType = 156;
pub const TemplateType_TEMPLATE_RIVER22: TemplateType = 157;
pub const TemplateType_TEMPLATE_RIVER23: TemplateType = 158;
pub const TemplateType_TEMPLATE_RIVER24: TemplateType = 159;
pub const TemplateType_TEMPLATE_RIVER25: TemplateType = 160;
pub const TemplateType_TEMPLATE_FORD1: TemplateType = 161;
pub const TemplateType_TEMPLATE_FORD2: TemplateType = 162;
pub const TemplateType_TEMPLATE_FALLS1: TemplateType = 163;
pub const TemplateType_TEMPLATE_FALLS2: TemplateType = 164;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 165;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 166;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 167;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 168;
pub const TemplateType_TEMPLATE_BRIDGE3: TemplateType = 169;
pub const TemplateType_TEMPLATE_BRIDGE3D: TemplateType = 170;
pub const TemplateType_TEMPLATE_BRIDGE4: TemplateType = 171;
pub const TemplateType_TEMPLATE_BRIDGE4D: TemplateType = 172;
pub const TemplateType_TEMPLATE_SHORE24: TemplateType = 173;
pub const TemplateType_TEMPLATE_SHORE25: TemplateType = 174;
pub const TemplateType_TEMPLATE_SHORE26: TemplateType = 175;
pub const TemplateType_TEMPLATE_SHORE27: TemplateType = 176;
pub const TemplateType_TEMPLATE_SHORE28: TemplateType = 177;
pub const TemplateType_TEMPLATE_SHORE29: TemplateType = 178;
pub const TemplateType_TEMPLATE_SHORE30: TemplateType = 179;
pub const TemplateType_TEMPLATE_SHORE31: TemplateType = 180;
pub const TemplateType_TEMPLATE_PATCH16: TemplateType = 181;
pub const TemplateType_TEMPLATE_PATCH17: TemplateType = 182;
pub const TemplateType_TEMPLATE_PATCH18: TemplateType = 183;
pub const TemplateType_TEMPLATE_PATCH19: TemplateType = 184;
pub const TemplateType_TEMPLATE_PATCH20: TemplateType = 185;
pub const TemplateType_TEMPLATE_SHORE34: TemplateType = 186;
pub const TemplateType_TEMPLATE_SHORE35: TemplateType = 187;
pub const TemplateType_TEMPLATE_SHORE36: TemplateType = 188;
pub const TemplateType_TEMPLATE_SHORE37: TemplateType = 189;
pub const TemplateType_TEMPLATE_SHORE38: TemplateType = 190;
pub const TemplateType_TEMPLATE_SHORE39: TemplateType = 191;
pub const TemplateType_TEMPLATE_SHORE40: TemplateType = 192;
pub const TemplateType_TEMPLATE_SHORE41: TemplateType = 193;
pub const TemplateType_TEMPLATE_SHORE42: TemplateType = 194;
pub const TemplateType_TEMPLATE_SHORE43: TemplateType = 195;
pub const TemplateType_TEMPLATE_SHORE44: TemplateType = 196;
pub const TemplateType_TEMPLATE_SHORE45: TemplateType = 197;
pub const TemplateType_TEMPLATE_SHORE46: TemplateType = 198;
pub const TemplateType_TEMPLATE_SHORE47: TemplateType = 199;
pub const TemplateType_TEMPLATE_SHORE48: TemplateType = 200;
pub const TemplateType_TEMPLATE_SHORE49: TemplateType = 201;
pub const TemplateType_TEMPLATE_SHORE50: TemplateType = 202;
pub const TemplateType_TEMPLATE_SHORE51: TemplateType = 203;
pub const TemplateType_TEMPLATE_SHORE52: TemplateType = 204;
pub const TemplateType_TEMPLATE_SHORE53: TemplateType = 205;
pub const TemplateType_TEMPLATE_SHORE54: TemplateType = 206;
pub const TemplateType_TEMPLATE_SHORE55: TemplateType = 207;
pub const TemplateType_TEMPLATE_SHORE56: TemplateType = 208;
pub const TemplateType_TEMPLATE_SHORE57: TemplateType = 209;
pub const TemplateType_TEMPLATE_SHORE58: TemplateType = 210;
pub const TemplateType_TEMPLATE_SHORE59: TemplateType = 211;
pub const TemplateType_TEMPLATE_SHORE60: TemplateType = 212;
pub const TemplateType_TEMPLATE_SHORE61: TemplateType = 213;
pub const TemplateType_TEMPLATE_SHORE62: TemplateType = 214;
pub const TemplateType_TEMPLATE_SHORE63: TemplateType = 215;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 216;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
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
pub unsafe fn Get_Icon_Set_Map_3(mut _a0: *const ::libc::c_void) -> *const ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CDATA_TD_MAP_2)).as_ptr()
        as *const ::libc::c_void);
}
pub unsafe fn Mem_Copy_4(
    mut source: *const ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut count: u32,
) {
    {
        let mut __tmp_0 = { (count as usize) };
        if __tmp_0 != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, __tmp_0)
        }
        dest
    };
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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TemplateClass {
    pub Type: TemplateType,
    pub Cell: i16,
}
impl TemplateClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(pos);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CdataTdCreateCalls_7)) < (64)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CdataTdCreateType_8))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CdataTdCreateCalls_7)) as usize] =
                (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CdataTdCreateCell_9))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut CdataTdCreateCalls_7)) as usize] =
                (pos as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CdataTdCreateCalls_7)).postfix_inc();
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
            strncpy_10(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name_String(this: *const Self) -> *const libc::c_char {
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
pub struct TemplateTypeClass {
    pub Type: TemplateType,
    pub Theater: u8,
    pub Land: LandType,
    pub FullName: i32,
    pub Width: u8,
    pub Height: u8,
    pub AltLand: LandType,
    pub AltIcons: *const libc::c_char,
}
impl TemplateTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut iconset: TemplateType,
        mut theater: i32,
        mut ininame: *const libc::c_char,
        mut fullname: i32,
        mut land: LandType,
        mut width: i32,
        mut height: i32,
        mut altland: LandType,
        mut alticons: *const libc::c_char,
    ) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Theater).write(0_u8);
        (&raw mut (*this).Land).write(0_u8);
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).Width).write(0_u8);
        (&raw mut (*this).Height).write(0_u8);
        (&raw mut (*this).AltLand).write(0_u8);
        (&raw mut (*this).AltIcons).write(std::ptr::null());
        (*this).Theater = (theater as u8);
        (*this).AltIcons = alticons;
        (*this).AltLand = altland;
        (*this).Type = iconset;
        (*this).Land = land;
        (*this).Width = (width as u8);
        (*this).Height = (height as u8);
    }
    pub unsafe fn As_Reference(mut type_: TemplateType) -> *const TemplateTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_11))[(type_) as usize]);
    }
}
pub static mut _slope00000001_12: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(7 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut _slope000000101_13: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (6 as libc::c_char),
            (8 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope00000011_14: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (6 as libc::c_char),
            (7 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope0000001_15: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(6 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut _slope000001001_16: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (5 as libc::c_char),
            (8 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope000001_17: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(5 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut _slope000101_18: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (3 as libc::c_char),
            (5 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope00011010000100000001000011_19: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (3 as libc::c_char),
            (4 as libc::c_char),
            (6 as libc::c_char),
            (11 as libc::c_char),
            (19 as libc::c_char),
            (25 as libc::c_char),
            (25 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope00011010010100100001000011_20: std::cell::LazyCell<[libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (3 as libc::c_char),
            (4 as libc::c_char),
            (6 as libc::c_char),
            (9 as libc::c_char),
            (11 as libc::c_char),
            (14 as libc::c_char),
            (19 as libc::c_char),
            (24 as libc::c_char),
            (25 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope0001_21: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(3 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut _slope001001001_22: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (2 as libc::c_char),
            (5 as libc::c_char),
            (8 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope00110000000011_23: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (2 as libc::c_char),
            (3 as libc::c_char),
            (12 as libc::c_char),
            (13 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope00110010010011_24: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (2 as libc::c_char),
            (3 as libc::c_char),
            (6 as libc::c_char),
            (9 as libc::c_char),
            (12 as libc::c_char),
            (13 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope001111001_25: std::cell::LazyCell<[libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (2 as libc::c_char),
            (3 as libc::c_char),
            (4 as libc::c_char),
            (5 as libc::c_char),
            (8 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope0011_26: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (2 as libc::c_char),
            (3 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope001_27: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(2 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut _slope01000000000000000000001_28: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (1 as libc::c_char),
            (22 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope01000000100000010000001_29: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (1 as libc::c_char),
            (8 as libc::c_char),
            (15 as libc::c_char),
            (22 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope0111_30: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (1 as libc::c_char),
            (2 as libc::c_char),
            (3 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope01_31: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(1 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut _slope1001001_32: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (3 as libc::c_char),
            (6 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope1001_33: std::cell::LazyCell<[libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (3 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope1100000000000000001100011_34: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (18 as libc::c_char),
            (19 as libc::c_char),
            (23 as libc::c_char),
            (24 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope1100001000001000001100011_35: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (6 as libc::c_char),
            (12 as libc::c_char),
            (18 as libc::c_char),
            (19 as libc::c_char),
            (23 as libc::c_char),
            (24 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope1101101_36: std::cell::LazyCell<[libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (3 as libc::c_char),
            (4 as libc::c_char),
            (6 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope1101_37: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (3 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope111_38: std::cell::LazyCell<[libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope111010011_39: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (4 as libc::c_char),
            (7 as libc::c_char),
            (8 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope11101_40: std::cell::LazyCell<[libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (4 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope111111011_41: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (3 as libc::c_char),
            (4 as libc::c_char),
            (5 as libc::c_char),
            (7 as libc::c_char),
            (8 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope11111111_42: std::cell::LazyCell<[libc::c_char; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (3 as libc::c_char),
            (4 as libc::c_char),
            (5 as libc::c_char),
            (6 as libc::c_char),
            (7 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope111111_43: std::cell::LazyCell<[libc::c_char; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (0 as libc::c_char),
            (1 as libc::c_char),
            (2 as libc::c_char),
            (3 as libc::c_char),
            (4 as libc::c_char),
            (5 as libc::c_char),
            (-1_i32 as libc::c_char),
        ]
    });
pub static mut _slope1_44: std::cell::LazyCell<[libc::c_char; 2]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char), (-1_i32 as libc::c_char)] });
pub static mut Empty_45: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_CLEAR1,
                (((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_JUNGLE as i32))),
                c"CLEAR1".as_ptr(),
                45,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Clear_46: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_CLEAR1,
                (((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_JUNGLE as i32))),
                c"CLEAR1".as_ptr(),
                45,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road1_47: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD1,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D01".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road2_48: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD2,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D02".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road3_49: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD3,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D03".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                1,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road4_50: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD4,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D04".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road5_51: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD5,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D05".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                4,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road6_52: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD6,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D06".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road7_53: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD7,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D07".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road8_54: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD8,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D08".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road9_55: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD9,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D09".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road10_56: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD10,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D10".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                4,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road11_57: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD11,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D11".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road12_58: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD12,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D12".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road13_59: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD13,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D13".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road14_60: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD14,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D14".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road15_61: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD15,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D15".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road16_62: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD16,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D16".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road17_63: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD17,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D17".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road18_64: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD18,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D18".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road19_65: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD19,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D19".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road20_66: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD20,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D20".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road21_67: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD21,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D21".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road22_68: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD22,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D22".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road23_69: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD23,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D23".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road24_70: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD24,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D24".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road25_71: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD25,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D25".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road26_72: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD26,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D26".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road27_73: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD27,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D27".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road28_74: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD28,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D28".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road29_75: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD29,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D29".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road30_76: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD30,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D30".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road31_77: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD31,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D31".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road32_78: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD32,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D32".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road33_79: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD33,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D33".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road34_80: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD34,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D34".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road35_81: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD35,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D35".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road36_82: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD36,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D36".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road37_83: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD37,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D37".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road38_84: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD38,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D38".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road39_85: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD39,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D39".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road40_86: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD40,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D40".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road41_87: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD41,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D41".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road42_88: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD42,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D42".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Road43_89: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_ROAD43,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"D43".as_ptr(),
                47,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Water_90: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WATER,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"W1".as_ptr(),
                46,
                LandType_LAND_WATER,
                1,
                1,
                LandType_LAND_WATER,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Water2_91: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_WATER2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"W2".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_WATER,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore1_92: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH1".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope111111_43)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore2_93: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH2".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope111_38)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore3_94: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH3".as_ptr(),
                46,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_WATER,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore4_95: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE4,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH4".as_ptr(),
                46,
                LandType_LAND_ROCK,
                2,
                1,
                LandType_LAND_WATER,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore5_96: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE5,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH5".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope111111_43)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore6_97: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE6,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH6".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope111111_43)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore7_98: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE7,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH7".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore8_99: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE8,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH8".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope11111111_42)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore9_100: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE9,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH9".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope111111011_41)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore10_101: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE10,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH10".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore11_102: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE11,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH11".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1001_33)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore12_103: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE12,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH12".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000001001_16)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore13_104: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE13,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH13".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope0000001_15)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore14_105: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE14,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH14".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope00000011_14)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore15_106: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE15,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH15".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                3,
                LandType_LAND_BEACH,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000000101_13)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore16_107: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE16,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"SH16".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore17_108: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE17,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"SH17".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_WATER,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore18_109: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE18,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"SH18".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_WATER,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore19_110: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE19,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH19".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore20_111: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE20,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH20".as_ptr(),
                46,
                LandType_LAND_ROCK,
                4,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore21_112: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE21,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH21".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore22_113: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE22,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH22".as_ptr(),
                46,
                LandType_LAND_ROCK,
                6,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore23_114: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE23,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH23".as_ptr(),
                46,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore24_115: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE24,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH24".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000001_17)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore25_116: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE25,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH25".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope0001_21)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore26_117: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE26,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH26".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore27_118: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE27,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH27".as_ptr(),
                46,
                LandType_LAND_ROCK,
                4,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore28_119: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE28,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH28".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore29_120: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE29,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH29".as_ptr(),
                46,
                LandType_LAND_ROCK,
                6,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope00000001_12)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore30_121: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE30,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH30".as_ptr(),
                46,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore31_122: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE31,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH31".as_ptr(),
                46,
                LandType_LAND_ROCK,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore32_123: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE32,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32))),
                c"SH32".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_WATER,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore33_124: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE33,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32))),
                c"SH33".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_WATER,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope001_27)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore34_125: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE34,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32))),
                c"SH34".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_WATER,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope001001001_22)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore35_126: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE35,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_WINTER as i32))),
                c"SH35".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_WATER,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1001001_32)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore36_127: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE36,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH36".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore37_128: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE37,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH37".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore38_129: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE38,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH38".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore39_130: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE39,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH39".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore40_131: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE40,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH40".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore41_132: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE41,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH41".as_ptr(),
                46,
                LandType_LAND_CLEAR,
                3,
                3,
                LandType_LAND_WATER,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1101101_36)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore42_133: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE42,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH42".as_ptr(),
                46,
                LandType_LAND_WATER,
                1,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore43_134: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE43,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH43".as_ptr(),
                46,
                LandType_LAND_WATER,
                1,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore44_135: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE44,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH44".as_ptr(),
                46,
                LandType_LAND_WATER,
                1,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore45_136: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE45,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH45".as_ptr(),
                46,
                LandType_LAND_WATER,
                1,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore46_137: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE46,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH46".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1101_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore47_138: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE47,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH47".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore48_139: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE48,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH48".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore49_140: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE49,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH49".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore50_141: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE50,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH50".as_ptr(),
                46,
                LandType_LAND_WATER,
                4,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope00000001_12)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore51_142: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE51,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH51".as_ptr(),
                46,
                LandType_LAND_WATER,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore52_143: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE52,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH52".as_ptr(),
                46,
                LandType_LAND_WATER,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore53_144: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE53,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH53".as_ptr(),
                46,
                LandType_LAND_WATER,
                4,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope11101_40)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore54_145: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE54,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH54".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore55_146: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE55,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH55".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope001_27)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore56_147: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE56,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH56".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore57_148: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE57,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH57".as_ptr(),
                46,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore58_149: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE58,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH58".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore59_150: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE59,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH59".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore60_151: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE60,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH60".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000101_18)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore61_152: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE61,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH61".as_ptr(),
                46,
                LandType_LAND_WATER,
                2,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Shore62_153: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE62,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH62".as_ptr(),
                46,
                LandType_LAND_WATER,
                6,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Shore63_154: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SHORE63,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"SH63".as_ptr(),
                46,
                LandType_LAND_WATER,
                4,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boulder1_155: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER1,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"B1".as_ptr(),
                49,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boulder2_156: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER2,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"B2".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boulder3_157: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"B3".as_ptr(),
                49,
                LandType_LAND_ROCK,
                3,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boulder4_158: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER4,
                ((1) << (TheaterType_THEATER_TEMPERATE as i32)),
                c"B4".as_ptr(),
                49,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boulder5_159: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER5,
                ((1) << (TheaterType_THEATER_TEMPERATE as i32)),
                c"B5".as_ptr(),
                49,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boulder6_160: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BOULDER6,
                ((1) << (TheaterType_THEATER_TEMPERATE as i32)),
                c"B6".as_ptr(),
                49,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope1_161: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE1,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S01".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope001_27)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope2_162: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE2,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S02".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope3_163: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE3,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S03".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope4_164: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE4,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S04".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope5_165: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE5,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S05".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope6_166: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE6,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S06".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope7_167: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE7,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S07".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope8_168: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE8,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S08".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope9_169: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE9,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S09".as_ptr(),
                49,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope0001_21)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope10_170: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE10,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S10".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope11_171: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE11,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S11".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope12_172: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE12,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S12".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope13_173: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE13,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S13".as_ptr(),
                49,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000001_17)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope14_174: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE14,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S14".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope0111_30)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope15_175: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE15,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S15".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope16_176: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE16,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S16".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope17_177: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE17,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S17".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope18_178: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE18,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S18".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope19_179: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE19,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S19".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope20_180: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE20,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S20".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000001_17)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope21_181: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE21,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S21".as_ptr(),
                49,
                LandType_LAND_ROCK,
                1,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope22_182: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE22,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S22".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope23_183: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE23,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S23".as_ptr(),
                49,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope000001_17)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope24_184: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE24,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S24".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope25_185: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE25,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S25".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope26_186: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE26,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S26".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope27_187: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE27,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S27".as_ptr(),
                49,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope0011_26)).as_ptr(),
            );
            __v
        }
    });
pub static mut Slope28_188: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE28,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S28".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope29_189: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE29,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S29".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope30_190: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE30,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S30".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope31_191: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE31,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S31".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope32_192: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE32,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S32".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope33_193: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE33,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S33".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope34_194: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE34,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S34".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope35_195: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE35,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S35".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope36_196: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE36,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S36".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope37_197: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE37,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S37".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Slope38_198: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_SLOPE38,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"S38".as_ptr(),
                49,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush1_199: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH1,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR1".as_ptr(),
                50,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush2_200: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH2,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR2".as_ptr(),
                50,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush3_201: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH3,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR3".as_ptr(),
                50,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush4_202: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH4,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR4".as_ptr(),
                50,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush5_203: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH5,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR5".as_ptr(),
                50,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush6_204: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH6,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR6".as_ptr(),
                50,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush7_205: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH7,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR7".as_ptr(),
                50,
                LandType_LAND_ROCK,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush8_206: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH8,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR8".as_ptr(),
                50,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush9_207: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH9,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR9".as_ptr(),
                50,
                LandType_LAND_ROCK,
                3,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Brush10_208: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRUSH10,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BR10".as_ptr(),
                50,
                LandType_LAND_ROCK,
                2,
                1,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch1_209: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"P01".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch2_210: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"P02".as_ptr(),
                51,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch3_211: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH3,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"P03".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch4_212: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH4,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"P04".as_ptr(),
                51,
                LandType_LAND_ROCK,
                1,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch5_213: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH5,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"P05".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch6_214: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH6,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"P06".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                6,
                4,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch7_215: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH7,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"P07".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                4,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch8_216: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH8,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32)))
                    | ((1) << (TheaterType_THEATER_DESERT as i32))),
                c"P08".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch13_217: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH13,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"P13".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch14_218: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH14,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"P14".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                2,
                1,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch15_219: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH15,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"P15".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                4,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch16_220: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH16,
                ((1) << (TheaterType_THEATER_WINTER as i32)),
                c"P16".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                2,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch17_221: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH17,
                ((1) << (TheaterType_THEATER_WINTER as i32)),
                c"P17".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                4,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch18_222: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH18,
                ((1) << (TheaterType_THEATER_WINTER as i32)),
                c"P18".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch19_223: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH19,
                ((1) << (TheaterType_THEATER_WINTER as i32)),
                c"P19".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Patch20_224: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_PATCH20,
                ((1) << (TheaterType_THEATER_WINTER as i32)),
                c"P20".as_ptr(),
                51,
                LandType_LAND_CLEAR,
                4,
                3,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River1_225: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV01".as_ptr(),
                52,
                LandType_LAND_WATER,
                5,
                4,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River2_226: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV02".as_ptr(),
                52,
                LandType_LAND_WATER,
                5,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River3_227: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER3,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV03".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope00000001_12)).as_ptr(),
            );
            __v
        }
    });
pub static mut River4_228: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER4,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV04".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River5_229: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER5,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV05".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River6_230: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER6,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV06".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River7_231: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER7,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV07".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River8_232: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER8,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV08".as_ptr(),
                52,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River9_233: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER9,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV09".as_ptr(),
                52,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River10_234: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER10,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV10".as_ptr(),
                52,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River11_235: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER11,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV11".as_ptr(),
                52,
                LandType_LAND_WATER,
                2,
                2,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River12_236: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER12,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV12".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                4,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River13_237: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER13,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"RV13".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River14_238: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER14,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV14".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River15_239: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER15,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV15".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River16_240: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER16,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV16".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                4,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River17_241: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER17,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV17".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                5,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River18_242: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER18,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV18".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River19_243: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER19,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV19".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River20_244: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER20,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV20".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                8,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River21_245: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER21,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV21".as_ptr(),
                52,
                LandType_LAND_WATER,
                5,
                8,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River22_246: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER22,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV22".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River23_247: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER23,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV23".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River24_248: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER24,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV24".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut River25_249: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_RIVER25,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"RV25".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_ROCK,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Ford1_250: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FORD1,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"FORD1".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope001111001_25)).as_ptr(),
            );
            __v
        }
    });
pub static mut Ford2_251: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FORD2,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"FORD2".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope111010011_39)).as_ptr(),
            );
            __v
        }
    });
pub static mut Falls1_252: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FALLS1,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"FALLS1".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                3,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope1_44)).as_ptr(),
            );
            __v
        }
    });
pub static mut Falls2_253: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_FALLS2,
                ((((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_DESERT as i32)))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"FALLS2".as_ptr(),
                52,
                LandType_LAND_WATER,
                3,
                2,
                LandType_LAND_CLEAR,
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Bridge1_254: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE1,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"BRIDGE1".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope00110010010011_24)).as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge1d_255: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE1D,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"BRIDGE1D".as_ptr(),
                52,
                LandType_LAND_WATER,
                4,
                4,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope00110000000011_23)).as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge2_256: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE2,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"BRIDGE2".as_ptr(),
                52,
                LandType_LAND_WATER,
                5,
                5,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut _slope1100001000001000001100011_35,
                ))
                .as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge2d_257: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE2D,
                (((1) << (TheaterType_THEATER_WINTER as i32))
                    | ((1) << (TheaterType_THEATER_TEMPERATE as i32))),
                c"BRIDGE2D".as_ptr(),
                52,
                LandType_LAND_WATER,
                5,
                5,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut _slope1100000000000000001100011_34,
                ))
                .as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge3_258: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE3,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BRIDGE3".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                5,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut _slope00011010010100100001000011_20,
                ))
                .as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge3d_259: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE3D,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BRIDGE3D".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                5,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut _slope00011010000100000001000011_19,
                ))
                .as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge4_260: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE4,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BRIDGE4".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                4,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01000000100000010000001_29))
                    .as_ptr(),
            );
            __v
        }
    });
pub static mut Bridge4d_261: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            TemplateTypeClass::construct(
                &raw mut __v,
                TemplateType_TEMPLATE_BRIDGE4D,
                ((1) << (TheaterType_THEATER_DESERT as i32)),
                c"BRIDGE4D".as_ptr(),
                52,
                LandType_LAND_WATER,
                6,
                4,
                LandType_LAND_CLEAR,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _slope01000000000000000000001_28))
                    .as_ptr(),
            );
            __v
        }
    });
static mut Pointers_11: std::cell::LazyCell<[*const TemplateTypeClass; 216]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Clear_46))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Water_90))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Water2_91))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore1_92))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore2_93))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore3_94))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore4_95))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore5_96))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore11_102))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore12_103))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore13_104))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore14_105))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore15_106))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope1_161))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope2_162))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope3_163))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope4_164))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope5_165))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope6_166))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope7_167))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope8_168))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope9_169))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope10_170))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope11_171))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope12_172))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope13_173))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope14_174))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope15_175))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope16_176))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope17_177))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope18_178))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope19_179))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope20_180))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope21_181))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope22_182))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope23_183))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope24_184))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope25_185))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope26_186))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope27_187))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope28_188))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope29_189))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope30_190))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope31_191))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope32_192))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope33_193))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope34_194))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope35_195))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope36_196))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope37_197))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Slope38_198))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore32_123))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore33_124))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore20_111))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore21_112))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore22_113))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore23_114))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush1_199))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush2_200))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush3_201))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush4_202))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush5_203))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush6_204))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush7_205))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush8_206))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush9_207))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brush10_208))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch1_209))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch2_210))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch3_211))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch4_212))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch5_213))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch6_214))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch7_215))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch8_216))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore16_107))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore17_108))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore18_109))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore19_110))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch13_217))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch14_218))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch15_219))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder1_155))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder2_156))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder3_157))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder4_158))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder5_159))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Boulder6_160))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore6_97))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore7_98))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore8_99))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore9_100))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore10_101))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road1_47))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road2_48))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road3_49))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road4_50))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road5_51))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road6_52))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road7_53))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road8_54))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road9_55))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road10_56))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road11_57))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road12_58))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road13_59))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road14_60))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road15_61))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road16_62))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road17_63))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road18_64))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road19_65))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road20_66))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road21_67))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road22_68))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road23_69))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road24_70))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road25_71))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road26_72))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road27_73))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road28_74))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road29_75))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road30_76))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road31_77))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road32_78))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road33_79))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road34_80))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road35_81))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road36_82))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road37_83))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road38_84))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road39_85))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road40_86))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road41_87))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road42_88))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road43_89))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River1_225))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River2_226))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River3_227))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River4_228))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River5_229))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River6_230))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River7_231))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River8_232))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River9_233))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River10_234))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River11_235))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River12_236))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River13_237))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River14_238))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River15_239))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River16_240))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River17_241))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River18_242))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River19_243))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River20_244))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River21_245))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River22_246))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River23_247))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River24_248))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut River25_249))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Ford1_250))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Ford2_251))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Falls1_252))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Falls2_253))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1_254))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge1d_255))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2_256))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge2d_257))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3_258))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge3d_259))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge4_260))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bridge4d_261))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore24_115))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore25_116))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore26_117))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore27_118))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore28_119))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore29_120))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore30_121))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore31_122))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch16_220))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch17_221))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch18_222))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch19_223))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Patch20_224))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore34_125))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore35_126))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore36_127))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore37_128))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore38_129))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore39_130))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore40_131))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore41_132))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore42_133))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore43_134))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore44_135))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore45_136))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore46_137))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore47_138))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore48_139))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore49_140))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore50_141))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore51_142))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore52_143))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore53_144))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore54_145))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore55_146))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore56_147))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore57_148))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore58_149))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore59_150))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore60_151))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore61_152))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore62_153))
                as *const TemplateTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Shore63_154))
                as *const TemplateTypeClass),
        ]
    });
impl TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> TemplateType {
        if !(name).is_null() {
            {
                let mut index: TemplateType = TemplateType_TEMPLATE_FIRST;
                'loop_: while ((index as i32) < (TemplateType_TEMPLATE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_262(
                                (*(unsafe { TemplateTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_ptr(),
                                name,
                            )
                        }) == (0))
                        {
                            return (index);
                        }
                    }
                    index = (((index as i32) + (1)) as TemplateType);
                }
            }
        }
        return (TemplateType_TEMPLATE_NONE);
    }
}
impl TemplateTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut map: [u8; 104] = [0_u8; 104];
        let mut ptr: *mut i16 = std::ptr::null_mut();
        let mut index: i32 = 0_i32;
        (unsafe {
            let _source: *const ::libc::c_void =
                (unsafe { Get_Icon_Set_Map_3((unsafe { ObjectTypeClass::Get_Image_Data(this) })) });
            let _count: u32 = ((((*this).Width as i32) * ((*this).Height as i32)) as u32);
            Mem_Copy_4(_source, (map.as_mut_ptr() as *mut ::libc::c_void), _count)
        });
        ptr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_263))[(0) as usize]
            as *mut i16);
        index = 0;
        'loop_: while ((index) < (((*this).Width as i32) * ((*this).Height as i32))) {
            'for_body: {
                if ((map[(index) as usize] as i32) != (255)) {
                    (*ptr.postfix_inc()) = ((((index) % ((*this).Width as i32))
                        + (((index) / ((*this).Width as i32)) * (64)))
                        as i16);
                }
            }
            index.postfix_inc();
        }
        (*ptr) = 32767_i16;
        return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_263))[(0) as usize]
            as *mut i16) as *mut i16 as *const i16);
    }
}
static mut _occupy_263: std::cell::LazyCell<[i16; 109]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 109] });
impl TemplateTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        let mut ptr: *const ::libc::c_void = std::ptr::null();
        {
            let mut index: TemplateType = TemplateType_TEMPLATE_FIRST;
            'loop_: while ((index as i32) < (TemplateType_TEMPLATE_COUNT as i32)) {
                'for_body: {
                    let tplate: *const TemplateTypeClass =
                        (unsafe { TemplateTypeClass::As_Reference(index) });
                    (*(&raw const (*tplate).ImageData).cast_mut()) = std::ptr::null();
                    if ((((*tplate).Theater as i32) & ((1) << (theater as i32))) != 0) {
                        (unsafe {
                            _makepath_5(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (*tplate).IniName.as_ptr(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_0))
                                    [(theater) as usize]
                                    .Suffix
                                    .as_ptr(),
                            )
                        });
                        ptr = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
                        (*(&raw const (*tplate).ImageData).cast_mut()) = ptr;
                    }
                }
                index = (((index as i32) + (1)) as TemplateType);
            }
        }
    }
}
impl TemplateTypeClass {
    pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut TemplateClass = Box::leak(Box::new(<TemplateClass>::zero_init()));
            TemplateClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
impl TemplateTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut TemplateClass = Box::leak(Box::new(<TemplateClass>::zero_init()));
            TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p
        });
    }
}
impl TemplateTypeClass {
    pub unsafe fn One_Time() {}
}
pub static mut Theaters_0: std::cell::LazyCell<[TheaterDataType; 4]> =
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
pub static mut LastTheater_1: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut CDATA_TD_MAP_2: std::cell::LazyCell<[u8; 104]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 104] });
pub static mut CdataTdCreateCalls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CdataTdCreateType_8: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
pub static mut CdataTdCreateCell_9: std::cell::LazyCell<[i32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 64] });
pub unsafe fn stricmp_262(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a.postfix_inc()) as u8);
        let mut cb: u8 = ((*b.postfix_inc()) as u8);
        if ((ca as i32) >= (('A' as libc::c_char) as i32))
            && ((ca as i32) <= (('Z' as libc::c_char) as i32))
        {
            ca = (((ca as i32) + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                as u8);
        }
        if ((cb as i32) >= (('A' as libc::c_char) as i32))
            && ((cb as i32) <= (('Z' as libc::c_char) as i32))
        {
            cb = (((cb as i32) + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                as u8);
        }
        if ((ca as i32) != (cb as i32)) {
            return ((ca as i32) - (cb as i32));
        }
        if ((ca as i32) == (0)) {
            return 0;
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _slope00000001_12);
    std::cell::LazyCell::force(&*&raw const _slope000000101_13);
    std::cell::LazyCell::force(&*&raw const _slope00000011_14);
    std::cell::LazyCell::force(&*&raw const _slope0000001_15);
    std::cell::LazyCell::force(&*&raw const _slope000001001_16);
    std::cell::LazyCell::force(&*&raw const _slope000001_17);
    std::cell::LazyCell::force(&*&raw const _slope000101_18);
    std::cell::LazyCell::force(&*&raw const _slope00011010000100000001000011_19);
    std::cell::LazyCell::force(&*&raw const _slope00011010010100100001000011_20);
    std::cell::LazyCell::force(&*&raw const _slope0001_21);
    std::cell::LazyCell::force(&*&raw const _slope001001001_22);
    std::cell::LazyCell::force(&*&raw const _slope00110000000011_23);
    std::cell::LazyCell::force(&*&raw const _slope00110010010011_24);
    std::cell::LazyCell::force(&*&raw const _slope001111001_25);
    std::cell::LazyCell::force(&*&raw const _slope0011_26);
    std::cell::LazyCell::force(&*&raw const _slope001_27);
    std::cell::LazyCell::force(&*&raw const _slope01000000000000000000001_28);
    std::cell::LazyCell::force(&*&raw const _slope01000000100000010000001_29);
    std::cell::LazyCell::force(&*&raw const _slope0111_30);
    std::cell::LazyCell::force(&*&raw const _slope01_31);
    std::cell::LazyCell::force(&*&raw const _slope1001001_32);
    std::cell::LazyCell::force(&*&raw const _slope1001_33);
    std::cell::LazyCell::force(&*&raw const _slope1100000000000000001100011_34);
    std::cell::LazyCell::force(&*&raw const _slope1100001000001000001100011_35);
    std::cell::LazyCell::force(&*&raw const _slope1101101_36);
    std::cell::LazyCell::force(&*&raw const _slope1101_37);
    std::cell::LazyCell::force(&*&raw const _slope111_38);
    std::cell::LazyCell::force(&*&raw const _slope111010011_39);
    std::cell::LazyCell::force(&*&raw const _slope11101_40);
    std::cell::LazyCell::force(&*&raw const _slope111111011_41);
    std::cell::LazyCell::force(&*&raw const _slope11111111_42);
    std::cell::LazyCell::force(&*&raw const _slope111111_43);
    std::cell::LazyCell::force(&*&raw const _slope1_44);
    std::cell::LazyCell::force(&*&raw const Empty_45);
    std::cell::LazyCell::force(&*&raw const Clear_46);
    std::cell::LazyCell::force(&*&raw const Road1_47);
    std::cell::LazyCell::force(&*&raw const Road2_48);
    std::cell::LazyCell::force(&*&raw const Road3_49);
    std::cell::LazyCell::force(&*&raw const Road4_50);
    std::cell::LazyCell::force(&*&raw const Road5_51);
    std::cell::LazyCell::force(&*&raw const Road6_52);
    std::cell::LazyCell::force(&*&raw const Road7_53);
    std::cell::LazyCell::force(&*&raw const Road8_54);
    std::cell::LazyCell::force(&*&raw const Road9_55);
    std::cell::LazyCell::force(&*&raw const Road10_56);
    std::cell::LazyCell::force(&*&raw const Road11_57);
    std::cell::LazyCell::force(&*&raw const Road12_58);
    std::cell::LazyCell::force(&*&raw const Road13_59);
    std::cell::LazyCell::force(&*&raw const Road14_60);
    std::cell::LazyCell::force(&*&raw const Road15_61);
    std::cell::LazyCell::force(&*&raw const Road16_62);
    std::cell::LazyCell::force(&*&raw const Road17_63);
    std::cell::LazyCell::force(&*&raw const Road18_64);
    std::cell::LazyCell::force(&*&raw const Road19_65);
    std::cell::LazyCell::force(&*&raw const Road20_66);
    std::cell::LazyCell::force(&*&raw const Road21_67);
    std::cell::LazyCell::force(&*&raw const Road22_68);
    std::cell::LazyCell::force(&*&raw const Road23_69);
    std::cell::LazyCell::force(&*&raw const Road24_70);
    std::cell::LazyCell::force(&*&raw const Road25_71);
    std::cell::LazyCell::force(&*&raw const Road26_72);
    std::cell::LazyCell::force(&*&raw const Road27_73);
    std::cell::LazyCell::force(&*&raw const Road28_74);
    std::cell::LazyCell::force(&*&raw const Road29_75);
    std::cell::LazyCell::force(&*&raw const Road30_76);
    std::cell::LazyCell::force(&*&raw const Road31_77);
    std::cell::LazyCell::force(&*&raw const Road32_78);
    std::cell::LazyCell::force(&*&raw const Road33_79);
    std::cell::LazyCell::force(&*&raw const Road34_80);
    std::cell::LazyCell::force(&*&raw const Road35_81);
    std::cell::LazyCell::force(&*&raw const Road36_82);
    std::cell::LazyCell::force(&*&raw const Road37_83);
    std::cell::LazyCell::force(&*&raw const Road38_84);
    std::cell::LazyCell::force(&*&raw const Road39_85);
    std::cell::LazyCell::force(&*&raw const Road40_86);
    std::cell::LazyCell::force(&*&raw const Road41_87);
    std::cell::LazyCell::force(&*&raw const Road42_88);
    std::cell::LazyCell::force(&*&raw const Road43_89);
    std::cell::LazyCell::force(&*&raw const Water_90);
    std::cell::LazyCell::force(&*&raw const Water2_91);
    std::cell::LazyCell::force(&*&raw const Shore1_92);
    std::cell::LazyCell::force(&*&raw const Shore2_93);
    std::cell::LazyCell::force(&*&raw const Shore3_94);
    std::cell::LazyCell::force(&*&raw const Shore4_95);
    std::cell::LazyCell::force(&*&raw const Shore5_96);
    std::cell::LazyCell::force(&*&raw const Shore6_97);
    std::cell::LazyCell::force(&*&raw const Shore7_98);
    std::cell::LazyCell::force(&*&raw const Shore8_99);
    std::cell::LazyCell::force(&*&raw const Shore9_100);
    std::cell::LazyCell::force(&*&raw const Shore10_101);
    std::cell::LazyCell::force(&*&raw const Shore11_102);
    std::cell::LazyCell::force(&*&raw const Shore12_103);
    std::cell::LazyCell::force(&*&raw const Shore13_104);
    std::cell::LazyCell::force(&*&raw const Shore14_105);
    std::cell::LazyCell::force(&*&raw const Shore15_106);
    std::cell::LazyCell::force(&*&raw const Shore16_107);
    std::cell::LazyCell::force(&*&raw const Shore17_108);
    std::cell::LazyCell::force(&*&raw const Shore18_109);
    std::cell::LazyCell::force(&*&raw const Shore19_110);
    std::cell::LazyCell::force(&*&raw const Shore20_111);
    std::cell::LazyCell::force(&*&raw const Shore21_112);
    std::cell::LazyCell::force(&*&raw const Shore22_113);
    std::cell::LazyCell::force(&*&raw const Shore23_114);
    std::cell::LazyCell::force(&*&raw const Shore24_115);
    std::cell::LazyCell::force(&*&raw const Shore25_116);
    std::cell::LazyCell::force(&*&raw const Shore26_117);
    std::cell::LazyCell::force(&*&raw const Shore27_118);
    std::cell::LazyCell::force(&*&raw const Shore28_119);
    std::cell::LazyCell::force(&*&raw const Shore29_120);
    std::cell::LazyCell::force(&*&raw const Shore30_121);
    std::cell::LazyCell::force(&*&raw const Shore31_122);
    std::cell::LazyCell::force(&*&raw const Shore32_123);
    std::cell::LazyCell::force(&*&raw const Shore33_124);
    std::cell::LazyCell::force(&*&raw const Shore34_125);
    std::cell::LazyCell::force(&*&raw const Shore35_126);
    std::cell::LazyCell::force(&*&raw const Shore36_127);
    std::cell::LazyCell::force(&*&raw const Shore37_128);
    std::cell::LazyCell::force(&*&raw const Shore38_129);
    std::cell::LazyCell::force(&*&raw const Shore39_130);
    std::cell::LazyCell::force(&*&raw const Shore40_131);
    std::cell::LazyCell::force(&*&raw const Shore41_132);
    std::cell::LazyCell::force(&*&raw const Shore42_133);
    std::cell::LazyCell::force(&*&raw const Shore43_134);
    std::cell::LazyCell::force(&*&raw const Shore44_135);
    std::cell::LazyCell::force(&*&raw const Shore45_136);
    std::cell::LazyCell::force(&*&raw const Shore46_137);
    std::cell::LazyCell::force(&*&raw const Shore47_138);
    std::cell::LazyCell::force(&*&raw const Shore48_139);
    std::cell::LazyCell::force(&*&raw const Shore49_140);
    std::cell::LazyCell::force(&*&raw const Shore50_141);
    std::cell::LazyCell::force(&*&raw const Shore51_142);
    std::cell::LazyCell::force(&*&raw const Shore52_143);
    std::cell::LazyCell::force(&*&raw const Shore53_144);
    std::cell::LazyCell::force(&*&raw const Shore54_145);
    std::cell::LazyCell::force(&*&raw const Shore55_146);
    std::cell::LazyCell::force(&*&raw const Shore56_147);
    std::cell::LazyCell::force(&*&raw const Shore57_148);
    std::cell::LazyCell::force(&*&raw const Shore58_149);
    std::cell::LazyCell::force(&*&raw const Shore59_150);
    std::cell::LazyCell::force(&*&raw const Shore60_151);
    std::cell::LazyCell::force(&*&raw const Shore61_152);
    std::cell::LazyCell::force(&*&raw const Shore62_153);
    std::cell::LazyCell::force(&*&raw const Shore63_154);
    std::cell::LazyCell::force(&*&raw const Boulder1_155);
    std::cell::LazyCell::force(&*&raw const Boulder2_156);
    std::cell::LazyCell::force(&*&raw const Boulder3_157);
    std::cell::LazyCell::force(&*&raw const Boulder4_158);
    std::cell::LazyCell::force(&*&raw const Boulder5_159);
    std::cell::LazyCell::force(&*&raw const Boulder6_160);
    std::cell::LazyCell::force(&*&raw const Slope1_161);
    std::cell::LazyCell::force(&*&raw const Slope2_162);
    std::cell::LazyCell::force(&*&raw const Slope3_163);
    std::cell::LazyCell::force(&*&raw const Slope4_164);
    std::cell::LazyCell::force(&*&raw const Slope5_165);
    std::cell::LazyCell::force(&*&raw const Slope6_166);
    std::cell::LazyCell::force(&*&raw const Slope7_167);
    std::cell::LazyCell::force(&*&raw const Slope8_168);
    std::cell::LazyCell::force(&*&raw const Slope9_169);
    std::cell::LazyCell::force(&*&raw const Slope10_170);
    std::cell::LazyCell::force(&*&raw const Slope11_171);
    std::cell::LazyCell::force(&*&raw const Slope12_172);
    std::cell::LazyCell::force(&*&raw const Slope13_173);
    std::cell::LazyCell::force(&*&raw const Slope14_174);
    std::cell::LazyCell::force(&*&raw const Slope15_175);
    std::cell::LazyCell::force(&*&raw const Slope16_176);
    std::cell::LazyCell::force(&*&raw const Slope17_177);
    std::cell::LazyCell::force(&*&raw const Slope18_178);
    std::cell::LazyCell::force(&*&raw const Slope19_179);
    std::cell::LazyCell::force(&*&raw const Slope20_180);
    std::cell::LazyCell::force(&*&raw const Slope21_181);
    std::cell::LazyCell::force(&*&raw const Slope22_182);
    std::cell::LazyCell::force(&*&raw const Slope23_183);
    std::cell::LazyCell::force(&*&raw const Slope24_184);
    std::cell::LazyCell::force(&*&raw const Slope25_185);
    std::cell::LazyCell::force(&*&raw const Slope26_186);
    std::cell::LazyCell::force(&*&raw const Slope27_187);
    std::cell::LazyCell::force(&*&raw const Slope28_188);
    std::cell::LazyCell::force(&*&raw const Slope29_189);
    std::cell::LazyCell::force(&*&raw const Slope30_190);
    std::cell::LazyCell::force(&*&raw const Slope31_191);
    std::cell::LazyCell::force(&*&raw const Slope32_192);
    std::cell::LazyCell::force(&*&raw const Slope33_193);
    std::cell::LazyCell::force(&*&raw const Slope34_194);
    std::cell::LazyCell::force(&*&raw const Slope35_195);
    std::cell::LazyCell::force(&*&raw const Slope36_196);
    std::cell::LazyCell::force(&*&raw const Slope37_197);
    std::cell::LazyCell::force(&*&raw const Slope38_198);
    std::cell::LazyCell::force(&*&raw const Brush1_199);
    std::cell::LazyCell::force(&*&raw const Brush2_200);
    std::cell::LazyCell::force(&*&raw const Brush3_201);
    std::cell::LazyCell::force(&*&raw const Brush4_202);
    std::cell::LazyCell::force(&*&raw const Brush5_203);
    std::cell::LazyCell::force(&*&raw const Brush6_204);
    std::cell::LazyCell::force(&*&raw const Brush7_205);
    std::cell::LazyCell::force(&*&raw const Brush8_206);
    std::cell::LazyCell::force(&*&raw const Brush9_207);
    std::cell::LazyCell::force(&*&raw const Brush10_208);
    std::cell::LazyCell::force(&*&raw const Patch1_209);
    std::cell::LazyCell::force(&*&raw const Patch2_210);
    std::cell::LazyCell::force(&*&raw const Patch3_211);
    std::cell::LazyCell::force(&*&raw const Patch4_212);
    std::cell::LazyCell::force(&*&raw const Patch5_213);
    std::cell::LazyCell::force(&*&raw const Patch6_214);
    std::cell::LazyCell::force(&*&raw const Patch7_215);
    std::cell::LazyCell::force(&*&raw const Patch8_216);
    std::cell::LazyCell::force(&*&raw const Patch13_217);
    std::cell::LazyCell::force(&*&raw const Patch14_218);
    std::cell::LazyCell::force(&*&raw const Patch15_219);
    std::cell::LazyCell::force(&*&raw const Patch16_220);
    std::cell::LazyCell::force(&*&raw const Patch17_221);
    std::cell::LazyCell::force(&*&raw const Patch18_222);
    std::cell::LazyCell::force(&*&raw const Patch19_223);
    std::cell::LazyCell::force(&*&raw const Patch20_224);
    std::cell::LazyCell::force(&*&raw const River1_225);
    std::cell::LazyCell::force(&*&raw const River2_226);
    std::cell::LazyCell::force(&*&raw const River3_227);
    std::cell::LazyCell::force(&*&raw const River4_228);
    std::cell::LazyCell::force(&*&raw const River5_229);
    std::cell::LazyCell::force(&*&raw const River6_230);
    std::cell::LazyCell::force(&*&raw const River7_231);
    std::cell::LazyCell::force(&*&raw const River8_232);
    std::cell::LazyCell::force(&*&raw const River9_233);
    std::cell::LazyCell::force(&*&raw const River10_234);
    std::cell::LazyCell::force(&*&raw const River11_235);
    std::cell::LazyCell::force(&*&raw const River12_236);
    std::cell::LazyCell::force(&*&raw const River13_237);
    std::cell::LazyCell::force(&*&raw const River14_238);
    std::cell::LazyCell::force(&*&raw const River15_239);
    std::cell::LazyCell::force(&*&raw const River16_240);
    std::cell::LazyCell::force(&*&raw const River17_241);
    std::cell::LazyCell::force(&*&raw const River18_242);
    std::cell::LazyCell::force(&*&raw const River19_243);
    std::cell::LazyCell::force(&*&raw const River20_244);
    std::cell::LazyCell::force(&*&raw const River21_245);
    std::cell::LazyCell::force(&*&raw const River22_246);
    std::cell::LazyCell::force(&*&raw const River23_247);
    std::cell::LazyCell::force(&*&raw const River24_248);
    std::cell::LazyCell::force(&*&raw const River25_249);
    std::cell::LazyCell::force(&*&raw const Ford1_250);
    std::cell::LazyCell::force(&*&raw const Ford2_251);
    std::cell::LazyCell::force(&*&raw const Falls1_252);
    std::cell::LazyCell::force(&*&raw const Falls2_253);
    std::cell::LazyCell::force(&*&raw const Bridge1_254);
    std::cell::LazyCell::force(&*&raw const Bridge1d_255);
    std::cell::LazyCell::force(&*&raw const Bridge2_256);
    std::cell::LazyCell::force(&*&raw const Bridge2d_257);
    std::cell::LazyCell::force(&*&raw const Bridge3_258);
    std::cell::LazyCell::force(&*&raw const Bridge3d_259);
    std::cell::LazyCell::force(&*&raw const Bridge4_260);
    std::cell::LazyCell::force(&*&raw const Bridge4d_261);
    std::cell::LazyCell::force(&*&raw const Pointers_11);
    std::cell::LazyCell::force(&*&raw const Theaters_0);
    std::cell::LazyCell::force(&*&raw const LastTheater_1);
    std::cell::LazyCell::force(&*&raw const CDATA_TD_MAP_2);
    std::cell::LazyCell::force(&*&raw const CdataTdCreateCalls_7);
    std::cell::LazyCell::force(&*&raw const CdataTdCreateType_8);
    std::cell::LazyCell::force(&*&raw const CdataTdCreateCell_9);
}
