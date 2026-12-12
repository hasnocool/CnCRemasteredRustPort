extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type anon_0 = u32;
pub const anon_0_WINDOWX: anon_0 = 0;
pub const anon_0_WINDOWY: anon_0 = 1;
pub const anon_0_WINDOWWIDTH: anon_0 = 2;
pub const anon_0_WINDOWHEIGHT: anon_0 = 3;
pub type anon_1 = u32;
pub const anon_1_NET_QUERY_GAME: anon_1 = 0;
pub const anon_1_NET_SIGN_OFF: anon_1 = 10;
pub const anon_1_NET_MESSAGE: anon_1 = 12;
pub unsafe fn stricmp_2(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_3((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_3((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_3((((*a) as u8) as i32)) })
        - (unsafe { tolower_3((((*b) as u8) as i32)) }));
}
pub unsafe fn _makepath_4(
    mut buf: *mut libc::c_char,
    mut drive: *const libc::c_char,
    mut dir: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*buf.offset((0) as isize)) = ('\0' as libc::c_char);
    if !(name).is_null() {
        (unsafe { strcat_5(buf, name) });
    }
    if !(ext).is_null() {
        (unsafe { strcat_5(buf, ext) });
    }
}
pub type anon_6 = u32;
pub const anon_6_WWKEY_SHIFT_BIT: anon_6 = 256;
pub const anon_6_WWKEY_CTRL_BIT: anon_6 = 512;
pub const anon_6_WWKEY_ALT_BIT: anon_6 = 1024;
pub const anon_6_WWKEY_RLS_BIT: anon_6 = 2048;
pub const anon_6_WWKEY_VK_BIT: anon_6 = 4096;
pub const anon_6_WWKEY_DBL_BIT: anon_6 = 8192;
pub const anon_6_WWKEY_BTN_BIT: anon_6 = 32768;
pub static mut KN_NONE_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut KN_0_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('0' as libc::c_char) as i32) });
pub static mut KN_1_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('1' as libc::c_char) as i32) });
pub static mut KN_2_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('2' as libc::c_char) as i32) });
pub static mut KN_3_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('3' as libc::c_char) as i32) });
pub static mut KN_4_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('4' as libc::c_char) as i32) });
pub static mut KN_5_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('5' as libc::c_char) as i32) });
pub static mut KN_6_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('6' as libc::c_char) as i32) });
pub static mut KN_7_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('7' as libc::c_char) as i32) });
pub static mut KN_8_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('8' as libc::c_char) as i32) });
pub static mut KN_9_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('9' as libc::c_char) as i32) });
pub static mut KN_A_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('A' as libc::c_char) as i32) });
pub static mut KN_B_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('B' as libc::c_char) as i32) });
pub static mut KN_C_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('C' as libc::c_char) as i32) });
pub static mut KN_D_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('D' as libc::c_char) as i32) });
pub static mut KN_E_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('E' as libc::c_char) as i32) });
pub static mut KN_F_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('F' as libc::c_char) as i32) });
pub static mut KN_G_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('G' as libc::c_char) as i32) });
pub static mut KN_H_25: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('H' as libc::c_char) as i32) });
pub static mut KN_I_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('I' as libc::c_char) as i32) });
pub static mut KN_J_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('J' as libc::c_char) as i32) });
pub static mut KN_K_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('K' as libc::c_char) as i32) });
pub static mut KN_L_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('L' as libc::c_char) as i32) });
pub static mut KN_M_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('M' as libc::c_char) as i32) });
pub static mut KN_N_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('N' as libc::c_char) as i32) });
pub static mut KN_O_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('O' as libc::c_char) as i32) });
pub static mut KN_P_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('P' as libc::c_char) as i32) });
pub static mut KN_Q_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('Q' as libc::c_char) as i32) });
pub static mut KN_R_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('R' as libc::c_char) as i32) });
pub static mut KN_S_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('S' as libc::c_char) as i32) });
pub static mut KN_T_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('T' as libc::c_char) as i32) });
pub static mut KN_U_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('U' as libc::c_char) as i32) });
pub static mut KN_V_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('V' as libc::c_char) as i32) });
pub static mut KN_W_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('W' as libc::c_char) as i32) });
pub static mut KN_X_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('X' as libc::c_char) as i32) });
pub static mut KN_Y_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('Y' as libc::c_char) as i32) });
pub static mut KN_Z_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('Z' as libc::c_char) as i32) });
pub static mut KN_SLASH_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (('/' as libc::c_char) as i32) });
pub static mut KN_SPACE_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((' ' as libc::c_char) as i32) });
pub static mut KN_ESC_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((27) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F1_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((112) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F2_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (1)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F3_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (2)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F4_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (3)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F5_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (4)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F6_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (5)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F7_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((118) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F8_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((119) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F9_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((120) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F10_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((121) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F11_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (10)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_F12_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (((112) + (11)) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_HOME_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((36) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_LEFT_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((37) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_UP_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((38) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_RIGHT_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((39) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_DOWN_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((40) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_UPLEFT_64: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((36) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_UPRIGHT_65: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((33) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_DOWNLEFT_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((35) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_DOWNRIGHT_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((34) | (anon_6_WWKEY_VK_BIT as i32)) });
pub static mut KN_SHIFT_BIT_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_6_WWKEY_SHIFT_BIT as i32) });
pub static mut KN_CTRL_BIT_69: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_6_WWKEY_CTRL_BIT as i32) });
pub static mut KN_ALT_BIT_70: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_6_WWKEY_ALT_BIT as i32) });
pub static mut KN_RLSE_BIT_71: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_6_WWKEY_RLS_BIT as i32) });
pub static mut KN_BUTTON_72: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (anon_6_WWKEY_BTN_BIT as i32) });
pub unsafe fn KN_To_VK_73(mut key: i32) -> i32 {
    if (((key) & (anon_6_WWKEY_RLS_BIT as i32)) != 0) {
        return 0;
    }
    return ((key) & (!(anon_6_WWKEY_VK_BIT as i32)));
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
pub const RTTIType_RTTI_COUNT: RTTIType = 25;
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type StructType = i32;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 60;
pub const StructType_STRUCT_BRICK_WALL: StructType = 61;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 62;
pub const StructType_STRUCT_WOOD_WALL: StructType = 63;
pub const StructType_STRUCT_COUNT: StructType = 64;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn operator_inc_74(t: *mut TheaterType) -> TheaterType {
    (*t) = ((((*t) as i32) + (1)) as TheaterType);
    return (*t);
}
pub unsafe fn operator_post_inc_75(t: *mut TheaterType, mut _a1: i32) -> TheaterType {
    let mut o: TheaterType = (*t);
    (*t) = ((((*t) as i32) + (1)) as TheaterType);
    return o;
}
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type ThemeType = i32;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub const ThemeType_THEME_80MX: ThemeType = 1;
pub const ThemeType_THEME_CHRG: ThemeType = 2;
pub const ThemeType_THEME_CREP: ThemeType = 3;
pub const ThemeType_THEME_DRIL: ThemeType = 4;
pub const ThemeType_THEME_DRON: ThemeType = 5;
pub const ThemeType_THEME_FIST: ThemeType = 6;
pub const ThemeType_THEME_RECON: ThemeType = 7;
pub const ThemeType_THEME_VOICE: ThemeType = 8;
pub const ThemeType_THEME_HEAVYG: ThemeType = 9;
pub const ThemeType_THEME_J1: ThemeType = 10;
pub const ThemeType_THEME_JDI_V2: ThemeType = 11;
pub const ThemeType_THEME_RADIO: ThemeType = 12;
pub const ThemeType_THEME_RAIN: ThemeType = 13;
pub const ThemeType_THEME_AOI: ThemeType = 14;
pub const ThemeType_THEME_CCTHANG: ThemeType = 15;
pub const ThemeType_THEME_DIE: ThemeType = 16;
pub const ThemeType_THEME_FWP: ThemeType = 17;
pub const ThemeType_THEME_IND: ThemeType = 18;
pub const ThemeType_THEME_IND2: ThemeType = 19;
pub const ThemeType_THEME_JUSTDOIT: ThemeType = 20;
pub const ThemeType_THEME_LINEFIRE: ThemeType = 21;
pub const ThemeType_THEME_MARCH: ThemeType = 22;
pub const ThemeType_THEME_MECHMAN: ThemeType = 23;
pub const ThemeType_THEME_NOMERCY: ThemeType = 24;
pub const ThemeType_THEME_OTP: ThemeType = 25;
pub const ThemeType_THEME_PRP: ThemeType = 26;
pub const ThemeType_THEME_ROUT: ThemeType = 27;
pub const ThemeType_THEME_HEART: ThemeType = 28;
pub const ThemeType_THEME_STOPTHEM: ThemeType = 29;
pub const ThemeType_THEME_TROUBLE: ThemeType = 30;
pub const ThemeType_THEME_WARFARE: ThemeType = 31;
pub const ThemeType_THEME_BFEARED: ThemeType = 32;
pub const ThemeType_THEME_IAM: ThemeType = 33;
pub const ThemeType_THEME_WIN1: ThemeType = 34;
pub const ThemeType_THEME_MAP1: ThemeType = 35;
pub const ThemeType_THEME_VALKYRIE: ThemeType = 36;
pub const ThemeType_THEME_COUNT: ThemeType = 37;
pub const ThemeType_THEME_LAST: ThemeType = 32;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
pub type MissionType = i32;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type SourceType = libc::c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_FIRST: SourceType = 0;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_SHIPPING: SourceType = 4;
pub const SourceType_SOURCE_BEACH: SourceType = 5;
pub const SourceType_SOURCE_AIR: SourceType = 6;
pub const SourceType_SOURCE_VISIBLE: SourceType = 7;
pub const SourceType_SOURCE_ENEMYBASE: SourceType = 8;
pub const SourceType_SOURCE_HOMEBASE: SourceType = 9;
pub const SourceType_SOURCE_OCEAN: SourceType = 10;
pub const SourceType_SOURCE_COUNT: SourceType = 11;
pub unsafe fn operator_inc_76(s: *mut SourceType) -> SourceType {
    (*s) = ((((*s) as i32) + (1)) as SourceType);
    return (*s);
}
pub unsafe fn operator_post_inc_77(s: *mut SourceType, mut _a1: i32) -> SourceType {
    let mut o: SourceType = (*s);
    (*s) = ((((*s) as i32) + (1)) as SourceType);
    return o;
}
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type SpecialDialogType = u8;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
pub type CommProtocolType = u32;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolType = 1;
pub const CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolType = 2;
pub const CommProtocolType_COMM_PROTOCOL_COUNT: CommProtocolType = 3;
pub const CommProtocolType_DEFAULT_COMM_PROTOCOL: CommProtocolType = 2;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub static mut SHAPE_NORMAL_78: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SHAPE_FADING_79: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut SHAPE_PREDATOR_80: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 512 });
pub static mut SHAPE_GHOST_81: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4096 });
pub static mut MOUSE_NORMAL_82: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type anon_83 = u32;
pub const anon_83_TPF_6PT_GRAD: anon_83 = 6;
pub const anon_83_TPF_FULLSHADOW: anon_83 = 64;
pub const anon_83_TPF_USE_GRAD_PAL: anon_83 = 16384;
pub unsafe fn Cell_X_84(mut cell: i16) -> i32 {
    return ((cell as i32) & (63));
}
pub unsafe fn Cell_Y_85(mut cell: i16) -> i32 {
    return ((((cell as u32) >> (6)) & (63_u32)) as i32);
}
pub unsafe fn XY_Cell_86(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (63)) | (((y) & (63)) << (6))) as i16);
}
pub unsafe fn XY_Coord_87(mut x: i32, mut y: i32) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn Coord_Cell_88(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (63_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (63_u32)) as i32);
        XY_Cell_86(_x, _y)
    });
}
pub unsafe fn Cell_Coord_89(mut cell: i16) -> u32 {
    return (((((((unsafe { Cell_Y_85(cell) }) as u32) << (8)) | (128_u32)) << (16))
        | ((((unsafe { Cell_X_84(cell) }) as u32) << (8)) | (128_u32))) as u32);
}
pub unsafe fn Add_Long_To_Pointer_90(
    mut ptr: *mut ::libc::c_void,
    mut off: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *mut libc::c_char).offset((off) as isize)) as *mut ::libc::c_void);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Rect {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl DefaultConstructibleUnsafe for Rect {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
    }
}
impl Default for Rect {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Rect = <Rect>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CountDownTimerClass {
    pub Remain: i32,
}
impl CountDownTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: i32, mut v: i32) {
        (&raw mut (*this).Remain).write((v as i32));
    }
    pub unsafe fn Set_3(this: *mut Self, mut v: i32) {
        (*this).Remain = v;
    }
    pub unsafe fn Set_4(this: *mut Self, mut v: i32, mut _a1: bool) {
        (*this).Remain = v;
    }
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if (((*this).Remain) > (0)) {
            (*this).Remain.postfix_dec();
        }
        return (*this).Remain;
    }
}
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Remain).write(0);
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Buffer: *mut u8,
    pub W: i32,
    pub H: i32,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut b: *mut u8) {
        (&raw mut (*this).Buffer).write(b);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
    }
    pub unsafe fn Clear(this: *mut Self) {}
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer as *mut ::libc::c_void);
    }
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).W;
    }
    pub unsafe fn Blit(this: *mut Self, _a0: *mut GraphicBufferClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Blit_111)).postfix_inc();
    }
    pub unsafe fn Texture_Fill_Rect(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: *mut u8,
        mut _a5: i32,
        mut _a6: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_TextureFill_112)).postfix_inc();
    }
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: u8,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_DrawLine_113)).postfix_inc();
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return this;
    }
    pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return 0;
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).W).write(320);
        (&raw mut (*this).H).write(200);
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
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
pub struct GraphicViewPortClass {
    pub Page: *mut GraphicBufferClass,
}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut pg: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Page).write(pg);
    }
    pub unsafe fn Lock(this: *mut Self) -> bool {
        return true;
    }
    pub unsafe fn Unlock(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IniName: [libc::c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IType).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub Type: UnitType,
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub Type: StructType,
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub Type: InfantryType,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub Type: AircraftType,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(AircraftType_AIRCRAFT_TRANSPORT);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut t: UnitType) -> *const UnitTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (UnitType_UNIT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitTypeTable_120))
            [(i) as usize];
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut t: StructType) -> *const BuildingTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (StructType_STRUCT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BuildingTypeTable_121))
            [(i) as usize];
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut t: InfantryType) -> *const InfantryTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (InfantryType_INFANTRY_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_InfantryTypeTable_122))
            [(i) as usize];
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut t: AircraftType) -> *const AircraftTypeClass {
        let mut i: i32 = (t as i32);
        if ((i) < (0)) || ((i) >= (AircraftType_AIRCRAFT_COUNT as i32)) {
            i = 0;
        }
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AircraftTypeTable_123))
            [(i) as usize];
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Blockage: bool,
    pub IsDefeated: bool,
    pub IsActive: bool,
    pub IsHuman: bool,
    pub Class: *mut HouseTypeClass,
    pub ScreenShakeTime: i32,
}
impl HouseClass {
    pub unsafe fn Flag_To_Win(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Blockage).write(false);
        (&raw mut (*this).IsDefeated).write(false);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ScreenShakeTime).write(0);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub IsInLimbo: bool,
    pub IsSelected: bool,
    pub RTTIValue: RTTIType,
    pub House: *mut HouseClass,
    pub Class: *mut TechnoTypeClass,
    pub Group: i32,
    pub TargetValue: i32,
    pub Coord: u32,
}
impl ObjectClass {
    pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTIValue;
    }
    pub unsafe fn Is_Selected_By_Player(this: *const Self) -> bool {
        return (*this).IsSelected;
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).TargetValue;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return if !((*this).House).is_null() {
            (*(*(*this).House).Class).House
        } else {
            HousesType_HOUSE_NONE
        };
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsInLimbo).write(false);
        (&raw mut (*this).IsSelected).write(false);
        (&raw mut (*this).RTTIValue).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).Group).write(0);
        (&raw mut (*this).TargetValue).write(0);
        (&raw mut (*this).Coord).write(0_u32);
    }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectVector {
    pub P: [*mut ObjectClass; 128],
    pub N: i32,
}
impl ObjectVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *const Self, mut i: i32) -> *mut ObjectClass {
        return (*this).P[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut o: *mut ObjectClass) {
        if (((*this).N) < (128)) {
            (*this).P[((*this).N.postfix_inc()) as usize] = o;
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut o: *mut ObjectClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).N)) {
                'for_body: {
                    if (((*this).P[(i) as usize]) == (o)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while ((j) < (((*this).N) - (1))) {
                                'for_body: {
                                    (*this).P[(j) as usize] = (*this).P[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).N.postfix_dec();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for ObjectVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 128]);
        (&raw mut (*this).N).write(0);
    }
}
impl Default for ObjectVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectVector = <ObjectVector>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl ObjectClass {
    pub unsafe fn Select(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Select_91)).postfix_inc();
        if !((*this).IsSelected) {
            (*this).IsSelected = true;
            (unsafe {
                ObjectVector::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                    this,
                )
            });
        }
        return true;
    }
}
impl ObjectClass {
    pub unsafe fn Unselect(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_Unselect_92)).postfix_inc();
        (*this).IsSelected = false;
        (unsafe {
            ObjectVector::Delete(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                this,
            )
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TechnoClass {}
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
pub struct FootClass {}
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
pub struct BuildingClass {}
impl BuildingClass {
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).IType) == (t as i32));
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
pub struct UnitClass {}
impl UnitClass {
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (!((*this).Class).is_null()) && (((*(*this).Class).IType) == (t as i32));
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
pub struct InfantryClass {}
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
pub struct AircraftClass {}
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
pub struct AnimClass {}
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
pub struct BulletClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingHeap {
    pub P: [*mut BuildingClass; 64],
    pub ActiveCount: i32,
}
impl BuildingHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for BuildingHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for BuildingHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeap = <BuildingHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitHeap {
    pub P: [*mut UnitClass; 64],
    pub ActiveCount: i32,
}
impl UnitHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for UnitHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for UnitHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitHeap = <UnitHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryHeap {
    pub P: [*mut InfantryClass; 64],
    pub ActiveCount: i32,
}
impl InfantryHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for InfantryHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for InfantryHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryHeap = <InfantryHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftHeap {
    pub P: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl AircraftHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for AircraftHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for AircraftHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftHeap = <AircraftHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimHeap {
    pub P: [*mut AnimClass; 64],
    pub ActiveCount: i32,
}
impl AnimHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AnimClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut AnimClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for AnimHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for AnimHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimHeap = <AnimHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletHeap {
    pub P: [*mut BulletClass; 64],
    pub ActiveCount: i32,
}
impl BulletHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BulletClass {
        return if (((i) >= (0)) && ((i) < ((*this).ActiveCount))) {
            (*this).P[(i) as usize]
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn Raw_Ptr(this: *const Self, mut i: i32) -> *mut BulletClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for BulletHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TrapPtrStruct {
    pub All: *mut ::libc::c_void,
    pub Aircraft: *mut AircraftClass,
    pub Anim: *mut AnimClass,
    pub Building: *mut BuildingClass,
    pub Bullet: *mut BulletClass,
    pub Infantry: *mut InfantryClass,
    pub Unit: *mut UnitClass,
}
impl DefaultConstructibleUnsafe for TrapPtrStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).All).write(std::ptr::null_mut());
        (&raw mut (*this).Aircraft).write(std::ptr::null_mut());
        (&raw mut (*this).Anim).write(std::ptr::null_mut());
        (&raw mut (*this).Building).write(std::ptr::null_mut());
        (&raw mut (*this).Bullet).write(std::ptr::null_mut());
        (&raw mut (*this).Infantry).write(std::ptr::null_mut());
        (&raw mut (*this).Unit).write(std::ptr::null_mut());
    }
}
impl Default for TrapPtrStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapPtrStruct = <TrapPtrStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TrapObjectStruct {
    pub Ptr: TrapPtrStruct,
}
impl DefaultConstructibleUnsafe for TrapObjectStruct {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Ptr);
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_IDLE: EventClass_EventType = 3;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 4;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 5;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 6;
pub const EventClass_EventType_PLACE: EventClass_EventType = 7;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 8;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 9;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 10;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 11;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 12;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 13;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 14;
pub const EventClass_EventType_EXIT: EventClass_EventType = 15;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 16;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 17;
pub const EventClass_EventType_SELL: EventClass_EventType = 18;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(EventClass_EventType, construct_1, value)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Target: i32,
    pub Mission: i32,
    pub House: i32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut t: EventClass_EventType) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(0);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut t: EventClass_EventType, mut tg: i32) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(tg);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(0);
    }
    pub unsafe fn construct_3(this: *mut Self, mut tg: i32, mut m: MissionType) {
        (&raw mut (*this).Type).write(EventClass_EventType_EMPTY);
        (&raw mut (*this).Target).write(tg);
        (&raw mut (*this).Mission).write((m as i32));
        (&raw mut (*this).House).write(0);
    }
    pub unsafe fn construct_4(this: *mut Self, mut t: EventClass_EventType, mut h: HousesType) {
        (&raw mut (*this).Type).write(t);
        (&raw mut (*this).Target).write(0);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write((h as i32));
    }
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(EventClass_EventType_EMPTY);
        (&raw mut (*this).Target).write(0);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).House).write(0);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventVector {
    pub P: [EventClass; 128],
    pub N: i32,
}
impl EventVector {
    pub unsafe fn Add(this: *mut Self, e: *const EventClass) {
        if (((*this).N) < (128)) {
            (*this).P[((*this).N.postfix_inc()) as usize] = (*e);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_OutListAdd_95)).postfix_inc();
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut EventClass {
        return &mut (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for EventVector {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write(std::array::from_fn::<_, 128, _>(|_| {
            let mut __v: EventClass = <EventClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).N).write(0);
    }
}
impl Default for EventVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventVector = <EventVector>::zero_init();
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
pub struct CCFileClass {
    pub NameBuf: [libc::c_char; 256],
    pub Available: bool,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).Available).write(false);
        (*this).NameBuf[(0) as usize] = ('\0' as libc::c_char);
        if !(n).is_null() {
            (unsafe { strncpy_137((*this).NameBuf.as_mut_ptr(), n, 255_usize) });
        }
    }
    pub unsafe fn Is_Available(this: *const Self) -> bool {
        return (*this).Available;
    }
    pub unsafe fn Set_Name(this: *mut Self, mut n: *const libc::c_char) {
        if !(n).is_null() {
            (unsafe { strncpy_137((*this).NameBuf.as_mut_ptr(), n, 255_usize) });
        }
    }
    pub unsafe fn Open(this: *mut Self, mut _a0: i32) {}
    pub unsafe fn Read(this: *mut Self, mut _a0: *mut ::libc::c_void, mut _a1: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_RecordRead_102)).postfix_inc();
        return 0;
    }
    pub unsafe fn Write(this: *mut Self, mut _a0: *const ::libc::c_void, mut _a1: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_RecordWrite_101)).postfix_inc();
        return 0;
    }
    pub unsafe fn Close(this: *mut Self) {}
    pub unsafe fn Seek(this: *mut Self, mut _a0: i32, mut _a1: i32) {}
    pub unsafe fn Size(this: *mut Self) -> i32 {
        return 0;
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NameBuf).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).Available).write(false);
        (*this).NameBuf[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MessageClass {
    pub EditFlag: bool,
    pub InputResult: i32,
    pub ManageFlag: bool,
}
impl MessageClass {
    pub unsafe fn Get_Edit_Buf(this: *const Self) -> *const libc::c_char {
        return if (*this).EditFlag {
            c"".as_ptr()
        } else {
            std::ptr::null()
        };
    }
    pub unsafe fn Add_Edit(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: *const libc::c_char,
        mut _a3: i32,
    ) {
    }
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: u16,
        mut _a5: u16,
    ) {
    }
    pub unsafe fn Input(this: *mut Self, _a0: *mut i32) -> i32 {
        return (*this).InputResult;
    }
    pub unsafe fn Manage(this: *mut Self) -> bool {
        return (*this).ManageFlag;
    }
}
impl DefaultConstructibleUnsafe for MessageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).EditFlag).write(false);
        (&raw mut (*this).InputResult).write(0);
        (&raw mut (*this).ManageFlag).write(false);
    }
}
impl Default for MessageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageClass = <MessageClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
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
pub struct anon_140 {
    pub NameCRC: u16,
    pub Buf: [libc::c_char; 28],
    pub ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GPacketStruct {
    pub Command: i32,
    pub Name: [libc::c_char; 80],
    pub Message: anon_140,
}
impl DefaultConstructibleUnsafe for GPacketStruct {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Command).write(0);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 80]);
        (&raw mut (*this).Message).write(<anon_140>::default());
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
        (*this).Message.NameCRC = 0_u16;
        (*this).Message.Buf[(0) as usize] = ('\0' as libc::c_char);
        (*this).Message.ID = 0;
    }
}
impl Default for GPacketStruct {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GPacketStruct = <GPacketStruct>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_145 = u32;
pub const anon_145_COMMAND_AND_CONQUER: anon_145 = 43521;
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
pub struct IPXGlobalConnClass {}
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
pub struct IPXManagerClass {}
impl IPXManagerClass {
    pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return 0;
    }
    pub unsafe fn Connection_ID(this: *mut Self, mut _a0: i32) -> i32 {
        return 0;
    }
    pub unsafe fn Connection_Address(this: *mut Self, mut _a0: i32) -> *mut IPXAddressClass {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_146))
            as *mut IPXAddressClass);
    }
    pub unsafe fn Connection_Name(this: *mut Self, mut _a0: i32) -> *const libc::c_char {
        return c"".as_ptr();
    }
    pub unsafe fn Service(this: *mut Self) {}
    pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut _a0: *mut GPacketStruct,
        mut _a1: *mut i32,
        mut _a2: *mut IPXAddressClass,
        mut _a3: *mut i32,
    ) -> bool {
        return false;
    }
}
static mut a_146: std::cell::LazyCell<IPXAddressClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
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
pub struct LayerClass {}
impl LayerClass {
    pub unsafe fn Sort(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DisplayClass {
    pub IsToRedraw: bool,
    pub TacticalCoord: u32,
    pub DesiredTacticalCoord: u32,
    pub Layer: [LayerClass; 4],
    pub SpecialGhost: *const ::libc::c_void,
}
impl DisplayClass {
    pub unsafe fn Help_Text(this: *mut Self, mut _a0: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_HelpText_96)).postfix_inc();
    }
    pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut _a0: i32, mut _a1: bool) {}
    pub unsafe fn Revert_Mouse_Shape(this: *mut Self) {}
    pub unsafe fn Prev_Object(this: *mut Self, mut o: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PrevNext_108)).postfix_inc();
        return std::ptr::null_mut();
    }
    pub unsafe fn Next_Object(this: *mut Self, mut o: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_PrevNext_108)).postfix_inc();
        return std::ptr::null_mut();
    }
    pub unsafe fn Center_Map(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_CenterMap_93)).postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_FlagRedraw_94)).postfix_inc();
    }
    pub unsafe fn Input(this: *mut Self, _a0: *mut i32, _a1: *mut i32, _a2: *mut i32) {}
    pub unsafe fn Render(this: *mut Self) {}
    pub unsafe fn Validate(this: *mut Self) -> bool {
        return true;
    }
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut c: u32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_SetTactical_107)).postfix_inc();
        (*this).TacticalCoord = c;
        (*this).DesiredTacticalCoord = c;
    }
}
impl DefaultConstructibleUnsafe for DisplayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsToRedraw).write(false);
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).DesiredTacticalCoord).write(0_u32);
        (&raw mut (*this).Layer).write([<LayerClass>::default(); 4]);
        (&raw mut (*this).SpecialGhost).write(std::ptr::null());
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = <DisplayClass>::zero_init();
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
pub struct ThemeClass {}
impl ThemeClass {
    pub unsafe fn AI(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ThemeAI_98)).postfix_inc();
    }
    pub unsafe fn What_Is_Playing(this: *mut Self) -> ThemeType {
        return ThemeType_THEME_NONE;
    }
    pub unsafe fn Queue_Song(this: *mut Self, mut _a0: ThemeType) {}
    pub unsafe fn Stop(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_ThemeStop_97)).postfix_inc();
    }
    pub unsafe fn Scan() {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OptionsClass {
    pub GameSpeed: i32,
}
impl OptionsClass {
    pub unsafe fn Process(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(0);
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsFromWChat: bool,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsFromWChat).write(false);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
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
pub struct DDEClass {}
impl DDEClass {
    pub unsafe fn Disable(this: *mut Self) {}
    pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {}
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
pub struct TcpipManagerClass {}
impl TcpipManagerClass {
    pub unsafe fn Close(this: *mut Self) {}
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
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Clear() {}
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
pub struct WWMouseClass {}
impl WWMouseClass {
    pub unsafe fn Erase_Mouse(this: *mut Self, mut _a0: *mut GraphicBufferClass, mut _a1: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_MouseErase_106)).postfix_inc();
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
pub struct LogicClass {}
impl LogicClass {
    pub unsafe fn AI(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScoreClass {
    pub ElapsedTime: u32,
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ElapsedTime).write(0_u32);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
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
pub struct MixFileClass {}
impl MixFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: *const libc::c_char) {}
    pub unsafe fn Retrieve(mut _a0: *const libc::c_char) -> *const ::libc::c_void {
        return std::ptr::null();
    }
}
impl DefaultConstructibleUnsafe for MixFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for MixFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MixFileClass = <MixFileClass>::zero_init();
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
pub struct TheaterDataType {
    pub Name: *const libc::c_char,
    pub Root: *const libc::c_char,
    pub Suffix: *const libc::c_char,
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
pub struct CCMessageBox {}
impl CCMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut _a0: *const libc::c_char,
        mut _a1: *const libc::c_char,
        mut _a2: *const libc::c_char,
    ) -> i32 {
        return 0;
    }
}
pub static mut InMainLoop_220: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Main_Game_221(mut argc: i32, mut argv: *mut *mut libc::c_char) {
    let mut fade: bool = false;
    if !(unsafe { Init_Game_222(argc, argv) }) {
        return;
    }
    (unsafe { CCDebugString_223(c"C&C95 - Game initialisation complete.\n".as_ptr()) });
    'loop_: while (unsafe { Select_Game_224(fade) }) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_168)) {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_169)) = 0;
        fade = true;
        (unsafe {
            Fade_Palette_To_225(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118)).as_mut_ptr(),
                ((60) / (4)),
                std::ptr::null_mut(),
            )
        });
        (unsafe { Keyboard::Clear() });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
            (unsafe { Hide_Mouse_226() });
        } else {
            (unsafe { Show_Mouse_227() });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
            SpecialDialogType_SDLG_NONE;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
        {
            (unsafe { Register_Game_Start_Time_228() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)) = false;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLater_181)) =
                std::ptr::null_mut();
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ConnectionLost_182)) = false;
        } else {
            (unsafe {
                DDEClass::Disable(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_152)),
                )
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_220)) = true;
        'loop_: while true {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalLocks_184)) = 0;
            if (unsafe { Main_Loop_229() }) {
                break;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
                != (SpecialDialogType_SDLG_NONE as i32))
            {
                'switch: {
                    match {
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
                    } {
                        __v if __v == (SpecialDialogType_SDLG_SPECIAL as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MOUSE_NORMAL_82,
                                    )),
                                    false,
                                )
                            });
                            (unsafe { Special_Dialog_230() });
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                                SpecialDialogType_SDLG_NONE;
                            break 'switch;
                        }
                        __v if __v == (SpecialDialogType_SDLG_OPTIONS as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MOUSE_NORMAL_82,
                                    )),
                                    false,
                                )
                            });
                            (unsafe {
                                OptionsClass::Process(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_150,
                                    )),
                                )
                            });
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                                SpecialDialogType_SDLG_NONE;
                            break 'switch;
                        }
                        __v if __v == (SpecialDialogType_SDLG_SURRENDER as i32) => {
                            (unsafe {
                                DisplayClass::Help_Text(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    0,
                                )
                            });
                            (unsafe {
                                DisplayClass::Override_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MOUSE_NORMAL_82,
                                    )),
                                    false,
                                )
                            });
                            if (unsafe { Surrender_Dialog_231() }) {
                                (unsafe {
                                    let mut _e: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_1(
                                        &raw mut _e,
                                        EventClass_EventType_DESTRUCT,
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                                SpecialDialogType_SDLG_NONE;
                            (unsafe {
                                DisplayClass::Revert_Mouse_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                )
                            });
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_220)) = false;
        if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut PacketLater_181)).is_null())
        {
            (unsafe { Send_Statistics_Packet_232() });
        }
        (unsafe {
            Fade_Palette_To_225(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_119)).as_mut_ptr(),
                ((60) / (2)),
                std::ptr::null_mut(),
            )
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_163)),
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_192))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut SuperRecord_193))))
            || (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191))
        {
            (unsafe {
                CCFileClass::Close(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                )
            });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
            'switch: {
                match { ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32) }
                {
                    __v if __v == (GameType_GAME_NULL_MODEM as i32)
                        || __v == (GameType_GAME_MODEM as i32) =>
                    {
                        break 'switch;
                    }
                    __v if __v == (GameType_GAME_IPX as i32) => {
                        (unsafe { Shutdown_Network_233() });
                        break 'switch;
                    }
                    __v if __v == (GameType_GAME_INTERNET as i32) => {
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
            (unsafe { Show_Mouse_227() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) = GameType_GAME_NORMAL;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) = false;
        }
    }
    (unsafe { Free_Scenario_Descriptions_234() });
    (unsafe { Uninit_Game_235() });
}
pub unsafe fn Keyboard_Process_236(input: *mut i32) {
    let mut obj: *mut ObjectClass = std::ptr::null_mut();
    let mut index: i32 = 0_i32;
    if ((*input) == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_NONE_7))) {
        return;
    }
    (unsafe { Message_Input_237(input) });
    let mut plain: i32 = ((*input)
        & (!(((anon_6_WWKEY_SHIFT_BIT as i32) | (anon_6_WWKEY_ALT_BIT as i32))
            | (anon_6_WWKEY_CTRL_BIT as i32))));
    if ((*input)
        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut KN_W_40))
            | (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_ALT_BIT_70))))
    {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))).Blockage = false;
        (unsafe {
            HouseClass::Flag_To_Win(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))),
            )
        });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_176))
        && ((*input) == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_SLASH_44)))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            != (GameType_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                SpecialDialogType_SDLG_SPECIAL;
            (*input) = (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_NONE_7));
        } else {
            (unsafe { Special_Dialog_230() });
        }
    }
    if ((*input) == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_SPACE_45)))
        || ((*input) == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_ESC_46)))
    {
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Queue_Options_238() });
        (*input) = (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_NONE_7));
    }
    let mut action: i32 = 0;
    if (((*input) & (anon_6_WWKEY_SHIFT_BIT as i32)) != 0) {
        action = 1;
    }
    if (((*input) & (anon_6_WWKEY_ALT_BIT as i32)) != 0) {
        action = 3;
    }
    if (((*input) & (anon_6_WWKEY_CTRL_BIT as i32)) != 0) {
        action = 2;
    }
    switch!(match (unsafe { KN_To_VK_73(plain,) }) {
        __v if __v == 36 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                (unsafe {
                    DisplayClass::Center_Map(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        true,
                    )
                });
                break;
            }
        }
        __v if __v == 72 => {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    UnitHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                    )
                }))
            {
                'for_body: {
                    let mut unit: *mut UnitClass = (unsafe {
                        UnitHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                            index,
                        )
                    });
                    if (((!(unit).is_null()) && (!((*unit).IsInLimbo)))
                        && (((*unit).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))))
                        && (unsafe {
                            UnitClass::operator_eq(&raw const (*unit), UnitType_UNIT_MCV)
                        })
                    {
                        (unsafe { Unselect_All_239() });
                        (unsafe { ObjectClass::Select(&raw mut (*unit)) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_126)),
                    )
                }))
            {
                'for_body: {
                    let mut building: *mut BuildingClass = (unsafe {
                        BuildingHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                            index,
                        )
                    });
                    if (((!(building).is_null()) && (!((*building).IsInLimbo)))
                        && (((*building).House)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))))
                        && (unsafe {
                            BuildingClass::operator_eq(
                                &raw const (*building),
                                StructType_STRUCT_CONST,
                            )
                        })
                    {
                        (unsafe { Unselect_All_239() });
                        (unsafe { ObjectClass::Select(&raw mut (*building)) });
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
            (unsafe {
                DisplayClass::Center_Map(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    true,
                )
            });
            break;
        }
        __v if __v == 78 => {
            if (action != 0) {
                obj = (unsafe {
                    DisplayClass::Prev_Object(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        if ((unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    0,
                                )
                            })
                        } else {
                            std::ptr::null_mut()
                        },
                    )
                });
            } else {
                obj = (unsafe {
                    DisplayClass::Next_Object(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        if ((unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    0,
                                )
                            })
                        } else {
                            std::ptr::null_mut()
                        },
                    )
                });
            }
            if !(obj).is_null() {
                (unsafe { Unselect_All_239() });
                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                (unsafe {
                    DisplayClass::Center_Map(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        true,
                    )
                });
            }
            break;
        }
        __v if __v == 82 => {
            if !((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157))).IsDefeated) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) =
                    SpecialDialogType_SDLG_SURRENDER;
                (*input) = (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_NONE_7));
            }
            break;
        }
        __v if __v == 65 => {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                != (GameType_GAME_NORMAL as i32))
                || (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_176))
            {
                if ((unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                    )
                }) != 0)
                    && (!((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        .IsDefeated))
                {
                    if (((unsafe {
                        ObjectClass::Owner(
                            &raw const (*(unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    0,
                                )
                            })
                            .cast_const()),
                        )
                    }) as i32)
                        != ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                            .Class)
                            .House as i32))
                    {
                        (unsafe {
                            let mut _e: EventClass = <EventClass>::zero_init();
                            EventClass::construct_4(
                                &raw mut _e,
                                EventClass_EventType_ALLY,
                                (unsafe {
                                    ObjectClass::Owner(
                                        &raw const (*(unsafe {
                                            ObjectVector::operator_index(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_125,
                                                )),
                                                0,
                                            )
                                        })
                                        .cast_const()),
                                    )
                                }),
                            );
                            EventVector::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_136,
                                )),
                                &mut _e,
                            )
                        });
                    }
                }
            }
            break;
        }
        __v if __v == 118 || __v == 119 || __v == 120 || __v == 121 => {
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_177)) {
                (unsafe { Handle_View_240(((unsafe { KN_To_VK_73(plain) }) - (118)), action) });
            }
            break;
        }
        __v if __v == 49
            || __v == 50
            || __v == 51
            || __v == 52
            || __v == 53
            || __v == 54
            || __v == 55
            || __v == 56
            || __v == 57
            || __v == 48 =>
        {
            (unsafe { Handle_Team_241(((unsafe { KN_To_VK_73(plain) }) - (49)), action) });
            break;
        }
        __v if __v == 83 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tech: *const ObjectClass = (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    index,
                                )
                            })
                            .cast_const();
                            if (!(tech).is_null())
                                && ((unsafe { ObjectClass::Can_Player_Move(&raw const (*tech)) })
                                    || ((unsafe {
                                        ObjectClass::Can_Player_Fire(&raw const (*tech))
                                    }) && (((unsafe {
                                        ObjectClass::What_Am_I(&raw const (*tech))
                                    }) as i32)
                                        != (RTTIType_RTTI_BUILDING as i32))))
                            {
                                (unsafe {
                                    let mut _e: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_2(
                                        &raw mut _e,
                                        EventClass_EventType_IDLE,
                                        (unsafe { ObjectClass::As_Target(&raw const (*tech)) }),
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            break;
        }
        __v if __v == 88 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tech: *const ObjectClass = (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    index,
                                )
                            })
                            .cast_const();
                            if (!(tech).is_null())
                                && (unsafe { ObjectClass::Can_Player_Move(&raw const (*tech)) })
                            {
                                (unsafe {
                                    let mut _e: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_2(
                                        &raw mut _e,
                                        EventClass_EventType_SCATTER,
                                        (unsafe { ObjectClass::As_Target(&raw const (*tech)) }),
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            break;
        }
        __v if __v == 71 => {
            if ((unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }) != 0)
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            ObjectVector::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut tech: *const ObjectClass = (unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    index,
                                )
                            })
                            .cast_const();
                            if ((!(tech).is_null())
                                && (unsafe { ObjectClass::Can_Player_Move(&raw const (*tech)) }))
                                && (unsafe { ObjectClass::Can_Player_Fire(&raw const (*tech)) })
                            {
                                (unsafe {
                                    let mut _e: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_3(
                                        &raw mut _e,
                                        (unsafe { ObjectClass::As_Target(&raw const (*tech)) }),
                                        MissionType_MISSION_GUARD_AREA,
                                    );
                                    EventVector::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_136,
                                        )),
                                        &mut _e,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            break;
        }
        _ => {
            break;
        }
    });
}
pub unsafe fn Message_Input_237(input: *mut i32) {
    let mut rc: i32 = 0_i32;
    let mut txt: [libc::c_char; 96] = [(0 as libc::c_char); 96];
    let mut id: i32 = 0_i32;
    let mut factor: i32 = if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    if (((*input) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47)))
        && ((*input)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47))
                + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_195)))))
        && ((unsafe {
            MessageClass::Get_Edit_Buf(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
            )
        })
        .is_null())
    {
        {
            let mut __tmp_0 = { (txt.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..40_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_NULL_MODEM as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                == (GameType_GAME_MODEM as i32))
        {
            if ((*input) == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47)))
                || ((*input)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_195)))
                        - (1)))
            {
                (unsafe { strcpy_242(txt.as_mut_ptr(), (unsafe { Text_String_243(295) })) });
                (unsafe {
                    MessageClass::Add_Edit(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_197))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_196))
                                as usize],
                        (((anon_83_TPF_6PT_GRAD as i32) | (anon_83_TPF_USE_GRAD_PAL as i32))
                            | (anon_83_TPF_FULLSHADOW as i32)),
                        (txt.as_mut_ptr()).cast_const(),
                        ((180) * (factor)),
                    )
                });
                (unsafe {
                    DisplayClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        false,
                    )
                });
            }
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                == (GameType_GAME_IPX as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
                    == (GameType_GAME_INTERNET as i32))
            {
                if ((*input)
                    == (((*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47))
                        + (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_195)))
                        - (1)))
                    && ((unsafe {
                        MessageClass::Get_Edit_Buf(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Messages_139,
                            )),
                        )
                    })
                    .is_null())
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageAddress_194)) = {
                        let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
                    (unsafe { strcpy_242(txt.as_mut_ptr(), (unsafe { Text_String_243(294) })) });
                    (unsafe {
                        MessageClass::Add_Edit(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_197))
                                [(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_196,
                                )) as usize],
                            (((anon_83_TPF_6PT_GRAD as i32) | (anon_83_TPF_USE_GRAD_PAL as i32))
                                | (anon_83_TPF_FULLSHADOW as i32)),
                            (txt.as_mut_ptr()).cast_const(),
                            ((180) * (factor)),
                        )
                    });
                    (unsafe {
                        DisplayClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                            false,
                        )
                    });
                } else {
                    if (unsafe {
                        MessageClass::Get_Edit_Buf(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Messages_139,
                            )),
                        )
                    })
                    .is_null()
                    {
                        if (((*input) - (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47)))
                            < (unsafe {
                                IPXManagerClass::Num_Connections(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_147,
                                    )),
                                )
                            }))
                            && (!(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerObiWan_198,
                            )))
                        {
                            id = (unsafe {
                                IPXManagerClass::Connection_ID(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_147,
                                    )),
                                    ((*input)
                                        - (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut KN_F1_47,
                                        ))),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageAddress_194)) =
                                (*(unsafe {
                                    IPXManagerClass::Connection_Address(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_147,
                                        )),
                                        id,
                                    )
                                }));
                            (unsafe {
                                sprintf_244(
                                    txt.as_mut_ptr(),
                                    (unsafe { Text_String_243(293) }),
                                    Box::new([(unsafe {
                                        IPXManagerClass::Connection_Name(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Ipx_147,
                                            )),
                                            id,
                                        )
                                    })
                                    .into()]),
                                )
                            });
                            (unsafe {
                                MessageClass::Add_Edit(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Messages_139,
                                    )),
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerTColors_197,
                                    ))
                                        [(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerColorIdx_196,
                                        )) as usize],
                                    (((anon_83_TPF_6PT_GRAD as i32)
                                        | (anon_83_TPF_USE_GRAD_PAL as i32))
                                        | (anon_83_TPF_FULLSHADOW as i32)),
                                    (txt.as_mut_ptr()).cast_const(),
                                    ((180) * (factor)),
                                )
                            });
                            (unsafe {
                                DisplayClass::Flag_To_Redraw(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_148,
                                    )),
                                    false,
                                )
                            });
                        }
                    }
                }
            }
        }
    }
    if ((*input) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F1_47)))
        && ((*input) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F10_56)))
    {
        return;
    }
    if ((*input) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F11_57)))
        && ((*input) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_F12_58)))
    {
        return;
    }
    rc = (unsafe {
        MessageClass::Input(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
            input,
        )
    });
    if ((rc) == (1)) {
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                false,
            )
        });
    }
    if ((rc) == (2)) {
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                false,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).IsToRedraw = true;
    }
    if ((rc) == (3)) {}
}
pub unsafe fn Color_Cycle_245() -> bool {
    let mut changed: bool = false;
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _ftimer_247)),
        )
    }) != 0)
    {
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _ftimer_247)),
                ((60) / (8)),
            )
        });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut _up_248)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                    as i32)
                    + 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize]
                    as i32)
                    + 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize]
                    as i32)
                    + 5) as u8;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                as i32)
                > (63))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                    63_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                    63_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                    63_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _up_248)) = false;
            }
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                    as i32)
                    - 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize]
                    as i32)
                    - 5) as u8;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize]
                    as i32)
                    - 5) as u8;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize]
                as u32)
                < (16_u32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(767) as usize] =
                    16_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(766) as usize] =
                    16_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))[(765) as usize] =
                    16_u8;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _up_248)) = true;
            }
        }
        changed = true;
    }
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _timer_246)),
        )
    }) != 0)
    {
        let mut colors: [u8; 3] = [0_u8; 3];
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _timer_246)),
                ((60) / (4)),
            )
        });
        {
            let mut __tmp_1 = { (colors.as_mut_ptr() as *mut ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 3]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [((((224) + (32)) - (1)) * (3)) as usize] as *mut u8)
                        as *const ::libc::c_void),
                    __tmp_1,
                    ::std::mem::size_of::<[u8; 3]>(),
                )
            }
            __tmp_1
        };
        {
            if ((((32) - (1)) * (3)) as usize) != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [((224) * (3)) as usize] as *mut u8)
                        as *const ::libc::c_void),
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [(((224) + (1)) * (3)) as usize] as *mut u8)
                        as *mut ::libc::c_void),
                    ((((32) - (1)) * (3)) as usize),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                [(((224) + (1)) * (3)) as usize] as *mut u8) as *mut ::libc::c_void)
        };
        {
            let mut __tmp_2 = { (colors.as_mut_ptr() as *const ::libc::c_void) };
            if ::std::mem::size_of::<[u8; 3]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_2,
                    ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                        [((224) * (3)) as usize] as *mut u8)
                        as *mut ::libc::c_void),
                    ::std::mem::size_of::<[u8; 3]>(),
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118))
                [((224) * (3)) as usize] as *mut u8) as *mut ::libc::c_void)
        };
        changed = true;
    }
    if changed {
        (unsafe { Wait_Vert_Blank_249() });
        (unsafe {
            Set_Palette_250(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_118)).as_mut_ptr(),
            )
        });
        return (true);
    }
    return (false);
}
static mut _timer_246: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct_1(&raw mut __v, 0, 0_i32);
            __v
        }
    });
static mut _ftimer_247: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct_1(&raw mut __v, 0, 0_i32);
            __v
        }
    });
static mut _up_248: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Call_Back_251() {
    let mut i: i32 = 0_i32;
    let mut id: i32 = 0_i32;
    let mut color: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_186)) != 0) {
        (unsafe {
            ThemeClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)))
        });
        (unsafe { Speak_AI_252() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        == (GameType_GAME_IPX as i32))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
    {
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_147)),
            )
        });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_209)) {
            if (unsafe {
                IPXManagerClass::Get_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_147)),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                        as *mut GPacketStruct),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacketlen_142))
                        as *mut i32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_143))
                        as *mut IPXAddressClass),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_144))
                        as *mut i32),
                )
            }) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_144))
                    == (anon_145_COMMAND_AND_CONQUER as i32))
                {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Command)
                        == (anon_1_NET_SIGN_OFF as i32))
                    {
                        i = 0;
                        'loop_: while ((i)
                            < (unsafe {
                                IPXManagerClass::Num_Connections(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_147,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                id = (unsafe {
                                    IPXManagerClass::Connection_ID(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_147,
                                        )),
                                        i,
                                    )
                                });
                                if (!(libc::strcmp(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                                        .Name
                                        .as_mut_ptr())
                                    .cast_const(),
                                    (unsafe {
                                        IPXManagerClass::Connection_Name(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Ipx_147,
                                            )),
                                            id,
                                        )
                                    }),
                                ) != 0))
                                    && (unsafe {
                                        WeaklyEqualityComparableWithUnsafe::equal(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GAddress_143,
                                            )),
                                            &(*(unsafe {
                                                IPXManagerClass::Connection_Address(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Ipx_147,
                                                    )),
                                                    id,
                                                )
                                            })),
                                        )
                                    })
                                {
                                    (unsafe {
                                        CCDebugString_223(
                                            c"C&C95 = Destroying connection due to sign off\n"
                                                .as_ptr(),
                                        )
                                    });
                                    (unsafe { Destroy_Connection_253(id, 0) });
                                }
                            }
                            i.postfix_inc();
                        }
                    } else {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141)).Command)
                            == (anon_1_NET_MESSAGE as i32))
                        {
                            let mut msg_ok: bool = false;
                            let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
                            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut NetProtect_210)) {
                                msg_ok = true;
                            } else {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                                    .Message
                                    .NameCRC as i32)
                                    == ((unsafe {
                                        Compute_Name_CRC_254(
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut MPlayerGameName_200,
                                            ))
                                            .as_mut_ptr())
                                            .cast_const(),
                                        )
                                    }) as i32))
                                {
                                    msg_ok = true;
                                } else {
                                    msg_ok = false;
                                }
                            }
                            if msg_ok {
                                (unsafe {
                                    sprintf_244(
                                        txt.as_mut_ptr(),
                                        (unsafe { Text_String_243(337) }),
                                        Box::new([
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GPacket_141,
                                            ))
                                            .Name
                                            .as_mut_ptr())
                                            .into(),
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GPacket_141,
                                            ))
                                            .Message
                                            .Buf
                                            .as_mut_ptr())
                                            .into(),
                                        ]),
                                    )
                                });
                                magic_number = (*(((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_141,
                                ))
                                .Message
                                .Buf
                                .as_mut_ptr()
                                .offset((28) as isize)
                                .offset(-((4) as isize)))
                                    as *mut u16));
                                crc = (*(((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_141,
                                ))
                                .Message
                                .Buf
                                .as_mut_ptr()
                                .offset((28) as isize)
                                .offset(-((2) as isize)))
                                    as *mut u16));
                                color = (unsafe {
                                    MPlayerID_To_ColorIndex_255(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GPacket_141,
                                        ))
                                        .Message
                                        .ID,
                                    )
                                });
                                (unsafe {
                                    MessageClass::Add_Message(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Messages_139,
                                        )),
                                        (txt.as_mut_ptr()).cast_const(),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerTColors_197,
                                        ))[(color) as usize],
                                        (((anon_83_TPF_6PT_GRAD as i32)
                                            | (anon_83_TPF_USE_GRAD_PAL as i32))
                                            | (anon_83_TPF_FULLSHADOW as i32)),
                                        600,
                                        magic_number,
                                        crc,
                                    )
                                });
                                (unsafe {
                                    DisplayClass::Flag_To_Redraw(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Map_148,
                                        )),
                                        false,
                                    )
                                });
                                if (libc::strlen(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_141))
                                        .Message
                                        .Buf
                                        .as_mut_ptr())
                                    .cast_const(),
                                ) != 0)
                                {
                                    (unsafe {
                                        strcpy_242(
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut LastMessage_211,
                                            ))
                                            .as_mut_ptr(),
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GPacket_141,
                                            ))
                                            .Message
                                            .Buf
                                            .as_mut_ptr())
                                            .cast_const(),
                                        )
                                    });
                                }
                            }
                        } else {
                            (unsafe {
                                Process_Global_Packet_256(
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GPacket_141,
                                    )) as *mut GPacketStruct),
                                    (&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GAddress_143,
                                    ))
                                        as *mut IPXAddressClass),
                                )
                            });
                        }
                    }
                }
            }
        }
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        == (GameType_GAME_NULL_MODEM as i32))
        || ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_MODEM as i32))
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut ModemService_201)))
    {}
}
pub unsafe fn Language_Name_257(mut basename: *const libc::c_char) -> *const libc::c_char {
    if !(!(basename).is_null()) {
        return std::ptr::null();
    }
    (unsafe {
        sprintf_244(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _fullname_258)).as_mut_ptr(),
            c"%s.ENG".as_ptr(),
            Box::new([(basename).into()]),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _fullname_258)).as_mut_ptr())
        .cast_const();
}
static mut _fullname_258: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub unsafe fn Source_From_Name_259(mut name: *const libc::c_char) -> SourceType {
    if !(name).is_null() {
        {
            let mut source: SourceType = SourceType_SOURCE_FIRST;
            'loop_: while ((source as i32) < (SourceType_SOURCE_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_2(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_218))
                                [(source) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return (source);
                    }
                }
                (unsafe {
                    let _s: *mut SourceType = &mut source;
                    operator_post_inc_77(_s, 0)
                });
            }
        }
    }
    return (SourceType_SOURCE_NONE);
}
pub unsafe fn Name_From_Source_260(mut source: SourceType) -> *const libc::c_char {
    if ((source as u32) < (SourceType_SOURCE_COUNT as u32)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SourceName_218))
            [(source) as usize]);
    }
    return (c"None").as_ptr();
}
pub unsafe fn Theater_From_Name_261(mut name: *const libc::c_char) -> TheaterType {
    let mut index: TheaterType = (0 as libc::c_char);
    if !(name).is_null() {
        index = TheaterType_THEATER_FIRST;
        'loop_: while ((index as i32) < (TheaterType_THEATER_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_2(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_217))
                            [(index) as usize]
                            .Name,
                    )
                }) == (0))
                {
                    return (index);
                }
            }
            (unsafe {
                let _t: *mut TheaterType = &mut index;
                operator_post_inc_75(_t, 0)
            });
        }
    }
    return (TheaterType_THEATER_NONE);
}
pub unsafe fn KN_To_Facing_262(mut input: i32) -> FacingType {
    input &= !(((*std::cell::LazyCell::force_mut(&mut *&raw mut KN_ALT_BIT_70))
        | (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_SHIFT_BIT_68)))
        | (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_CTRL_BIT_69)));
    'switch: {
        match { input } {
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_LEFT_60)) => {
                return (FacingType_FACING_W);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_RIGHT_62)) => {
                return (FacingType_FACING_E);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_UP_61)) => {
                return (FacingType_FACING_N);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_DOWN_63)) => {
                return (FacingType_FACING_S);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_UPLEFT_64)) => {
                return (FacingType_FACING_NW);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_UPRIGHT_65)) => {
                return (FacingType_FACING_NE);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_DOWNLEFT_66)) => {
                return (FacingType_FACING_SW);
            }
            __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_DOWNRIGHT_67)) => {
                return (FacingType_FACING_SE);
            }
            _ => {}
        }
    };
    return (FacingType_FACING_NONE);
}
pub unsafe fn Sync_Delay_263() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpareTicks_188)) += (unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
        )
    });
    'loop_: while ((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
        )
    }) != 0)
    {
        (unsafe { Color_Cycle_245() });
        (unsafe { Call_Back_251() });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
            == (SpecialDialogType_SDLG_NONE as i32))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            let mut input: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut KN_NONE_7));
            let mut x: i32 = 0_i32;
            let mut y: i32 = 0_i32;
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            (unsafe {
                DisplayClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_236(&mut input) });
            }
            (unsafe {
                DisplayClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
        }
    }
    (unsafe { Color_Cycle_245() });
    (unsafe { Call_Back_251() });
}
pub unsafe fn Main_Loop_229() -> bool {
    let mut input: i32 = 0_i32;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut framedelay: i32 = 0_i32;
    if (unsafe { Get_Mouse_State_264() }) {
        (unsafe { Show_Mouse_227() });
    }
    (unsafe { Check_For_Focus_Loss_265() });
    (unsafe { Reallocate_Big_Shape_Buffer_266() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187))
        >= (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapFrame_204)))
    {
        (unsafe { Trap_Object_267() });
    }
    (unsafe {
        CountDownTimerClass::Set_4(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTimer_213)),
            0,
            true,
        )
    });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCheckHeap_205)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Trap_Check_Heap_179)) = true;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_186)) != 0)
        && (((unsafe {
            ThemeClass::What_Is_Playing(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)),
            )
        }) as i32)
            == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)),
                ThemeType_THEME_PICK_ANOTHER,
            )
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        != (GameType_GAME_NORMAL as i32))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CommProtocol_202))
            == (CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32))
    {
        framedelay =
            ((60) / (*std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_203)));
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
                framedelay,
            )
        });
    } else {
        (unsafe {
            CountDownTimerClass::Set_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FrameTimer_212)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_150)).GameSpeed,
            )
        });
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_189)) as i32)
            == (SpecialDialogType_SDLG_NONE as i32))
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_171))
        {
            (unsafe {
                WWMouseClass::Erase_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                        as *mut GraphicBufferClass),
                    1,
                )
            });
            (unsafe {
                DisplayClass::Input(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    &mut input,
                    &mut x,
                    &mut y,
                )
            });
            if (input != 0) {
                (unsafe { Keyboard_Process_236(&mut input) });
            }
            (unsafe {
                DisplayClass::Render(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
        }
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_192))
        || (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191))
    {
        (unsafe { Do_Record_Playback_268() });
    }
    (unsafe {
        LayerClass::Sort(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).Layer
                [(LayerType_LAYER_GROUND) as usize],
        )
    });
    (unsafe {
        LogicClass::AI(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_155)))
    });
    if (unsafe {
        MessageClass::Manage(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_139)),
        )
    }) {
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_160)),
            )
        });
        (unsafe {
            DisplayClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                true,
            )
        });
    }
    {
        let __tmp_3 = ((unsafe {
            CountDownTimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTimer_213)),
            )
        }) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_206)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessTicks_206)).wrapping_add(__tmp_3)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ProcessFrames_207)).postfix_inc();
    (unsafe { Queue_AI_269() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_156)).ElapsedTime =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Score_156)).ElapsedTime)
            .wrapping_add((((60) / (15)) as u32));
    (unsafe { Call_Back_251() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_208)) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_208)).postfix_dec();
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)))
        {
            (unsafe { Register_Game_End_Time_270() });
            (unsafe { Send_Statistics_Packet_232() });
        }
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Do_Win_271() });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
            == (GameType_GAME_INTERNET as i32))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_180)))
        {
            (unsafe { Register_Game_End_Time_270() });
            (unsafe { Send_Statistics_Packet_232() });
        }
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Do_Lose_272() });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) {
        (unsafe {
            WWMouseClass::Erase_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_154))),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159))
                    as *mut GraphicBufferClass),
                1,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerWins_172)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerLoses_173)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerRestarts_174)) = false;
        (unsafe {
            DisplayClass::Help_Text(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                0,
            )
        });
        (unsafe { Do_Restart_273() });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187)).postfix_inc();
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_190)) as i32)
        != (GameType_GAME_NORMAL as i32))
        && (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_199)))
        && ((unsafe { IRandom_274(0, 10000) }) == (1))
    {
        (unsafe { Computer_Message_275() });
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Check_Map_178)) {
        if !(unsafe {
            DisplayClass::Validate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
            )
        }) {
            if ((unsafe {
                CCMessageBox::Process(
                    &mut <CCMessageBox>::default(),
                    c"Map Error!".as_ptr(),
                    c"Stop".as_ptr(),
                    c"Continue".as_ptr(),
                )
            }) == (0))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_170)) = false;
            }
            (unsafe {
                DisplayClass::Validate(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                )
            });
        }
    }
    (unsafe { Sync_Delay_263() });
    return (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_170)));
}
pub unsafe fn MixFileHandler_276(
    mut vqa: *mut *mut ::libc::c_void,
    mut action: i32,
    mut buffer: *mut ::libc::c_void,
    mut nbytes: i32,
) -> i32 {
    return 0;
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Rebuild_Interpolated_Palette_277(mut interpal: *mut u8) {
    {
        let mut y: i32 = 0;
        'loop_: while ((y) < (255)) {
            'for_body: {
                {
                    let mut x: i32 = ((y) + (1));
                    'loop_: while ((x) < (256)) {
                        'for_body: {
                            (*(interpal.offset((((y) * (256)) + (x)) as isize))) =
                                (*(interpal.offset((((x) * (256)) + (y)) as isize)));
                        }
                        x.postfix_inc();
                    }
                }
            }
            y.postfix_inc();
        }
    }
}
pub static mut InterpolatedPalettes_278: std::cell::LazyCell<[*mut u8; 100]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 100] });
pub static mut PalettesRead_279: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut PaletteCounter_280: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn Load_Interpolated_Palettes_281(
    mut filename: *const libc::c_char,
    mut add: i32,
) -> i32 {
    let mut num_palettes: i32 = 0;
    let mut i: i32 = 0_i32;
    let mut start_palette: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PalettesRead_279)) = 0;
    object_unsafe!(file, CCFileClass::construct_1(filename));
    if !(add != 0) {
        i = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
        start_palette = 0;
    } else {
        start_palette = 0;
        'loop_: while ((start_palette as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                if !(!((*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                    [(start_palette) as usize])
                    .is_null())
                {
                    break 'loop_;
                }
            }
            start_palette.postfix_inc();
        }
    }
    (unsafe { CCFileClass::Open(&raw mut file, 0) });
    (unsafe {
        CCFileClass::Read(
            &raw mut file,
            ((&mut num_palettes as *mut i32) as *mut ::libc::c_void),
            4,
        )
    });
    i = 0;
    'loop_: while ((i) < (num_palettes)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                [((i) + (start_palette)) as usize] =
                ((libcc2rs::malloc_unsafe(65536_usize)) as *mut u8);
            {
                let mut __tmp_4 = {
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                        [((i) + (start_palette)) as usize]
                        as *mut ::libc::c_void)
                };
                let byte_0 = __tmp_4 as *mut u8;
                for offset in 0..65536_usize {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_4
            };
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < (256)) {
                    'for_body: {
                        (unsafe {
                            let _arg0: *mut ::libc::c_void = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut InterpolatedPalettes_278,
                            ))[((i) + (start_palette)) as usize]
                                .offset(((y) * (256)) as isize)
                                as *mut ::libc::c_void);
                            let _arg1: i32 = ((y) + (1));
                            CCFileClass::Read(&raw mut file, _arg0, _arg1)
                        });
                    }
                    y.postfix_inc();
                }
            }
            (unsafe {
                Rebuild_Interpolated_Palette_277(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                        [((i) + (start_palette)) as usize],
                )
            });
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PalettesRead_279)) = 1;
    (unsafe { CCFileClass::Close(&raw mut file) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteCounter_280)) = 0_u32;
    return (num_palettes);
}
pub unsafe fn Free_Interpolated_Palettes_282() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[*mut u8; 100]>() as usize)
                .wrapping_div((::std::mem::size_of::<*mut u8>() as usize))))
        {
            'for_body: {
                if !((*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                    [(i) as usize])
                    .is_null()
                {
                    libcc2rs::free_unsafe(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                            [(i) as usize] as *mut ::libc::c_void),
                    );
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_278))
                        [(i) as usize] = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Play_Movie_285(
    mut name: *const libc::c_char,
    mut theme: ThemeType,
    mut clrscrn: bool,
) {
    if ((libc::strcmp(name, c"x".as_ptr())) == (0)) || ((libc::strcmp(name, c"X".as_ptr())) == (0))
    {
        return;
    }
    (unsafe { Play_Movie_GlyphX_286(name, theme) });
    return;
}
pub unsafe fn Unselect_All_239() {
    'loop_: while ((unsafe {
        ObjectVector::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
        )
    }) != 0)
    {
        let mut count_before: i32 = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        0,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }))
        {
            (unsafe {
                GlyphX_Debug_Print_287(c"Unselect_All failed to remove an object".as_ptr())
            });
            (unsafe {
                let _o: *mut ObjectClass = (unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        0,
                    )
                });
                ObjectVector::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                    _o,
                )
            });
        }
    }
}
pub unsafe fn Unselect_All_Except_288(mut object: *mut ObjectClass) {
    let mut index: i32 = 0;
    'loop_: while ((index)
        < (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        }))
    {
        if ((unsafe {
            ObjectVector::operator_index(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                index,
            )
        }) == (object))
        {
            index.postfix_inc();
            continue 'loop_;
        }
        let mut count_before: i32 = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        index,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                ObjectVector::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                )
            }))
        {
            (unsafe {
                GlyphX_Debug_Print_287(c"Unselect_All failed to remove an object".as_ptr())
            });
            (unsafe {
                let _o: *mut ObjectClass = (unsafe {
                    ObjectVector::operator_index(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                        index,
                    )
                });
                ObjectVector::Delete(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
                    _o,
                )
            });
        }
    }
}
pub unsafe fn Fading_Table_Name_289(
    mut base: *const libc::c_char,
    mut theater: TheaterType,
) -> *const libc::c_char {
    let mut root: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    (unsafe {
        sprintf_244(
            root.as_mut_ptr(),
            c"%1.1s%s".as_ptr(),
            Box::new([
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_217))
                    [(theater) as usize]
                    .Root)
                    .into(),
                (base).into(),
            ]),
        )
    });
    (unsafe {
        _makepath_4(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _buffer_290)).as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            (root.as_mut_ptr()).cast_const(),
            c".MRF".as_ptr(),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _buffer_290)).as_mut_ptr())
        .cast_const();
}
static mut _buffer_290: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub unsafe fn Get_Radar_Icon_291(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const ::libc::c_void {
    let mut lp: i32 = 0_i32;
    let mut framelp: i32 = 0_i32;
    let mut pixel: libc::c_char = (0 as libc::c_char);
    let mut retval: *mut libc::c_char = std::ptr::null_mut();
    let mut buffer: *mut libc::c_char = std::ptr::null_mut();
    let mut ptr: *mut ::libc::c_void = std::ptr::null_mut();
    if !(!(shapefile).is_null()) {
        return std::ptr::null();
    }
    let mut pixel_width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
    let mut pixel_height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
    let mut icon_width: i32 = (((pixel_width) + (12)) / (24));
    let mut icon_height: i32 = (((pixel_height) + (12)) / (24));
    if ((frames) == (-1_i32)) {
        frames = (unsafe { Get_Build_Frame_Count_296(shapefile) });
    }
    buffer = Box::leak(
        (0..((((((icon_width) * (icon_height)) * (9)) * (frames)) + (2)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    );
    if !(!(buffer).is_null()) {
        return std::ptr::null();
    }
    retval = buffer;
    (*buffer.postfix_inc()) = (icon_width as libc::c_char);
    (*buffer.postfix_inc()) = (icon_height as libc::c_char);
    let mut val: i32 = ((24) / (zoomfactor));
    framelp = 0;
    'loop_: while ((framelp) < (frames)) {
        'for_body: {
            if !(({
                ptr = ((unsafe {
                    Build_Frame_297(
                        shapefile,
                        ((shapenum) + (framelp)),
                        (unsafe {
                            GraphicBufferClass::Get_Buffer(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SysMemPage_162,
                                )),
                            )
                        }),
                    )
                }) as *mut ::libc::c_void);
                ptr
            })
            .is_null())
            {
                ptr = (unsafe { Get_Shape_Header_Data_298(ptr) });
                {
                    let mut icony: i32 = 0;
                    'loop_: while ((icony) < (icon_height)) {
                        'for_body: {
                            {
                                let mut iconx: i32 = 0;
                                'loop_: while ((iconx) < (icon_width)) {
                                    'for_body: {
                                        {
                                            let mut y: i32 = 0;
                                            'loop_: while ((y) < (zoomfactor)) {
                                                'for_body: {
                                                    {
                                                        let mut x: i32 = 0;
                                                        'loop_: while ((x) < (zoomfactor)) {
                                                            'for_body: {
                                                                let mut getx: i32 = ((((iconx)
                                                                    * (24))
                                                                    + ((x) * (val)))
                                                                    + ((zoomfactor) / (2)));
                                                                let mut gety: i32 = ((((icony)
                                                                    * (24))
                                                                    + ((y) * (val)))
                                                                    + ((zoomfactor) / (2)));
                                                                if ((getx) < (pixel_width))
                                                                    && ((gety) < (pixel_height))
                                                                {
                                                                    lp = 0;
                                                                    'loop_: while ((lp) < (9)) {
                                                                        'for_body: {
                                                                            pixel = ( * ( ( ( ( unsafe { Add_Long_To_Pointer_90 ( ptr , ( ( ( ( ( ( ( ( ( ( gety ) - ( (*std::cell::LazyCell::force_mut(&mut *&raw mut _offy_293)) [ ( lp ) as usize ] ) ) ) ) * ( pixel_width ) ) ) ) + ( getx ) ) ) - ( (*std::cell::LazyCell::force_mut(&mut *&raw mut _offx_292)) [ ( lp ) as usize ] ) ) , ) } ) ) as *mut libc::c_char ) ) ) ;
                                                                            if ((pixel as i32)
                                                                                == (4))
                                                                            {
                                                                                pixel = (0 as libc::c_char) ;
                                                                            }
                                                                            if (pixel != 0) {
                                                                                break 'loop_;
                                                                            }
                                                                        }
                                                                        lp.postfix_inc();
                                                                    }
                                                                    (*buffer.postfix_inc()) = pixel;
                                                                } else {
                                                                    (*buffer.postfix_inc()) =
                                                                        (0 as libc::c_char);
                                                                }
                                                            }
                                                            x.postfix_inc();
                                                        }
                                                    }
                                                }
                                                y.postfix_inc();
                                            }
                                        }
                                    }
                                    iconx.postfix_inc();
                                }
                            }
                        }
                        icony.postfix_inc();
                    }
                }
            } else {
                buffer = (buffer).wrapping_add((((icon_width) * (icon_height)) * (9)) as usize);
            }
        }
        framelp.postfix_inc();
    }
    return ((retval) as *const ::libc::c_void);
}
static mut _offx_292: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [0, 0, -1_i32, 1, 0, -1_i32, 1, -1_i32, 1] });
static mut _offy_293: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [0, 0, -1_i32, 1, 0, -1_i32, 1, -1_i32, 1] });
pub unsafe fn CC_Texture_Fill_299(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut xpos: i32,
    mut ypos: i32,
    mut width: i32,
    mut height: i32,
) {
    let mut shape_pointer: *mut u8 = std::ptr::null_mut();
    let mut shape_size: u32 = 0_u32;
    if (!(shapefile).is_null()) && ((shapenum) != (-1_i32)) {
        shape_size = (unsafe {
            Build_Frame_297(
                shapefile,
                shapenum,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_164))
                    as *mut ::libc::c_void),
            )
        });
        if (((unsafe { Get_Last_Frame_Length_300() }) as u32)
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165)))
        {
            (unsafe {
                Mono_Printf_301(
                    c"Attempt to use shape buffer for size %d buffer is only size %d".as_ptr(),
                    Box::new([
                        (shape_size).into(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165))
                            .into(),
                    ]),
                )
            });
            (unsafe { Get_Key_302() });
        }
        if (shape_size != 0) {
            shape_pointer =
                ((unsafe { Get_Shape_Header_Data_298((shape_size as *mut ::libc::c_void)) })
                    as *mut u8);
            let mut source_width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
            let mut source_height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
            (unsafe {
                GraphicBufferClass::Texture_Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_158))),
                    xpos,
                    ypos,
                    width,
                    height,
                    shape_pointer,
                    source_width,
                    source_height,
                )
            });
        }
    }
}
pub unsafe fn CC_Draw_Shape_303(
    mut object: *mut ObjectClass,
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
    mut scale: i32,
    mut width: i32,
    mut height: i32,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        if ((width) == (0)) {
            width = (unsafe { Get_Build_Frame_Width_294(shapefile) });
        }
        if ((height) == (0)) {
            height = (unsafe { Get_Build_Frame_Height_295(shapefile) });
        }
        (unsafe {
            DLL_Draw_Intercept_304(
                shapenum,
                x,
                y,
                width,
                height,
                (flags as i32),
                object,
                std::ptr::null(),
                (-1_i32 as libc::c_char),
                scale,
            )
        });
        return;
    }
    (unsafe {
        CC_Draw_Shape_305(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
pub unsafe fn CC_Draw_Shape_306(
    mut object: *mut ObjectClass,
    mut shape_file_name: *const libc::c_char,
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
    mut override_owner: libc::c_char,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        let mut width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
        let mut height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
        (unsafe {
            DLL_Draw_Intercept_304(
                shapenum,
                x,
                y,
                width,
                height,
                (flags as i32),
                object,
                shape_file_name,
                override_owner,
                256,
            )
        });
        return;
    }
    (unsafe {
        CC_Draw_Shape_305(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
pub unsafe fn CC_Draw_Pip_307(
    mut object: *mut ObjectClass,
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        (unsafe { DLL_Draw_Pip_Intercept_308((object).cast_const(), shapenum) });
        return;
    }
    (unsafe {
        CC_Draw_Shape_305(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
pub unsafe fn CC_Draw_Line_309(
    mut x: i32,
    mut y: i32,
    mut x1: i32,
    mut y1: i32,
    mut color: u8,
    mut frame: i32,
    mut window: WindowNumberType,
) {
    if ((window as i32) == (WindowNumberType_WINDOW_VIRTUAL as i32)) {
        (unsafe { DLL_Draw_Line_Intercept_310(x, y, x1, y1, color, frame) });
        return;
    }
    (unsafe {
        GraphicBufferClass::Draw_Line(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_158))),
            x,
            y,
            x1,
            y1,
            color,
        )
    });
}
pub unsafe fn CC_Draw_Shape_305(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
) {
    let mut predoffset: i32 = 0_i32;
    let mut shape_pointer: *mut libc::c_char = std::ptr::null_mut();
    let mut shape_size: u32 = 0_u32;
    if (!(shapefile).is_null()) && ((shapenum) != (-1_i32)) {
        shape_size = (unsafe {
            Build_Frame_297(
                shapefile,
                shapenum,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_164))
                    as *mut ::libc::c_void),
            )
        });
        if (((unsafe { Get_Last_Frame_Length_300() }) as u32)
            > (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165)))
        {
            (unsafe {
                Mono_Printf_301(
                    c"Attempt to use shape buffer for size %d buffer is only size %d".as_ptr(),
                    Box::new([
                        (shape_size).into(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBufferSize_165))
                            .into(),
                    ]),
                )
            });
            (unsafe { Get_Key_302() });
        }
        if (shape_size != 0) {
            object_unsafe!(
                draw_window,
                GraphicViewPortClass(
                    (unsafe {
                        GraphicBufferClass::Get_Graphic_Buffer(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_158,
                            ))),
                        )
                    }),
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWX) as usize])
                        << (3))
                        + (unsafe {
                            GraphicBufferClass::Get_XPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_158,
                                ))),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWY) as usize])
                        + (unsafe {
                            GraphicBufferClass::Get_YPos(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_158,
                                ))),
                            )
                        })),
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWWIDTH) as usize])
                        << (3)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                        [(window) as usize][(anon_0_WINDOWHEIGHT) as usize]
                )
            );
            shape_pointer = (shape_size as *mut libc::c_char);
            if (((flags)
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_79))
                    | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_PREDATOR_80))))
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_79))
                    | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_PREDATOR_80))))
            {
                flags = ((flags)
                    & (!((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_79))
                        | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_PREDATOR_80)))));
                flags =
                    ((flags) | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_GHOST_81)));
                ghostdata = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).SpecialGhost;
            }
            predoffset = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_187)) as i32);
            if ((x)
                > (((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_166))
                    [(window) as usize][(anon_0_WINDOWWIDTH) as usize])
                    << (2)))
            {
                predoffset = -predoffset;
            }
            if (unsafe { GraphicViewPortClass::Lock(&raw mut draw_window) }) {
                if (((flags)
                    & ((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_GHOST_81))
                        | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_79))))
                    == ((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_GHOST_81))
                        | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_79))))
                {
                    (unsafe {
                        let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                        let _height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
                        Buffer_Frame_To_Page_311(
                            x,
                            y,
                            _width,
                            _height,
                            shape_pointer,
                            &mut draw_window,
                            ((flags) | (64)),
                            ghostdata,
                            fadingdata,
                            1,
                            predoffset,
                        )
                    });
                } else {
                    if (((flags)
                        & (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_79)))
                        != 0)
                    {
                        (unsafe {
                            let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                            let _height: i32 = (unsafe { Get_Build_Frame_Height_295(shapefile) });
                            Buffer_Frame_To_Page_312(
                                x,
                                y,
                                _width,
                                _height,
                                shape_pointer,
                                &mut draw_window,
                                ((flags) | (64)),
                                fadingdata,
                                1,
                                predoffset,
                            )
                        });
                    } else {
                        if (((flags)
                            & (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_PREDATOR_80)))
                            != 0)
                        {
                            (unsafe {
                                let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                                let _height: i32 =
                                    (unsafe { Get_Build_Frame_Height_295(shapefile) });
                                Buffer_Frame_To_Page_313(
                                    x,
                                    y,
                                    _width,
                                    _height,
                                    shape_pointer,
                                    &mut draw_window,
                                    ((flags) | (64)),
                                    predoffset,
                                )
                            });
                        } else {
                            (unsafe {
                                let _width: i32 = (unsafe { Get_Build_Frame_Width_294(shapefile) });
                                let _height: i32 =
                                    (unsafe { Get_Build_Frame_Height_295(shapefile) });
                                Buffer_Frame_To_Page_314(
                                    x,
                                    y,
                                    _width,
                                    _height,
                                    shape_pointer,
                                    &mut draw_window,
                                    ((flags) | (64)),
                                    ghostdata,
                                    predoffset,
                                )
                            });
                        }
                    }
                }
            }
            (unsafe { GraphicViewPortClass::Unlock(&raw mut draw_window) });
        }
    }
}
pub unsafe fn Fetch_Techno_Type_315(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    'switch: {
        match { (type_ as i32) } {
            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) || __v == (RTTIType_RTTI_UNIT as i32) => {
                return (unsafe { UnitTypeClass::As_Reference(((id) as UnitType)) });
            }
            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32)
                || __v == (RTTIType_RTTI_BUILDING as i32) =>
            {
                return (unsafe { BuildingTypeClass::As_Reference(((id) as StructType)) });
            }
            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32)
                || __v == (RTTIType_RTTI_INFANTRY as i32) =>
            {
                return (unsafe { InfantryTypeClass::As_Reference(((id) as InfantryType)) });
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32)
                || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
            {
                return (unsafe { AircraftTypeClass::As_Reference(((id) as AircraftType)) });
            }
            _ => {}
        }
    };
    return std::ptr::null();
}
pub unsafe fn Trap_Object_267() {
    let mut i: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
        .Ptr
        .All = std::ptr::null_mut();
    switch!(
        match ((*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) as i32) {
            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AircraftHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Aircraft = (unsafe {
                                AircraftHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AnimHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_130)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AnimHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_130,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AnimHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Anim = (unsafe {
                                AnimHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BuildingHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BuildingHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_126,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BuildingHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Building = (unsafe {
                                BuildingHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BulletHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Bullets_131,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BulletHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_131,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BulletHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Bullet = (unsafe {
                                BulletHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                InfantryHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Infantry = (unsafe {
                                InfantryHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                UnitHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Unit = (unsafe {
                                UnitHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                break;
            }
            __v if __v == (RTTIType_RTTI_NONE as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AircraftHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AircraftHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Aircraft = (unsafe {
                                AircraftHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Aircraft_129,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_AIRCRAFT;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        AnimHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_130)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            AnimHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Anims_130,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                AnimHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Anim = (unsafe {
                                AnimHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Anims_130,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_ANIM;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BuildingHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buildings_126,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BuildingHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_126,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BuildingHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Building = (unsafe {
                                BuildingHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_126,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_BUILDING;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        BulletHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Bullets_131,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            BulletHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_131,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                BulletHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Bullet = (unsafe {
                                BulletHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Bullets_131,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_BULLET;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            InfantryHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                InfantryHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Infantry = (unsafe {
                                InfantryHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_128,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_INFANTRY;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            UnitHeap::Raw_Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                i,
                            )
                        }))
                        .Coord)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapCoord_134)))
                            || ((unsafe {
                                UnitHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            }) == (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TrapThis_135,
                            )))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObject_132))
                                .Ptr
                                .Unit = (unsafe {
                                UnitHeap::Raw_Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_127,
                                    )),
                                    i,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TrapObjType_133)) =
                                RTTIType_RTTI_UNIT;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
            }
            _ => {
                break;
            }
        }
    );
}
pub unsafe fn VQA_PauseAudio_316() {}
pub unsafe fn VQ_Call_Back_317(mut _a0: *mut u8, mut _a1: i32) -> i32 {
    return ((false) as i32);
}
pub unsafe fn Handle_Team_241(mut team: i32, mut action: i32) {
    let mut index: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
    'switch: {
        match { action } {
            __v if __v == 3 || __v == 0 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        ObjectVector::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_125,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut ObjectClass = (unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                                index,
                            )
                        });
                        if ((((unsafe { ObjectClass::What_Am_I(&raw const (*(obj).cast_const())) })
                            as i32)
                            == (RTTIType_RTTI_UNIT as i32))
                            || (((unsafe {
                                ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                            }) as i32)
                                == (RTTIType_RTTI_INFANTRY as i32)))
                            || (((unsafe {
                                ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                            }) as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))
                        {
                            if (((*(obj as *mut FootClass)).Group) != (team)) {
                                (unsafe { Unselect_All_239() });
                                break 'loop_;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                if ((action) == (3)) {
                    (unsafe {
                        DisplayClass::Center_Map(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        )
                    });
                    (unsafe {
                        DisplayClass::Flag_To_Redraw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                            true,
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == 1 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                index,
                            )
                        });
                        if (((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).Group) == (team)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if !(unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                    false;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                break 'switch;
            }
            __v if __v == 2 => {
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        UnitHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_127)),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut UnitClass = (unsafe {
                            UnitHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_127,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (*obj).Group = team;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        InfantryHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Infantry_128,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut InfantryClass = (unsafe {
                            InfantryHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_128,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (*obj).Group = team;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                index = 0;
                'loop_: while ((index)
                    < (unsafe {
                        AircraftHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_129,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        let mut obj: *mut AircraftClass = (unsafe {
                            AircraftHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_129,
                                )),
                                index,
                            )
                        });
                        if ((!(obj).is_null()) && (!((*obj).IsInLimbo)))
                            && (((*obj).House)
                                == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_157)))
                        {
                            if (((*obj).Group) == (team)) {
                                (*obj).Group = -1_i32;
                            }
                            if (unsafe { ObjectClass::Is_Selected_By_Player(&raw const (*obj)) }) {
                                (*obj).Group = team;
                            }
                        }
                    }
                    index.postfix_inc();
                }
                break 'switch;
            }
            _ => {}
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
}
pub unsafe fn Handle_View_240(mut view: i32, mut action: i32) {
    if (((view as u32) as usize)
        < ((::std::mem::size_of::<[u32; 4]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        if ((action) == (0)) {
            (unsafe {
                DisplayClass::Set_Tactical_Position(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    ((((unsafe {
                        Cell_Coord_89(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Views_167))
                                [(view) as usize] as i16),
                        )
                    }) as i64)
                        & (4278255360_i64)) as u32),
                )
            });
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                    true,
                )
            });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Views_167))[(view) as usize] = ((unsafe {
                Coord_Cell_88(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).TacticalCoord,
                )
            })
                as u32);
        }
    }
}
pub unsafe fn Get_CD_Index_318(mut cd_drive: i32, mut timeout: i32) -> i32 {
    let mut volume_name: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    let mut filename_length: u32 = 0_u32;
    let mut misc_dword: u32 = 0_u32;
    let mut count: i32 = 0;
    object_unsafe!(timer, CountDownTimerClass);
    let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    (unsafe { CountDownTimerClass::Set_3(&raw mut timer, timeout) });
    let mut __do_while = true;
    'loop_: while __do_while || (true) {
        __do_while = false;
        (unsafe {
            sprintf_244(
                buffer.as_mut_ptr(),
                c"%c:\\".as_ptr(),
                Box::new([((('A' as libc::c_char) as i32) + (cd_drive)).into()]),
            )
        });
        if ((unsafe {
            GetVolumeInformation_321(
                (buffer.as_mut_ptr() as *const libc::c_char),
                (&mut volume_name[(0) as usize] as *mut libc::c_char),
                128_u32,
                std::ptr::null_mut(),
                ((&mut filename_length as *mut u32) as *mut u32),
                ((&mut misc_dword as *mut u32) as *mut u32),
                std::ptr::null_mut(),
                0_u32,
            )
        }) != 0)
        {
            (unsafe {
                sprintf_244(
                    buffer.as_mut_ptr(),
                    c"%c:\\movies.mix".as_ptr(),
                    Box::new([((('A' as libc::c_char) as i32) + (cd_drive)).into()]),
                )
            });
            let mut handle: *mut ::libc::c_void = (unsafe {
                CreateFile_322(
                    (buffer.as_mut_ptr()).cast_const(),
                    2147483648_u32,
                    1_u32,
                    std::ptr::null_mut(),
                    3_u32,
                    128_u32,
                    std::ptr::null_mut(),
                )
            });
            if ((handle) != (-1_i32 as *mut ::libc::c_void)) {
                (unsafe { CloseHandle_323(handle) });
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut num_volumes_320)))
                    {
                        'for_body: {
                            if !((unsafe {
                                stricmp_2(
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _volid_319))
                                        [(i) as usize])
                                        .cast_const(),
                                    (volume_name.as_mut_ptr()).cast_const(),
                                )
                            }) != 0)
                            {
                                return (i);
                            }
                        }
                        i.postfix_inc();
                    }
                }
            } else {
                if (count.postfix_inc() != 0) {
                    return (-1_i32);
                }
            }
        } else {
            if ((unsafe { GetLastError_324() }) != (21_u32))
                || (!((unsafe { CountDownTimerClass::Time(&raw mut timer) }) != 0))
            {
                return (-1_i32);
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
static mut _volid_319: std::cell::LazyCell<[*mut libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"GDI95".as_ptr()).cast_mut(),
            (c"NOD95".as_ptr()).cast_mut(),
            (c"COVERT".as_ptr()).cast_mut(),
        ]
    });
static mut num_volumes_320: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub unsafe fn Force_CD_Available_325(mut cd: i32) -> bool {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut _last_326)) != (cd)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_326)) = cd;
        (unsafe {
            ThemeClass::Stop(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_149)))
        });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214)).is_null() {
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215)).is_null() {
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215)) = std::ptr::null_mut();
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216)).is_null() {
            {
                let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216));
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216)) = std::ptr::null_mut();
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MoviesMix_214)) = {
            let __p: *mut MixFileClass = Box::leak(Box::new(<MixFileClass>::zero_init()));
            MixFileClass::construct_1(__p, c"MOVIES.MIX".as_ptr());
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GeneralMix_215)) = {
            let __p: *mut MixFileClass = Box::leak(Box::new(<MixFileClass>::zero_init()));
            MixFileClass::construct_1(__p, c"GENERAL.MIX".as_ptr());
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScoreMix_216)) = {
            let __p: *mut MixFileClass = Box::leak(Box::new(<MixFileClass>::zero_init()));
            MixFileClass::construct_1(__p, c"SCORES.MIX".as_ptr());
            __p
        };
        (unsafe { ThemeClass::Scan() });
    }
    return true;
}
static mut _last_326: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub unsafe fn Disk_Space_Available_327() -> u32 {
    return 2147483647_u32;
}
pub unsafe fn Validate_Error_328(mut name: *mut libc::c_char) {
    (unsafe { GlyphX_Debug_Print_287(c"Validate_Error".as_ptr()) });
    (unsafe { GlyphX_Debug_Print_287((name).cast_const()) });
    name = name;
}
pub unsafe fn Do_Record_Playback_268() {
    let mut count: i32 = 0_i32;
    let mut tgt: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut coord: u32 = 0_u32;
    let mut obj: *mut ObjectClass = std::ptr::null_mut();
    let mut sum: u32 = 0_u32;
    let mut sum2: u32 = 0_u32;
    let mut ltgt: u32 = 0_u32;
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordGame_192)) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SuperRecord_193)) {
            (unsafe {
                CCFileClass::Open(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                    ((0) | (1)),
                )
            });
            (unsafe {
                CCFileClass::Seek(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                    0,
                    ::libc::SEEK_END,
                )
            });
        }
        (unsafe {
            let _arg0: *const ::libc::c_void =
                ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148))
                    .DesiredTacticalCoord as *mut u32) as *const ::libc::c_void);
            let _arg1: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        });
        count = (unsafe {
            ObjectVector::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_125)),
            )
        });
        (unsafe {
            let _arg0: *const ::libc::c_void = ((&mut count as *mut i32) as *const ::libc::c_void);
            let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        });
        sum = 0_u32;
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                ltgt = ((unsafe {
                    ObjectClass::As_Target(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                                i,
                            )
                        })
                        .cast_const()),
                    )
                }) as u32);
                sum = (sum).wrapping_add(ltgt);
            }
            i.postfix_inc();
        }
        (unsafe {
            let _arg0: *const ::libc::c_void = ((&mut sum as *mut u32) as *const ::libc::c_void);
            let _arg1: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Write(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                tgt = (unsafe {
                    ObjectClass::As_Target(
                        &raw const (*(unsafe {
                            ObjectVector::operator_index(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_125,
                                )),
                                i,
                            )
                        })
                        .cast_const()),
                    )
                });
                (unsafe {
                    let _arg0: *const ::libc::c_void =
                        ((&mut tgt as *mut i32) as *const ::libc::c_void);
                    let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
                    CCFileClass::Write(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                        _arg0,
                        _arg1,
                    )
                });
            }
            i.postfix_inc();
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SuperRecord_193)) {
            (unsafe {
                CCFileClass::Close(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                )
            });
        }
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_191)) {
        if (((unsafe {
            let _arg0: *mut ::libc::c_void = ((&mut coord as *mut u32) as *mut ::libc::c_void);
            let _arg1: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        }) as usize)
            == (::std::mem::size_of::<u32>()))
        {
            if ((coord)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)).DesiredTacticalCoord))
            {
                (unsafe {
                    DisplayClass::Set_Tactical_Position(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)),
                        coord,
                    )
                });
            }
        }
        if (((unsafe {
            let _arg0: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
            let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                _arg0,
                _arg1,
            )
        }) as usize)
            == (::std::mem::size_of::<i32>()))
        {
            sum = 0_u32;
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    ObjectVector::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_125,
                        )),
                    )
                }))
            {
                'for_body: {
                    ltgt = ((unsafe {
                        ObjectClass::As_Target(
                            &raw const (*(unsafe {
                                ObjectVector::operator_index(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_125,
                                    )),
                                    i,
                                )
                            })
                            .cast_const()),
                        )
                    }) as u32);
                    sum = (sum).wrapping_add(ltgt);
                }
                i.postfix_inc();
            }
            (unsafe {
                let _arg0: *mut ::libc::c_void = ((&mut sum2 as *mut u32) as *mut ::libc::c_void);
                let _arg1: i32 = (::std::mem::size_of::<u32>() as i32);
                CCFileClass::Read(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RecordFile_138)),
                    _arg0,
                    _arg1,
                )
            });
            if ((sum2) != (sum)) {
                (unsafe { Unselect_All_239() });
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
            i = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    if (((unsafe {
                        let _arg0: *mut ::libc::c_void =
                            ((&mut tgt as *mut i32) as *mut ::libc::c_void);
                        let _arg1: i32 = (::std::mem::size_of::<i32>() as i32);
                        CCFileClass::Read(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut RecordFile_138,
                            )),
                            _arg0,
                            _arg1,
                        )
                    }) as usize)
                        == (::std::mem::size_of::<i32>()))
                    {
                        obj = (unsafe { As_Object_329(tgt) });
                        if (!(obj).is_null()) && ((sum2) != (sum)) {
                            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) =
                                false;
                        }
                    }
                }
                i.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllowVoice_175)) = true;
        }
        (unsafe {
            DisplayClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_148)))
        });
    }
}
pub unsafe fn Hires_Retrieve_330(mut name: *mut libc::c_char) -> *const ::libc::c_void {
    let mut filename: [libc::c_char; 30] = [(0 as libc::c_char); 30];
    if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    }) != (320))
    {
        (unsafe {
            sprintf_244(
                filename.as_mut_ptr(),
                c"H%s".as_ptr(),
                Box::new([(name).into()]),
            )
        });
    } else {
        (unsafe { strcpy_242(filename.as_mut_ptr(), (name).cast_const()) });
    }
    return (unsafe { MixFileClass::Retrieve((filename.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Get_Resolution_Factor_331() -> i32 {
    return (if ((unsafe {
        GraphicBufferClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    }) == (320))
    {
        0
    } else {
        1
    });
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_332() {
    (unsafe {
        GraphicBufferClass::Blit(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_159)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_161)),
        )
    });
}
pub unsafe fn Shake_The_Screen_333(mut shakes: i32, mut house: HousesType) {
    {
        let mut h: libc::c_char = (HousesType_HOUSE_FIRST as libc::c_char);
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                if ((house as i32) != (HousesType_HOUSE_NONE as i32))
                    && ((h as i32) != (house as i32))
                {
                    break 'for_body;
                }
                let mut hptr: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((h) as HousesType)) });
                if ((!((hptr).is_null())) && ((*hptr).IsActive)) && ((*hptr).IsHuman) {
                    (*hptr).ScreenShakeTime = ((((*hptr).ScreenShakeTime) + (shakes)) + (shakes));
                }
            }
            h.prefix_inc();
        }
    }
}
impl WeaklyEqualityComparableWithUnsafe for IPXAddressClass {
    unsafe fn equal(this: *const Self, _a0: *const IPXAddressClass) -> bool {
        return true;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const KN_NONE_7);
    std::cell::LazyCell::force(&*&raw const KN_0_8);
    std::cell::LazyCell::force(&*&raw const KN_1_9);
    std::cell::LazyCell::force(&*&raw const KN_2_10);
    std::cell::LazyCell::force(&*&raw const KN_3_11);
    std::cell::LazyCell::force(&*&raw const KN_4_12);
    std::cell::LazyCell::force(&*&raw const KN_5_13);
    std::cell::LazyCell::force(&*&raw const KN_6_14);
    std::cell::LazyCell::force(&*&raw const KN_7_15);
    std::cell::LazyCell::force(&*&raw const KN_8_16);
    std::cell::LazyCell::force(&*&raw const KN_9_17);
    std::cell::LazyCell::force(&*&raw const KN_A_18);
    std::cell::LazyCell::force(&*&raw const KN_B_19);
    std::cell::LazyCell::force(&*&raw const KN_C_20);
    std::cell::LazyCell::force(&*&raw const KN_D_21);
    std::cell::LazyCell::force(&*&raw const KN_E_22);
    std::cell::LazyCell::force(&*&raw const KN_F_23);
    std::cell::LazyCell::force(&*&raw const KN_G_24);
    std::cell::LazyCell::force(&*&raw const KN_H_25);
    std::cell::LazyCell::force(&*&raw const KN_I_26);
    std::cell::LazyCell::force(&*&raw const KN_J_27);
    std::cell::LazyCell::force(&*&raw const KN_K_28);
    std::cell::LazyCell::force(&*&raw const KN_L_29);
    std::cell::LazyCell::force(&*&raw const KN_M_30);
    std::cell::LazyCell::force(&*&raw const KN_N_31);
    std::cell::LazyCell::force(&*&raw const KN_O_32);
    std::cell::LazyCell::force(&*&raw const KN_P_33);
    std::cell::LazyCell::force(&*&raw const KN_Q_34);
    std::cell::LazyCell::force(&*&raw const KN_R_35);
    std::cell::LazyCell::force(&*&raw const KN_S_36);
    std::cell::LazyCell::force(&*&raw const KN_T_37);
    std::cell::LazyCell::force(&*&raw const KN_U_38);
    std::cell::LazyCell::force(&*&raw const KN_V_39);
    std::cell::LazyCell::force(&*&raw const KN_W_40);
    std::cell::LazyCell::force(&*&raw const KN_X_41);
    std::cell::LazyCell::force(&*&raw const KN_Y_42);
    std::cell::LazyCell::force(&*&raw const KN_Z_43);
    std::cell::LazyCell::force(&*&raw const KN_SLASH_44);
    std::cell::LazyCell::force(&*&raw const KN_SPACE_45);
    std::cell::LazyCell::force(&*&raw const KN_ESC_46);
    std::cell::LazyCell::force(&*&raw const KN_F1_47);
    std::cell::LazyCell::force(&*&raw const KN_F2_48);
    std::cell::LazyCell::force(&*&raw const KN_F3_49);
    std::cell::LazyCell::force(&*&raw const KN_F4_50);
    std::cell::LazyCell::force(&*&raw const KN_F5_51);
    std::cell::LazyCell::force(&*&raw const KN_F6_52);
    std::cell::LazyCell::force(&*&raw const KN_F7_53);
    std::cell::LazyCell::force(&*&raw const KN_F8_54);
    std::cell::LazyCell::force(&*&raw const KN_F9_55);
    std::cell::LazyCell::force(&*&raw const KN_F10_56);
    std::cell::LazyCell::force(&*&raw const KN_F11_57);
    std::cell::LazyCell::force(&*&raw const KN_F12_58);
    std::cell::LazyCell::force(&*&raw const KN_HOME_59);
    std::cell::LazyCell::force(&*&raw const KN_LEFT_60);
    std::cell::LazyCell::force(&*&raw const KN_UP_61);
    std::cell::LazyCell::force(&*&raw const KN_RIGHT_62);
    std::cell::LazyCell::force(&*&raw const KN_DOWN_63);
    std::cell::LazyCell::force(&*&raw const KN_UPLEFT_64);
    std::cell::LazyCell::force(&*&raw const KN_UPRIGHT_65);
    std::cell::LazyCell::force(&*&raw const KN_DOWNLEFT_66);
    std::cell::LazyCell::force(&*&raw const KN_DOWNRIGHT_67);
    std::cell::LazyCell::force(&*&raw const KN_SHIFT_BIT_68);
    std::cell::LazyCell::force(&*&raw const KN_CTRL_BIT_69);
    std::cell::LazyCell::force(&*&raw const KN_ALT_BIT_70);
    std::cell::LazyCell::force(&*&raw const KN_RLSE_BIT_71);
    std::cell::LazyCell::force(&*&raw const KN_BUTTON_72);
    std::cell::LazyCell::force(&*&raw const SHAPE_NORMAL_78);
    std::cell::LazyCell::force(&*&raw const SHAPE_FADING_79);
    std::cell::LazyCell::force(&*&raw const SHAPE_PREDATOR_80);
    std::cell::LazyCell::force(&*&raw const SHAPE_GHOST_81);
    std::cell::LazyCell::force(&*&raw const MOUSE_NORMAL_82);
    std::cell::LazyCell::force(&*&raw const InMainLoop_220);
    std::cell::LazyCell::force(&*&raw const InterpolatedPalettes_278);
    std::cell::LazyCell::force(&*&raw const PalettesRead_279);
    std::cell::LazyCell::force(&*&raw const PaletteCounter_280);
}
