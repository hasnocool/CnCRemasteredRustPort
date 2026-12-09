use std::ffi::{c_char, c_void};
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
pub type HousesType = c_char;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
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
pub unsafe fn Get_Icon_Set_Map_3(mut _a0: *const c_void) -> *const c_void {
    return ((*CDATA_TD_MAP_2_get_mut()).as_ptr()
        as *const c_void);
}
pub unsafe fn Mem_Copy_4(
    mut source: *const c_void,
    mut dest: *mut c_void,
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
#[derive(Clone)]
pub struct ObjectClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {
    pub Type: TemplateType,
    pub Cell: i16,
}
impl TemplateClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TemplateType, mut pos: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(pos);
        if ((*CdataTdCreateCalls_7_get_mut()) < (64)) {
            (*CdataTdCreateType_8_get_mut())
                [(*CdataTdCreateCalls_7_get_mut()) as usize] =
                (type_ as i32);
            (*CdataTdCreateCell_9_get_mut())
                [(*CdataTdCreateCalls_7_get_mut()) as usize] =
                (pos as i32);
        }
        (*CdataTdCreateCalls_7_get_mut()).postfix_inc();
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
    pub unsafe fn Name_String(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {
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
    pub Type: TemplateType,
    pub Theater: u8,
    pub Land: LandType,
    pub FullName: i32,
    pub Width: u8,
    pub Height: u8,
    pub AltLand: LandType,
    pub AltIcons: *const c_char,
}
impl TemplateTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut iconset: TemplateType,
        mut theater: i32,
        mut ininame: *const c_char,
        mut fullname: i32,
        mut land: LandType,
        mut width: i32,
        mut height: i32,
        mut altland: LandType,
        mut alticons: *const c_char,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            false,
            false,
            false,
            true,
            false,
            false,
            true,
            true,
            fullname,
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );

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
        return &(*(*Pointers_11_get_mut())[(type_) as usize]);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> TemplateType {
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
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut map: [u8; 104] = [0_u8; 104];
        let mut ptr: *mut i16 = std::ptr::null_mut();
        let mut index: i32 = 0_i32;
        (unsafe {
            let _source: *const c_void =
                (unsafe { Get_Icon_Set_Map_3((unsafe { ObjectTypeClass::Get_Image_Data(this.cast()) })) });
            let _count: u32 = ((((*this).Width as i32) * ((*this).Height as i32)) as u32);
            Mem_Copy_4(_source, (map.as_mut_ptr() as *mut c_void), _count)
        });
        ptr = (&mut (*_occupy_263_get_mut())[(0) as usize]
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
        return ((&mut (*_occupy_263_get_mut())[(0) as usize]
            as *mut i16) as *mut i16 as *const i16);
    }
pub unsafe fn Init(mut theater: TheaterType) {
        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
        let mut ptr: *const c_void = std::ptr::null();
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
                                (*Theaters_0_get_mut())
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
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut TemplateClass = Box::leak(Box::new(std::mem::zeroed()));
            TemplateClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut TemplateClass = Box::leak(Box::new(std::mem::zeroed()));
            TemplateClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p as *mut ObjectClass
        });
    }
pub unsafe fn One_Time() {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope00000001_12_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope00000001_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope00000001_12_SyncCell<T> {}
unsafe impl<T> Send for _slope00000001_12_SyncCell<T> {}

unsafe fn __static_init__slope00000001_12() -> _slope00000001_12_SyncCell<[c_char; 2]> {
    _slope00000001_12_SyncCell(unsafe {  [(7 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope00000001_12: std::sync::OnceLock<_slope00000001_12_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope00000001_12_get() -> &'static [c_char; 2] {
    &_slope00000001_12.get_or_init(|| unsafe { __static_init__slope00000001_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope00000001_12_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope00000001_12.get_or_init(|| unsafe { __static_init__slope00000001_12() });
    &mut (*(cell as *const _slope00000001_12_SyncCell<[c_char; 2]> as *mut _slope00000001_12_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope000000101_13_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope000000101_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope000000101_13_SyncCell<T> {}
unsafe impl<T> Send for _slope000000101_13_SyncCell<T> {}

unsafe fn __static_init__slope000000101_13() -> _slope000000101_13_SyncCell<[c_char; 3]> {
    _slope000000101_13_SyncCell(unsafe { 
        [
            (6 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope000000101_13: std::sync::OnceLock<_slope000000101_13_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope000000101_13_get() -> &'static [c_char; 3] {
    &_slope000000101_13.get_or_init(|| unsafe { __static_init__slope000000101_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope000000101_13_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope000000101_13.get_or_init(|| unsafe { __static_init__slope000000101_13() });
    &mut (*(cell as *const _slope000000101_13_SyncCell<[c_char; 3]> as *mut _slope000000101_13_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope00000011_14_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope00000011_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope00000011_14_SyncCell<T> {}
unsafe impl<T> Send for _slope00000011_14_SyncCell<T> {}

unsafe fn __static_init__slope00000011_14() -> _slope00000011_14_SyncCell<[c_char; 3]> {
    _slope00000011_14_SyncCell(unsafe { 
        [
            (6 as c_char),
            (7 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope00000011_14: std::sync::OnceLock<_slope00000011_14_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope00000011_14_get() -> &'static [c_char; 3] {
    &_slope00000011_14.get_or_init(|| unsafe { __static_init__slope00000011_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope00000011_14_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope00000011_14.get_or_init(|| unsafe { __static_init__slope00000011_14() });
    &mut (*(cell as *const _slope00000011_14_SyncCell<[c_char; 3]> as *mut _slope00000011_14_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope0000001_15_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope0000001_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope0000001_15_SyncCell<T> {}
unsafe impl<T> Send for _slope0000001_15_SyncCell<T> {}

unsafe fn __static_init__slope0000001_15() -> _slope0000001_15_SyncCell<[c_char; 2]> {
    _slope0000001_15_SyncCell(unsafe {  [(6 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope0000001_15: std::sync::OnceLock<_slope0000001_15_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope0000001_15_get() -> &'static [c_char; 2] {
    &_slope0000001_15.get_or_init(|| unsafe { __static_init__slope0000001_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope0000001_15_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope0000001_15.get_or_init(|| unsafe { __static_init__slope0000001_15() });
    &mut (*(cell as *const _slope0000001_15_SyncCell<[c_char; 2]> as *mut _slope0000001_15_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope000001001_16_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope000001001_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope000001001_16_SyncCell<T> {}
unsafe impl<T> Send for _slope000001001_16_SyncCell<T> {}

unsafe fn __static_init__slope000001001_16() -> _slope000001001_16_SyncCell<[c_char; 3]> {
    _slope000001001_16_SyncCell(unsafe { 
        [
            (5 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope000001001_16: std::sync::OnceLock<_slope000001001_16_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope000001001_16_get() -> &'static [c_char; 3] {
    &_slope000001001_16.get_or_init(|| unsafe { __static_init__slope000001001_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope000001001_16_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope000001001_16.get_or_init(|| unsafe { __static_init__slope000001001_16() });
    &mut (*(cell as *const _slope000001001_16_SyncCell<[c_char; 3]> as *mut _slope000001001_16_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope000001_17_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope000001_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope000001_17_SyncCell<T> {}
unsafe impl<T> Send for _slope000001_17_SyncCell<T> {}

unsafe fn __static_init__slope000001_17() -> _slope000001_17_SyncCell<[c_char; 2]> {
    _slope000001_17_SyncCell(unsafe {  [(5 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope000001_17: std::sync::OnceLock<_slope000001_17_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope000001_17_get() -> &'static [c_char; 2] {
    &_slope000001_17.get_or_init(|| unsafe { __static_init__slope000001_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope000001_17_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope000001_17.get_or_init(|| unsafe { __static_init__slope000001_17() });
    &mut (*(cell as *const _slope000001_17_SyncCell<[c_char; 2]> as *mut _slope000001_17_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope000101_18_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope000101_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope000101_18_SyncCell<T> {}
unsafe impl<T> Send for _slope000101_18_SyncCell<T> {}

unsafe fn __static_init__slope000101_18() -> _slope000101_18_SyncCell<[c_char; 3]> {
    _slope000101_18_SyncCell(unsafe { 
        [
            (3 as c_char),
            (5 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope000101_18: std::sync::OnceLock<_slope000101_18_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope000101_18_get() -> &'static [c_char; 3] {
    &_slope000101_18.get_or_init(|| unsafe { __static_init__slope000101_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope000101_18_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope000101_18.get_or_init(|| unsafe { __static_init__slope000101_18() });
    &mut (*(cell as *const _slope000101_18_SyncCell<[c_char; 3]> as *mut _slope000101_18_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope00011010000100000001000011_19_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope00011010000100000001000011_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope00011010000100000001000011_19_SyncCell<T> {}
unsafe impl<T> Send for _slope00011010000100000001000011_19_SyncCell<T> {}

unsafe fn __static_init__slope00011010000100000001000011_19() -> _slope00011010000100000001000011_19_SyncCell<[c_char; 8]> {
    _slope00011010000100000001000011_19_SyncCell(unsafe { 
        [
            (3 as c_char),
            (4 as c_char),
            (6 as c_char),
            (11 as c_char),
            (19 as c_char),
            (25 as c_char),
            (25 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope00011010000100000001000011_19: std::sync::OnceLock<_slope00011010000100000001000011_19_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope00011010000100000001000011_19_get() -> &'static [c_char; 8] {
    &_slope00011010000100000001000011_19.get_or_init(|| unsafe { __static_init__slope00011010000100000001000011_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope00011010000100000001000011_19_get_mut() -> &'static mut [c_char; 8] {
    let cell = _slope00011010000100000001000011_19.get_or_init(|| unsafe { __static_init__slope00011010000100000001000011_19() });
    &mut (*(cell as *const _slope00011010000100000001000011_19_SyncCell<[c_char; 8]> as *mut _slope00011010000100000001000011_19_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope00011010010100100001000011_20_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope00011010010100100001000011_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope00011010010100100001000011_20_SyncCell<T> {}
unsafe impl<T> Send for _slope00011010010100100001000011_20_SyncCell<T> {}

unsafe fn __static_init__slope00011010010100100001000011_20() -> _slope00011010010100100001000011_20_SyncCell<[c_char; 10]> {
    _slope00011010010100100001000011_20_SyncCell(unsafe { 
        [
            (3 as c_char),
            (4 as c_char),
            (6 as c_char),
            (9 as c_char),
            (11 as c_char),
            (14 as c_char),
            (19 as c_char),
            (24 as c_char),
            (25 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope00011010010100100001000011_20: std::sync::OnceLock<_slope00011010010100100001000011_20_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope00011010010100100001000011_20_get() -> &'static [c_char; 10] {
    &_slope00011010010100100001000011_20.get_or_init(|| unsafe { __static_init__slope00011010010100100001000011_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope00011010010100100001000011_20_get_mut() -> &'static mut [c_char; 10] {
    let cell = _slope00011010010100100001000011_20.get_or_init(|| unsafe { __static_init__slope00011010010100100001000011_20() });
    &mut (*(cell as *const _slope00011010010100100001000011_20_SyncCell<[c_char; 10]> as *mut _slope00011010010100100001000011_20_SyncCell<[c_char; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope0001_21_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope0001_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope0001_21_SyncCell<T> {}
unsafe impl<T> Send for _slope0001_21_SyncCell<T> {}

unsafe fn __static_init__slope0001_21() -> _slope0001_21_SyncCell<[c_char; 2]> {
    _slope0001_21_SyncCell(unsafe {  [(3 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope0001_21: std::sync::OnceLock<_slope0001_21_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope0001_21_get() -> &'static [c_char; 2] {
    &_slope0001_21.get_or_init(|| unsafe { __static_init__slope0001_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope0001_21_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope0001_21.get_or_init(|| unsafe { __static_init__slope0001_21() });
    &mut (*(cell as *const _slope0001_21_SyncCell<[c_char; 2]> as *mut _slope0001_21_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope001001001_22_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope001001001_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope001001001_22_SyncCell<T> {}
unsafe impl<T> Send for _slope001001001_22_SyncCell<T> {}

unsafe fn __static_init__slope001001001_22() -> _slope001001001_22_SyncCell<[c_char; 4]> {
    _slope001001001_22_SyncCell(unsafe { 
        [
            (2 as c_char),
            (5 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope001001001_22: std::sync::OnceLock<_slope001001001_22_SyncCell<[c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope001001001_22_get() -> &'static [c_char; 4] {
    &_slope001001001_22.get_or_init(|| unsafe { __static_init__slope001001001_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope001001001_22_get_mut() -> &'static mut [c_char; 4] {
    let cell = _slope001001001_22.get_or_init(|| unsafe { __static_init__slope001001001_22() });
    &mut (*(cell as *const _slope001001001_22_SyncCell<[c_char; 4]> as *mut _slope001001001_22_SyncCell<[c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope00110000000011_23_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope00110000000011_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope00110000000011_23_SyncCell<T> {}
unsafe impl<T> Send for _slope00110000000011_23_SyncCell<T> {}

unsafe fn __static_init__slope00110000000011_23() -> _slope00110000000011_23_SyncCell<[c_char; 5]> {
    _slope00110000000011_23_SyncCell(unsafe { 
        [
            (2 as c_char),
            (3 as c_char),
            (12 as c_char),
            (13 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope00110000000011_23: std::sync::OnceLock<_slope00110000000011_23_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope00110000000011_23_get() -> &'static [c_char; 5] {
    &_slope00110000000011_23.get_or_init(|| unsafe { __static_init__slope00110000000011_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope00110000000011_23_get_mut() -> &'static mut [c_char; 5] {
    let cell = _slope00110000000011_23.get_or_init(|| unsafe { __static_init__slope00110000000011_23() });
    &mut (*(cell as *const _slope00110000000011_23_SyncCell<[c_char; 5]> as *mut _slope00110000000011_23_SyncCell<[c_char; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope00110010010011_24_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope00110010010011_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope00110010010011_24_SyncCell<T> {}
unsafe impl<T> Send for _slope00110010010011_24_SyncCell<T> {}

unsafe fn __static_init__slope00110010010011_24() -> _slope00110010010011_24_SyncCell<[c_char; 7]> {
    _slope00110010010011_24_SyncCell(unsafe { 
        [
            (2 as c_char),
            (3 as c_char),
            (6 as c_char),
            (9 as c_char),
            (12 as c_char),
            (13 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope00110010010011_24: std::sync::OnceLock<_slope00110010010011_24_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope00110010010011_24_get() -> &'static [c_char; 7] {
    &_slope00110010010011_24.get_or_init(|| unsafe { __static_init__slope00110010010011_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope00110010010011_24_get_mut() -> &'static mut [c_char; 7] {
    let cell = _slope00110010010011_24.get_or_init(|| unsafe { __static_init__slope00110010010011_24() });
    &mut (*(cell as *const _slope00110010010011_24_SyncCell<[c_char; 7]> as *mut _slope00110010010011_24_SyncCell<[c_char; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope001111001_25_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope001111001_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope001111001_25_SyncCell<T> {}
unsafe impl<T> Send for _slope001111001_25_SyncCell<T> {}

unsafe fn __static_init__slope001111001_25() -> _slope001111001_25_SyncCell<[c_char; 6]> {
    _slope001111001_25_SyncCell(unsafe { 
        [
            (2 as c_char),
            (3 as c_char),
            (4 as c_char),
            (5 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope001111001_25: std::sync::OnceLock<_slope001111001_25_SyncCell<[c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope001111001_25_get() -> &'static [c_char; 6] {
    &_slope001111001_25.get_or_init(|| unsafe { __static_init__slope001111001_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope001111001_25_get_mut() -> &'static mut [c_char; 6] {
    let cell = _slope001111001_25.get_or_init(|| unsafe { __static_init__slope001111001_25() });
    &mut (*(cell as *const _slope001111001_25_SyncCell<[c_char; 6]> as *mut _slope001111001_25_SyncCell<[c_char; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope0011_26_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope0011_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope0011_26_SyncCell<T> {}
unsafe impl<T> Send for _slope0011_26_SyncCell<T> {}

unsafe fn __static_init__slope0011_26() -> _slope0011_26_SyncCell<[c_char; 3]> {
    _slope0011_26_SyncCell(unsafe { 
        [
            (2 as c_char),
            (3 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope0011_26: std::sync::OnceLock<_slope0011_26_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope0011_26_get() -> &'static [c_char; 3] {
    &_slope0011_26.get_or_init(|| unsafe { __static_init__slope0011_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope0011_26_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope0011_26.get_or_init(|| unsafe { __static_init__slope0011_26() });
    &mut (*(cell as *const _slope0011_26_SyncCell<[c_char; 3]> as *mut _slope0011_26_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope001_27_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope001_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope001_27_SyncCell<T> {}
unsafe impl<T> Send for _slope001_27_SyncCell<T> {}

unsafe fn __static_init__slope001_27() -> _slope001_27_SyncCell<[c_char; 2]> {
    _slope001_27_SyncCell(unsafe {  [(2 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope001_27: std::sync::OnceLock<_slope001_27_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope001_27_get() -> &'static [c_char; 2] {
    &_slope001_27.get_or_init(|| unsafe { __static_init__slope001_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope001_27_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope001_27.get_or_init(|| unsafe { __static_init__slope001_27() });
    &mut (*(cell as *const _slope001_27_SyncCell<[c_char; 2]> as *mut _slope001_27_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope01000000000000000000001_28_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope01000000000000000000001_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope01000000000000000000001_28_SyncCell<T> {}
unsafe impl<T> Send for _slope01000000000000000000001_28_SyncCell<T> {}

unsafe fn __static_init__slope01000000000000000000001_28() -> _slope01000000000000000000001_28_SyncCell<[c_char; 3]> {
    _slope01000000000000000000001_28_SyncCell(unsafe { 
        [
            (1 as c_char),
            (22 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope01000000000000000000001_28: std::sync::OnceLock<_slope01000000000000000000001_28_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope01000000000000000000001_28_get() -> &'static [c_char; 3] {
    &_slope01000000000000000000001_28.get_or_init(|| unsafe { __static_init__slope01000000000000000000001_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope01000000000000000000001_28_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope01000000000000000000001_28.get_or_init(|| unsafe { __static_init__slope01000000000000000000001_28() });
    &mut (*(cell as *const _slope01000000000000000000001_28_SyncCell<[c_char; 3]> as *mut _slope01000000000000000000001_28_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope01000000100000010000001_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope01000000100000010000001_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope01000000100000010000001_29_SyncCell<T> {}
unsafe impl<T> Send for _slope01000000100000010000001_29_SyncCell<T> {}

unsafe fn __static_init__slope01000000100000010000001_29() -> _slope01000000100000010000001_29_SyncCell<[c_char; 5]> {
    _slope01000000100000010000001_29_SyncCell(unsafe { 
        [
            (1 as c_char),
            (8 as c_char),
            (15 as c_char),
            (22 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope01000000100000010000001_29: std::sync::OnceLock<_slope01000000100000010000001_29_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope01000000100000010000001_29_get() -> &'static [c_char; 5] {
    &_slope01000000100000010000001_29.get_or_init(|| unsafe { __static_init__slope01000000100000010000001_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope01000000100000010000001_29_get_mut() -> &'static mut [c_char; 5] {
    let cell = _slope01000000100000010000001_29.get_or_init(|| unsafe { __static_init__slope01000000100000010000001_29() });
    &mut (*(cell as *const _slope01000000100000010000001_29_SyncCell<[c_char; 5]> as *mut _slope01000000100000010000001_29_SyncCell<[c_char; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope0111_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope0111_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope0111_30_SyncCell<T> {}
unsafe impl<T> Send for _slope0111_30_SyncCell<T> {}

unsafe fn __static_init__slope0111_30() -> _slope0111_30_SyncCell<[c_char; 4]> {
    _slope0111_30_SyncCell(unsafe { 
        [
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope0111_30: std::sync::OnceLock<_slope0111_30_SyncCell<[c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope0111_30_get() -> &'static [c_char; 4] {
    &_slope0111_30.get_or_init(|| unsafe { __static_init__slope0111_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope0111_30_get_mut() -> &'static mut [c_char; 4] {
    let cell = _slope0111_30.get_or_init(|| unsafe { __static_init__slope0111_30() });
    &mut (*(cell as *const _slope0111_30_SyncCell<[c_char; 4]> as *mut _slope0111_30_SyncCell<[c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope01_31_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope01_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope01_31_SyncCell<T> {}
unsafe impl<T> Send for _slope01_31_SyncCell<T> {}

unsafe fn __static_init__slope01_31() -> _slope01_31_SyncCell<[c_char; 2]> {
    _slope01_31_SyncCell(unsafe {  [(1 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope01_31: std::sync::OnceLock<_slope01_31_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope01_31_get() -> &'static [c_char; 2] {
    &_slope01_31.get_or_init(|| unsafe { __static_init__slope01_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope01_31_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope01_31.get_or_init(|| unsafe { __static_init__slope01_31() });
    &mut (*(cell as *const _slope01_31_SyncCell<[c_char; 2]> as *mut _slope01_31_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1001001_32_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1001001_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1001001_32_SyncCell<T> {}
unsafe impl<T> Send for _slope1001001_32_SyncCell<T> {}

unsafe fn __static_init__slope1001001_32() -> _slope1001001_32_SyncCell<[c_char; 4]> {
    _slope1001001_32_SyncCell(unsafe { 
        [
            (0 as c_char),
            (3 as c_char),
            (6 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope1001001_32: std::sync::OnceLock<_slope1001001_32_SyncCell<[c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1001001_32_get() -> &'static [c_char; 4] {
    &_slope1001001_32.get_or_init(|| unsafe { __static_init__slope1001001_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1001001_32_get_mut() -> &'static mut [c_char; 4] {
    let cell = _slope1001001_32.get_or_init(|| unsafe { __static_init__slope1001001_32() });
    &mut (*(cell as *const _slope1001001_32_SyncCell<[c_char; 4]> as *mut _slope1001001_32_SyncCell<[c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1001_33_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1001_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1001_33_SyncCell<T> {}
unsafe impl<T> Send for _slope1001_33_SyncCell<T> {}

unsafe fn __static_init__slope1001_33() -> _slope1001_33_SyncCell<[c_char; 3]> {
    _slope1001_33_SyncCell(unsafe { 
        [
            (0 as c_char),
            (3 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope1001_33: std::sync::OnceLock<_slope1001_33_SyncCell<[c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1001_33_get() -> &'static [c_char; 3] {
    &_slope1001_33.get_or_init(|| unsafe { __static_init__slope1001_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1001_33_get_mut() -> &'static mut [c_char; 3] {
    let cell = _slope1001_33.get_or_init(|| unsafe { __static_init__slope1001_33() });
    &mut (*(cell as *const _slope1001_33_SyncCell<[c_char; 3]> as *mut _slope1001_33_SyncCell<[c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1100000000000000001100011_34_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1100000000000000001100011_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1100000000000000001100011_34_SyncCell<T> {}
unsafe impl<T> Send for _slope1100000000000000001100011_34_SyncCell<T> {}

unsafe fn __static_init__slope1100000000000000001100011_34() -> _slope1100000000000000001100011_34_SyncCell<[c_char; 7]> {
    _slope1100000000000000001100011_34_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (18 as c_char),
            (19 as c_char),
            (23 as c_char),
            (24 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope1100000000000000001100011_34: std::sync::OnceLock<_slope1100000000000000001100011_34_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1100000000000000001100011_34_get() -> &'static [c_char; 7] {
    &_slope1100000000000000001100011_34.get_or_init(|| unsafe { __static_init__slope1100000000000000001100011_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1100000000000000001100011_34_get_mut() -> &'static mut [c_char; 7] {
    let cell = _slope1100000000000000001100011_34.get_or_init(|| unsafe { __static_init__slope1100000000000000001100011_34() });
    &mut (*(cell as *const _slope1100000000000000001100011_34_SyncCell<[c_char; 7]> as *mut _slope1100000000000000001100011_34_SyncCell<[c_char; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1100001000001000001100011_35_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1100001000001000001100011_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1100001000001000001100011_35_SyncCell<T> {}
unsafe impl<T> Send for _slope1100001000001000001100011_35_SyncCell<T> {}

unsafe fn __static_init__slope1100001000001000001100011_35() -> _slope1100001000001000001100011_35_SyncCell<[c_char; 9]> {
    _slope1100001000001000001100011_35_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (6 as c_char),
            (12 as c_char),
            (18 as c_char),
            (19 as c_char),
            (23 as c_char),
            (24 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope1100001000001000001100011_35: std::sync::OnceLock<_slope1100001000001000001100011_35_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1100001000001000001100011_35_get() -> &'static [c_char; 9] {
    &_slope1100001000001000001100011_35.get_or_init(|| unsafe { __static_init__slope1100001000001000001100011_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1100001000001000001100011_35_get_mut() -> &'static mut [c_char; 9] {
    let cell = _slope1100001000001000001100011_35.get_or_init(|| unsafe { __static_init__slope1100001000001000001100011_35() });
    &mut (*(cell as *const _slope1100001000001000001100011_35_SyncCell<[c_char; 9]> as *mut _slope1100001000001000001100011_35_SyncCell<[c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1101101_36_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1101101_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1101101_36_SyncCell<T> {}
unsafe impl<T> Send for _slope1101101_36_SyncCell<T> {}

unsafe fn __static_init__slope1101101_36() -> _slope1101101_36_SyncCell<[c_char; 6]> {
    _slope1101101_36_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (3 as c_char),
            (4 as c_char),
            (6 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope1101101_36: std::sync::OnceLock<_slope1101101_36_SyncCell<[c_char; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1101101_36_get() -> &'static [c_char; 6] {
    &_slope1101101_36.get_or_init(|| unsafe { __static_init__slope1101101_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1101101_36_get_mut() -> &'static mut [c_char; 6] {
    let cell = _slope1101101_36.get_or_init(|| unsafe { __static_init__slope1101101_36() });
    &mut (*(cell as *const _slope1101101_36_SyncCell<[c_char; 6]> as *mut _slope1101101_36_SyncCell<[c_char; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1101_37_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1101_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1101_37_SyncCell<T> {}
unsafe impl<T> Send for _slope1101_37_SyncCell<T> {}

unsafe fn __static_init__slope1101_37() -> _slope1101_37_SyncCell<[c_char; 4]> {
    _slope1101_37_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (3 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope1101_37: std::sync::OnceLock<_slope1101_37_SyncCell<[c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1101_37_get() -> &'static [c_char; 4] {
    &_slope1101_37.get_or_init(|| unsafe { __static_init__slope1101_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1101_37_get_mut() -> &'static mut [c_char; 4] {
    let cell = _slope1101_37.get_or_init(|| unsafe { __static_init__slope1101_37() });
    &mut (*(cell as *const _slope1101_37_SyncCell<[c_char; 4]> as *mut _slope1101_37_SyncCell<[c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope111_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope111_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope111_38_SyncCell<T> {}
unsafe impl<T> Send for _slope111_38_SyncCell<T> {}

unsafe fn __static_init__slope111_38() -> _slope111_38_SyncCell<[c_char; 4]> {
    _slope111_38_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope111_38: std::sync::OnceLock<_slope111_38_SyncCell<[c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope111_38_get() -> &'static [c_char; 4] {
    &_slope111_38.get_or_init(|| unsafe { __static_init__slope111_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope111_38_get_mut() -> &'static mut [c_char; 4] {
    let cell = _slope111_38.get_or_init(|| unsafe { __static_init__slope111_38() });
    &mut (*(cell as *const _slope111_38_SyncCell<[c_char; 4]> as *mut _slope111_38_SyncCell<[c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope111010011_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope111010011_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope111010011_39_SyncCell<T> {}
unsafe impl<T> Send for _slope111010011_39_SyncCell<T> {}

unsafe fn __static_init__slope111010011_39() -> _slope111010011_39_SyncCell<[c_char; 7]> {
    _slope111010011_39_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (4 as c_char),
            (7 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope111010011_39: std::sync::OnceLock<_slope111010011_39_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope111010011_39_get() -> &'static [c_char; 7] {
    &_slope111010011_39.get_or_init(|| unsafe { __static_init__slope111010011_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope111010011_39_get_mut() -> &'static mut [c_char; 7] {
    let cell = _slope111010011_39.get_or_init(|| unsafe { __static_init__slope111010011_39() });
    &mut (*(cell as *const _slope111010011_39_SyncCell<[c_char; 7]> as *mut _slope111010011_39_SyncCell<[c_char; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope11101_40_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope11101_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope11101_40_SyncCell<T> {}
unsafe impl<T> Send for _slope11101_40_SyncCell<T> {}

unsafe fn __static_init__slope11101_40() -> _slope11101_40_SyncCell<[c_char; 5]> {
    _slope11101_40_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (4 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope11101_40: std::sync::OnceLock<_slope11101_40_SyncCell<[c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope11101_40_get() -> &'static [c_char; 5] {
    &_slope11101_40.get_or_init(|| unsafe { __static_init__slope11101_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope11101_40_get_mut() -> &'static mut [c_char; 5] {
    let cell = _slope11101_40.get_or_init(|| unsafe { __static_init__slope11101_40() });
    &mut (*(cell as *const _slope11101_40_SyncCell<[c_char; 5]> as *mut _slope11101_40_SyncCell<[c_char; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope111111011_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope111111011_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope111111011_41_SyncCell<T> {}
unsafe impl<T> Send for _slope111111011_41_SyncCell<T> {}

unsafe fn __static_init__slope111111011_41() -> _slope111111011_41_SyncCell<[c_char; 9]> {
    _slope111111011_41_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (4 as c_char),
            (5 as c_char),
            (7 as c_char),
            (8 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope111111011_41: std::sync::OnceLock<_slope111111011_41_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope111111011_41_get() -> &'static [c_char; 9] {
    &_slope111111011_41.get_or_init(|| unsafe { __static_init__slope111111011_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope111111011_41_get_mut() -> &'static mut [c_char; 9] {
    let cell = _slope111111011_41.get_or_init(|| unsafe { __static_init__slope111111011_41() });
    &mut (*(cell as *const _slope111111011_41_SyncCell<[c_char; 9]> as *mut _slope111111011_41_SyncCell<[c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope11111111_42_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope11111111_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope11111111_42_SyncCell<T> {}
unsafe impl<T> Send for _slope11111111_42_SyncCell<T> {}

unsafe fn __static_init__slope11111111_42() -> _slope11111111_42_SyncCell<[c_char; 9]> {
    _slope11111111_42_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (4 as c_char),
            (5 as c_char),
            (6 as c_char),
            (7 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope11111111_42: std::sync::OnceLock<_slope11111111_42_SyncCell<[c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope11111111_42_get() -> &'static [c_char; 9] {
    &_slope11111111_42.get_or_init(|| unsafe { __static_init__slope11111111_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope11111111_42_get_mut() -> &'static mut [c_char; 9] {
    let cell = _slope11111111_42.get_or_init(|| unsafe { __static_init__slope11111111_42() });
    &mut (*(cell as *const _slope11111111_42_SyncCell<[c_char; 9]> as *mut _slope11111111_42_SyncCell<[c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope111111_43_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope111111_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope111111_43_SyncCell<T> {}
unsafe impl<T> Send for _slope111111_43_SyncCell<T> {}

unsafe fn __static_init__slope111111_43() -> _slope111111_43_SyncCell<[c_char; 7]> {
    _slope111111_43_SyncCell(unsafe { 
        [
            (0 as c_char),
            (1 as c_char),
            (2 as c_char),
            (3 as c_char),
            (4 as c_char),
            (5 as c_char),
            (-1_i32 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _slope111111_43: std::sync::OnceLock<_slope111111_43_SyncCell<[c_char; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope111111_43_get() -> &'static [c_char; 7] {
    &_slope111111_43.get_or_init(|| unsafe { __static_init__slope111111_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope111111_43_get_mut() -> &'static mut [c_char; 7] {
    let cell = _slope111111_43.get_or_init(|| unsafe { __static_init__slope111111_43() });
    &mut (*(cell as *const _slope111111_43_SyncCell<[c_char; 7]> as *mut _slope111111_43_SyncCell<[c_char; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _slope1_44_SyncCell<T>(T);
impl<T> std::ops::Deref for _slope1_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _slope1_44_SyncCell<T> {}
unsafe impl<T> Send for _slope1_44_SyncCell<T> {}

unsafe fn __static_init__slope1_44() -> _slope1_44_SyncCell<[c_char; 2]> {
    _slope1_44_SyncCell(unsafe {  [(0 as c_char), (-1_i32 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static _slope1_44: std::sync::OnceLock<_slope1_44_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _slope1_44_get() -> &'static [c_char; 2] {
    &_slope1_44.get_or_init(|| unsafe { __static_init__slope1_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _slope1_44_get_mut() -> &'static mut [c_char; 2] {
    let cell = _slope1_44.get_or_init(|| unsafe { __static_init__slope1_44() });
    &mut (*(cell as *const _slope1_44_SyncCell<[c_char; 2]> as *mut _slope1_44_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Empty_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Empty_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Empty_45_SyncCell<T> {}
unsafe impl<T> Send for Empty_45_SyncCell<T> {}

unsafe fn __static_init_Empty_45() -> Empty_45_SyncCell<TemplateTypeClass> {
    Empty_45_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Empty_45: std::sync::OnceLock<Empty_45_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Empty_45_get() -> &'static TemplateTypeClass {
    &Empty_45.get_or_init(|| unsafe { __static_init_Empty_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Empty_45_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Empty_45.get_or_init(|| unsafe { __static_init_Empty_45() });
    &mut (*(cell as *const Empty_45_SyncCell<TemplateTypeClass> as *mut Empty_45_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clear_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Clear_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clear_46_SyncCell<T> {}
unsafe impl<T> Send for Clear_46_SyncCell<T> {}

unsafe fn __static_init_Clear_46() -> Clear_46_SyncCell<TemplateTypeClass> {
    Clear_46_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Clear_46: std::sync::OnceLock<Clear_46_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clear_46_get() -> &'static TemplateTypeClass {
    &Clear_46.get_or_init(|| unsafe { __static_init_Clear_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clear_46_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Clear_46.get_or_init(|| unsafe { __static_init_Clear_46() });
    &mut (*(cell as *const Clear_46_SyncCell<TemplateTypeClass> as *mut Clear_46_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road1_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Road1_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road1_47_SyncCell<T> {}
unsafe impl<T> Send for Road1_47_SyncCell<T> {}

unsafe fn __static_init_Road1_47() -> Road1_47_SyncCell<TemplateTypeClass> {
    Road1_47_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road1_47: std::sync::OnceLock<Road1_47_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road1_47_get() -> &'static TemplateTypeClass {
    &Road1_47.get_or_init(|| unsafe { __static_init_Road1_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road1_47_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road1_47.get_or_init(|| unsafe { __static_init_Road1_47() });
    &mut (*(cell as *const Road1_47_SyncCell<TemplateTypeClass> as *mut Road1_47_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road2_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Road2_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road2_48_SyncCell<T> {}
unsafe impl<T> Send for Road2_48_SyncCell<T> {}

unsafe fn __static_init_Road2_48() -> Road2_48_SyncCell<TemplateTypeClass> {
    Road2_48_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road2_48: std::sync::OnceLock<Road2_48_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road2_48_get() -> &'static TemplateTypeClass {
    &Road2_48.get_or_init(|| unsafe { __static_init_Road2_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road2_48_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road2_48.get_or_init(|| unsafe { __static_init_Road2_48() });
    &mut (*(cell as *const Road2_48_SyncCell<TemplateTypeClass> as *mut Road2_48_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road3_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Road3_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road3_49_SyncCell<T> {}
unsafe impl<T> Send for Road3_49_SyncCell<T> {}

unsafe fn __static_init_Road3_49() -> Road3_49_SyncCell<TemplateTypeClass> {
    Road3_49_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road3_49: std::sync::OnceLock<Road3_49_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road3_49_get() -> &'static TemplateTypeClass {
    &Road3_49.get_or_init(|| unsafe { __static_init_Road3_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road3_49_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road3_49.get_or_init(|| unsafe { __static_init_Road3_49() });
    &mut (*(cell as *const Road3_49_SyncCell<TemplateTypeClass> as *mut Road3_49_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road4_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Road4_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road4_50_SyncCell<T> {}
unsafe impl<T> Send for Road4_50_SyncCell<T> {}

unsafe fn __static_init_Road4_50() -> Road4_50_SyncCell<TemplateTypeClass> {
    Road4_50_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road4_50: std::sync::OnceLock<Road4_50_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road4_50_get() -> &'static TemplateTypeClass {
    &Road4_50.get_or_init(|| unsafe { __static_init_Road4_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road4_50_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road4_50.get_or_init(|| unsafe { __static_init_Road4_50() });
    &mut (*(cell as *const Road4_50_SyncCell<TemplateTypeClass> as *mut Road4_50_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road5_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Road5_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road5_51_SyncCell<T> {}
unsafe impl<T> Send for Road5_51_SyncCell<T> {}

unsafe fn __static_init_Road5_51() -> Road5_51_SyncCell<TemplateTypeClass> {
    Road5_51_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road5_51: std::sync::OnceLock<Road5_51_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road5_51_get() -> &'static TemplateTypeClass {
    &Road5_51.get_or_init(|| unsafe { __static_init_Road5_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road5_51_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road5_51.get_or_init(|| unsafe { __static_init_Road5_51() });
    &mut (*(cell as *const Road5_51_SyncCell<TemplateTypeClass> as *mut Road5_51_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road6_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Road6_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road6_52_SyncCell<T> {}
unsafe impl<T> Send for Road6_52_SyncCell<T> {}

unsafe fn __static_init_Road6_52() -> Road6_52_SyncCell<TemplateTypeClass> {
    Road6_52_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road6_52: std::sync::OnceLock<Road6_52_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road6_52_get() -> &'static TemplateTypeClass {
    &Road6_52.get_or_init(|| unsafe { __static_init_Road6_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road6_52_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road6_52.get_or_init(|| unsafe { __static_init_Road6_52() });
    &mut (*(cell as *const Road6_52_SyncCell<TemplateTypeClass> as *mut Road6_52_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road7_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Road7_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road7_53_SyncCell<T> {}
unsafe impl<T> Send for Road7_53_SyncCell<T> {}

unsafe fn __static_init_Road7_53() -> Road7_53_SyncCell<TemplateTypeClass> {
    Road7_53_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road7_53: std::sync::OnceLock<Road7_53_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road7_53_get() -> &'static TemplateTypeClass {
    &Road7_53.get_or_init(|| unsafe { __static_init_Road7_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road7_53_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road7_53.get_or_init(|| unsafe { __static_init_Road7_53() });
    &mut (*(cell as *const Road7_53_SyncCell<TemplateTypeClass> as *mut Road7_53_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road8_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Road8_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road8_54_SyncCell<T> {}
unsafe impl<T> Send for Road8_54_SyncCell<T> {}

unsafe fn __static_init_Road8_54() -> Road8_54_SyncCell<TemplateTypeClass> {
    Road8_54_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road8_54: std::sync::OnceLock<Road8_54_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road8_54_get() -> &'static TemplateTypeClass {
    &Road8_54.get_or_init(|| unsafe { __static_init_Road8_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road8_54_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road8_54.get_or_init(|| unsafe { __static_init_Road8_54() });
    &mut (*(cell as *const Road8_54_SyncCell<TemplateTypeClass> as *mut Road8_54_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road9_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Road9_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road9_55_SyncCell<T> {}
unsafe impl<T> Send for Road9_55_SyncCell<T> {}

unsafe fn __static_init_Road9_55() -> Road9_55_SyncCell<TemplateTypeClass> {
    Road9_55_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road9_55: std::sync::OnceLock<Road9_55_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road9_55_get() -> &'static TemplateTypeClass {
    &Road9_55.get_or_init(|| unsafe { __static_init_Road9_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road9_55_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road9_55.get_or_init(|| unsafe { __static_init_Road9_55() });
    &mut (*(cell as *const Road9_55_SyncCell<TemplateTypeClass> as *mut Road9_55_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road10_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Road10_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road10_56_SyncCell<T> {}
unsafe impl<T> Send for Road10_56_SyncCell<T> {}

unsafe fn __static_init_Road10_56() -> Road10_56_SyncCell<TemplateTypeClass> {
    Road10_56_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road10_56: std::sync::OnceLock<Road10_56_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road10_56_get() -> &'static TemplateTypeClass {
    &Road10_56.get_or_init(|| unsafe { __static_init_Road10_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road10_56_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road10_56.get_or_init(|| unsafe { __static_init_Road10_56() });
    &mut (*(cell as *const Road10_56_SyncCell<TemplateTypeClass> as *mut Road10_56_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road11_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Road11_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road11_57_SyncCell<T> {}
unsafe impl<T> Send for Road11_57_SyncCell<T> {}

unsafe fn __static_init_Road11_57() -> Road11_57_SyncCell<TemplateTypeClass> {
    Road11_57_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road11_57: std::sync::OnceLock<Road11_57_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road11_57_get() -> &'static TemplateTypeClass {
    &Road11_57.get_or_init(|| unsafe { __static_init_Road11_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road11_57_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road11_57.get_or_init(|| unsafe { __static_init_Road11_57() });
    &mut (*(cell as *const Road11_57_SyncCell<TemplateTypeClass> as *mut Road11_57_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road12_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Road12_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road12_58_SyncCell<T> {}
unsafe impl<T> Send for Road12_58_SyncCell<T> {}

unsafe fn __static_init_Road12_58() -> Road12_58_SyncCell<TemplateTypeClass> {
    Road12_58_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road12_58: std::sync::OnceLock<Road12_58_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road12_58_get() -> &'static TemplateTypeClass {
    &Road12_58.get_or_init(|| unsafe { __static_init_Road12_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road12_58_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road12_58.get_or_init(|| unsafe { __static_init_Road12_58() });
    &mut (*(cell as *const Road12_58_SyncCell<TemplateTypeClass> as *mut Road12_58_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road13_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Road13_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road13_59_SyncCell<T> {}
unsafe impl<T> Send for Road13_59_SyncCell<T> {}

unsafe fn __static_init_Road13_59() -> Road13_59_SyncCell<TemplateTypeClass> {
    Road13_59_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road13_59: std::sync::OnceLock<Road13_59_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road13_59_get() -> &'static TemplateTypeClass {
    &Road13_59.get_or_init(|| unsafe { __static_init_Road13_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road13_59_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road13_59.get_or_init(|| unsafe { __static_init_Road13_59() });
    &mut (*(cell as *const Road13_59_SyncCell<TemplateTypeClass> as *mut Road13_59_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road14_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Road14_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road14_60_SyncCell<T> {}
unsafe impl<T> Send for Road14_60_SyncCell<T> {}

unsafe fn __static_init_Road14_60() -> Road14_60_SyncCell<TemplateTypeClass> {
    Road14_60_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road14_60: std::sync::OnceLock<Road14_60_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road14_60_get() -> &'static TemplateTypeClass {
    &Road14_60.get_or_init(|| unsafe { __static_init_Road14_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road14_60_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road14_60.get_or_init(|| unsafe { __static_init_Road14_60() });
    &mut (*(cell as *const Road14_60_SyncCell<TemplateTypeClass> as *mut Road14_60_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road15_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Road15_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road15_61_SyncCell<T> {}
unsafe impl<T> Send for Road15_61_SyncCell<T> {}

unsafe fn __static_init_Road15_61() -> Road15_61_SyncCell<TemplateTypeClass> {
    Road15_61_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road15_61: std::sync::OnceLock<Road15_61_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road15_61_get() -> &'static TemplateTypeClass {
    &Road15_61.get_or_init(|| unsafe { __static_init_Road15_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road15_61_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road15_61.get_or_init(|| unsafe { __static_init_Road15_61() });
    &mut (*(cell as *const Road15_61_SyncCell<TemplateTypeClass> as *mut Road15_61_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road16_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Road16_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road16_62_SyncCell<T> {}
unsafe impl<T> Send for Road16_62_SyncCell<T> {}

unsafe fn __static_init_Road16_62() -> Road16_62_SyncCell<TemplateTypeClass> {
    Road16_62_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road16_62: std::sync::OnceLock<Road16_62_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road16_62_get() -> &'static TemplateTypeClass {
    &Road16_62.get_or_init(|| unsafe { __static_init_Road16_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road16_62_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road16_62.get_or_init(|| unsafe { __static_init_Road16_62() });
    &mut (*(cell as *const Road16_62_SyncCell<TemplateTypeClass> as *mut Road16_62_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road17_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Road17_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road17_63_SyncCell<T> {}
unsafe impl<T> Send for Road17_63_SyncCell<T> {}

unsafe fn __static_init_Road17_63() -> Road17_63_SyncCell<TemplateTypeClass> {
    Road17_63_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road17_63: std::sync::OnceLock<Road17_63_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road17_63_get() -> &'static TemplateTypeClass {
    &Road17_63.get_or_init(|| unsafe { __static_init_Road17_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road17_63_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road17_63.get_or_init(|| unsafe { __static_init_Road17_63() });
    &mut (*(cell as *const Road17_63_SyncCell<TemplateTypeClass> as *mut Road17_63_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road18_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Road18_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road18_64_SyncCell<T> {}
unsafe impl<T> Send for Road18_64_SyncCell<T> {}

unsafe fn __static_init_Road18_64() -> Road18_64_SyncCell<TemplateTypeClass> {
    Road18_64_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road18_64: std::sync::OnceLock<Road18_64_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road18_64_get() -> &'static TemplateTypeClass {
    &Road18_64.get_or_init(|| unsafe { __static_init_Road18_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road18_64_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road18_64.get_or_init(|| unsafe { __static_init_Road18_64() });
    &mut (*(cell as *const Road18_64_SyncCell<TemplateTypeClass> as *mut Road18_64_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road19_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Road19_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road19_65_SyncCell<T> {}
unsafe impl<T> Send for Road19_65_SyncCell<T> {}

unsafe fn __static_init_Road19_65() -> Road19_65_SyncCell<TemplateTypeClass> {
    Road19_65_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road19_65: std::sync::OnceLock<Road19_65_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road19_65_get() -> &'static TemplateTypeClass {
    &Road19_65.get_or_init(|| unsafe { __static_init_Road19_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road19_65_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road19_65.get_or_init(|| unsafe { __static_init_Road19_65() });
    &mut (*(cell as *const Road19_65_SyncCell<TemplateTypeClass> as *mut Road19_65_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road20_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Road20_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road20_66_SyncCell<T> {}
unsafe impl<T> Send for Road20_66_SyncCell<T> {}

unsafe fn __static_init_Road20_66() -> Road20_66_SyncCell<TemplateTypeClass> {
    Road20_66_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road20_66: std::sync::OnceLock<Road20_66_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road20_66_get() -> &'static TemplateTypeClass {
    &Road20_66.get_or_init(|| unsafe { __static_init_Road20_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road20_66_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road20_66.get_or_init(|| unsafe { __static_init_Road20_66() });
    &mut (*(cell as *const Road20_66_SyncCell<TemplateTypeClass> as *mut Road20_66_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road21_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Road21_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road21_67_SyncCell<T> {}
unsafe impl<T> Send for Road21_67_SyncCell<T> {}

unsafe fn __static_init_Road21_67() -> Road21_67_SyncCell<TemplateTypeClass> {
    Road21_67_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road21_67: std::sync::OnceLock<Road21_67_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road21_67_get() -> &'static TemplateTypeClass {
    &Road21_67.get_or_init(|| unsafe { __static_init_Road21_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road21_67_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road21_67.get_or_init(|| unsafe { __static_init_Road21_67() });
    &mut (*(cell as *const Road21_67_SyncCell<TemplateTypeClass> as *mut Road21_67_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road22_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Road22_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road22_68_SyncCell<T> {}
unsafe impl<T> Send for Road22_68_SyncCell<T> {}

unsafe fn __static_init_Road22_68() -> Road22_68_SyncCell<TemplateTypeClass> {
    Road22_68_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road22_68: std::sync::OnceLock<Road22_68_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road22_68_get() -> &'static TemplateTypeClass {
    &Road22_68.get_or_init(|| unsafe { __static_init_Road22_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road22_68_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road22_68.get_or_init(|| unsafe { __static_init_Road22_68() });
    &mut (*(cell as *const Road22_68_SyncCell<TemplateTypeClass> as *mut Road22_68_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road23_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Road23_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road23_69_SyncCell<T> {}
unsafe impl<T> Send for Road23_69_SyncCell<T> {}

unsafe fn __static_init_Road23_69() -> Road23_69_SyncCell<TemplateTypeClass> {
    Road23_69_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road23_69: std::sync::OnceLock<Road23_69_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road23_69_get() -> &'static TemplateTypeClass {
    &Road23_69.get_or_init(|| unsafe { __static_init_Road23_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road23_69_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road23_69.get_or_init(|| unsafe { __static_init_Road23_69() });
    &mut (*(cell as *const Road23_69_SyncCell<TemplateTypeClass> as *mut Road23_69_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road24_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Road24_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road24_70_SyncCell<T> {}
unsafe impl<T> Send for Road24_70_SyncCell<T> {}

unsafe fn __static_init_Road24_70() -> Road24_70_SyncCell<TemplateTypeClass> {
    Road24_70_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road24_70: std::sync::OnceLock<Road24_70_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road24_70_get() -> &'static TemplateTypeClass {
    &Road24_70.get_or_init(|| unsafe { __static_init_Road24_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road24_70_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road24_70.get_or_init(|| unsafe { __static_init_Road24_70() });
    &mut (*(cell as *const Road24_70_SyncCell<TemplateTypeClass> as *mut Road24_70_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road25_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Road25_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road25_71_SyncCell<T> {}
unsafe impl<T> Send for Road25_71_SyncCell<T> {}

unsafe fn __static_init_Road25_71() -> Road25_71_SyncCell<TemplateTypeClass> {
    Road25_71_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road25_71: std::sync::OnceLock<Road25_71_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road25_71_get() -> &'static TemplateTypeClass {
    &Road25_71.get_or_init(|| unsafe { __static_init_Road25_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road25_71_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road25_71.get_or_init(|| unsafe { __static_init_Road25_71() });
    &mut (*(cell as *const Road25_71_SyncCell<TemplateTypeClass> as *mut Road25_71_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road26_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Road26_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road26_72_SyncCell<T> {}
unsafe impl<T> Send for Road26_72_SyncCell<T> {}

unsafe fn __static_init_Road26_72() -> Road26_72_SyncCell<TemplateTypeClass> {
    Road26_72_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road26_72: std::sync::OnceLock<Road26_72_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road26_72_get() -> &'static TemplateTypeClass {
    &Road26_72.get_or_init(|| unsafe { __static_init_Road26_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road26_72_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road26_72.get_or_init(|| unsafe { __static_init_Road26_72() });
    &mut (*(cell as *const Road26_72_SyncCell<TemplateTypeClass> as *mut Road26_72_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road27_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Road27_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road27_73_SyncCell<T> {}
unsafe impl<T> Send for Road27_73_SyncCell<T> {}

unsafe fn __static_init_Road27_73() -> Road27_73_SyncCell<TemplateTypeClass> {
    Road27_73_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road27_73: std::sync::OnceLock<Road27_73_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road27_73_get() -> &'static TemplateTypeClass {
    &Road27_73.get_or_init(|| unsafe { __static_init_Road27_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road27_73_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road27_73.get_or_init(|| unsafe { __static_init_Road27_73() });
    &mut (*(cell as *const Road27_73_SyncCell<TemplateTypeClass> as *mut Road27_73_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road28_74_SyncCell<T>(T);
impl<T> std::ops::Deref for Road28_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road28_74_SyncCell<T> {}
unsafe impl<T> Send for Road28_74_SyncCell<T> {}

unsafe fn __static_init_Road28_74() -> Road28_74_SyncCell<TemplateTypeClass> {
    Road28_74_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road28_74: std::sync::OnceLock<Road28_74_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road28_74_get() -> &'static TemplateTypeClass {
    &Road28_74.get_or_init(|| unsafe { __static_init_Road28_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road28_74_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road28_74.get_or_init(|| unsafe { __static_init_Road28_74() });
    &mut (*(cell as *const Road28_74_SyncCell<TemplateTypeClass> as *mut Road28_74_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road29_75_SyncCell<T>(T);
impl<T> std::ops::Deref for Road29_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road29_75_SyncCell<T> {}
unsafe impl<T> Send for Road29_75_SyncCell<T> {}

unsafe fn __static_init_Road29_75() -> Road29_75_SyncCell<TemplateTypeClass> {
    Road29_75_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road29_75: std::sync::OnceLock<Road29_75_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road29_75_get() -> &'static TemplateTypeClass {
    &Road29_75.get_or_init(|| unsafe { __static_init_Road29_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road29_75_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road29_75.get_or_init(|| unsafe { __static_init_Road29_75() });
    &mut (*(cell as *const Road29_75_SyncCell<TemplateTypeClass> as *mut Road29_75_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road30_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Road30_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road30_76_SyncCell<T> {}
unsafe impl<T> Send for Road30_76_SyncCell<T> {}

unsafe fn __static_init_Road30_76() -> Road30_76_SyncCell<TemplateTypeClass> {
    Road30_76_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road30_76: std::sync::OnceLock<Road30_76_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road30_76_get() -> &'static TemplateTypeClass {
    &Road30_76.get_or_init(|| unsafe { __static_init_Road30_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road30_76_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road30_76.get_or_init(|| unsafe { __static_init_Road30_76() });
    &mut (*(cell as *const Road30_76_SyncCell<TemplateTypeClass> as *mut Road30_76_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road31_77_SyncCell<T>(T);
impl<T> std::ops::Deref for Road31_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road31_77_SyncCell<T> {}
unsafe impl<T> Send for Road31_77_SyncCell<T> {}

unsafe fn __static_init_Road31_77() -> Road31_77_SyncCell<TemplateTypeClass> {
    Road31_77_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road31_77: std::sync::OnceLock<Road31_77_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road31_77_get() -> &'static TemplateTypeClass {
    &Road31_77.get_or_init(|| unsafe { __static_init_Road31_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road31_77_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road31_77.get_or_init(|| unsafe { __static_init_Road31_77() });
    &mut (*(cell as *const Road31_77_SyncCell<TemplateTypeClass> as *mut Road31_77_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road32_78_SyncCell<T>(T);
impl<T> std::ops::Deref for Road32_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road32_78_SyncCell<T> {}
unsafe impl<T> Send for Road32_78_SyncCell<T> {}

unsafe fn __static_init_Road32_78() -> Road32_78_SyncCell<TemplateTypeClass> {
    Road32_78_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road32_78: std::sync::OnceLock<Road32_78_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road32_78_get() -> &'static TemplateTypeClass {
    &Road32_78.get_or_init(|| unsafe { __static_init_Road32_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road32_78_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road32_78.get_or_init(|| unsafe { __static_init_Road32_78() });
    &mut (*(cell as *const Road32_78_SyncCell<TemplateTypeClass> as *mut Road32_78_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road33_79_SyncCell<T>(T);
impl<T> std::ops::Deref for Road33_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road33_79_SyncCell<T> {}
unsafe impl<T> Send for Road33_79_SyncCell<T> {}

unsafe fn __static_init_Road33_79() -> Road33_79_SyncCell<TemplateTypeClass> {
    Road33_79_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road33_79: std::sync::OnceLock<Road33_79_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road33_79_get() -> &'static TemplateTypeClass {
    &Road33_79.get_or_init(|| unsafe { __static_init_Road33_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road33_79_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road33_79.get_or_init(|| unsafe { __static_init_Road33_79() });
    &mut (*(cell as *const Road33_79_SyncCell<TemplateTypeClass> as *mut Road33_79_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road34_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Road34_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road34_80_SyncCell<T> {}
unsafe impl<T> Send for Road34_80_SyncCell<T> {}

unsafe fn __static_init_Road34_80() -> Road34_80_SyncCell<TemplateTypeClass> {
    Road34_80_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road34_80: std::sync::OnceLock<Road34_80_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road34_80_get() -> &'static TemplateTypeClass {
    &Road34_80.get_or_init(|| unsafe { __static_init_Road34_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road34_80_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road34_80.get_or_init(|| unsafe { __static_init_Road34_80() });
    &mut (*(cell as *const Road34_80_SyncCell<TemplateTypeClass> as *mut Road34_80_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road35_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Road35_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road35_81_SyncCell<T> {}
unsafe impl<T> Send for Road35_81_SyncCell<T> {}

unsafe fn __static_init_Road35_81() -> Road35_81_SyncCell<TemplateTypeClass> {
    Road35_81_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road35_81: std::sync::OnceLock<Road35_81_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road35_81_get() -> &'static TemplateTypeClass {
    &Road35_81.get_or_init(|| unsafe { __static_init_Road35_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road35_81_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road35_81.get_or_init(|| unsafe { __static_init_Road35_81() });
    &mut (*(cell as *const Road35_81_SyncCell<TemplateTypeClass> as *mut Road35_81_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road36_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Road36_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road36_82_SyncCell<T> {}
unsafe impl<T> Send for Road36_82_SyncCell<T> {}

unsafe fn __static_init_Road36_82() -> Road36_82_SyncCell<TemplateTypeClass> {
    Road36_82_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road36_82: std::sync::OnceLock<Road36_82_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road36_82_get() -> &'static TemplateTypeClass {
    &Road36_82.get_or_init(|| unsafe { __static_init_Road36_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road36_82_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road36_82.get_or_init(|| unsafe { __static_init_Road36_82() });
    &mut (*(cell as *const Road36_82_SyncCell<TemplateTypeClass> as *mut Road36_82_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road37_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Road37_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road37_83_SyncCell<T> {}
unsafe impl<T> Send for Road37_83_SyncCell<T> {}

unsafe fn __static_init_Road37_83() -> Road37_83_SyncCell<TemplateTypeClass> {
    Road37_83_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road37_83: std::sync::OnceLock<Road37_83_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road37_83_get() -> &'static TemplateTypeClass {
    &Road37_83.get_or_init(|| unsafe { __static_init_Road37_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road37_83_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road37_83.get_or_init(|| unsafe { __static_init_Road37_83() });
    &mut (*(cell as *const Road37_83_SyncCell<TemplateTypeClass> as *mut Road37_83_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road38_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Road38_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road38_84_SyncCell<T> {}
unsafe impl<T> Send for Road38_84_SyncCell<T> {}

unsafe fn __static_init_Road38_84() -> Road38_84_SyncCell<TemplateTypeClass> {
    Road38_84_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road38_84: std::sync::OnceLock<Road38_84_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road38_84_get() -> &'static TemplateTypeClass {
    &Road38_84.get_or_init(|| unsafe { __static_init_Road38_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road38_84_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road38_84.get_or_init(|| unsafe { __static_init_Road38_84() });
    &mut (*(cell as *const Road38_84_SyncCell<TemplateTypeClass> as *mut Road38_84_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road39_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Road39_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road39_85_SyncCell<T> {}
unsafe impl<T> Send for Road39_85_SyncCell<T> {}

unsafe fn __static_init_Road39_85() -> Road39_85_SyncCell<TemplateTypeClass> {
    Road39_85_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road39_85: std::sync::OnceLock<Road39_85_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road39_85_get() -> &'static TemplateTypeClass {
    &Road39_85.get_or_init(|| unsafe { __static_init_Road39_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road39_85_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road39_85.get_or_init(|| unsafe { __static_init_Road39_85() });
    &mut (*(cell as *const Road39_85_SyncCell<TemplateTypeClass> as *mut Road39_85_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road40_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Road40_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road40_86_SyncCell<T> {}
unsafe impl<T> Send for Road40_86_SyncCell<T> {}

unsafe fn __static_init_Road40_86() -> Road40_86_SyncCell<TemplateTypeClass> {
    Road40_86_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road40_86: std::sync::OnceLock<Road40_86_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road40_86_get() -> &'static TemplateTypeClass {
    &Road40_86.get_or_init(|| unsafe { __static_init_Road40_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road40_86_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road40_86.get_or_init(|| unsafe { __static_init_Road40_86() });
    &mut (*(cell as *const Road40_86_SyncCell<TemplateTypeClass> as *mut Road40_86_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road41_87_SyncCell<T>(T);
impl<T> std::ops::Deref for Road41_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road41_87_SyncCell<T> {}
unsafe impl<T> Send for Road41_87_SyncCell<T> {}

unsafe fn __static_init_Road41_87() -> Road41_87_SyncCell<TemplateTypeClass> {
    Road41_87_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road41_87: std::sync::OnceLock<Road41_87_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road41_87_get() -> &'static TemplateTypeClass {
    &Road41_87.get_or_init(|| unsafe { __static_init_Road41_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road41_87_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road41_87.get_or_init(|| unsafe { __static_init_Road41_87() });
    &mut (*(cell as *const Road41_87_SyncCell<TemplateTypeClass> as *mut Road41_87_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road42_88_SyncCell<T>(T);
impl<T> std::ops::Deref for Road42_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road42_88_SyncCell<T> {}
unsafe impl<T> Send for Road42_88_SyncCell<T> {}

unsafe fn __static_init_Road42_88() -> Road42_88_SyncCell<TemplateTypeClass> {
    Road42_88_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road42_88: std::sync::OnceLock<Road42_88_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road42_88_get() -> &'static TemplateTypeClass {
    &Road42_88.get_or_init(|| unsafe { __static_init_Road42_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road42_88_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road42_88.get_or_init(|| unsafe { __static_init_Road42_88() });
    &mut (*(cell as *const Road42_88_SyncCell<TemplateTypeClass> as *mut Road42_88_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road43_89_SyncCell<T>(T);
impl<T> std::ops::Deref for Road43_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road43_89_SyncCell<T> {}
unsafe impl<T> Send for Road43_89_SyncCell<T> {}

unsafe fn __static_init_Road43_89() -> Road43_89_SyncCell<TemplateTypeClass> {
    Road43_89_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Road43_89: std::sync::OnceLock<Road43_89_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road43_89_get() -> &'static TemplateTypeClass {
    &Road43_89.get_or_init(|| unsafe { __static_init_Road43_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road43_89_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Road43_89.get_or_init(|| unsafe { __static_init_Road43_89() });
    &mut (*(cell as *const Road43_89_SyncCell<TemplateTypeClass> as *mut Road43_89_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Water_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Water_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Water_90_SyncCell<T> {}
unsafe impl<T> Send for Water_90_SyncCell<T> {}

unsafe fn __static_init_Water_90() -> Water_90_SyncCell<TemplateTypeClass> {
    Water_90_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Water_90: std::sync::OnceLock<Water_90_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Water_90_get() -> &'static TemplateTypeClass {
    &Water_90.get_or_init(|| unsafe { __static_init_Water_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Water_90_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Water_90.get_or_init(|| unsafe { __static_init_Water_90() });
    &mut (*(cell as *const Water_90_SyncCell<TemplateTypeClass> as *mut Water_90_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Water2_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Water2_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Water2_91_SyncCell<T> {}
unsafe impl<T> Send for Water2_91_SyncCell<T> {}

unsafe fn __static_init_Water2_91() -> Water2_91_SyncCell<TemplateTypeClass> {
    Water2_91_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Water2_91: std::sync::OnceLock<Water2_91_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Water2_91_get() -> &'static TemplateTypeClass {
    &Water2_91.get_or_init(|| unsafe { __static_init_Water2_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Water2_91_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Water2_91.get_or_init(|| unsafe { __static_init_Water2_91() });
    &mut (*(cell as *const Water2_91_SyncCell<TemplateTypeClass> as *mut Water2_91_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore1_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore1_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore1_92_SyncCell<T> {}
unsafe impl<T> Send for Shore1_92_SyncCell<T> {}

unsafe fn __static_init_Shore1_92() -> Shore1_92_SyncCell<TemplateTypeClass> {
    Shore1_92_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope111111_43_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore1_92: std::sync::OnceLock<Shore1_92_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore1_92_get() -> &'static TemplateTypeClass {
    &Shore1_92.get_or_init(|| unsafe { __static_init_Shore1_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore1_92_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore1_92.get_or_init(|| unsafe { __static_init_Shore1_92() });
    &mut (*(cell as *const Shore1_92_SyncCell<TemplateTypeClass> as *mut Shore1_92_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore2_93_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore2_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore2_93_SyncCell<T> {}
unsafe impl<T> Send for Shore2_93_SyncCell<T> {}

unsafe fn __static_init_Shore2_93() -> Shore2_93_SyncCell<TemplateTypeClass> {
    Shore2_93_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope111_38_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore2_93: std::sync::OnceLock<Shore2_93_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore2_93_get() -> &'static TemplateTypeClass {
    &Shore2_93.get_or_init(|| unsafe { __static_init_Shore2_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore2_93_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore2_93.get_or_init(|| unsafe { __static_init_Shore2_93() });
    &mut (*(cell as *const Shore2_93_SyncCell<TemplateTypeClass> as *mut Shore2_93_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore3_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore3_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore3_94_SyncCell<T> {}
unsafe impl<T> Send for Shore3_94_SyncCell<T> {}

unsafe fn __static_init_Shore3_94() -> Shore3_94_SyncCell<TemplateTypeClass> {
    Shore3_94_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore3_94: std::sync::OnceLock<Shore3_94_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore3_94_get() -> &'static TemplateTypeClass {
    &Shore3_94.get_or_init(|| unsafe { __static_init_Shore3_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore3_94_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore3_94.get_or_init(|| unsafe { __static_init_Shore3_94() });
    &mut (*(cell as *const Shore3_94_SyncCell<TemplateTypeClass> as *mut Shore3_94_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore4_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore4_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore4_95_SyncCell<T> {}
unsafe impl<T> Send for Shore4_95_SyncCell<T> {}

unsafe fn __static_init_Shore4_95() -> Shore4_95_SyncCell<TemplateTypeClass> {
    Shore4_95_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore4_95: std::sync::OnceLock<Shore4_95_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore4_95_get() -> &'static TemplateTypeClass {
    &Shore4_95.get_or_init(|| unsafe { __static_init_Shore4_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore4_95_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore4_95.get_or_init(|| unsafe { __static_init_Shore4_95() });
    &mut (*(cell as *const Shore4_95_SyncCell<TemplateTypeClass> as *mut Shore4_95_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore5_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore5_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore5_96_SyncCell<T> {}
unsafe impl<T> Send for Shore5_96_SyncCell<T> {}

unsafe fn __static_init_Shore5_96() -> Shore5_96_SyncCell<TemplateTypeClass> {
    Shore5_96_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope111111_43_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore5_96: std::sync::OnceLock<Shore5_96_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore5_96_get() -> &'static TemplateTypeClass {
    &Shore5_96.get_or_init(|| unsafe { __static_init_Shore5_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore5_96_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore5_96.get_or_init(|| unsafe { __static_init_Shore5_96() });
    &mut (*(cell as *const Shore5_96_SyncCell<TemplateTypeClass> as *mut Shore5_96_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore6_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore6_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore6_97_SyncCell<T> {}
unsafe impl<T> Send for Shore6_97_SyncCell<T> {}

unsafe fn __static_init_Shore6_97() -> Shore6_97_SyncCell<TemplateTypeClass> {
    Shore6_97_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope111111_43_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore6_97: std::sync::OnceLock<Shore6_97_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore6_97_get() -> &'static TemplateTypeClass {
    &Shore6_97.get_or_init(|| unsafe { __static_init_Shore6_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore6_97_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore6_97.get_or_init(|| unsafe { __static_init_Shore6_97() });
    &mut (*(cell as *const Shore6_97_SyncCell<TemplateTypeClass> as *mut Shore6_97_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore7_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore7_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore7_98_SyncCell<T> {}
unsafe impl<T> Send for Shore7_98_SyncCell<T> {}

unsafe fn __static_init_Shore7_98() -> Shore7_98_SyncCell<TemplateTypeClass> {
    Shore7_98_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore7_98: std::sync::OnceLock<Shore7_98_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore7_98_get() -> &'static TemplateTypeClass {
    &Shore7_98.get_or_init(|| unsafe { __static_init_Shore7_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore7_98_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore7_98.get_or_init(|| unsafe { __static_init_Shore7_98() });
    &mut (*(cell as *const Shore7_98_SyncCell<TemplateTypeClass> as *mut Shore7_98_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore8_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore8_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore8_99_SyncCell<T> {}
unsafe impl<T> Send for Shore8_99_SyncCell<T> {}

unsafe fn __static_init_Shore8_99() -> Shore8_99_SyncCell<TemplateTypeClass> {
    Shore8_99_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope11111111_42_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore8_99: std::sync::OnceLock<Shore8_99_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore8_99_get() -> &'static TemplateTypeClass {
    &Shore8_99.get_or_init(|| unsafe { __static_init_Shore8_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore8_99_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore8_99.get_or_init(|| unsafe { __static_init_Shore8_99() });
    &mut (*(cell as *const Shore8_99_SyncCell<TemplateTypeClass> as *mut Shore8_99_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore9_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore9_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore9_100_SyncCell<T> {}
unsafe impl<T> Send for Shore9_100_SyncCell<T> {}

unsafe fn __static_init_Shore9_100() -> Shore9_100_SyncCell<TemplateTypeClass> {
    Shore9_100_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope111111011_41_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore9_100: std::sync::OnceLock<Shore9_100_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore9_100_get() -> &'static TemplateTypeClass {
    &Shore9_100.get_or_init(|| unsafe { __static_init_Shore9_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore9_100_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore9_100.get_or_init(|| unsafe { __static_init_Shore9_100() });
    &mut (*(cell as *const Shore9_100_SyncCell<TemplateTypeClass> as *mut Shore9_100_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore10_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore10_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore10_101_SyncCell<T> {}
unsafe impl<T> Send for Shore10_101_SyncCell<T> {}

unsafe fn __static_init_Shore10_101() -> Shore10_101_SyncCell<TemplateTypeClass> {
    Shore10_101_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore10_101: std::sync::OnceLock<Shore10_101_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore10_101_get() -> &'static TemplateTypeClass {
    &Shore10_101.get_or_init(|| unsafe { __static_init_Shore10_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore10_101_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore10_101.get_or_init(|| unsafe { __static_init_Shore10_101() });
    &mut (*(cell as *const Shore10_101_SyncCell<TemplateTypeClass> as *mut Shore10_101_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore11_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore11_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore11_102_SyncCell<T> {}
unsafe impl<T> Send for Shore11_102_SyncCell<T> {}

unsafe fn __static_init_Shore11_102() -> Shore11_102_SyncCell<TemplateTypeClass> {
    Shore11_102_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1001_33_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore11_102: std::sync::OnceLock<Shore11_102_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore11_102_get() -> &'static TemplateTypeClass {
    &Shore11_102.get_or_init(|| unsafe { __static_init_Shore11_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore11_102_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore11_102.get_or_init(|| unsafe { __static_init_Shore11_102() });
    &mut (*(cell as *const Shore11_102_SyncCell<TemplateTypeClass> as *mut Shore11_102_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore12_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore12_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore12_103_SyncCell<T> {}
unsafe impl<T> Send for Shore12_103_SyncCell<T> {}

unsafe fn __static_init_Shore12_103() -> Shore12_103_SyncCell<TemplateTypeClass> {
    Shore12_103_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000001001_16_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore12_103: std::sync::OnceLock<Shore12_103_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore12_103_get() -> &'static TemplateTypeClass {
    &Shore12_103.get_or_init(|| unsafe { __static_init_Shore12_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore12_103_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore12_103.get_or_init(|| unsafe { __static_init_Shore12_103() });
    &mut (*(cell as *const Shore12_103_SyncCell<TemplateTypeClass> as *mut Shore12_103_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore13_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore13_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore13_104_SyncCell<T> {}
unsafe impl<T> Send for Shore13_104_SyncCell<T> {}

unsafe fn __static_init_Shore13_104() -> Shore13_104_SyncCell<TemplateTypeClass> {
    Shore13_104_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope0000001_15_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore13_104: std::sync::OnceLock<Shore13_104_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore13_104_get() -> &'static TemplateTypeClass {
    &Shore13_104.get_or_init(|| unsafe { __static_init_Shore13_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore13_104_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore13_104.get_or_init(|| unsafe { __static_init_Shore13_104() });
    &mut (*(cell as *const Shore13_104_SyncCell<TemplateTypeClass> as *mut Shore13_104_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore14_105_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore14_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore14_105_SyncCell<T> {}
unsafe impl<T> Send for Shore14_105_SyncCell<T> {}

unsafe fn __static_init_Shore14_105() -> Shore14_105_SyncCell<TemplateTypeClass> {
    Shore14_105_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00000011_14_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore14_105: std::sync::OnceLock<Shore14_105_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore14_105_get() -> &'static TemplateTypeClass {
    &Shore14_105.get_or_init(|| unsafe { __static_init_Shore14_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore14_105_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore14_105.get_or_init(|| unsafe { __static_init_Shore14_105() });
    &mut (*(cell as *const Shore14_105_SyncCell<TemplateTypeClass> as *mut Shore14_105_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore15_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore15_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore15_106_SyncCell<T> {}
unsafe impl<T> Send for Shore15_106_SyncCell<T> {}

unsafe fn __static_init_Shore15_106() -> Shore15_106_SyncCell<TemplateTypeClass> {
    Shore15_106_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000000101_13_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore15_106: std::sync::OnceLock<Shore15_106_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore15_106_get() -> &'static TemplateTypeClass {
    &Shore15_106.get_or_init(|| unsafe { __static_init_Shore15_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore15_106_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore15_106.get_or_init(|| unsafe { __static_init_Shore15_106() });
    &mut (*(cell as *const Shore15_106_SyncCell<TemplateTypeClass> as *mut Shore15_106_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore16_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore16_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore16_107_SyncCell<T> {}
unsafe impl<T> Send for Shore16_107_SyncCell<T> {}

unsafe fn __static_init_Shore16_107() -> Shore16_107_SyncCell<TemplateTypeClass> {
    Shore16_107_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore16_107: std::sync::OnceLock<Shore16_107_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore16_107_get() -> &'static TemplateTypeClass {
    &Shore16_107.get_or_init(|| unsafe { __static_init_Shore16_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore16_107_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore16_107.get_or_init(|| unsafe { __static_init_Shore16_107() });
    &mut (*(cell as *const Shore16_107_SyncCell<TemplateTypeClass> as *mut Shore16_107_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore17_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore17_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore17_108_SyncCell<T> {}
unsafe impl<T> Send for Shore17_108_SyncCell<T> {}

unsafe fn __static_init_Shore17_108() -> Shore17_108_SyncCell<TemplateTypeClass> {
    Shore17_108_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore17_108: std::sync::OnceLock<Shore17_108_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore17_108_get() -> &'static TemplateTypeClass {
    &Shore17_108.get_or_init(|| unsafe { __static_init_Shore17_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore17_108_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore17_108.get_or_init(|| unsafe { __static_init_Shore17_108() });
    &mut (*(cell as *const Shore17_108_SyncCell<TemplateTypeClass> as *mut Shore17_108_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore18_109_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore18_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore18_109_SyncCell<T> {}
unsafe impl<T> Send for Shore18_109_SyncCell<T> {}

unsafe fn __static_init_Shore18_109() -> Shore18_109_SyncCell<TemplateTypeClass> {
    Shore18_109_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore18_109: std::sync::OnceLock<Shore18_109_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore18_109_get() -> &'static TemplateTypeClass {
    &Shore18_109.get_or_init(|| unsafe { __static_init_Shore18_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore18_109_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore18_109.get_or_init(|| unsafe { __static_init_Shore18_109() });
    &mut (*(cell as *const Shore18_109_SyncCell<TemplateTypeClass> as *mut Shore18_109_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore19_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore19_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore19_110_SyncCell<T> {}
unsafe impl<T> Send for Shore19_110_SyncCell<T> {}

unsafe fn __static_init_Shore19_110() -> Shore19_110_SyncCell<TemplateTypeClass> {
    Shore19_110_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore19_110: std::sync::OnceLock<Shore19_110_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore19_110_get() -> &'static TemplateTypeClass {
    &Shore19_110.get_or_init(|| unsafe { __static_init_Shore19_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore19_110_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore19_110.get_or_init(|| unsafe { __static_init_Shore19_110() });
    &mut (*(cell as *const Shore19_110_SyncCell<TemplateTypeClass> as *mut Shore19_110_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore20_111_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore20_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore20_111_SyncCell<T> {}
unsafe impl<T> Send for Shore20_111_SyncCell<T> {}

unsafe fn __static_init_Shore20_111() -> Shore20_111_SyncCell<TemplateTypeClass> {
    Shore20_111_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore20_111: std::sync::OnceLock<Shore20_111_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore20_111_get() -> &'static TemplateTypeClass {
    &Shore20_111.get_or_init(|| unsafe { __static_init_Shore20_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore20_111_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore20_111.get_or_init(|| unsafe { __static_init_Shore20_111() });
    &mut (*(cell as *const Shore20_111_SyncCell<TemplateTypeClass> as *mut Shore20_111_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore21_112_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore21_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore21_112_SyncCell<T> {}
unsafe impl<T> Send for Shore21_112_SyncCell<T> {}

unsafe fn __static_init_Shore21_112() -> Shore21_112_SyncCell<TemplateTypeClass> {
    Shore21_112_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore21_112: std::sync::OnceLock<Shore21_112_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore21_112_get() -> &'static TemplateTypeClass {
    &Shore21_112.get_or_init(|| unsafe { __static_init_Shore21_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore21_112_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore21_112.get_or_init(|| unsafe { __static_init_Shore21_112() });
    &mut (*(cell as *const Shore21_112_SyncCell<TemplateTypeClass> as *mut Shore21_112_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore22_113_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore22_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore22_113_SyncCell<T> {}
unsafe impl<T> Send for Shore22_113_SyncCell<T> {}

unsafe fn __static_init_Shore22_113() -> Shore22_113_SyncCell<TemplateTypeClass> {
    Shore22_113_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore22_113: std::sync::OnceLock<Shore22_113_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore22_113_get() -> &'static TemplateTypeClass {
    &Shore22_113.get_or_init(|| unsafe { __static_init_Shore22_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore22_113_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore22_113.get_or_init(|| unsafe { __static_init_Shore22_113() });
    &mut (*(cell as *const Shore22_113_SyncCell<TemplateTypeClass> as *mut Shore22_113_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore23_114_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore23_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore23_114_SyncCell<T> {}
unsafe impl<T> Send for Shore23_114_SyncCell<T> {}

unsafe fn __static_init_Shore23_114() -> Shore23_114_SyncCell<TemplateTypeClass> {
    Shore23_114_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore23_114: std::sync::OnceLock<Shore23_114_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore23_114_get() -> &'static TemplateTypeClass {
    &Shore23_114.get_or_init(|| unsafe { __static_init_Shore23_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore23_114_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore23_114.get_or_init(|| unsafe { __static_init_Shore23_114() });
    &mut (*(cell as *const Shore23_114_SyncCell<TemplateTypeClass> as *mut Shore23_114_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore24_115_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore24_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore24_115_SyncCell<T> {}
unsafe impl<T> Send for Shore24_115_SyncCell<T> {}

unsafe fn __static_init_Shore24_115() -> Shore24_115_SyncCell<TemplateTypeClass> {
    Shore24_115_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000001_17_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore24_115: std::sync::OnceLock<Shore24_115_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore24_115_get() -> &'static TemplateTypeClass {
    &Shore24_115.get_or_init(|| unsafe { __static_init_Shore24_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore24_115_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore24_115.get_or_init(|| unsafe { __static_init_Shore24_115() });
    &mut (*(cell as *const Shore24_115_SyncCell<TemplateTypeClass> as *mut Shore24_115_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore25_116_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore25_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore25_116_SyncCell<T> {}
unsafe impl<T> Send for Shore25_116_SyncCell<T> {}

unsafe fn __static_init_Shore25_116() -> Shore25_116_SyncCell<TemplateTypeClass> {
    Shore25_116_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope0001_21_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore25_116: std::sync::OnceLock<Shore25_116_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore25_116_get() -> &'static TemplateTypeClass {
    &Shore25_116.get_or_init(|| unsafe { __static_init_Shore25_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore25_116_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore25_116.get_or_init(|| unsafe { __static_init_Shore25_116() });
    &mut (*(cell as *const Shore25_116_SyncCell<TemplateTypeClass> as *mut Shore25_116_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore26_117_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore26_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore26_117_SyncCell<T> {}
unsafe impl<T> Send for Shore26_117_SyncCell<T> {}

unsafe fn __static_init_Shore26_117() -> Shore26_117_SyncCell<TemplateTypeClass> {
    Shore26_117_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore26_117: std::sync::OnceLock<Shore26_117_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore26_117_get() -> &'static TemplateTypeClass {
    &Shore26_117.get_or_init(|| unsafe { __static_init_Shore26_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore26_117_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore26_117.get_or_init(|| unsafe { __static_init_Shore26_117() });
    &mut (*(cell as *const Shore26_117_SyncCell<TemplateTypeClass> as *mut Shore26_117_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore27_118_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore27_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore27_118_SyncCell<T> {}
unsafe impl<T> Send for Shore27_118_SyncCell<T> {}

unsafe fn __static_init_Shore27_118() -> Shore27_118_SyncCell<TemplateTypeClass> {
    Shore27_118_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore27_118: std::sync::OnceLock<Shore27_118_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore27_118_get() -> &'static TemplateTypeClass {
    &Shore27_118.get_or_init(|| unsafe { __static_init_Shore27_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore27_118_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore27_118.get_or_init(|| unsafe { __static_init_Shore27_118() });
    &mut (*(cell as *const Shore27_118_SyncCell<TemplateTypeClass> as *mut Shore27_118_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore28_119_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore28_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore28_119_SyncCell<T> {}
unsafe impl<T> Send for Shore28_119_SyncCell<T> {}

unsafe fn __static_init_Shore28_119() -> Shore28_119_SyncCell<TemplateTypeClass> {
    Shore28_119_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore28_119: std::sync::OnceLock<Shore28_119_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore28_119_get() -> &'static TemplateTypeClass {
    &Shore28_119.get_or_init(|| unsafe { __static_init_Shore28_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore28_119_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore28_119.get_or_init(|| unsafe { __static_init_Shore28_119() });
    &mut (*(cell as *const Shore28_119_SyncCell<TemplateTypeClass> as *mut Shore28_119_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore29_120_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore29_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore29_120_SyncCell<T> {}
unsafe impl<T> Send for Shore29_120_SyncCell<T> {}

unsafe fn __static_init_Shore29_120() -> Shore29_120_SyncCell<TemplateTypeClass> {
    Shore29_120_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00000001_12_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore29_120: std::sync::OnceLock<Shore29_120_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore29_120_get() -> &'static TemplateTypeClass {
    &Shore29_120.get_or_init(|| unsafe { __static_init_Shore29_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore29_120_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore29_120.get_or_init(|| unsafe { __static_init_Shore29_120() });
    &mut (*(cell as *const Shore29_120_SyncCell<TemplateTypeClass> as *mut Shore29_120_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore30_121_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore30_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore30_121_SyncCell<T> {}
unsafe impl<T> Send for Shore30_121_SyncCell<T> {}

unsafe fn __static_init_Shore30_121() -> Shore30_121_SyncCell<TemplateTypeClass> {
    Shore30_121_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore30_121: std::sync::OnceLock<Shore30_121_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore30_121_get() -> &'static TemplateTypeClass {
    &Shore30_121.get_or_init(|| unsafe { __static_init_Shore30_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore30_121_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore30_121.get_or_init(|| unsafe { __static_init_Shore30_121() });
    &mut (*(cell as *const Shore30_121_SyncCell<TemplateTypeClass> as *mut Shore30_121_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore31_122_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore31_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore31_122_SyncCell<T> {}
unsafe impl<T> Send for Shore31_122_SyncCell<T> {}

unsafe fn __static_init_Shore31_122() -> Shore31_122_SyncCell<TemplateTypeClass> {
    Shore31_122_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore31_122: std::sync::OnceLock<Shore31_122_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore31_122_get() -> &'static TemplateTypeClass {
    &Shore31_122.get_or_init(|| unsafe { __static_init_Shore31_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore31_122_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore31_122.get_or_init(|| unsafe { __static_init_Shore31_122() });
    &mut (*(cell as *const Shore31_122_SyncCell<TemplateTypeClass> as *mut Shore31_122_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore32_123_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore32_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore32_123_SyncCell<T> {}
unsafe impl<T> Send for Shore32_123_SyncCell<T> {}

unsafe fn __static_init_Shore32_123() -> Shore32_123_SyncCell<TemplateTypeClass> {
    Shore32_123_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore32_123: std::sync::OnceLock<Shore32_123_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore32_123_get() -> &'static TemplateTypeClass {
    &Shore32_123.get_or_init(|| unsafe { __static_init_Shore32_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore32_123_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore32_123.get_or_init(|| unsafe { __static_init_Shore32_123() });
    &mut (*(cell as *const Shore32_123_SyncCell<TemplateTypeClass> as *mut Shore32_123_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore33_124_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore33_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore33_124_SyncCell<T> {}
unsafe impl<T> Send for Shore33_124_SyncCell<T> {}

unsafe fn __static_init_Shore33_124() -> Shore33_124_SyncCell<TemplateTypeClass> {
    Shore33_124_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope001_27_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore33_124: std::sync::OnceLock<Shore33_124_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore33_124_get() -> &'static TemplateTypeClass {
    &Shore33_124.get_or_init(|| unsafe { __static_init_Shore33_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore33_124_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore33_124.get_or_init(|| unsafe { __static_init_Shore33_124() });
    &mut (*(cell as *const Shore33_124_SyncCell<TemplateTypeClass> as *mut Shore33_124_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore34_125_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore34_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore34_125_SyncCell<T> {}
unsafe impl<T> Send for Shore34_125_SyncCell<T> {}

unsafe fn __static_init_Shore34_125() -> Shore34_125_SyncCell<TemplateTypeClass> {
    Shore34_125_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope001001001_22_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore34_125: std::sync::OnceLock<Shore34_125_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore34_125_get() -> &'static TemplateTypeClass {
    &Shore34_125.get_or_init(|| unsafe { __static_init_Shore34_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore34_125_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore34_125.get_or_init(|| unsafe { __static_init_Shore34_125() });
    &mut (*(cell as *const Shore34_125_SyncCell<TemplateTypeClass> as *mut Shore34_125_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore35_126_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore35_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore35_126_SyncCell<T> {}
unsafe impl<T> Send for Shore35_126_SyncCell<T> {}

unsafe fn __static_init_Shore35_126() -> Shore35_126_SyncCell<TemplateTypeClass> {
    Shore35_126_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1001001_32_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore35_126: std::sync::OnceLock<Shore35_126_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore35_126_get() -> &'static TemplateTypeClass {
    &Shore35_126.get_or_init(|| unsafe { __static_init_Shore35_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore35_126_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore35_126.get_or_init(|| unsafe { __static_init_Shore35_126() });
    &mut (*(cell as *const Shore35_126_SyncCell<TemplateTypeClass> as *mut Shore35_126_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore36_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore36_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore36_127_SyncCell<T> {}
unsafe impl<T> Send for Shore36_127_SyncCell<T> {}

unsafe fn __static_init_Shore36_127() -> Shore36_127_SyncCell<TemplateTypeClass> {
    Shore36_127_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore36_127: std::sync::OnceLock<Shore36_127_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore36_127_get() -> &'static TemplateTypeClass {
    &Shore36_127.get_or_init(|| unsafe { __static_init_Shore36_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore36_127_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore36_127.get_or_init(|| unsafe { __static_init_Shore36_127() });
    &mut (*(cell as *const Shore36_127_SyncCell<TemplateTypeClass> as *mut Shore36_127_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore37_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore37_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore37_128_SyncCell<T> {}
unsafe impl<T> Send for Shore37_128_SyncCell<T> {}

unsafe fn __static_init_Shore37_128() -> Shore37_128_SyncCell<TemplateTypeClass> {
    Shore37_128_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore37_128: std::sync::OnceLock<Shore37_128_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore37_128_get() -> &'static TemplateTypeClass {
    &Shore37_128.get_or_init(|| unsafe { __static_init_Shore37_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore37_128_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore37_128.get_or_init(|| unsafe { __static_init_Shore37_128() });
    &mut (*(cell as *const Shore37_128_SyncCell<TemplateTypeClass> as *mut Shore37_128_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore38_129_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore38_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore38_129_SyncCell<T> {}
unsafe impl<T> Send for Shore38_129_SyncCell<T> {}

unsafe fn __static_init_Shore38_129() -> Shore38_129_SyncCell<TemplateTypeClass> {
    Shore38_129_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore38_129: std::sync::OnceLock<Shore38_129_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore38_129_get() -> &'static TemplateTypeClass {
    &Shore38_129.get_or_init(|| unsafe { __static_init_Shore38_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore38_129_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore38_129.get_or_init(|| unsafe { __static_init_Shore38_129() });
    &mut (*(cell as *const Shore38_129_SyncCell<TemplateTypeClass> as *mut Shore38_129_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore39_130_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore39_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore39_130_SyncCell<T> {}
unsafe impl<T> Send for Shore39_130_SyncCell<T> {}

unsafe fn __static_init_Shore39_130() -> Shore39_130_SyncCell<TemplateTypeClass> {
    Shore39_130_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore39_130: std::sync::OnceLock<Shore39_130_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore39_130_get() -> &'static TemplateTypeClass {
    &Shore39_130.get_or_init(|| unsafe { __static_init_Shore39_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore39_130_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore39_130.get_or_init(|| unsafe { __static_init_Shore39_130() });
    &mut (*(cell as *const Shore39_130_SyncCell<TemplateTypeClass> as *mut Shore39_130_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore40_131_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore40_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore40_131_SyncCell<T> {}
unsafe impl<T> Send for Shore40_131_SyncCell<T> {}

unsafe fn __static_init_Shore40_131() -> Shore40_131_SyncCell<TemplateTypeClass> {
    Shore40_131_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore40_131: std::sync::OnceLock<Shore40_131_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore40_131_get() -> &'static TemplateTypeClass {
    &Shore40_131.get_or_init(|| unsafe { __static_init_Shore40_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore40_131_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore40_131.get_or_init(|| unsafe { __static_init_Shore40_131() });
    &mut (*(cell as *const Shore40_131_SyncCell<TemplateTypeClass> as *mut Shore40_131_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore41_132_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore41_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore41_132_SyncCell<T> {}
unsafe impl<T> Send for Shore41_132_SyncCell<T> {}

unsafe fn __static_init_Shore41_132() -> Shore41_132_SyncCell<TemplateTypeClass> {
    Shore41_132_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1101101_36_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore41_132: std::sync::OnceLock<Shore41_132_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore41_132_get() -> &'static TemplateTypeClass {
    &Shore41_132.get_or_init(|| unsafe { __static_init_Shore41_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore41_132_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore41_132.get_or_init(|| unsafe { __static_init_Shore41_132() });
    &mut (*(cell as *const Shore41_132_SyncCell<TemplateTypeClass> as *mut Shore41_132_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore42_133_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore42_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore42_133_SyncCell<T> {}
unsafe impl<T> Send for Shore42_133_SyncCell<T> {}

unsafe fn __static_init_Shore42_133() -> Shore42_133_SyncCell<TemplateTypeClass> {
    Shore42_133_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore42_133: std::sync::OnceLock<Shore42_133_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore42_133_get() -> &'static TemplateTypeClass {
    &Shore42_133.get_or_init(|| unsafe { __static_init_Shore42_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore42_133_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore42_133.get_or_init(|| unsafe { __static_init_Shore42_133() });
    &mut (*(cell as *const Shore42_133_SyncCell<TemplateTypeClass> as *mut Shore42_133_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore43_134_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore43_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore43_134_SyncCell<T> {}
unsafe impl<T> Send for Shore43_134_SyncCell<T> {}

unsafe fn __static_init_Shore43_134() -> Shore43_134_SyncCell<TemplateTypeClass> {
    Shore43_134_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore43_134: std::sync::OnceLock<Shore43_134_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore43_134_get() -> &'static TemplateTypeClass {
    &Shore43_134.get_or_init(|| unsafe { __static_init_Shore43_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore43_134_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore43_134.get_or_init(|| unsafe { __static_init_Shore43_134() });
    &mut (*(cell as *const Shore43_134_SyncCell<TemplateTypeClass> as *mut Shore43_134_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore44_135_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore44_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore44_135_SyncCell<T> {}
unsafe impl<T> Send for Shore44_135_SyncCell<T> {}

unsafe fn __static_init_Shore44_135() -> Shore44_135_SyncCell<TemplateTypeClass> {
    Shore44_135_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore44_135: std::sync::OnceLock<Shore44_135_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore44_135_get() -> &'static TemplateTypeClass {
    &Shore44_135.get_or_init(|| unsafe { __static_init_Shore44_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore44_135_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore44_135.get_or_init(|| unsafe { __static_init_Shore44_135() });
    &mut (*(cell as *const Shore44_135_SyncCell<TemplateTypeClass> as *mut Shore44_135_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore45_136_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore45_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore45_136_SyncCell<T> {}
unsafe impl<T> Send for Shore45_136_SyncCell<T> {}

unsafe fn __static_init_Shore45_136() -> Shore45_136_SyncCell<TemplateTypeClass> {
    Shore45_136_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore45_136: std::sync::OnceLock<Shore45_136_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore45_136_get() -> &'static TemplateTypeClass {
    &Shore45_136.get_or_init(|| unsafe { __static_init_Shore45_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore45_136_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore45_136.get_or_init(|| unsafe { __static_init_Shore45_136() });
    &mut (*(cell as *const Shore45_136_SyncCell<TemplateTypeClass> as *mut Shore45_136_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore46_137_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore46_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore46_137_SyncCell<T> {}
unsafe impl<T> Send for Shore46_137_SyncCell<T> {}

unsafe fn __static_init_Shore46_137() -> Shore46_137_SyncCell<TemplateTypeClass> {
    Shore46_137_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1101_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore46_137: std::sync::OnceLock<Shore46_137_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore46_137_get() -> &'static TemplateTypeClass {
    &Shore46_137.get_or_init(|| unsafe { __static_init_Shore46_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore46_137_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore46_137.get_or_init(|| unsafe { __static_init_Shore46_137() });
    &mut (*(cell as *const Shore46_137_SyncCell<TemplateTypeClass> as *mut Shore46_137_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore47_138_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore47_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore47_138_SyncCell<T> {}
unsafe impl<T> Send for Shore47_138_SyncCell<T> {}

unsafe fn __static_init_Shore47_138() -> Shore47_138_SyncCell<TemplateTypeClass> {
    Shore47_138_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore47_138: std::sync::OnceLock<Shore47_138_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore47_138_get() -> &'static TemplateTypeClass {
    &Shore47_138.get_or_init(|| unsafe { __static_init_Shore47_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore47_138_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore47_138.get_or_init(|| unsafe { __static_init_Shore47_138() });
    &mut (*(cell as *const Shore47_138_SyncCell<TemplateTypeClass> as *mut Shore47_138_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore48_139_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore48_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore48_139_SyncCell<T> {}
unsafe impl<T> Send for Shore48_139_SyncCell<T> {}

unsafe fn __static_init_Shore48_139() -> Shore48_139_SyncCell<TemplateTypeClass> {
    Shore48_139_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore48_139: std::sync::OnceLock<Shore48_139_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore48_139_get() -> &'static TemplateTypeClass {
    &Shore48_139.get_or_init(|| unsafe { __static_init_Shore48_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore48_139_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore48_139.get_or_init(|| unsafe { __static_init_Shore48_139() });
    &mut (*(cell as *const Shore48_139_SyncCell<TemplateTypeClass> as *mut Shore48_139_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore49_140_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore49_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore49_140_SyncCell<T> {}
unsafe impl<T> Send for Shore49_140_SyncCell<T> {}

unsafe fn __static_init_Shore49_140() -> Shore49_140_SyncCell<TemplateTypeClass> {
    Shore49_140_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore49_140: std::sync::OnceLock<Shore49_140_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore49_140_get() -> &'static TemplateTypeClass {
    &Shore49_140.get_or_init(|| unsafe { __static_init_Shore49_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore49_140_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore49_140.get_or_init(|| unsafe { __static_init_Shore49_140() });
    &mut (*(cell as *const Shore49_140_SyncCell<TemplateTypeClass> as *mut Shore49_140_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore50_141_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore50_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore50_141_SyncCell<T> {}
unsafe impl<T> Send for Shore50_141_SyncCell<T> {}

unsafe fn __static_init_Shore50_141() -> Shore50_141_SyncCell<TemplateTypeClass> {
    Shore50_141_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00000001_12_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore50_141: std::sync::OnceLock<Shore50_141_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore50_141_get() -> &'static TemplateTypeClass {
    &Shore50_141.get_or_init(|| unsafe { __static_init_Shore50_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore50_141_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore50_141.get_or_init(|| unsafe { __static_init_Shore50_141() });
    &mut (*(cell as *const Shore50_141_SyncCell<TemplateTypeClass> as *mut Shore50_141_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore51_142_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore51_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore51_142_SyncCell<T> {}
unsafe impl<T> Send for Shore51_142_SyncCell<T> {}

unsafe fn __static_init_Shore51_142() -> Shore51_142_SyncCell<TemplateTypeClass> {
    Shore51_142_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore51_142: std::sync::OnceLock<Shore51_142_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore51_142_get() -> &'static TemplateTypeClass {
    &Shore51_142.get_or_init(|| unsafe { __static_init_Shore51_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore51_142_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore51_142.get_or_init(|| unsafe { __static_init_Shore51_142() });
    &mut (*(cell as *const Shore51_142_SyncCell<TemplateTypeClass> as *mut Shore51_142_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore52_143_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore52_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore52_143_SyncCell<T> {}
unsafe impl<T> Send for Shore52_143_SyncCell<T> {}

unsafe fn __static_init_Shore52_143() -> Shore52_143_SyncCell<TemplateTypeClass> {
    Shore52_143_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore52_143: std::sync::OnceLock<Shore52_143_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore52_143_get() -> &'static TemplateTypeClass {
    &Shore52_143.get_or_init(|| unsafe { __static_init_Shore52_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore52_143_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore52_143.get_or_init(|| unsafe { __static_init_Shore52_143() });
    &mut (*(cell as *const Shore52_143_SyncCell<TemplateTypeClass> as *mut Shore52_143_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore53_144_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore53_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore53_144_SyncCell<T> {}
unsafe impl<T> Send for Shore53_144_SyncCell<T> {}

unsafe fn __static_init_Shore53_144() -> Shore53_144_SyncCell<TemplateTypeClass> {
    Shore53_144_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope11101_40_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore53_144: std::sync::OnceLock<Shore53_144_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore53_144_get() -> &'static TemplateTypeClass {
    &Shore53_144.get_or_init(|| unsafe { __static_init_Shore53_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore53_144_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore53_144.get_or_init(|| unsafe { __static_init_Shore53_144() });
    &mut (*(cell as *const Shore53_144_SyncCell<TemplateTypeClass> as *mut Shore53_144_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore54_145_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore54_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore54_145_SyncCell<T> {}
unsafe impl<T> Send for Shore54_145_SyncCell<T> {}

unsafe fn __static_init_Shore54_145() -> Shore54_145_SyncCell<TemplateTypeClass> {
    Shore54_145_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore54_145: std::sync::OnceLock<Shore54_145_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore54_145_get() -> &'static TemplateTypeClass {
    &Shore54_145.get_or_init(|| unsafe { __static_init_Shore54_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore54_145_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore54_145.get_or_init(|| unsafe { __static_init_Shore54_145() });
    &mut (*(cell as *const Shore54_145_SyncCell<TemplateTypeClass> as *mut Shore54_145_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore55_146_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore55_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore55_146_SyncCell<T> {}
unsafe impl<T> Send for Shore55_146_SyncCell<T> {}

unsafe fn __static_init_Shore55_146() -> Shore55_146_SyncCell<TemplateTypeClass> {
    Shore55_146_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope001_27_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore55_146: std::sync::OnceLock<Shore55_146_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore55_146_get() -> &'static TemplateTypeClass {
    &Shore55_146.get_or_init(|| unsafe { __static_init_Shore55_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore55_146_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore55_146.get_or_init(|| unsafe { __static_init_Shore55_146() });
    &mut (*(cell as *const Shore55_146_SyncCell<TemplateTypeClass> as *mut Shore55_146_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore56_147_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore56_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore56_147_SyncCell<T> {}
unsafe impl<T> Send for Shore56_147_SyncCell<T> {}

unsafe fn __static_init_Shore56_147() -> Shore56_147_SyncCell<TemplateTypeClass> {
    Shore56_147_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore56_147: std::sync::OnceLock<Shore56_147_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore56_147_get() -> &'static TemplateTypeClass {
    &Shore56_147.get_or_init(|| unsafe { __static_init_Shore56_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore56_147_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore56_147.get_or_init(|| unsafe { __static_init_Shore56_147() });
    &mut (*(cell as *const Shore56_147_SyncCell<TemplateTypeClass> as *mut Shore56_147_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore57_148_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore57_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore57_148_SyncCell<T> {}
unsafe impl<T> Send for Shore57_148_SyncCell<T> {}

unsafe fn __static_init_Shore57_148() -> Shore57_148_SyncCell<TemplateTypeClass> {
    Shore57_148_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore57_148: std::sync::OnceLock<Shore57_148_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore57_148_get() -> &'static TemplateTypeClass {
    &Shore57_148.get_or_init(|| unsafe { __static_init_Shore57_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore57_148_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore57_148.get_or_init(|| unsafe { __static_init_Shore57_148() });
    &mut (*(cell as *const Shore57_148_SyncCell<TemplateTypeClass> as *mut Shore57_148_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore58_149_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore58_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore58_149_SyncCell<T> {}
unsafe impl<T> Send for Shore58_149_SyncCell<T> {}

unsafe fn __static_init_Shore58_149() -> Shore58_149_SyncCell<TemplateTypeClass> {
    Shore58_149_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore58_149: std::sync::OnceLock<Shore58_149_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore58_149_get() -> &'static TemplateTypeClass {
    &Shore58_149.get_or_init(|| unsafe { __static_init_Shore58_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore58_149_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore58_149.get_or_init(|| unsafe { __static_init_Shore58_149() });
    &mut (*(cell as *const Shore58_149_SyncCell<TemplateTypeClass> as *mut Shore58_149_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore59_150_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore59_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore59_150_SyncCell<T> {}
unsafe impl<T> Send for Shore59_150_SyncCell<T> {}

unsafe fn __static_init_Shore59_150() -> Shore59_150_SyncCell<TemplateTypeClass> {
    Shore59_150_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore59_150: std::sync::OnceLock<Shore59_150_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore59_150_get() -> &'static TemplateTypeClass {
    &Shore59_150.get_or_init(|| unsafe { __static_init_Shore59_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore59_150_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore59_150.get_or_init(|| unsafe { __static_init_Shore59_150() });
    &mut (*(cell as *const Shore59_150_SyncCell<TemplateTypeClass> as *mut Shore59_150_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore60_151_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore60_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore60_151_SyncCell<T> {}
unsafe impl<T> Send for Shore60_151_SyncCell<T> {}

unsafe fn __static_init_Shore60_151() -> Shore60_151_SyncCell<TemplateTypeClass> {
    Shore60_151_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000101_18_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore60_151: std::sync::OnceLock<Shore60_151_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore60_151_get() -> &'static TemplateTypeClass {
    &Shore60_151.get_or_init(|| unsafe { __static_init_Shore60_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore60_151_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore60_151.get_or_init(|| unsafe { __static_init_Shore60_151() });
    &mut (*(cell as *const Shore60_151_SyncCell<TemplateTypeClass> as *mut Shore60_151_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore61_152_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore61_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore61_152_SyncCell<T> {}
unsafe impl<T> Send for Shore61_152_SyncCell<T> {}

unsafe fn __static_init_Shore61_152() -> Shore61_152_SyncCell<TemplateTypeClass> {
    Shore61_152_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Shore61_152: std::sync::OnceLock<Shore61_152_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore61_152_get() -> &'static TemplateTypeClass {
    &Shore61_152.get_or_init(|| unsafe { __static_init_Shore61_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore61_152_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore61_152.get_or_init(|| unsafe { __static_init_Shore61_152() });
    &mut (*(cell as *const Shore61_152_SyncCell<TemplateTypeClass> as *mut Shore61_152_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore62_153_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore62_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore62_153_SyncCell<T> {}
unsafe impl<T> Send for Shore62_153_SyncCell<T> {}

unsafe fn __static_init_Shore62_153() -> Shore62_153_SyncCell<TemplateTypeClass> {
    Shore62_153_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore62_153: std::sync::OnceLock<Shore62_153_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore62_153_get() -> &'static TemplateTypeClass {
    &Shore62_153.get_or_init(|| unsafe { __static_init_Shore62_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore62_153_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore62_153.get_or_init(|| unsafe { __static_init_Shore62_153() });
    &mut (*(cell as *const Shore62_153_SyncCell<TemplateTypeClass> as *mut Shore62_153_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Shore63_154_SyncCell<T>(T);
impl<T> std::ops::Deref for Shore63_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Shore63_154_SyncCell<T> {}
unsafe impl<T> Send for Shore63_154_SyncCell<T> {}

unsafe fn __static_init_Shore63_154() -> Shore63_154_SyncCell<TemplateTypeClass> {
    Shore63_154_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Shore63_154: std::sync::OnceLock<Shore63_154_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Shore63_154_get() -> &'static TemplateTypeClass {
    &Shore63_154.get_or_init(|| unsafe { __static_init_Shore63_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Shore63_154_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Shore63_154.get_or_init(|| unsafe { __static_init_Shore63_154() });
    &mut (*(cell as *const Shore63_154_SyncCell<TemplateTypeClass> as *mut Shore63_154_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder1_155_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder1_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder1_155_SyncCell<T> {}
unsafe impl<T> Send for Boulder1_155_SyncCell<T> {}

unsafe fn __static_init_Boulder1_155() -> Boulder1_155_SyncCell<TemplateTypeClass> {
    Boulder1_155_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder1_155: std::sync::OnceLock<Boulder1_155_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder1_155_get() -> &'static TemplateTypeClass {
    &Boulder1_155.get_or_init(|| unsafe { __static_init_Boulder1_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder1_155_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder1_155.get_or_init(|| unsafe { __static_init_Boulder1_155() });
    &mut (*(cell as *const Boulder1_155_SyncCell<TemplateTypeClass> as *mut Boulder1_155_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder2_156_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder2_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder2_156_SyncCell<T> {}
unsafe impl<T> Send for Boulder2_156_SyncCell<T> {}

unsafe fn __static_init_Boulder2_156() -> Boulder2_156_SyncCell<TemplateTypeClass> {
    Boulder2_156_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder2_156: std::sync::OnceLock<Boulder2_156_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder2_156_get() -> &'static TemplateTypeClass {
    &Boulder2_156.get_or_init(|| unsafe { __static_init_Boulder2_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder2_156_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder2_156.get_or_init(|| unsafe { __static_init_Boulder2_156() });
    &mut (*(cell as *const Boulder2_156_SyncCell<TemplateTypeClass> as *mut Boulder2_156_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder3_157_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder3_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder3_157_SyncCell<T> {}
unsafe impl<T> Send for Boulder3_157_SyncCell<T> {}

unsafe fn __static_init_Boulder3_157() -> Boulder3_157_SyncCell<TemplateTypeClass> {
    Boulder3_157_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder3_157: std::sync::OnceLock<Boulder3_157_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder3_157_get() -> &'static TemplateTypeClass {
    &Boulder3_157.get_or_init(|| unsafe { __static_init_Boulder3_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder3_157_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder3_157.get_or_init(|| unsafe { __static_init_Boulder3_157() });
    &mut (*(cell as *const Boulder3_157_SyncCell<TemplateTypeClass> as *mut Boulder3_157_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder4_158_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder4_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder4_158_SyncCell<T> {}
unsafe impl<T> Send for Boulder4_158_SyncCell<T> {}

unsafe fn __static_init_Boulder4_158() -> Boulder4_158_SyncCell<TemplateTypeClass> {
    Boulder4_158_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder4_158: std::sync::OnceLock<Boulder4_158_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder4_158_get() -> &'static TemplateTypeClass {
    &Boulder4_158.get_or_init(|| unsafe { __static_init_Boulder4_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder4_158_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder4_158.get_or_init(|| unsafe { __static_init_Boulder4_158() });
    &mut (*(cell as *const Boulder4_158_SyncCell<TemplateTypeClass> as *mut Boulder4_158_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder5_159_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder5_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder5_159_SyncCell<T> {}
unsafe impl<T> Send for Boulder5_159_SyncCell<T> {}

unsafe fn __static_init_Boulder5_159() -> Boulder5_159_SyncCell<TemplateTypeClass> {
    Boulder5_159_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder5_159: std::sync::OnceLock<Boulder5_159_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder5_159_get() -> &'static TemplateTypeClass {
    &Boulder5_159.get_or_init(|| unsafe { __static_init_Boulder5_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder5_159_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder5_159.get_or_init(|| unsafe { __static_init_Boulder5_159() });
    &mut (*(cell as *const Boulder5_159_SyncCell<TemplateTypeClass> as *mut Boulder5_159_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boulder6_160_SyncCell<T>(T);
impl<T> std::ops::Deref for Boulder6_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boulder6_160_SyncCell<T> {}
unsafe impl<T> Send for Boulder6_160_SyncCell<T> {}

unsafe fn __static_init_Boulder6_160() -> Boulder6_160_SyncCell<TemplateTypeClass> {
    Boulder6_160_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Boulder6_160: std::sync::OnceLock<Boulder6_160_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boulder6_160_get() -> &'static TemplateTypeClass {
    &Boulder6_160.get_or_init(|| unsafe { __static_init_Boulder6_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boulder6_160_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Boulder6_160.get_or_init(|| unsafe { __static_init_Boulder6_160() });
    &mut (*(cell as *const Boulder6_160_SyncCell<TemplateTypeClass> as *mut Boulder6_160_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope1_161_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope1_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope1_161_SyncCell<T> {}
unsafe impl<T> Send for Slope1_161_SyncCell<T> {}

unsafe fn __static_init_Slope1_161() -> Slope1_161_SyncCell<TemplateTypeClass> {
    Slope1_161_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope001_27_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope1_161: std::sync::OnceLock<Slope1_161_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope1_161_get() -> &'static TemplateTypeClass {
    &Slope1_161.get_or_init(|| unsafe { __static_init_Slope1_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope1_161_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope1_161.get_or_init(|| unsafe { __static_init_Slope1_161() });
    &mut (*(cell as *const Slope1_161_SyncCell<TemplateTypeClass> as *mut Slope1_161_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope2_162_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope2_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope2_162_SyncCell<T> {}
unsafe impl<T> Send for Slope2_162_SyncCell<T> {}

unsafe fn __static_init_Slope2_162() -> Slope2_162_SyncCell<TemplateTypeClass> {
    Slope2_162_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope2_162: std::sync::OnceLock<Slope2_162_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope2_162_get() -> &'static TemplateTypeClass {
    &Slope2_162.get_or_init(|| unsafe { __static_init_Slope2_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope2_162_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope2_162.get_or_init(|| unsafe { __static_init_Slope2_162() });
    &mut (*(cell as *const Slope2_162_SyncCell<TemplateTypeClass> as *mut Slope2_162_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope3_163_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope3_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope3_163_SyncCell<T> {}
unsafe impl<T> Send for Slope3_163_SyncCell<T> {}

unsafe fn __static_init_Slope3_163() -> Slope3_163_SyncCell<TemplateTypeClass> {
    Slope3_163_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope3_163: std::sync::OnceLock<Slope3_163_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope3_163_get() -> &'static TemplateTypeClass {
    &Slope3_163.get_or_init(|| unsafe { __static_init_Slope3_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope3_163_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope3_163.get_or_init(|| unsafe { __static_init_Slope3_163() });
    &mut (*(cell as *const Slope3_163_SyncCell<TemplateTypeClass> as *mut Slope3_163_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope4_164_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope4_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope4_164_SyncCell<T> {}
unsafe impl<T> Send for Slope4_164_SyncCell<T> {}

unsafe fn __static_init_Slope4_164() -> Slope4_164_SyncCell<TemplateTypeClass> {
    Slope4_164_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope4_164: std::sync::OnceLock<Slope4_164_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope4_164_get() -> &'static TemplateTypeClass {
    &Slope4_164.get_or_init(|| unsafe { __static_init_Slope4_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope4_164_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope4_164.get_or_init(|| unsafe { __static_init_Slope4_164() });
    &mut (*(cell as *const Slope4_164_SyncCell<TemplateTypeClass> as *mut Slope4_164_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope5_165_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope5_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope5_165_SyncCell<T> {}
unsafe impl<T> Send for Slope5_165_SyncCell<T> {}

unsafe fn __static_init_Slope5_165() -> Slope5_165_SyncCell<TemplateTypeClass> {
    Slope5_165_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope5_165: std::sync::OnceLock<Slope5_165_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope5_165_get() -> &'static TemplateTypeClass {
    &Slope5_165.get_or_init(|| unsafe { __static_init_Slope5_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope5_165_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope5_165.get_or_init(|| unsafe { __static_init_Slope5_165() });
    &mut (*(cell as *const Slope5_165_SyncCell<TemplateTypeClass> as *mut Slope5_165_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope6_166_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope6_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope6_166_SyncCell<T> {}
unsafe impl<T> Send for Slope6_166_SyncCell<T> {}

unsafe fn __static_init_Slope6_166() -> Slope6_166_SyncCell<TemplateTypeClass> {
    Slope6_166_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope6_166: std::sync::OnceLock<Slope6_166_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope6_166_get() -> &'static TemplateTypeClass {
    &Slope6_166.get_or_init(|| unsafe { __static_init_Slope6_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope6_166_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope6_166.get_or_init(|| unsafe { __static_init_Slope6_166() });
    &mut (*(cell as *const Slope6_166_SyncCell<TemplateTypeClass> as *mut Slope6_166_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope7_167_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope7_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope7_167_SyncCell<T> {}
unsafe impl<T> Send for Slope7_167_SyncCell<T> {}

unsafe fn __static_init_Slope7_167() -> Slope7_167_SyncCell<TemplateTypeClass> {
    Slope7_167_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope7_167: std::sync::OnceLock<Slope7_167_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope7_167_get() -> &'static TemplateTypeClass {
    &Slope7_167.get_or_init(|| unsafe { __static_init_Slope7_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope7_167_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope7_167.get_or_init(|| unsafe { __static_init_Slope7_167() });
    &mut (*(cell as *const Slope7_167_SyncCell<TemplateTypeClass> as *mut Slope7_167_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope8_168_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope8_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope8_168_SyncCell<T> {}
unsafe impl<T> Send for Slope8_168_SyncCell<T> {}

unsafe fn __static_init_Slope8_168() -> Slope8_168_SyncCell<TemplateTypeClass> {
    Slope8_168_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope8_168: std::sync::OnceLock<Slope8_168_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope8_168_get() -> &'static TemplateTypeClass {
    &Slope8_168.get_or_init(|| unsafe { __static_init_Slope8_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope8_168_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope8_168.get_or_init(|| unsafe { __static_init_Slope8_168() });
    &mut (*(cell as *const Slope8_168_SyncCell<TemplateTypeClass> as *mut Slope8_168_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope9_169_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope9_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope9_169_SyncCell<T> {}
unsafe impl<T> Send for Slope9_169_SyncCell<T> {}

unsafe fn __static_init_Slope9_169() -> Slope9_169_SyncCell<TemplateTypeClass> {
    Slope9_169_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope0001_21_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope9_169: std::sync::OnceLock<Slope9_169_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope9_169_get() -> &'static TemplateTypeClass {
    &Slope9_169.get_or_init(|| unsafe { __static_init_Slope9_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope9_169_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope9_169.get_or_init(|| unsafe { __static_init_Slope9_169() });
    &mut (*(cell as *const Slope9_169_SyncCell<TemplateTypeClass> as *mut Slope9_169_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope10_170_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope10_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope10_170_SyncCell<T> {}
unsafe impl<T> Send for Slope10_170_SyncCell<T> {}

unsafe fn __static_init_Slope10_170() -> Slope10_170_SyncCell<TemplateTypeClass> {
    Slope10_170_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope10_170: std::sync::OnceLock<Slope10_170_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope10_170_get() -> &'static TemplateTypeClass {
    &Slope10_170.get_or_init(|| unsafe { __static_init_Slope10_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope10_170_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope10_170.get_or_init(|| unsafe { __static_init_Slope10_170() });
    &mut (*(cell as *const Slope10_170_SyncCell<TemplateTypeClass> as *mut Slope10_170_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope11_171_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope11_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope11_171_SyncCell<T> {}
unsafe impl<T> Send for Slope11_171_SyncCell<T> {}

unsafe fn __static_init_Slope11_171() -> Slope11_171_SyncCell<TemplateTypeClass> {
    Slope11_171_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope11_171: std::sync::OnceLock<Slope11_171_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope11_171_get() -> &'static TemplateTypeClass {
    &Slope11_171.get_or_init(|| unsafe { __static_init_Slope11_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope11_171_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope11_171.get_or_init(|| unsafe { __static_init_Slope11_171() });
    &mut (*(cell as *const Slope11_171_SyncCell<TemplateTypeClass> as *mut Slope11_171_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope12_172_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope12_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope12_172_SyncCell<T> {}
unsafe impl<T> Send for Slope12_172_SyncCell<T> {}

unsafe fn __static_init_Slope12_172() -> Slope12_172_SyncCell<TemplateTypeClass> {
    Slope12_172_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope12_172: std::sync::OnceLock<Slope12_172_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope12_172_get() -> &'static TemplateTypeClass {
    &Slope12_172.get_or_init(|| unsafe { __static_init_Slope12_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope12_172_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope12_172.get_or_init(|| unsafe { __static_init_Slope12_172() });
    &mut (*(cell as *const Slope12_172_SyncCell<TemplateTypeClass> as *mut Slope12_172_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope13_173_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope13_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope13_173_SyncCell<T> {}
unsafe impl<T> Send for Slope13_173_SyncCell<T> {}

unsafe fn __static_init_Slope13_173() -> Slope13_173_SyncCell<TemplateTypeClass> {
    Slope13_173_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000001_17_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope13_173: std::sync::OnceLock<Slope13_173_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope13_173_get() -> &'static TemplateTypeClass {
    &Slope13_173.get_or_init(|| unsafe { __static_init_Slope13_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope13_173_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope13_173.get_or_init(|| unsafe { __static_init_Slope13_173() });
    &mut (*(cell as *const Slope13_173_SyncCell<TemplateTypeClass> as *mut Slope13_173_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope14_174_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope14_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope14_174_SyncCell<T> {}
unsafe impl<T> Send for Slope14_174_SyncCell<T> {}

unsafe fn __static_init_Slope14_174() -> Slope14_174_SyncCell<TemplateTypeClass> {
    Slope14_174_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope0111_30_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope14_174: std::sync::OnceLock<Slope14_174_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope14_174_get() -> &'static TemplateTypeClass {
    &Slope14_174.get_or_init(|| unsafe { __static_init_Slope14_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope14_174_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope14_174.get_or_init(|| unsafe { __static_init_Slope14_174() });
    &mut (*(cell as *const Slope14_174_SyncCell<TemplateTypeClass> as *mut Slope14_174_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope15_175_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope15_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope15_175_SyncCell<T> {}
unsafe impl<T> Send for Slope15_175_SyncCell<T> {}

unsafe fn __static_init_Slope15_175() -> Slope15_175_SyncCell<TemplateTypeClass> {
    Slope15_175_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope15_175: std::sync::OnceLock<Slope15_175_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope15_175_get() -> &'static TemplateTypeClass {
    &Slope15_175.get_or_init(|| unsafe { __static_init_Slope15_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope15_175_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope15_175.get_or_init(|| unsafe { __static_init_Slope15_175() });
    &mut (*(cell as *const Slope15_175_SyncCell<TemplateTypeClass> as *mut Slope15_175_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope16_176_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope16_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope16_176_SyncCell<T> {}
unsafe impl<T> Send for Slope16_176_SyncCell<T> {}

unsafe fn __static_init_Slope16_176() -> Slope16_176_SyncCell<TemplateTypeClass> {
    Slope16_176_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope16_176: std::sync::OnceLock<Slope16_176_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope16_176_get() -> &'static TemplateTypeClass {
    &Slope16_176.get_or_init(|| unsafe { __static_init_Slope16_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope16_176_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope16_176.get_or_init(|| unsafe { __static_init_Slope16_176() });
    &mut (*(cell as *const Slope16_176_SyncCell<TemplateTypeClass> as *mut Slope16_176_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope17_177_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope17_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope17_177_SyncCell<T> {}
unsafe impl<T> Send for Slope17_177_SyncCell<T> {}

unsafe fn __static_init_Slope17_177() -> Slope17_177_SyncCell<TemplateTypeClass> {
    Slope17_177_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope17_177: std::sync::OnceLock<Slope17_177_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope17_177_get() -> &'static TemplateTypeClass {
    &Slope17_177.get_or_init(|| unsafe { __static_init_Slope17_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope17_177_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope17_177.get_or_init(|| unsafe { __static_init_Slope17_177() });
    &mut (*(cell as *const Slope17_177_SyncCell<TemplateTypeClass> as *mut Slope17_177_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope18_178_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope18_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope18_178_SyncCell<T> {}
unsafe impl<T> Send for Slope18_178_SyncCell<T> {}

unsafe fn __static_init_Slope18_178() -> Slope18_178_SyncCell<TemplateTypeClass> {
    Slope18_178_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope18_178: std::sync::OnceLock<Slope18_178_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope18_178_get() -> &'static TemplateTypeClass {
    &Slope18_178.get_or_init(|| unsafe { __static_init_Slope18_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope18_178_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope18_178.get_or_init(|| unsafe { __static_init_Slope18_178() });
    &mut (*(cell as *const Slope18_178_SyncCell<TemplateTypeClass> as *mut Slope18_178_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope19_179_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope19_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope19_179_SyncCell<T> {}
unsafe impl<T> Send for Slope19_179_SyncCell<T> {}

unsafe fn __static_init_Slope19_179() -> Slope19_179_SyncCell<TemplateTypeClass> {
    Slope19_179_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope19_179: std::sync::OnceLock<Slope19_179_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope19_179_get() -> &'static TemplateTypeClass {
    &Slope19_179.get_or_init(|| unsafe { __static_init_Slope19_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope19_179_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope19_179.get_or_init(|| unsafe { __static_init_Slope19_179() });
    &mut (*(cell as *const Slope19_179_SyncCell<TemplateTypeClass> as *mut Slope19_179_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope20_180_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope20_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope20_180_SyncCell<T> {}
unsafe impl<T> Send for Slope20_180_SyncCell<T> {}

unsafe fn __static_init_Slope20_180() -> Slope20_180_SyncCell<TemplateTypeClass> {
    Slope20_180_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000001_17_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope20_180: std::sync::OnceLock<Slope20_180_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope20_180_get() -> &'static TemplateTypeClass {
    &Slope20_180.get_or_init(|| unsafe { __static_init_Slope20_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope20_180_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope20_180.get_or_init(|| unsafe { __static_init_Slope20_180() });
    &mut (*(cell as *const Slope20_180_SyncCell<TemplateTypeClass> as *mut Slope20_180_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope21_181_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope21_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope21_181_SyncCell<T> {}
unsafe impl<T> Send for Slope21_181_SyncCell<T> {}

unsafe fn __static_init_Slope21_181() -> Slope21_181_SyncCell<TemplateTypeClass> {
    Slope21_181_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope21_181: std::sync::OnceLock<Slope21_181_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope21_181_get() -> &'static TemplateTypeClass {
    &Slope21_181.get_or_init(|| unsafe { __static_init_Slope21_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope21_181_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope21_181.get_or_init(|| unsafe { __static_init_Slope21_181() });
    &mut (*(cell as *const Slope21_181_SyncCell<TemplateTypeClass> as *mut Slope21_181_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope22_182_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope22_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope22_182_SyncCell<T> {}
unsafe impl<T> Send for Slope22_182_SyncCell<T> {}

unsafe fn __static_init_Slope22_182() -> Slope22_182_SyncCell<TemplateTypeClass> {
    Slope22_182_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope22_182: std::sync::OnceLock<Slope22_182_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope22_182_get() -> &'static TemplateTypeClass {
    &Slope22_182.get_or_init(|| unsafe { __static_init_Slope22_182() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope22_182_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope22_182.get_or_init(|| unsafe { __static_init_Slope22_182() });
    &mut (*(cell as *const Slope22_182_SyncCell<TemplateTypeClass> as *mut Slope22_182_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope23_183_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope23_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope23_183_SyncCell<T> {}
unsafe impl<T> Send for Slope23_183_SyncCell<T> {}

unsafe fn __static_init_Slope23_183() -> Slope23_183_SyncCell<TemplateTypeClass> {
    Slope23_183_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope000001_17_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope23_183: std::sync::OnceLock<Slope23_183_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope23_183_get() -> &'static TemplateTypeClass {
    &Slope23_183.get_or_init(|| unsafe { __static_init_Slope23_183() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope23_183_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope23_183.get_or_init(|| unsafe { __static_init_Slope23_183() });
    &mut (*(cell as *const Slope23_183_SyncCell<TemplateTypeClass> as *mut Slope23_183_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope24_184_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope24_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope24_184_SyncCell<T> {}
unsafe impl<T> Send for Slope24_184_SyncCell<T> {}

unsafe fn __static_init_Slope24_184() -> Slope24_184_SyncCell<TemplateTypeClass> {
    Slope24_184_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope24_184: std::sync::OnceLock<Slope24_184_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope24_184_get() -> &'static TemplateTypeClass {
    &Slope24_184.get_or_init(|| unsafe { __static_init_Slope24_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope24_184_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope24_184.get_or_init(|| unsafe { __static_init_Slope24_184() });
    &mut (*(cell as *const Slope24_184_SyncCell<TemplateTypeClass> as *mut Slope24_184_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope25_185_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope25_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope25_185_SyncCell<T> {}
unsafe impl<T> Send for Slope25_185_SyncCell<T> {}

unsafe fn __static_init_Slope25_185() -> Slope25_185_SyncCell<TemplateTypeClass> {
    Slope25_185_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope25_185: std::sync::OnceLock<Slope25_185_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope25_185_get() -> &'static TemplateTypeClass {
    &Slope25_185.get_or_init(|| unsafe { __static_init_Slope25_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope25_185_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope25_185.get_or_init(|| unsafe { __static_init_Slope25_185() });
    &mut (*(cell as *const Slope25_185_SyncCell<TemplateTypeClass> as *mut Slope25_185_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope26_186_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope26_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope26_186_SyncCell<T> {}
unsafe impl<T> Send for Slope26_186_SyncCell<T> {}

unsafe fn __static_init_Slope26_186() -> Slope26_186_SyncCell<TemplateTypeClass> {
    Slope26_186_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope26_186: std::sync::OnceLock<Slope26_186_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope26_186_get() -> &'static TemplateTypeClass {
    &Slope26_186.get_or_init(|| unsafe { __static_init_Slope26_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope26_186_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope26_186.get_or_init(|| unsafe { __static_init_Slope26_186() });
    &mut (*(cell as *const Slope26_186_SyncCell<TemplateTypeClass> as *mut Slope26_186_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope27_187_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope27_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope27_187_SyncCell<T> {}
unsafe impl<T> Send for Slope27_187_SyncCell<T> {}

unsafe fn __static_init_Slope27_187() -> Slope27_187_SyncCell<TemplateTypeClass> {
    Slope27_187_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope0011_26_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Slope27_187: std::sync::OnceLock<Slope27_187_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope27_187_get() -> &'static TemplateTypeClass {
    &Slope27_187.get_or_init(|| unsafe { __static_init_Slope27_187() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope27_187_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope27_187.get_or_init(|| unsafe { __static_init_Slope27_187() });
    &mut (*(cell as *const Slope27_187_SyncCell<TemplateTypeClass> as *mut Slope27_187_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope28_188_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope28_188_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope28_188_SyncCell<T> {}
unsafe impl<T> Send for Slope28_188_SyncCell<T> {}

unsafe fn __static_init_Slope28_188() -> Slope28_188_SyncCell<TemplateTypeClass> {
    Slope28_188_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope28_188: std::sync::OnceLock<Slope28_188_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope28_188_get() -> &'static TemplateTypeClass {
    &Slope28_188.get_or_init(|| unsafe { __static_init_Slope28_188() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope28_188_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope28_188.get_or_init(|| unsafe { __static_init_Slope28_188() });
    &mut (*(cell as *const Slope28_188_SyncCell<TemplateTypeClass> as *mut Slope28_188_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope29_189_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope29_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope29_189_SyncCell<T> {}
unsafe impl<T> Send for Slope29_189_SyncCell<T> {}

unsafe fn __static_init_Slope29_189() -> Slope29_189_SyncCell<TemplateTypeClass> {
    Slope29_189_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope29_189: std::sync::OnceLock<Slope29_189_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope29_189_get() -> &'static TemplateTypeClass {
    &Slope29_189.get_or_init(|| unsafe { __static_init_Slope29_189() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope29_189_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope29_189.get_or_init(|| unsafe { __static_init_Slope29_189() });
    &mut (*(cell as *const Slope29_189_SyncCell<TemplateTypeClass> as *mut Slope29_189_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope30_190_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope30_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope30_190_SyncCell<T> {}
unsafe impl<T> Send for Slope30_190_SyncCell<T> {}

unsafe fn __static_init_Slope30_190() -> Slope30_190_SyncCell<TemplateTypeClass> {
    Slope30_190_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope30_190: std::sync::OnceLock<Slope30_190_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope30_190_get() -> &'static TemplateTypeClass {
    &Slope30_190.get_or_init(|| unsafe { __static_init_Slope30_190() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope30_190_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope30_190.get_or_init(|| unsafe { __static_init_Slope30_190() });
    &mut (*(cell as *const Slope30_190_SyncCell<TemplateTypeClass> as *mut Slope30_190_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope31_191_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope31_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope31_191_SyncCell<T> {}
unsafe impl<T> Send for Slope31_191_SyncCell<T> {}

unsafe fn __static_init_Slope31_191() -> Slope31_191_SyncCell<TemplateTypeClass> {
    Slope31_191_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope31_191: std::sync::OnceLock<Slope31_191_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope31_191_get() -> &'static TemplateTypeClass {
    &Slope31_191.get_or_init(|| unsafe { __static_init_Slope31_191() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope31_191_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope31_191.get_or_init(|| unsafe { __static_init_Slope31_191() });
    &mut (*(cell as *const Slope31_191_SyncCell<TemplateTypeClass> as *mut Slope31_191_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope32_192_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope32_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope32_192_SyncCell<T> {}
unsafe impl<T> Send for Slope32_192_SyncCell<T> {}

unsafe fn __static_init_Slope32_192() -> Slope32_192_SyncCell<TemplateTypeClass> {
    Slope32_192_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope32_192: std::sync::OnceLock<Slope32_192_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope32_192_get() -> &'static TemplateTypeClass {
    &Slope32_192.get_or_init(|| unsafe { __static_init_Slope32_192() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope32_192_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope32_192.get_or_init(|| unsafe { __static_init_Slope32_192() });
    &mut (*(cell as *const Slope32_192_SyncCell<TemplateTypeClass> as *mut Slope32_192_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope33_193_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope33_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope33_193_SyncCell<T> {}
unsafe impl<T> Send for Slope33_193_SyncCell<T> {}

unsafe fn __static_init_Slope33_193() -> Slope33_193_SyncCell<TemplateTypeClass> {
    Slope33_193_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope33_193: std::sync::OnceLock<Slope33_193_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope33_193_get() -> &'static TemplateTypeClass {
    &Slope33_193.get_or_init(|| unsafe { __static_init_Slope33_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope33_193_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope33_193.get_or_init(|| unsafe { __static_init_Slope33_193() });
    &mut (*(cell as *const Slope33_193_SyncCell<TemplateTypeClass> as *mut Slope33_193_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope34_194_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope34_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope34_194_SyncCell<T> {}
unsafe impl<T> Send for Slope34_194_SyncCell<T> {}

unsafe fn __static_init_Slope34_194() -> Slope34_194_SyncCell<TemplateTypeClass> {
    Slope34_194_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope34_194: std::sync::OnceLock<Slope34_194_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope34_194_get() -> &'static TemplateTypeClass {
    &Slope34_194.get_or_init(|| unsafe { __static_init_Slope34_194() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope34_194_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope34_194.get_or_init(|| unsafe { __static_init_Slope34_194() });
    &mut (*(cell as *const Slope34_194_SyncCell<TemplateTypeClass> as *mut Slope34_194_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope35_195_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope35_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope35_195_SyncCell<T> {}
unsafe impl<T> Send for Slope35_195_SyncCell<T> {}

unsafe fn __static_init_Slope35_195() -> Slope35_195_SyncCell<TemplateTypeClass> {
    Slope35_195_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope35_195: std::sync::OnceLock<Slope35_195_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope35_195_get() -> &'static TemplateTypeClass {
    &Slope35_195.get_or_init(|| unsafe { __static_init_Slope35_195() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope35_195_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope35_195.get_or_init(|| unsafe { __static_init_Slope35_195() });
    &mut (*(cell as *const Slope35_195_SyncCell<TemplateTypeClass> as *mut Slope35_195_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope36_196_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope36_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope36_196_SyncCell<T> {}
unsafe impl<T> Send for Slope36_196_SyncCell<T> {}

unsafe fn __static_init_Slope36_196() -> Slope36_196_SyncCell<TemplateTypeClass> {
    Slope36_196_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope36_196: std::sync::OnceLock<Slope36_196_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope36_196_get() -> &'static TemplateTypeClass {
    &Slope36_196.get_or_init(|| unsafe { __static_init_Slope36_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope36_196_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope36_196.get_or_init(|| unsafe { __static_init_Slope36_196() });
    &mut (*(cell as *const Slope36_196_SyncCell<TemplateTypeClass> as *mut Slope36_196_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope37_197_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope37_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope37_197_SyncCell<T> {}
unsafe impl<T> Send for Slope37_197_SyncCell<T> {}

unsafe fn __static_init_Slope37_197() -> Slope37_197_SyncCell<TemplateTypeClass> {
    Slope37_197_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope37_197: std::sync::OnceLock<Slope37_197_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope37_197_get() -> &'static TemplateTypeClass {
    &Slope37_197.get_or_init(|| unsafe { __static_init_Slope37_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope37_197_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope37_197.get_or_init(|| unsafe { __static_init_Slope37_197() });
    &mut (*(cell as *const Slope37_197_SyncCell<TemplateTypeClass> as *mut Slope37_197_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Slope38_198_SyncCell<T>(T);
impl<T> std::ops::Deref for Slope38_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Slope38_198_SyncCell<T> {}
unsafe impl<T> Send for Slope38_198_SyncCell<T> {}

unsafe fn __static_init_Slope38_198() -> Slope38_198_SyncCell<TemplateTypeClass> {
    Slope38_198_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Slope38_198: std::sync::OnceLock<Slope38_198_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Slope38_198_get() -> &'static TemplateTypeClass {
    &Slope38_198.get_or_init(|| unsafe { __static_init_Slope38_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Slope38_198_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Slope38_198.get_or_init(|| unsafe { __static_init_Slope38_198() });
    &mut (*(cell as *const Slope38_198_SyncCell<TemplateTypeClass> as *mut Slope38_198_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush1_199_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush1_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush1_199_SyncCell<T> {}
unsafe impl<T> Send for Brush1_199_SyncCell<T> {}

unsafe fn __static_init_Brush1_199() -> Brush1_199_SyncCell<TemplateTypeClass> {
    Brush1_199_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush1_199: std::sync::OnceLock<Brush1_199_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush1_199_get() -> &'static TemplateTypeClass {
    &Brush1_199.get_or_init(|| unsafe { __static_init_Brush1_199() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush1_199_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush1_199.get_or_init(|| unsafe { __static_init_Brush1_199() });
    &mut (*(cell as *const Brush1_199_SyncCell<TemplateTypeClass> as *mut Brush1_199_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush2_200_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush2_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush2_200_SyncCell<T> {}
unsafe impl<T> Send for Brush2_200_SyncCell<T> {}

unsafe fn __static_init_Brush2_200() -> Brush2_200_SyncCell<TemplateTypeClass> {
    Brush2_200_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush2_200: std::sync::OnceLock<Brush2_200_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush2_200_get() -> &'static TemplateTypeClass {
    &Brush2_200.get_or_init(|| unsafe { __static_init_Brush2_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush2_200_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush2_200.get_or_init(|| unsafe { __static_init_Brush2_200() });
    &mut (*(cell as *const Brush2_200_SyncCell<TemplateTypeClass> as *mut Brush2_200_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush3_201_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush3_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush3_201_SyncCell<T> {}
unsafe impl<T> Send for Brush3_201_SyncCell<T> {}

unsafe fn __static_init_Brush3_201() -> Brush3_201_SyncCell<TemplateTypeClass> {
    Brush3_201_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush3_201: std::sync::OnceLock<Brush3_201_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush3_201_get() -> &'static TemplateTypeClass {
    &Brush3_201.get_or_init(|| unsafe { __static_init_Brush3_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush3_201_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush3_201.get_or_init(|| unsafe { __static_init_Brush3_201() });
    &mut (*(cell as *const Brush3_201_SyncCell<TemplateTypeClass> as *mut Brush3_201_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush4_202_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush4_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush4_202_SyncCell<T> {}
unsafe impl<T> Send for Brush4_202_SyncCell<T> {}

unsafe fn __static_init_Brush4_202() -> Brush4_202_SyncCell<TemplateTypeClass> {
    Brush4_202_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush4_202: std::sync::OnceLock<Brush4_202_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush4_202_get() -> &'static TemplateTypeClass {
    &Brush4_202.get_or_init(|| unsafe { __static_init_Brush4_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush4_202_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush4_202.get_or_init(|| unsafe { __static_init_Brush4_202() });
    &mut (*(cell as *const Brush4_202_SyncCell<TemplateTypeClass> as *mut Brush4_202_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush5_203_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush5_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush5_203_SyncCell<T> {}
unsafe impl<T> Send for Brush5_203_SyncCell<T> {}

unsafe fn __static_init_Brush5_203() -> Brush5_203_SyncCell<TemplateTypeClass> {
    Brush5_203_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush5_203: std::sync::OnceLock<Brush5_203_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush5_203_get() -> &'static TemplateTypeClass {
    &Brush5_203.get_or_init(|| unsafe { __static_init_Brush5_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush5_203_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush5_203.get_or_init(|| unsafe { __static_init_Brush5_203() });
    &mut (*(cell as *const Brush5_203_SyncCell<TemplateTypeClass> as *mut Brush5_203_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush6_204_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush6_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush6_204_SyncCell<T> {}
unsafe impl<T> Send for Brush6_204_SyncCell<T> {}

unsafe fn __static_init_Brush6_204() -> Brush6_204_SyncCell<TemplateTypeClass> {
    Brush6_204_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush6_204: std::sync::OnceLock<Brush6_204_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush6_204_get() -> &'static TemplateTypeClass {
    &Brush6_204.get_or_init(|| unsafe { __static_init_Brush6_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush6_204_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush6_204.get_or_init(|| unsafe { __static_init_Brush6_204() });
    &mut (*(cell as *const Brush6_204_SyncCell<TemplateTypeClass> as *mut Brush6_204_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush7_205_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush7_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush7_205_SyncCell<T> {}
unsafe impl<T> Send for Brush7_205_SyncCell<T> {}

unsafe fn __static_init_Brush7_205() -> Brush7_205_SyncCell<TemplateTypeClass> {
    Brush7_205_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush7_205: std::sync::OnceLock<Brush7_205_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush7_205_get() -> &'static TemplateTypeClass {
    &Brush7_205.get_or_init(|| unsafe { __static_init_Brush7_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush7_205_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush7_205.get_or_init(|| unsafe { __static_init_Brush7_205() });
    &mut (*(cell as *const Brush7_205_SyncCell<TemplateTypeClass> as *mut Brush7_205_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush8_206_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush8_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush8_206_SyncCell<T> {}
unsafe impl<T> Send for Brush8_206_SyncCell<T> {}

unsafe fn __static_init_Brush8_206() -> Brush8_206_SyncCell<TemplateTypeClass> {
    Brush8_206_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush8_206: std::sync::OnceLock<Brush8_206_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush8_206_get() -> &'static TemplateTypeClass {
    &Brush8_206.get_or_init(|| unsafe { __static_init_Brush8_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush8_206_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush8_206.get_or_init(|| unsafe { __static_init_Brush8_206() });
    &mut (*(cell as *const Brush8_206_SyncCell<TemplateTypeClass> as *mut Brush8_206_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush9_207_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush9_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush9_207_SyncCell<T> {}
unsafe impl<T> Send for Brush9_207_SyncCell<T> {}

unsafe fn __static_init_Brush9_207() -> Brush9_207_SyncCell<TemplateTypeClass> {
    Brush9_207_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush9_207: std::sync::OnceLock<Brush9_207_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush9_207_get() -> &'static TemplateTypeClass {
    &Brush9_207.get_or_init(|| unsafe { __static_init_Brush9_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush9_207_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush9_207.get_or_init(|| unsafe { __static_init_Brush9_207() });
    &mut (*(cell as *const Brush9_207_SyncCell<TemplateTypeClass> as *mut Brush9_207_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brush10_208_SyncCell<T>(T);
impl<T> std::ops::Deref for Brush10_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brush10_208_SyncCell<T> {}
unsafe impl<T> Send for Brush10_208_SyncCell<T> {}

unsafe fn __static_init_Brush10_208() -> Brush10_208_SyncCell<TemplateTypeClass> {
    Brush10_208_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Brush10_208: std::sync::OnceLock<Brush10_208_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brush10_208_get() -> &'static TemplateTypeClass {
    &Brush10_208.get_or_init(|| unsafe { __static_init_Brush10_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brush10_208_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Brush10_208.get_or_init(|| unsafe { __static_init_Brush10_208() });
    &mut (*(cell as *const Brush10_208_SyncCell<TemplateTypeClass> as *mut Brush10_208_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch1_209_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch1_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch1_209_SyncCell<T> {}
unsafe impl<T> Send for Patch1_209_SyncCell<T> {}

unsafe fn __static_init_Patch1_209() -> Patch1_209_SyncCell<TemplateTypeClass> {
    Patch1_209_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch1_209: std::sync::OnceLock<Patch1_209_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch1_209_get() -> &'static TemplateTypeClass {
    &Patch1_209.get_or_init(|| unsafe { __static_init_Patch1_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch1_209_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch1_209.get_or_init(|| unsafe { __static_init_Patch1_209() });
    &mut (*(cell as *const Patch1_209_SyncCell<TemplateTypeClass> as *mut Patch1_209_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch2_210_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch2_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch2_210_SyncCell<T> {}
unsafe impl<T> Send for Patch2_210_SyncCell<T> {}

unsafe fn __static_init_Patch2_210() -> Patch2_210_SyncCell<TemplateTypeClass> {
    Patch2_210_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch2_210: std::sync::OnceLock<Patch2_210_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch2_210_get() -> &'static TemplateTypeClass {
    &Patch2_210.get_or_init(|| unsafe { __static_init_Patch2_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch2_210_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch2_210.get_or_init(|| unsafe { __static_init_Patch2_210() });
    &mut (*(cell as *const Patch2_210_SyncCell<TemplateTypeClass> as *mut Patch2_210_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch3_211_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch3_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch3_211_SyncCell<T> {}
unsafe impl<T> Send for Patch3_211_SyncCell<T> {}

unsafe fn __static_init_Patch3_211() -> Patch3_211_SyncCell<TemplateTypeClass> {
    Patch3_211_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch3_211: std::sync::OnceLock<Patch3_211_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch3_211_get() -> &'static TemplateTypeClass {
    &Patch3_211.get_or_init(|| unsafe { __static_init_Patch3_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch3_211_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch3_211.get_or_init(|| unsafe { __static_init_Patch3_211() });
    &mut (*(cell as *const Patch3_211_SyncCell<TemplateTypeClass> as *mut Patch3_211_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch4_212_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch4_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch4_212_SyncCell<T> {}
unsafe impl<T> Send for Patch4_212_SyncCell<T> {}

unsafe fn __static_init_Patch4_212() -> Patch4_212_SyncCell<TemplateTypeClass> {
    Patch4_212_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch4_212: std::sync::OnceLock<Patch4_212_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch4_212_get() -> &'static TemplateTypeClass {
    &Patch4_212.get_or_init(|| unsafe { __static_init_Patch4_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch4_212_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch4_212.get_or_init(|| unsafe { __static_init_Patch4_212() });
    &mut (*(cell as *const Patch4_212_SyncCell<TemplateTypeClass> as *mut Patch4_212_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch5_213_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch5_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch5_213_SyncCell<T> {}
unsafe impl<T> Send for Patch5_213_SyncCell<T> {}

unsafe fn __static_init_Patch5_213() -> Patch5_213_SyncCell<TemplateTypeClass> {
    Patch5_213_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch5_213: std::sync::OnceLock<Patch5_213_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch5_213_get() -> &'static TemplateTypeClass {
    &Patch5_213.get_or_init(|| unsafe { __static_init_Patch5_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch5_213_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch5_213.get_or_init(|| unsafe { __static_init_Patch5_213() });
    &mut (*(cell as *const Patch5_213_SyncCell<TemplateTypeClass> as *mut Patch5_213_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch6_214_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch6_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch6_214_SyncCell<T> {}
unsafe impl<T> Send for Patch6_214_SyncCell<T> {}

unsafe fn __static_init_Patch6_214() -> Patch6_214_SyncCell<TemplateTypeClass> {
    Patch6_214_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch6_214: std::sync::OnceLock<Patch6_214_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch6_214_get() -> &'static TemplateTypeClass {
    &Patch6_214.get_or_init(|| unsafe { __static_init_Patch6_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch6_214_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch6_214.get_or_init(|| unsafe { __static_init_Patch6_214() });
    &mut (*(cell as *const Patch6_214_SyncCell<TemplateTypeClass> as *mut Patch6_214_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch7_215_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch7_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch7_215_SyncCell<T> {}
unsafe impl<T> Send for Patch7_215_SyncCell<T> {}

unsafe fn __static_init_Patch7_215() -> Patch7_215_SyncCell<TemplateTypeClass> {
    Patch7_215_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch7_215: std::sync::OnceLock<Patch7_215_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch7_215_get() -> &'static TemplateTypeClass {
    &Patch7_215.get_or_init(|| unsafe { __static_init_Patch7_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch7_215_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch7_215.get_or_init(|| unsafe { __static_init_Patch7_215() });
    &mut (*(cell as *const Patch7_215_SyncCell<TemplateTypeClass> as *mut Patch7_215_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch8_216_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch8_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch8_216_SyncCell<T> {}
unsafe impl<T> Send for Patch8_216_SyncCell<T> {}

unsafe fn __static_init_Patch8_216() -> Patch8_216_SyncCell<TemplateTypeClass> {
    Patch8_216_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch8_216: std::sync::OnceLock<Patch8_216_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch8_216_get() -> &'static TemplateTypeClass {
    &Patch8_216.get_or_init(|| unsafe { __static_init_Patch8_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch8_216_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch8_216.get_or_init(|| unsafe { __static_init_Patch8_216() });
    &mut (*(cell as *const Patch8_216_SyncCell<TemplateTypeClass> as *mut Patch8_216_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch13_217_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch13_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch13_217_SyncCell<T> {}
unsafe impl<T> Send for Patch13_217_SyncCell<T> {}

unsafe fn __static_init_Patch13_217() -> Patch13_217_SyncCell<TemplateTypeClass> {
    Patch13_217_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch13_217: std::sync::OnceLock<Patch13_217_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch13_217_get() -> &'static TemplateTypeClass {
    &Patch13_217.get_or_init(|| unsafe { __static_init_Patch13_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch13_217_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch13_217.get_or_init(|| unsafe { __static_init_Patch13_217() });
    &mut (*(cell as *const Patch13_217_SyncCell<TemplateTypeClass> as *mut Patch13_217_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch14_218_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch14_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch14_218_SyncCell<T> {}
unsafe impl<T> Send for Patch14_218_SyncCell<T> {}

unsafe fn __static_init_Patch14_218() -> Patch14_218_SyncCell<TemplateTypeClass> {
    Patch14_218_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch14_218: std::sync::OnceLock<Patch14_218_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch14_218_get() -> &'static TemplateTypeClass {
    &Patch14_218.get_or_init(|| unsafe { __static_init_Patch14_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch14_218_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch14_218.get_or_init(|| unsafe { __static_init_Patch14_218() });
    &mut (*(cell as *const Patch14_218_SyncCell<TemplateTypeClass> as *mut Patch14_218_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch15_219_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch15_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch15_219_SyncCell<T> {}
unsafe impl<T> Send for Patch15_219_SyncCell<T> {}

unsafe fn __static_init_Patch15_219() -> Patch15_219_SyncCell<TemplateTypeClass> {
    Patch15_219_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch15_219: std::sync::OnceLock<Patch15_219_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch15_219_get() -> &'static TemplateTypeClass {
    &Patch15_219.get_or_init(|| unsafe { __static_init_Patch15_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch15_219_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch15_219.get_or_init(|| unsafe { __static_init_Patch15_219() });
    &mut (*(cell as *const Patch15_219_SyncCell<TemplateTypeClass> as *mut Patch15_219_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch16_220_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch16_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch16_220_SyncCell<T> {}
unsafe impl<T> Send for Patch16_220_SyncCell<T> {}

unsafe fn __static_init_Patch16_220() -> Patch16_220_SyncCell<TemplateTypeClass> {
    Patch16_220_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch16_220: std::sync::OnceLock<Patch16_220_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch16_220_get() -> &'static TemplateTypeClass {
    &Patch16_220.get_or_init(|| unsafe { __static_init_Patch16_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch16_220_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch16_220.get_or_init(|| unsafe { __static_init_Patch16_220() });
    &mut (*(cell as *const Patch16_220_SyncCell<TemplateTypeClass> as *mut Patch16_220_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch17_221_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch17_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch17_221_SyncCell<T> {}
unsafe impl<T> Send for Patch17_221_SyncCell<T> {}

unsafe fn __static_init_Patch17_221() -> Patch17_221_SyncCell<TemplateTypeClass> {
    Patch17_221_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch17_221: std::sync::OnceLock<Patch17_221_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch17_221_get() -> &'static TemplateTypeClass {
    &Patch17_221.get_or_init(|| unsafe { __static_init_Patch17_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch17_221_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch17_221.get_or_init(|| unsafe { __static_init_Patch17_221() });
    &mut (*(cell as *const Patch17_221_SyncCell<TemplateTypeClass> as *mut Patch17_221_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch18_222_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch18_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch18_222_SyncCell<T> {}
unsafe impl<T> Send for Patch18_222_SyncCell<T> {}

unsafe fn __static_init_Patch18_222() -> Patch18_222_SyncCell<TemplateTypeClass> {
    Patch18_222_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch18_222: std::sync::OnceLock<Patch18_222_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch18_222_get() -> &'static TemplateTypeClass {
    &Patch18_222.get_or_init(|| unsafe { __static_init_Patch18_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch18_222_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch18_222.get_or_init(|| unsafe { __static_init_Patch18_222() });
    &mut (*(cell as *const Patch18_222_SyncCell<TemplateTypeClass> as *mut Patch18_222_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch19_223_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch19_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch19_223_SyncCell<T> {}
unsafe impl<T> Send for Patch19_223_SyncCell<T> {}

unsafe fn __static_init_Patch19_223() -> Patch19_223_SyncCell<TemplateTypeClass> {
    Patch19_223_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch19_223: std::sync::OnceLock<Patch19_223_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch19_223_get() -> &'static TemplateTypeClass {
    &Patch19_223.get_or_init(|| unsafe { __static_init_Patch19_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch19_223_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch19_223.get_or_init(|| unsafe { __static_init_Patch19_223() });
    &mut (*(cell as *const Patch19_223_SyncCell<TemplateTypeClass> as *mut Patch19_223_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Patch20_224_SyncCell<T>(T);
impl<T> std::ops::Deref for Patch20_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Patch20_224_SyncCell<T> {}
unsafe impl<T> Send for Patch20_224_SyncCell<T> {}

unsafe fn __static_init_Patch20_224() -> Patch20_224_SyncCell<TemplateTypeClass> {
    Patch20_224_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Patch20_224: std::sync::OnceLock<Patch20_224_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Patch20_224_get() -> &'static TemplateTypeClass {
    &Patch20_224.get_or_init(|| unsafe { __static_init_Patch20_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Patch20_224_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Patch20_224.get_or_init(|| unsafe { __static_init_Patch20_224() });
    &mut (*(cell as *const Patch20_224_SyncCell<TemplateTypeClass> as *mut Patch20_224_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River1_225_SyncCell<T>(T);
impl<T> std::ops::Deref for River1_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River1_225_SyncCell<T> {}
unsafe impl<T> Send for River1_225_SyncCell<T> {}

unsafe fn __static_init_River1_225() -> River1_225_SyncCell<TemplateTypeClass> {
    River1_225_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River1_225: std::sync::OnceLock<River1_225_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River1_225_get() -> &'static TemplateTypeClass {
    &River1_225.get_or_init(|| unsafe { __static_init_River1_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River1_225_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River1_225.get_or_init(|| unsafe { __static_init_River1_225() });
    &mut (*(cell as *const River1_225_SyncCell<TemplateTypeClass> as *mut River1_225_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River2_226_SyncCell<T>(T);
impl<T> std::ops::Deref for River2_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River2_226_SyncCell<T> {}
unsafe impl<T> Send for River2_226_SyncCell<T> {}

unsafe fn __static_init_River2_226() -> River2_226_SyncCell<TemplateTypeClass> {
    River2_226_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River2_226: std::sync::OnceLock<River2_226_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River2_226_get() -> &'static TemplateTypeClass {
    &River2_226.get_or_init(|| unsafe { __static_init_River2_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River2_226_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River2_226.get_or_init(|| unsafe { __static_init_River2_226() });
    &mut (*(cell as *const River2_226_SyncCell<TemplateTypeClass> as *mut River2_226_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River3_227_SyncCell<T>(T);
impl<T> std::ops::Deref for River3_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River3_227_SyncCell<T> {}
unsafe impl<T> Send for River3_227_SyncCell<T> {}

unsafe fn __static_init_River3_227() -> River3_227_SyncCell<TemplateTypeClass> {
    River3_227_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00000001_12_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static River3_227: std::sync::OnceLock<River3_227_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River3_227_get() -> &'static TemplateTypeClass {
    &River3_227.get_or_init(|| unsafe { __static_init_River3_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River3_227_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River3_227.get_or_init(|| unsafe { __static_init_River3_227() });
    &mut (*(cell as *const River3_227_SyncCell<TemplateTypeClass> as *mut River3_227_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River4_228_SyncCell<T>(T);
impl<T> std::ops::Deref for River4_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River4_228_SyncCell<T> {}
unsafe impl<T> Send for River4_228_SyncCell<T> {}

unsafe fn __static_init_River4_228() -> River4_228_SyncCell<TemplateTypeClass> {
    River4_228_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River4_228: std::sync::OnceLock<River4_228_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River4_228_get() -> &'static TemplateTypeClass {
    &River4_228.get_or_init(|| unsafe { __static_init_River4_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River4_228_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River4_228.get_or_init(|| unsafe { __static_init_River4_228() });
    &mut (*(cell as *const River4_228_SyncCell<TemplateTypeClass> as *mut River4_228_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River5_229_SyncCell<T>(T);
impl<T> std::ops::Deref for River5_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River5_229_SyncCell<T> {}
unsafe impl<T> Send for River5_229_SyncCell<T> {}

unsafe fn __static_init_River5_229() -> River5_229_SyncCell<TemplateTypeClass> {
    River5_229_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River5_229: std::sync::OnceLock<River5_229_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River5_229_get() -> &'static TemplateTypeClass {
    &River5_229.get_or_init(|| unsafe { __static_init_River5_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River5_229_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River5_229.get_or_init(|| unsafe { __static_init_River5_229() });
    &mut (*(cell as *const River5_229_SyncCell<TemplateTypeClass> as *mut River5_229_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River6_230_SyncCell<T>(T);
impl<T> std::ops::Deref for River6_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River6_230_SyncCell<T> {}
unsafe impl<T> Send for River6_230_SyncCell<T> {}

unsafe fn __static_init_River6_230() -> River6_230_SyncCell<TemplateTypeClass> {
    River6_230_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River6_230: std::sync::OnceLock<River6_230_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River6_230_get() -> &'static TemplateTypeClass {
    &River6_230.get_or_init(|| unsafe { __static_init_River6_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River6_230_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River6_230.get_or_init(|| unsafe { __static_init_River6_230() });
    &mut (*(cell as *const River6_230_SyncCell<TemplateTypeClass> as *mut River6_230_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River7_231_SyncCell<T>(T);
impl<T> std::ops::Deref for River7_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River7_231_SyncCell<T> {}
unsafe impl<T> Send for River7_231_SyncCell<T> {}

unsafe fn __static_init_River7_231() -> River7_231_SyncCell<TemplateTypeClass> {
    River7_231_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River7_231: std::sync::OnceLock<River7_231_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River7_231_get() -> &'static TemplateTypeClass {
    &River7_231.get_or_init(|| unsafe { __static_init_River7_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River7_231_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River7_231.get_or_init(|| unsafe { __static_init_River7_231() });
    &mut (*(cell as *const River7_231_SyncCell<TemplateTypeClass> as *mut River7_231_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River8_232_SyncCell<T>(T);
impl<T> std::ops::Deref for River8_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River8_232_SyncCell<T> {}
unsafe impl<T> Send for River8_232_SyncCell<T> {}

unsafe fn __static_init_River8_232() -> River8_232_SyncCell<TemplateTypeClass> {
    River8_232_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River8_232: std::sync::OnceLock<River8_232_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River8_232_get() -> &'static TemplateTypeClass {
    &River8_232.get_or_init(|| unsafe { __static_init_River8_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River8_232_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River8_232.get_or_init(|| unsafe { __static_init_River8_232() });
    &mut (*(cell as *const River8_232_SyncCell<TemplateTypeClass> as *mut River8_232_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River9_233_SyncCell<T>(T);
impl<T> std::ops::Deref for River9_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River9_233_SyncCell<T> {}
unsafe impl<T> Send for River9_233_SyncCell<T> {}

unsafe fn __static_init_River9_233() -> River9_233_SyncCell<TemplateTypeClass> {
    River9_233_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River9_233: std::sync::OnceLock<River9_233_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River9_233_get() -> &'static TemplateTypeClass {
    &River9_233.get_or_init(|| unsafe { __static_init_River9_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River9_233_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River9_233.get_or_init(|| unsafe { __static_init_River9_233() });
    &mut (*(cell as *const River9_233_SyncCell<TemplateTypeClass> as *mut River9_233_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River10_234_SyncCell<T>(T);
impl<T> std::ops::Deref for River10_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River10_234_SyncCell<T> {}
unsafe impl<T> Send for River10_234_SyncCell<T> {}

unsafe fn __static_init_River10_234() -> River10_234_SyncCell<TemplateTypeClass> {
    River10_234_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River10_234: std::sync::OnceLock<River10_234_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River10_234_get() -> &'static TemplateTypeClass {
    &River10_234.get_or_init(|| unsafe { __static_init_River10_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River10_234_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River10_234.get_or_init(|| unsafe { __static_init_River10_234() });
    &mut (*(cell as *const River10_234_SyncCell<TemplateTypeClass> as *mut River10_234_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River11_235_SyncCell<T>(T);
impl<T> std::ops::Deref for River11_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River11_235_SyncCell<T> {}
unsafe impl<T> Send for River11_235_SyncCell<T> {}

unsafe fn __static_init_River11_235() -> River11_235_SyncCell<TemplateTypeClass> {
    River11_235_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River11_235: std::sync::OnceLock<River11_235_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River11_235_get() -> &'static TemplateTypeClass {
    &River11_235.get_or_init(|| unsafe { __static_init_River11_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River11_235_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River11_235.get_or_init(|| unsafe { __static_init_River11_235() });
    &mut (*(cell as *const River11_235_SyncCell<TemplateTypeClass> as *mut River11_235_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River12_236_SyncCell<T>(T);
impl<T> std::ops::Deref for River12_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River12_236_SyncCell<T> {}
unsafe impl<T> Send for River12_236_SyncCell<T> {}

unsafe fn __static_init_River12_236() -> River12_236_SyncCell<TemplateTypeClass> {
    River12_236_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River12_236: std::sync::OnceLock<River12_236_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River12_236_get() -> &'static TemplateTypeClass {
    &River12_236.get_or_init(|| unsafe { __static_init_River12_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River12_236_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River12_236.get_or_init(|| unsafe { __static_init_River12_236() });
    &mut (*(cell as *const River12_236_SyncCell<TemplateTypeClass> as *mut River12_236_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River13_237_SyncCell<T>(T);
impl<T> std::ops::Deref for River13_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River13_237_SyncCell<T> {}
unsafe impl<T> Send for River13_237_SyncCell<T> {}

unsafe fn __static_init_River13_237() -> River13_237_SyncCell<TemplateTypeClass> {
    River13_237_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River13_237: std::sync::OnceLock<River13_237_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River13_237_get() -> &'static TemplateTypeClass {
    &River13_237.get_or_init(|| unsafe { __static_init_River13_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River13_237_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River13_237.get_or_init(|| unsafe { __static_init_River13_237() });
    &mut (*(cell as *const River13_237_SyncCell<TemplateTypeClass> as *mut River13_237_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River14_238_SyncCell<T>(T);
impl<T> std::ops::Deref for River14_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River14_238_SyncCell<T> {}
unsafe impl<T> Send for River14_238_SyncCell<T> {}

unsafe fn __static_init_River14_238() -> River14_238_SyncCell<TemplateTypeClass> {
    River14_238_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River14_238: std::sync::OnceLock<River14_238_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River14_238_get() -> &'static TemplateTypeClass {
    &River14_238.get_or_init(|| unsafe { __static_init_River14_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River14_238_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River14_238.get_or_init(|| unsafe { __static_init_River14_238() });
    &mut (*(cell as *const River14_238_SyncCell<TemplateTypeClass> as *mut River14_238_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River15_239_SyncCell<T>(T);
impl<T> std::ops::Deref for River15_239_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River15_239_SyncCell<T> {}
unsafe impl<T> Send for River15_239_SyncCell<T> {}

unsafe fn __static_init_River15_239() -> River15_239_SyncCell<TemplateTypeClass> {
    River15_239_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River15_239: std::sync::OnceLock<River15_239_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River15_239_get() -> &'static TemplateTypeClass {
    &River15_239.get_or_init(|| unsafe { __static_init_River15_239() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River15_239_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River15_239.get_or_init(|| unsafe { __static_init_River15_239() });
    &mut (*(cell as *const River15_239_SyncCell<TemplateTypeClass> as *mut River15_239_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River16_240_SyncCell<T>(T);
impl<T> std::ops::Deref for River16_240_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River16_240_SyncCell<T> {}
unsafe impl<T> Send for River16_240_SyncCell<T> {}

unsafe fn __static_init_River16_240() -> River16_240_SyncCell<TemplateTypeClass> {
    River16_240_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River16_240: std::sync::OnceLock<River16_240_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River16_240_get() -> &'static TemplateTypeClass {
    &River16_240.get_or_init(|| unsafe { __static_init_River16_240() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River16_240_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River16_240.get_or_init(|| unsafe { __static_init_River16_240() });
    &mut (*(cell as *const River16_240_SyncCell<TemplateTypeClass> as *mut River16_240_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River17_241_SyncCell<T>(T);
impl<T> std::ops::Deref for River17_241_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River17_241_SyncCell<T> {}
unsafe impl<T> Send for River17_241_SyncCell<T> {}

unsafe fn __static_init_River17_241() -> River17_241_SyncCell<TemplateTypeClass> {
    River17_241_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River17_241: std::sync::OnceLock<River17_241_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River17_241_get() -> &'static TemplateTypeClass {
    &River17_241.get_or_init(|| unsafe { __static_init_River17_241() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River17_241_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River17_241.get_or_init(|| unsafe { __static_init_River17_241() });
    &mut (*(cell as *const River17_241_SyncCell<TemplateTypeClass> as *mut River17_241_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River18_242_SyncCell<T>(T);
impl<T> std::ops::Deref for River18_242_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River18_242_SyncCell<T> {}
unsafe impl<T> Send for River18_242_SyncCell<T> {}

unsafe fn __static_init_River18_242() -> River18_242_SyncCell<TemplateTypeClass> {
    River18_242_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River18_242: std::sync::OnceLock<River18_242_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River18_242_get() -> &'static TemplateTypeClass {
    &River18_242.get_or_init(|| unsafe { __static_init_River18_242() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River18_242_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River18_242.get_or_init(|| unsafe { __static_init_River18_242() });
    &mut (*(cell as *const River18_242_SyncCell<TemplateTypeClass> as *mut River18_242_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River19_243_SyncCell<T>(T);
impl<T> std::ops::Deref for River19_243_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River19_243_SyncCell<T> {}
unsafe impl<T> Send for River19_243_SyncCell<T> {}

unsafe fn __static_init_River19_243() -> River19_243_SyncCell<TemplateTypeClass> {
    River19_243_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River19_243: std::sync::OnceLock<River19_243_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River19_243_get() -> &'static TemplateTypeClass {
    &River19_243.get_or_init(|| unsafe { __static_init_River19_243() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River19_243_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River19_243.get_or_init(|| unsafe { __static_init_River19_243() });
    &mut (*(cell as *const River19_243_SyncCell<TemplateTypeClass> as *mut River19_243_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River20_244_SyncCell<T>(T);
impl<T> std::ops::Deref for River20_244_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River20_244_SyncCell<T> {}
unsafe impl<T> Send for River20_244_SyncCell<T> {}

unsafe fn __static_init_River20_244() -> River20_244_SyncCell<TemplateTypeClass> {
    River20_244_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River20_244: std::sync::OnceLock<River20_244_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River20_244_get() -> &'static TemplateTypeClass {
    &River20_244.get_or_init(|| unsafe { __static_init_River20_244() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River20_244_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River20_244.get_or_init(|| unsafe { __static_init_River20_244() });
    &mut (*(cell as *const River20_244_SyncCell<TemplateTypeClass> as *mut River20_244_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River21_245_SyncCell<T>(T);
impl<T> std::ops::Deref for River21_245_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River21_245_SyncCell<T> {}
unsafe impl<T> Send for River21_245_SyncCell<T> {}

unsafe fn __static_init_River21_245() -> River21_245_SyncCell<TemplateTypeClass> {
    River21_245_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River21_245: std::sync::OnceLock<River21_245_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River21_245_get() -> &'static TemplateTypeClass {
    &River21_245.get_or_init(|| unsafe { __static_init_River21_245() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River21_245_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River21_245.get_or_init(|| unsafe { __static_init_River21_245() });
    &mut (*(cell as *const River21_245_SyncCell<TemplateTypeClass> as *mut River21_245_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River22_246_SyncCell<T>(T);
impl<T> std::ops::Deref for River22_246_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River22_246_SyncCell<T> {}
unsafe impl<T> Send for River22_246_SyncCell<T> {}

unsafe fn __static_init_River22_246() -> River22_246_SyncCell<TemplateTypeClass> {
    River22_246_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River22_246: std::sync::OnceLock<River22_246_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River22_246_get() -> &'static TemplateTypeClass {
    &River22_246.get_or_init(|| unsafe { __static_init_River22_246() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River22_246_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River22_246.get_or_init(|| unsafe { __static_init_River22_246() });
    &mut (*(cell as *const River22_246_SyncCell<TemplateTypeClass> as *mut River22_246_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River23_247_SyncCell<T>(T);
impl<T> std::ops::Deref for River23_247_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River23_247_SyncCell<T> {}
unsafe impl<T> Send for River23_247_SyncCell<T> {}

unsafe fn __static_init_River23_247() -> River23_247_SyncCell<TemplateTypeClass> {
    River23_247_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River23_247: std::sync::OnceLock<River23_247_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River23_247_get() -> &'static TemplateTypeClass {
    &River23_247.get_or_init(|| unsafe { __static_init_River23_247() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River23_247_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River23_247.get_or_init(|| unsafe { __static_init_River23_247() });
    &mut (*(cell as *const River23_247_SyncCell<TemplateTypeClass> as *mut River23_247_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River24_248_SyncCell<T>(T);
impl<T> std::ops::Deref for River24_248_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River24_248_SyncCell<T> {}
unsafe impl<T> Send for River24_248_SyncCell<T> {}

unsafe fn __static_init_River24_248() -> River24_248_SyncCell<TemplateTypeClass> {
    River24_248_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River24_248: std::sync::OnceLock<River24_248_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River24_248_get() -> &'static TemplateTypeClass {
    &River24_248.get_or_init(|| unsafe { __static_init_River24_248() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River24_248_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River24_248.get_or_init(|| unsafe { __static_init_River24_248() });
    &mut (*(cell as *const River24_248_SyncCell<TemplateTypeClass> as *mut River24_248_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct River25_249_SyncCell<T>(T);
impl<T> std::ops::Deref for River25_249_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for River25_249_SyncCell<T> {}
unsafe impl<T> Send for River25_249_SyncCell<T> {}

unsafe fn __static_init_River25_249() -> River25_249_SyncCell<TemplateTypeClass> {
    River25_249_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static River25_249: std::sync::OnceLock<River25_249_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn River25_249_get() -> &'static TemplateTypeClass {
    &River25_249.get_or_init(|| unsafe { __static_init_River25_249() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn River25_249_get_mut() -> &'static mut TemplateTypeClass {
    let cell = River25_249.get_or_init(|| unsafe { __static_init_River25_249() });
    &mut (*(cell as *const River25_249_SyncCell<TemplateTypeClass> as *mut River25_249_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ford1_250_SyncCell<T>(T);
impl<T> std::ops::Deref for Ford1_250_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ford1_250_SyncCell<T> {}
unsafe impl<T> Send for Ford1_250_SyncCell<T> {}

unsafe fn __static_init_Ford1_250() -> Ford1_250_SyncCell<TemplateTypeClass> {
    Ford1_250_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope001111001_25_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ford1_250: std::sync::OnceLock<Ford1_250_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ford1_250_get() -> &'static TemplateTypeClass {
    &Ford1_250.get_or_init(|| unsafe { __static_init_Ford1_250() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ford1_250_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Ford1_250.get_or_init(|| unsafe { __static_init_Ford1_250() });
    &mut (*(cell as *const Ford1_250_SyncCell<TemplateTypeClass> as *mut Ford1_250_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ford2_251_SyncCell<T>(T);
impl<T> std::ops::Deref for Ford2_251_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ford2_251_SyncCell<T> {}
unsafe impl<T> Send for Ford2_251_SyncCell<T> {}

unsafe fn __static_init_Ford2_251() -> Ford2_251_SyncCell<TemplateTypeClass> {
    Ford2_251_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope111010011_39_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ford2_251: std::sync::OnceLock<Ford2_251_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ford2_251_get() -> &'static TemplateTypeClass {
    &Ford2_251.get_or_init(|| unsafe { __static_init_Ford2_251() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ford2_251_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Ford2_251.get_or_init(|| unsafe { __static_init_Ford2_251() });
    &mut (*(cell as *const Ford2_251_SyncCell<TemplateTypeClass> as *mut Ford2_251_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Falls1_252_SyncCell<T>(T);
impl<T> std::ops::Deref for Falls1_252_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Falls1_252_SyncCell<T> {}
unsafe impl<T> Send for Falls1_252_SyncCell<T> {}

unsafe fn __static_init_Falls1_252() -> Falls1_252_SyncCell<TemplateTypeClass> {
    Falls1_252_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1_44_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Falls1_252: std::sync::OnceLock<Falls1_252_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Falls1_252_get() -> &'static TemplateTypeClass {
    &Falls1_252.get_or_init(|| unsafe { __static_init_Falls1_252() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Falls1_252_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Falls1_252.get_or_init(|| unsafe { __static_init_Falls1_252() });
    &mut (*(cell as *const Falls1_252_SyncCell<TemplateTypeClass> as *mut Falls1_252_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Falls2_253_SyncCell<T>(T);
impl<T> std::ops::Deref for Falls2_253_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Falls2_253_SyncCell<T> {}
unsafe impl<T> Send for Falls2_253_SyncCell<T> {}

unsafe fn __static_init_Falls2_253() -> Falls2_253_SyncCell<TemplateTypeClass> {
    Falls2_253_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Falls2_253: std::sync::OnceLock<Falls2_253_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Falls2_253_get() -> &'static TemplateTypeClass {
    &Falls2_253.get_or_init(|| unsafe { __static_init_Falls2_253() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Falls2_253_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Falls2_253.get_or_init(|| unsafe { __static_init_Falls2_253() });
    &mut (*(cell as *const Falls2_253_SyncCell<TemplateTypeClass> as *mut Falls2_253_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1_254_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1_254_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1_254_SyncCell<T> {}
unsafe impl<T> Send for Bridge1_254_SyncCell<T> {}

unsafe fn __static_init_Bridge1_254() -> Bridge1_254_SyncCell<TemplateTypeClass> {
    Bridge1_254_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00110010010011_24_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1_254: std::sync::OnceLock<Bridge1_254_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1_254_get() -> &'static TemplateTypeClass {
    &Bridge1_254.get_or_init(|| unsafe { __static_init_Bridge1_254() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1_254_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1_254.get_or_init(|| unsafe { __static_init_Bridge1_254() });
    &mut (*(cell as *const Bridge1_254_SyncCell<TemplateTypeClass> as *mut Bridge1_254_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge1d_255_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge1d_255_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge1d_255_SyncCell<T> {}
unsafe impl<T> Send for Bridge1d_255_SyncCell<T> {}

unsafe fn __static_init_Bridge1d_255() -> Bridge1d_255_SyncCell<TemplateTypeClass> {
    Bridge1d_255_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00110000000011_23_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge1d_255: std::sync::OnceLock<Bridge1d_255_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge1d_255_get() -> &'static TemplateTypeClass {
    &Bridge1d_255.get_or_init(|| unsafe { __static_init_Bridge1d_255() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge1d_255_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge1d_255.get_or_init(|| unsafe { __static_init_Bridge1d_255() });
    &mut (*(cell as *const Bridge1d_255_SyncCell<TemplateTypeClass> as *mut Bridge1d_255_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2_256_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2_256_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2_256_SyncCell<T> {}
unsafe impl<T> Send for Bridge2_256_SyncCell<T> {}

unsafe fn __static_init_Bridge2_256() -> Bridge2_256_SyncCell<TemplateTypeClass> {
    Bridge2_256_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1100001000001000001100011_35_get_mut())
                .as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2_256: std::sync::OnceLock<Bridge2_256_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2_256_get() -> &'static TemplateTypeClass {
    &Bridge2_256.get_or_init(|| unsafe { __static_init_Bridge2_256() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2_256_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2_256.get_or_init(|| unsafe { __static_init_Bridge2_256() });
    &mut (*(cell as *const Bridge2_256_SyncCell<TemplateTypeClass> as *mut Bridge2_256_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge2d_257_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge2d_257_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge2d_257_SyncCell<T> {}
unsafe impl<T> Send for Bridge2d_257_SyncCell<T> {}

unsafe fn __static_init_Bridge2d_257() -> Bridge2d_257_SyncCell<TemplateTypeClass> {
    Bridge2d_257_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope1100000000000000001100011_34_get_mut())
                .as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge2d_257: std::sync::OnceLock<Bridge2d_257_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge2d_257_get() -> &'static TemplateTypeClass {
    &Bridge2d_257.get_or_init(|| unsafe { __static_init_Bridge2d_257() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge2d_257_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge2d_257.get_or_init(|| unsafe { __static_init_Bridge2d_257() });
    &mut (*(cell as *const Bridge2d_257_SyncCell<TemplateTypeClass> as *mut Bridge2d_257_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3_258_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3_258_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3_258_SyncCell<T> {}
unsafe impl<T> Send for Bridge3_258_SyncCell<T> {}

unsafe fn __static_init_Bridge3_258() -> Bridge3_258_SyncCell<TemplateTypeClass> {
    Bridge3_258_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00011010010100100001000011_20_get_mut())
                .as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3_258: std::sync::OnceLock<Bridge3_258_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3_258_get() -> &'static TemplateTypeClass {
    &Bridge3_258.get_or_init(|| unsafe { __static_init_Bridge3_258() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3_258_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3_258.get_or_init(|| unsafe { __static_init_Bridge3_258() });
    &mut (*(cell as *const Bridge3_258_SyncCell<TemplateTypeClass> as *mut Bridge3_258_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge3d_259_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge3d_259_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge3d_259_SyncCell<T> {}
unsafe impl<T> Send for Bridge3d_259_SyncCell<T> {}

unsafe fn __static_init_Bridge3d_259() -> Bridge3d_259_SyncCell<TemplateTypeClass> {
    Bridge3d_259_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope00011010000100000001000011_19_get_mut())
                .as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge3d_259: std::sync::OnceLock<Bridge3d_259_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge3d_259_get() -> &'static TemplateTypeClass {
    &Bridge3d_259.get_or_init(|| unsafe { __static_init_Bridge3d_259() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge3d_259_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge3d_259.get_or_init(|| unsafe { __static_init_Bridge3d_259() });
    &mut (*(cell as *const Bridge3d_259_SyncCell<TemplateTypeClass> as *mut Bridge3d_259_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge4_260_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge4_260_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge4_260_SyncCell<T> {}
unsafe impl<T> Send for Bridge4_260_SyncCell<T> {}

unsafe fn __static_init_Bridge4_260() -> Bridge4_260_SyncCell<TemplateTypeClass> {
    Bridge4_260_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01000000100000010000001_29_get_mut())
                    .as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge4_260: std::sync::OnceLock<Bridge4_260_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge4_260_get() -> &'static TemplateTypeClass {
    &Bridge4_260.get_or_init(|| unsafe { __static_init_Bridge4_260() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge4_260_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge4_260.get_or_init(|| unsafe { __static_init_Bridge4_260() });
    &mut (*(cell as *const Bridge4_260_SyncCell<TemplateTypeClass> as *mut Bridge4_260_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bridge4d_261_SyncCell<T>(T);
impl<T> std::ops::Deref for Bridge4d_261_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bridge4d_261_SyncCell<T> {}
unsafe impl<T> Send for Bridge4d_261_SyncCell<T> {}

unsafe fn __static_init_Bridge4d_261() -> Bridge4d_261_SyncCell<TemplateTypeClass> {
    Bridge4d_261_SyncCell(unsafe { 
        {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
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
                (*_slope01000000000000000000001_28_get_mut())
                    .as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bridge4d_261: std::sync::OnceLock<Bridge4d_261_SyncCell<TemplateTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bridge4d_261_get() -> &'static TemplateTypeClass {
    &Bridge4d_261.get_or_init(|| unsafe { __static_init_Bridge4d_261() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bridge4d_261_get_mut() -> &'static mut TemplateTypeClass {
    let cell = Bridge4d_261.get_or_init(|| unsafe { __static_init_Bridge4d_261() });
    &mut (*(cell as *const Bridge4d_261_SyncCell<TemplateTypeClass> as *mut Bridge4d_261_SyncCell<TemplateTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_11_SyncCell<T> {}
unsafe impl<T> Send for Pointers_11_SyncCell<T> {}

unsafe fn __static_init_Pointers_11() -> Pointers_11_SyncCell<[*const TemplateTypeClass; 216]> {
    Pointers_11_SyncCell(unsafe { 
        [
            (&raw const (*Clear_46_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Water_90_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Water2_91_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore1_92_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore2_93_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore3_94_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore4_95_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore5_96_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore11_102_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore12_103_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore13_104_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore14_105_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore15_106_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope1_161_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope2_162_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope3_163_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope4_164_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope5_165_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope6_166_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope7_167_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope8_168_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope9_169_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope10_170_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope11_171_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope12_172_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope13_173_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope14_174_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope15_175_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope16_176_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope17_177_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope18_178_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope19_179_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope20_180_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope21_181_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope22_182_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope23_183_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope24_184_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope25_185_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope26_186_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope27_187_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope28_188_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope29_189_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope30_190_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope31_191_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope32_192_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope33_193_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope34_194_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope35_195_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope36_196_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope37_197_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Slope38_198_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore32_123_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore33_124_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore20_111_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore21_112_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore22_113_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore23_114_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush1_199_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush2_200_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush3_201_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush4_202_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush5_203_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush6_204_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush7_205_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush8_206_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush9_207_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Brush10_208_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch1_209_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch2_210_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch3_211_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch4_212_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch5_213_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch6_214_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch7_215_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch8_216_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore16_107_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore17_108_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore18_109_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore19_110_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch13_217_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch14_218_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch15_219_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Boulder1_155_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Boulder2_156_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Boulder3_157_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Boulder4_158_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Boulder5_159_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Boulder6_160_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore6_97_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore7_98_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore8_99_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore9_100_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore10_101_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road1_47_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road2_48_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road3_49_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road4_50_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road5_51_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road6_52_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road7_53_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road8_54_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road9_55_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road10_56_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road11_57_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road12_58_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road13_59_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road14_60_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road15_61_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road16_62_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road17_63_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road18_64_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road19_65_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road20_66_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road21_67_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road22_68_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road23_69_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road24_70_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road25_71_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road26_72_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road27_73_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road28_74_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road29_75_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road30_76_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road31_77_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road32_78_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road33_79_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road34_80_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road35_81_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road36_82_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road37_83_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road38_84_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road39_85_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road40_86_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road41_87_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road42_88_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Road43_89_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River1_225_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River2_226_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River3_227_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River4_228_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River5_229_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River6_230_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River7_231_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River8_232_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River9_233_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River10_234_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River11_235_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River12_236_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River13_237_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River14_238_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River15_239_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River16_240_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River17_241_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River18_242_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River19_243_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River20_244_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River21_245_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River22_246_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River23_247_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River24_248_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*River25_249_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Ford1_250_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Ford2_251_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Falls1_252_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Falls2_253_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge1_254_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge1d_255_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge2_256_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge2d_257_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge3_258_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge3d_259_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge4_260_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Bridge4d_261_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore24_115_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore25_116_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore26_117_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore27_118_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore28_119_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore29_120_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore30_121_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore31_122_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch16_220_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch17_221_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch18_222_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch19_223_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Patch20_224_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore34_125_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore35_126_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore36_127_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore37_128_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore38_129_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore39_130_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore40_131_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore41_132_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore42_133_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore43_134_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore44_135_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore45_136_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore46_137_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore47_138_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore48_139_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore49_140_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore50_141_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore51_142_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore52_143_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore53_144_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore54_145_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore55_146_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore56_147_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore57_148_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore58_149_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore59_150_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore60_151_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore61_152_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore62_153_get_mut())
                as *const TemplateTypeClass),
            (&raw const (*Shore63_154_get_mut())
                as *const TemplateTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_11: std::sync::OnceLock<Pointers_11_SyncCell<[*const TemplateTypeClass; 216]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_11_get() -> &'static [*const TemplateTypeClass; 216] {
    &Pointers_11.get_or_init(|| unsafe { __static_init_Pointers_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_11_get_mut() -> &'static mut [*const TemplateTypeClass; 216] {
    let cell = Pointers_11.get_or_init(|| unsafe { __static_init_Pointers_11() });
    &mut (*(cell as *const Pointers_11_SyncCell<[*const TemplateTypeClass; 216]> as *mut Pointers_11_SyncCell<[*const TemplateTypeClass; 216]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _occupy_263_SyncCell<T>(T);
impl<T> std::ops::Deref for _occupy_263_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _occupy_263_SyncCell<T> {}
unsafe impl<T> Send for _occupy_263_SyncCell<T> {}

unsafe fn __static_init__occupy_263() -> _occupy_263_SyncCell<[i16; 109]> {
    _occupy_263_SyncCell(unsafe {  [0_i16; 109] 
    })
}

/// The static, initialised exactly once.
pub static _occupy_263: std::sync::OnceLock<_occupy_263_SyncCell<[i16; 109]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _occupy_263_get() -> &'static [i16; 109] {
    &_occupy_263.get_or_init(|| unsafe { __static_init__occupy_263() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _occupy_263_get_mut() -> &'static mut [i16; 109] {
    let cell = _occupy_263.get_or_init(|| unsafe { __static_init__occupy_263() });
    &mut (*(cell as *const _occupy_263_SyncCell<[i16; 109]> as *mut _occupy_263_SyncCell<[i16; 109]>)).0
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

unsafe fn __static_init_Theaters_0() -> Theaters_0_SyncCell<[TheaterDataType; 4]> {
    Theaters_0_SyncCell(unsafe { 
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
pub static Theaters_0: std::sync::OnceLock<Theaters_0_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get() -> &'static [TheaterDataType; 4] {
    &Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_0_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_0.get_or_init(|| unsafe { __static_init_Theaters_0() });
    &mut (*(cell as *const Theaters_0_SyncCell<[TheaterDataType; 4]> as *mut Theaters_0_SyncCell<[TheaterDataType; 4]>)).0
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CDATA_TD_MAP_2_SyncCell<T>(T);
impl<T> std::ops::Deref for CDATA_TD_MAP_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CDATA_TD_MAP_2_SyncCell<T> {}
unsafe impl<T> Send for CDATA_TD_MAP_2_SyncCell<T> {}

unsafe fn __static_init_CDATA_TD_MAP_2() -> CDATA_TD_MAP_2_SyncCell<[u8; 104]> {
    CDATA_TD_MAP_2_SyncCell(unsafe {  [0_u8; 104] 
    })
}

/// The static, initialised exactly once.
pub static CDATA_TD_MAP_2: std::sync::OnceLock<CDATA_TD_MAP_2_SyncCell<[u8; 104]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CDATA_TD_MAP_2_get() -> &'static [u8; 104] {
    &CDATA_TD_MAP_2.get_or_init(|| unsafe { __static_init_CDATA_TD_MAP_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CDATA_TD_MAP_2_get_mut() -> &'static mut [u8; 104] {
    let cell = CDATA_TD_MAP_2.get_or_init(|| unsafe { __static_init_CDATA_TD_MAP_2() });
    &mut (*(cell as *const CDATA_TD_MAP_2_SyncCell<[u8; 104]> as *mut CDATA_TD_MAP_2_SyncCell<[u8; 104]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CdataTdCreateCalls_7_SyncCell<T>(T);
impl<T> std::ops::Deref for CdataTdCreateCalls_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CdataTdCreateCalls_7_SyncCell<T> {}
unsafe impl<T> Send for CdataTdCreateCalls_7_SyncCell<T> {}

unsafe fn __static_init_CdataTdCreateCalls_7() -> CdataTdCreateCalls_7_SyncCell<i32> {
    CdataTdCreateCalls_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CdataTdCreateCalls_7: std::sync::OnceLock<CdataTdCreateCalls_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CdataTdCreateCalls_7_get() -> &'static i32 {
    &CdataTdCreateCalls_7.get_or_init(|| unsafe { __static_init_CdataTdCreateCalls_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CdataTdCreateCalls_7_get_mut() -> &'static mut i32 {
    let cell = CdataTdCreateCalls_7.get_or_init(|| unsafe { __static_init_CdataTdCreateCalls_7() });
    &mut (*(cell as *const CdataTdCreateCalls_7_SyncCell<i32> as *mut CdataTdCreateCalls_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CdataTdCreateType_8_SyncCell<T>(T);
impl<T> std::ops::Deref for CdataTdCreateType_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CdataTdCreateType_8_SyncCell<T> {}
unsafe impl<T> Send for CdataTdCreateType_8_SyncCell<T> {}

unsafe fn __static_init_CdataTdCreateType_8() -> CdataTdCreateType_8_SyncCell<[i32; 64]> {
    CdataTdCreateType_8_SyncCell(unsafe {  [0_i32; 64] 
    })
}

/// The static, initialised exactly once.
pub static CdataTdCreateType_8: std::sync::OnceLock<CdataTdCreateType_8_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CdataTdCreateType_8_get() -> &'static [i32; 64] {
    &CdataTdCreateType_8.get_or_init(|| unsafe { __static_init_CdataTdCreateType_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CdataTdCreateType_8_get_mut() -> &'static mut [i32; 64] {
    let cell = CdataTdCreateType_8.get_or_init(|| unsafe { __static_init_CdataTdCreateType_8() });
    &mut (*(cell as *const CdataTdCreateType_8_SyncCell<[i32; 64]> as *mut CdataTdCreateType_8_SyncCell<[i32; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CdataTdCreateCell_9_SyncCell<T>(T);
impl<T> std::ops::Deref for CdataTdCreateCell_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CdataTdCreateCell_9_SyncCell<T> {}
unsafe impl<T> Send for CdataTdCreateCell_9_SyncCell<T> {}

unsafe fn __static_init_CdataTdCreateCell_9() -> CdataTdCreateCell_9_SyncCell<[i32; 64]> {
    CdataTdCreateCell_9_SyncCell(unsafe {  [0_i32; 64] 
    })
}

/// The static, initialised exactly once.
pub static CdataTdCreateCell_9: std::sync::OnceLock<CdataTdCreateCell_9_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CdataTdCreateCell_9_get() -> &'static [i32; 64] {
    &CdataTdCreateCell_9.get_or_init(|| unsafe { __static_init_CdataTdCreateCell_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CdataTdCreateCell_9_get_mut() -> &'static mut [i32; 64] {
    let cell = CdataTdCreateCell_9.get_or_init(|| unsafe { __static_init_CdataTdCreateCell_9() });
    &mut (*(cell as *const CdataTdCreateCell_9_SyncCell<[i32; 64]> as *mut CdataTdCreateCell_9_SyncCell<[i32; 64]>)).0
}
pub unsafe fn stricmp_262(mut a: *const c_char, mut b: *const c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a.postfix_inc()) as u8);
        let mut cb: u8 = ((*b.postfix_inc()) as u8);
        if ((ca as i32) >= (('A' as c_char) as i32))
            && ((ca as i32) <= (('Z' as c_char) as i32))
        {
            ca = (((ca as i32) + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                as u8);
        }
        if ((cb as i32) >= (('A' as c_char) as i32))
            && ((cb as i32) <= (('Z' as c_char) as i32))
        {
            cb = (((cb as i32) + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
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
#[derive(Clone, Copy, Default)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    let _ = _slope00000001_12_get();
    let _ = _slope000000101_13_get();
    let _ = _slope00000011_14_get();
    let _ = _slope0000001_15_get();
    let _ = _slope000001001_16_get();
    let _ = _slope000001_17_get();
    let _ = _slope000101_18_get();
    let _ = _slope00011010000100000001000011_19_get();
    let _ = _slope00011010010100100001000011_20_get();
    let _ = _slope0001_21_get();
    let _ = _slope001001001_22_get();
    let _ = _slope00110000000011_23_get();
    let _ = _slope00110010010011_24_get();
    let _ = _slope001111001_25_get();
    let _ = _slope0011_26_get();
    let _ = _slope001_27_get();
    let _ = _slope01000000000000000000001_28_get();
    let _ = _slope01000000100000010000001_29_get();
    let _ = _slope0111_30_get();
    let _ = _slope01_31_get();
    let _ = _slope1001001_32_get();
    let _ = _slope1001_33_get();
    let _ = _slope1100000000000000001100011_34_get();
    let _ = _slope1100001000001000001100011_35_get();
    let _ = _slope1101101_36_get();
    let _ = _slope1101_37_get();
    let _ = _slope111_38_get();
    let _ = _slope111010011_39_get();
    let _ = _slope11101_40_get();
    let _ = _slope111111011_41_get();
    let _ = _slope11111111_42_get();
    let _ = _slope111111_43_get();
    let _ = _slope1_44_get();
    let _ = Empty_45_get();
    let _ = Clear_46_get();
    let _ = Road1_47_get();
    let _ = Road2_48_get();
    let _ = Road3_49_get();
    let _ = Road4_50_get();
    let _ = Road5_51_get();
    let _ = Road6_52_get();
    let _ = Road7_53_get();
    let _ = Road8_54_get();
    let _ = Road9_55_get();
    let _ = Road10_56_get();
    let _ = Road11_57_get();
    let _ = Road12_58_get();
    let _ = Road13_59_get();
    let _ = Road14_60_get();
    let _ = Road15_61_get();
    let _ = Road16_62_get();
    let _ = Road17_63_get();
    let _ = Road18_64_get();
    let _ = Road19_65_get();
    let _ = Road20_66_get();
    let _ = Road21_67_get();
    let _ = Road22_68_get();
    let _ = Road23_69_get();
    let _ = Road24_70_get();
    let _ = Road25_71_get();
    let _ = Road26_72_get();
    let _ = Road27_73_get();
    let _ = Road28_74_get();
    let _ = Road29_75_get();
    let _ = Road30_76_get();
    let _ = Road31_77_get();
    let _ = Road32_78_get();
    let _ = Road33_79_get();
    let _ = Road34_80_get();
    let _ = Road35_81_get();
    let _ = Road36_82_get();
    let _ = Road37_83_get();
    let _ = Road38_84_get();
    let _ = Road39_85_get();
    let _ = Road40_86_get();
    let _ = Road41_87_get();
    let _ = Road42_88_get();
    let _ = Road43_89_get();
    let _ = Water_90_get();
    let _ = Water2_91_get();
    let _ = Shore1_92_get();
    let _ = Shore2_93_get();
    let _ = Shore3_94_get();
    let _ = Shore4_95_get();
    let _ = Shore5_96_get();
    let _ = Shore6_97_get();
    let _ = Shore7_98_get();
    let _ = Shore8_99_get();
    let _ = Shore9_100_get();
    let _ = Shore10_101_get();
    let _ = Shore11_102_get();
    let _ = Shore12_103_get();
    let _ = Shore13_104_get();
    let _ = Shore14_105_get();
    let _ = Shore15_106_get();
    let _ = Shore16_107_get();
    let _ = Shore17_108_get();
    let _ = Shore18_109_get();
    let _ = Shore19_110_get();
    let _ = Shore20_111_get();
    let _ = Shore21_112_get();
    let _ = Shore22_113_get();
    let _ = Shore23_114_get();
    let _ = Shore24_115_get();
    let _ = Shore25_116_get();
    let _ = Shore26_117_get();
    let _ = Shore27_118_get();
    let _ = Shore28_119_get();
    let _ = Shore29_120_get();
    let _ = Shore30_121_get();
    let _ = Shore31_122_get();
    let _ = Shore32_123_get();
    let _ = Shore33_124_get();
    let _ = Shore34_125_get();
    let _ = Shore35_126_get();
    let _ = Shore36_127_get();
    let _ = Shore37_128_get();
    let _ = Shore38_129_get();
    let _ = Shore39_130_get();
    let _ = Shore40_131_get();
    let _ = Shore41_132_get();
    let _ = Shore42_133_get();
    let _ = Shore43_134_get();
    let _ = Shore44_135_get();
    let _ = Shore45_136_get();
    let _ = Shore46_137_get();
    let _ = Shore47_138_get();
    let _ = Shore48_139_get();
    let _ = Shore49_140_get();
    let _ = Shore50_141_get();
    let _ = Shore51_142_get();
    let _ = Shore52_143_get();
    let _ = Shore53_144_get();
    let _ = Shore54_145_get();
    let _ = Shore55_146_get();
    let _ = Shore56_147_get();
    let _ = Shore57_148_get();
    let _ = Shore58_149_get();
    let _ = Shore59_150_get();
    let _ = Shore60_151_get();
    let _ = Shore61_152_get();
    let _ = Shore62_153_get();
    let _ = Shore63_154_get();
    let _ = Boulder1_155_get();
    let _ = Boulder2_156_get();
    let _ = Boulder3_157_get();
    let _ = Boulder4_158_get();
    let _ = Boulder5_159_get();
    let _ = Boulder6_160_get();
    let _ = Slope1_161_get();
    let _ = Slope2_162_get();
    let _ = Slope3_163_get();
    let _ = Slope4_164_get();
    let _ = Slope5_165_get();
    let _ = Slope6_166_get();
    let _ = Slope7_167_get();
    let _ = Slope8_168_get();
    let _ = Slope9_169_get();
    let _ = Slope10_170_get();
    let _ = Slope11_171_get();
    let _ = Slope12_172_get();
    let _ = Slope13_173_get();
    let _ = Slope14_174_get();
    let _ = Slope15_175_get();
    let _ = Slope16_176_get();
    let _ = Slope17_177_get();
    let _ = Slope18_178_get();
    let _ = Slope19_179_get();
    let _ = Slope20_180_get();
    let _ = Slope21_181_get();
    let _ = Slope22_182_get();
    let _ = Slope23_183_get();
    let _ = Slope24_184_get();
    let _ = Slope25_185_get();
    let _ = Slope26_186_get();
    let _ = Slope27_187_get();
    let _ = Slope28_188_get();
    let _ = Slope29_189_get();
    let _ = Slope30_190_get();
    let _ = Slope31_191_get();
    let _ = Slope32_192_get();
    let _ = Slope33_193_get();
    let _ = Slope34_194_get();
    let _ = Slope35_195_get();
    let _ = Slope36_196_get();
    let _ = Slope37_197_get();
    let _ = Slope38_198_get();
    let _ = Brush1_199_get();
    let _ = Brush2_200_get();
    let _ = Brush3_201_get();
    let _ = Brush4_202_get();
    let _ = Brush5_203_get();
    let _ = Brush6_204_get();
    let _ = Brush7_205_get();
    let _ = Brush8_206_get();
    let _ = Brush9_207_get();
    let _ = Brush10_208_get();
    let _ = Patch1_209_get();
    let _ = Patch2_210_get();
    let _ = Patch3_211_get();
    let _ = Patch4_212_get();
    let _ = Patch5_213_get();
    let _ = Patch6_214_get();
    let _ = Patch7_215_get();
    let _ = Patch8_216_get();
    let _ = Patch13_217_get();
    let _ = Patch14_218_get();
    let _ = Patch15_219_get();
    let _ = Patch16_220_get();
    let _ = Patch17_221_get();
    let _ = Patch18_222_get();
    let _ = Patch19_223_get();
    let _ = Patch20_224_get();
    let _ = River1_225_get();
    let _ = River2_226_get();
    let _ = River3_227_get();
    let _ = River4_228_get();
    let _ = River5_229_get();
    let _ = River6_230_get();
    let _ = River7_231_get();
    let _ = River8_232_get();
    let _ = River9_233_get();
    let _ = River10_234_get();
    let _ = River11_235_get();
    let _ = River12_236_get();
    let _ = River13_237_get();
    let _ = River14_238_get();
    let _ = River15_239_get();
    let _ = River16_240_get();
    let _ = River17_241_get();
    let _ = River18_242_get();
    let _ = River19_243_get();
    let _ = River20_244_get();
    let _ = River21_245_get();
    let _ = River22_246_get();
    let _ = River23_247_get();
    let _ = River24_248_get();
    let _ = River25_249_get();
    let _ = Ford1_250_get();
    let _ = Ford2_251_get();
    let _ = Falls1_252_get();
    let _ = Falls2_253_get();
    let _ = Bridge1_254_get();
    let _ = Bridge1d_255_get();
    let _ = Bridge2_256_get();
    let _ = Bridge2d_257_get();
    let _ = Bridge3_258_get();
    let _ = Bridge3d_259_get();
    let _ = Bridge4_260_get();
    let _ = Bridge4d_261_get();
    let _ = Pointers_11_get();
    let _ = Theaters_0_get();
    let _ = LastTheater_1_get();
    let _ = CDATA_TD_MAP_2_get();
    let _ = CdataTdCreateCalls_7_get();
    let _ = CdataTdCreateType_8_get();
    let _ = CdataTdCreateCell_9_get();
}
