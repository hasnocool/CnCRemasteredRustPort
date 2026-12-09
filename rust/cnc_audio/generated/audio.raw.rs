extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub const VocType_VOC_x7: VocType = 78;
pub const VocType_VOC_DOG_HURT: VocType = 79;
pub const VocType_VOC_DOG_YES: VocType = 80;
pub const VocType_VOC_CRUMBLE: VocType = 81;
pub const VocType_VOC_MONEY_UP: VocType = 82;
pub const VocType_VOC_MONEY_DOWN: VocType = 83;
pub const VocType_VOC_CONSTRUCTION: VocType = 84;
pub const VocType_VOC_GAME_CLOSED: VocType = 85;
pub const VocType_VOC_INCOMING_MESSAGE: VocType = 86;
pub const VocType_VOC_SYS_ERROR: VocType = 87;
pub const VocType_VOC_OPTIONS_CHANGED: VocType = 88;
pub const VocType_VOC_GAME_FORMING: VocType = 89;
pub const VocType_VOC_PLAYER_LEFT: VocType = 90;
pub const VocType_VOC_PLAYER_JOINED: VocType = 91;
pub const VocType_VOC_DEPTH_CHARGE: VocType = 92;
pub const VocType_VOC_CASHTURN: VocType = 93;
pub const VocType_VOC_TANYA_CHEW: VocType = 94;
pub const VocType_VOC_TANYA_ROCK: VocType = 95;
pub const VocType_VOC_TANYA_LAUGH: VocType = 96;
pub const VocType_VOC_TANYA_SHAKE: VocType = 97;
pub const VocType_VOC_TANYA_CHING: VocType = 98;
pub const VocType_VOC_TANYA_GOT: VocType = 99;
pub const VocType_VOC_TANYA_KISS: VocType = 100;
pub const VocType_VOC_TANYA_THERE: VocType = 101;
pub const VocType_VOC_TANYA_GIVE: VocType = 102;
pub const VocType_VOC_TANYA_YEA: VocType = 103;
pub const VocType_VOC_TANYA_YES: VocType = 104;
pub const VocType_VOC_TANYA_WHATS: VocType = 105;
pub const VocType_VOC_WALLKILL2: VocType = 106;
pub const VocType_VOC_x8: VocType = 107;
pub const VocType_VOC_TRIPLE_SHOT: VocType = 108;
pub const VocType_VOC_SUBSHOW: VocType = 109;
pub const VocType_VOC_E_AH: VocType = 110;
pub const VocType_VOC_E_OK: VocType = 111;
pub const VocType_VOC_E_YES: VocType = 112;
pub const VocType_VOC_TRIP_MINE: VocType = 113;
pub const VocType_VOC_SPY_COMMANDER: VocType = 114;
pub const VocType_VOC_SPY_YESSIR: VocType = 115;
pub const VocType_VOC_SPY_INDEED: VocType = 116;
pub const VocType_VOC_SPY_ONWAY: VocType = 117;
pub const VocType_VOC_SPY_KING: VocType = 118;
pub const VocType_VOC_MED_REPORTING: VocType = 119;
pub const VocType_VOC_MED_YESSIR: VocType = 120;
pub const VocType_VOC_MED_AFFIRM: VocType = 121;
pub const VocType_VOC_MED_MOVEOUT: VocType = 122;
pub const VocType_VOC_BEEP_SELECT: VocType = 123;
pub const VocType_VOC_THIEF_YEA: VocType = 124;
pub const VocType_VOC_ANTDIE: VocType = 125;
pub const VocType_VOC_ANTBITE: VocType = 126;
pub const VocType_VOC_THIEF_MOVEOUT: VocType = 127;
pub const VocType_VOC_THIEF_OKAY: VocType = 128;
pub const VocType_VOC_x11: VocType = 129;
pub const VocType_VOC_THIEF_WHAT: VocType = 130;
pub const VocType_VOC_THIEF_AFFIRM: VocType = 131;
pub const VocType_VOC_STAVCMDR: VocType = 132;
pub const VocType_VOC_STAVCRSE: VocType = 133;
pub const VocType_VOC_STAVYES: VocType = 134;
pub const VocType_VOC_STAVMOV: VocType = 135;
pub const VocType_VOC_BUZZY1: VocType = 136;
pub const VocType_VOC_RAMBO1: VocType = 137;
pub const VocType_VOC_RAMBO2: VocType = 138;
pub const VocType_VOC_RAMBO3: VocType = 139;
pub const VocType_VOC_MECHYES1: VocType = 140;
pub const VocType_VOC_MECHHOWDY1: VocType = 141;
pub const VocType_VOC_MECHRISE1: VocType = 142;
pub const VocType_VOC_MECHHUH1: VocType = 143;
pub const VocType_VOC_MECHHEAR1: VocType = 144;
pub const VocType_VOC_MECHLAFF1: VocType = 145;
pub const VocType_VOC_MECHBOSS1: VocType = 146;
pub const VocType_VOC_MECHYEEHAW1: VocType = 147;
pub const VocType_VOC_MECHHOTDIG1: VocType = 148;
pub const VocType_VOC_MECHWRENCH1: VocType = 149;
pub const VocType_VOC_STBURN1: VocType = 150;
pub const VocType_VOC_STCHRGE1: VocType = 151;
pub const VocType_VOC_STCRISP1: VocType = 152;
pub const VocType_VOC_STDANCE1: VocType = 153;
pub const VocType_VOC_STJUICE1: VocType = 154;
pub const VocType_VOC_STJUMP1: VocType = 155;
pub const VocType_VOC_STLIGHT1: VocType = 156;
pub const VocType_VOC_STPOWER1: VocType = 157;
pub const VocType_VOC_STSHOCK1: VocType = 158;
pub const VocType_VOC_STYES1: VocType = 159;
pub const VocType_VOC_CHRONOTANK1: VocType = 160;
pub const VocType_VOC_MECH_FIXIT1: VocType = 161;
pub const VocType_VOC_MAD_CHARGE: VocType = 162;
pub const VocType_VOC_MAD_EXPLODE: VocType = 163;
pub const VocType_VOC_SHOCK_TROOP1: VocType = 164;
pub const VocType_VOC_BEACON: VocType = 165;
pub const VocType_VOC_COUNT: VocType = 166;
pub const VocType_VOC_FIRST: VocType = 0;
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_STRUCTURE_DESTROYED: VoxType = 7;
pub const VoxType_VOX_INSUFFICIENT_POWER: VoxType = 8;
pub const VoxType_VOX_NO_CASH: VoxType = 9;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 10;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 11;
pub const VoxType_VOX_CANCELED: VoxType = 12;
pub const VoxType_VOX_BUILDING: VoxType = 13;
pub const VoxType_VOX_LOW_POWER: VoxType = 14;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 15;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 16;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 17;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 18;
pub const VoxType_VOX_MADTANK_DEPLOYED: VoxType = 19;
pub const VoxType_VOX_none4: VoxType = 20;
pub const VoxType_VOX_UNIT_LOST: VoxType = 21;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 22;
pub const VoxType_VOX_PREPARE: VoxType = 23;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 24;
pub const VoxType_VOX_SUSPENDED: VoxType = 25;
pub const VoxType_VOX_REPAIRING: VoxType = 26;
pub const VoxType_VOX_none5: VoxType = 27;
pub const VoxType_VOX_none6: VoxType = 28;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 29;
pub const VoxType_VOX_none7: VoxType = 30;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 31;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 32;
pub const VoxType_VOX_none8: VoxType = 33;
pub const VoxType_VOX_none9: VoxType = 34;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 35;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 36;
pub const VoxType_VOX_CHRONO_READY: VoxType = 37;
pub const VoxType_VOX_CHRONO_TEST: VoxType = 38;
pub const VoxType_VOX_HQ_UNDER_ATTACK: VoxType = 39;
pub const VoxType_VOX_CENTER_DEACTIVATED: VoxType = 40;
pub const VoxType_VOX_CONVOY_APPROACHING: VoxType = 41;
pub const VoxType_VOX_CONVOY_UNIT_LOST: VoxType = 42;
pub const VoxType_VOX_EXPLOSIVE_PLACED: VoxType = 43;
pub const VoxType_VOX_MONEY_STOLEN: VoxType = 44;
pub const VoxType_VOX_SHIP_LOST: VoxType = 45;
pub const VoxType_VOX_SATALITE_LAUNCHED: VoxType = 46;
pub const VoxType_VOX_SONAR_AVAILABLE: VoxType = 47;
pub const VoxType_VOX_none10: VoxType = 48;
pub const VoxType_VOX_SOVIET_FORCES_APPROACHING: VoxType = 49;
pub const VoxType_VOX_SOVIET_REINFORCEMENTS: VoxType = 50;
pub const VoxType_VOX_TRAINING: VoxType = 51;
pub const VoxType_VOX_ABOMB_READY: VoxType = 52;
pub const VoxType_VOX_ABOMB_LAUNCH: VoxType = 53;
pub const VoxType_VOX_ALLIES_N: VoxType = 54;
pub const VoxType_VOX_ALLIES_S: VoxType = 55;
pub const VoxType_VOX_ALLIES_E: VoxType = 56;
pub const VoxType_VOX_ALLIES_W: VoxType = 57;
pub const VoxType_VOX_OBJECTIVE1: VoxType = 58;
pub const VoxType_VOX_OBJECTIVE2: VoxType = 59;
pub const VoxType_VOX_OBJECTIVE3: VoxType = 60;
pub const VoxType_VOX_IRON_CHARGING: VoxType = 61;
pub const VoxType_VOX_IRON_READY: VoxType = 62;
pub const VoxType_VOX_RESCUED: VoxType = 63;
pub const VoxType_VOX_OBJECTIVE_NOT: VoxType = 64;
pub const VoxType_VOX_SIGNAL_N: VoxType = 65;
pub const VoxType_VOX_SIGNAL_S: VoxType = 66;
pub const VoxType_VOX_SIGNAL_E: VoxType = 67;
pub const VoxType_VOX_SIGNAL_W: VoxType = 68;
pub const VoxType_VOX_SPY_PLANE: VoxType = 69;
pub const VoxType_VOX_FREED: VoxType = 70;
pub const VoxType_VOX_UPGRADE_ARMOR: VoxType = 71;
pub const VoxType_VOX_UPGRADE_FIREPOWER: VoxType = 72;
pub const VoxType_VOX_UPGRADE_SPEED: VoxType = 73;
pub const VoxType_VOX_MISSION_TIMER: VoxType = 74;
pub const VoxType_VOX_UNIT_FULL: VoxType = 75;
pub const VoxType_VOX_UNIT_REPAIRED: VoxType = 76;
pub const VoxType_VOX_TIME_40: VoxType = 77;
pub const VoxType_VOX_TIME_30: VoxType = 78;
pub const VoxType_VOX_TIME_20: VoxType = 79;
pub const VoxType_VOX_TIME_10: VoxType = 80;
pub const VoxType_VOX_TIME_5: VoxType = 81;
pub const VoxType_VOX_TIME_4: VoxType = 82;
pub const VoxType_VOX_TIME_3: VoxType = 83;
pub const VoxType_VOX_TIME_2: VoxType = 84;
pub const VoxType_VOX_TIME_1: VoxType = 85;
pub const VoxType_VOX_TIME_STOP: VoxType = 86;
pub const VoxType_VOX_UNIT_SOLD: VoxType = 87;
pub const VoxType_VOX_TIMER_STARTED: VoxType = 88;
pub const VoxType_VOX_TARGET_RESCUED: VoxType = 89;
pub const VoxType_VOX_TARGET_FREED: VoxType = 90;
pub const VoxType_VOX_TANYA_RESCUED: VoxType = 91;
pub const VoxType_VOX_STRUCTURE_SOLD: VoxType = 92;
pub const VoxType_VOX_SOVIET_FORCES_FALLEN: VoxType = 93;
pub const VoxType_VOX_SOVIET_SELECTED: VoxType = 94;
pub const VoxType_VOX_SOVIET_EMPIRE_FALLEN: VoxType = 95;
pub const VoxType_VOX_OPERATION_TERMINATED: VoxType = 96;
pub const VoxType_VOX_OBJECTIVE_REACHED: VoxType = 97;
pub const VoxType_VOX_OBJECTIVE_NOT_REACHED: VoxType = 98;
pub const VoxType_VOX_OBJECTIVE_MET: VoxType = 99;
pub const VoxType_VOX_MERCENARY_RESCUED: VoxType = 100;
pub const VoxType_VOX_MERCENARY_FREED: VoxType = 101;
pub const VoxType_VOX_KOSOYGEN_FREED: VoxType = 102;
pub const VoxType_VOX_FLARE_DETECTED: VoxType = 103;
pub const VoxType_VOX_COMMANDO_RESCUED: VoxType = 104;
pub const VoxType_VOX_COMMANDO_FREED: VoxType = 105;
pub const VoxType_VOX_BUILDING_IN_PROGRESS: VoxType = 106;
pub const VoxType_VOX_ATOM_PREPPING: VoxType = 107;
pub const VoxType_VOX_ALLIED_SELECTED: VoxType = 108;
pub const VoxType_VOX_ABOMB_PREPPING: VoxType = 109;
pub const VoxType_VOX_ATOM_LAUNCHED: VoxType = 110;
pub const VoxType_VOX_ALLIED_FORCES_FALLEN: VoxType = 111;
pub const VoxType_VOX_ABOMB_AVAILABLE: VoxType = 112;
pub const VoxType_VOX_ALLIED_REINFORCEMENTS: VoxType = 113;
pub const VoxType_VOX_SAVE1: VoxType = 114;
pub const VoxType_VOX_LOAD1: VoxType = 115;
pub const VoxType_VOX_COUNT: VoxType = 116;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type Sample_Type = u32;
pub const Sample_Type_SAMPLE_NONE: Sample_Type = 0;
pub const Sample_Type_SAMPLE_SB: Sample_Type = 1;
pub const Sample_Type_SAMPLE_LAST: Sample_Type = 2;
pub type SFX_Type = u32;
pub const SFX_Type_SFX_NONE: SFX_Type = 0;
pub const SFX_Type_SFX_ALFX: SFX_Type = 1;
pub const SFX_Type_SFX_LAST: SFX_Type = 2;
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
pub struct SpecialClass {
    pub IsJuvenile: u32,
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
pub struct GameOptionsClass {
    pub Volume: u8,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub unsafe fn Fixed_To_Cardinal_8(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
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
)]
pub struct CNC_Audio_Record {
    pub OnSoundCalls: i32,
    pub SoundIndex: i32,
    pub Variation: i32,
    pub Coord: u32,
    pub SoundHouse: i32,
    pub OnSpeechCalls: i32,
    pub SpeechIndex: i32,
    pub SpeechHouse: *mut ::libc::c_void,
    pub OnPingCalls: i32,
    pub PingHouse: *mut ::libc::c_void,
    pub PingCoord: u32,
    pub RetrieveCalls: i32,
    pub RetrieveName: [libc::c_char; 128],
}
impl Default for CNC_Audio_Record {
    fn default() -> Self {
        unsafe {
            CNC_Audio_Record {
                OnSoundCalls: 0_i32,
                SoundIndex: 0_i32,
                Variation: 0_i32,
                Coord: 0_u32,
                SoundHouse: 0_i32,
                OnSpeechCalls: 0_i32,
                SpeechIndex: 0_i32,
                SpeechHouse: std::ptr::null_mut(),
                OnPingCalls: 0_i32,
                PingHouse: std::ptr::null_mut(),
                PingCoord: 0_u32,
                RetrieveCalls: 0_i32,
                RetrieveName: [(0 as libc::c_char); 128],
            }
        }
    }
}
pub static mut SoundType_6: std::cell::LazyCell<SFX_Type> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut SampleType_7: std::cell::LazyCell<Sample_Type> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn File_Stream_Sample_9(
    mut filename: *const libc::c_char,
    mut real_time_start: i32,
) -> i32 {
    return 1;
}
pub unsafe fn File_Stream_Sample_Vol_10(
    mut filename: *const libc::c_char,
    mut volume: i32,
    mut real_time_start: i32,
) -> i32 {
    return 1;
}
pub unsafe fn Sound_Callback_11() {}
pub unsafe fn maintenance_callback_12() {}
pub unsafe fn Load_Sample_13(mut filename: *const libc::c_char) -> *mut ::libc::c_void {
    return std::ptr::null_mut();
}
pub unsafe fn Load_Sample_Into_Buffer_14(
    mut filename: *const libc::c_char,
    mut buffer: *mut ::libc::c_void,
    mut size: i32,
) -> i32 {
    return 0;
}
pub unsafe fn Sample_Read_15(mut fh: i32, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
    return 0;
}
pub unsafe fn Free_Sample_16(mut sample: *const ::libc::c_void) {}
pub unsafe fn Audio_Init_17(
    mut window: *mut ::libc::c_void,
    mut bits_per_sample: i32,
    mut stereo: i32,
    mut rate: i32,
    mut reverse_channels: i32,
) -> i32 {
    return 0;
}
pub unsafe fn Sound_End_18() {}
pub unsafe fn Stop_Sample_19(mut handle: i32) {}
pub unsafe fn Sample_Status_20(mut handle: i32) -> i32 {
    return 0;
}
pub unsafe fn Is_Sample_Playing_21(mut sample: *const ::libc::c_void) -> i32 {
    return 0;
}
pub unsafe fn Stop_Sample_Playing_22(mut sample: *const ::libc::c_void) {}
pub unsafe fn Play_Sample_23(
    mut sample: *const ::libc::c_void,
    mut priority: i32,
    mut volume: i32,
    mut panloc: i16,
) -> i32 {
    return 1;
}
pub unsafe fn Play_Sample_Handle_24(
    mut sample: *const ::libc::c_void,
    mut priority: i32,
    mut volume: i32,
    mut panloc: i16,
    mut id: i32,
) -> i32 {
    return 1;
}
pub unsafe fn Set_Sound_Vol_25(mut volume: i32) -> i32 {
    return 0;
}
pub unsafe fn Set_Score_Vol_26(mut volume: i32) -> i32 {
    return 0;
}
pub unsafe fn Fade_Sample_27(mut handle: i32, mut ticks: i32) {}
pub unsafe fn Get_Free_Sample_Handle_28(mut priority: i32) -> i32 {
    return 1;
}
pub unsafe fn Get_Digi_Handle_29() -> i32 {
    return 1;
}
pub unsafe fn Sample_Length_30(mut sample: *const ::libc::c_void) -> i32 {
    return 0;
}
pub unsafe fn Restore_Sound_Buffers_31() {}
pub unsafe fn Set_Primary_Buffer_Format_32() -> i32 {
    return 0;
}
pub unsafe fn Start_Primary_Sound_Buffer_33(mut forced: i32) -> i32 {
    return 0;
}
pub unsafe fn Stop_Primary_Sound_Buffer_34() {}
pub type ContextType = u32;
pub const ContextType_IN_NOVAR: ContextType = 0;
pub const ContextType_IN_VAR: ContextType = 1;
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
pub struct SoundEffectNameStruct {
    pub Name: *const libc::c_char,
    pub Priority: i32,
    pub Where: ContextType,
}
pub static mut SoundEffectName_35: std::cell::LazyCell<[SoundEffectNameStruct; 166]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            SoundEffectNameStruct {
                Name: c"GIRLOKAY".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GIRLYEAH".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GUYOKAY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GUYYEAH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MINELAY1".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"ACKNO".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"AFFIRM1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"AWAIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"EAFFIRM1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"EENGIN1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NOPROB".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"READY".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"REPORT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"RITAWAY".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"ROGER".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"UGOTIT".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"VEHIC1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"YESSIR1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN3".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN4".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN5".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN6".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN7".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN8".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DEDMAN10".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CHRONO2".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CANNON1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CANNON2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"IRONCUR9".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"EMOVOUT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SONPULSE".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SANDBAG2".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MINEBLO1".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CHUTE1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DOGY1".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DOGW5".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DOGG5P".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"FIREBL3".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"FIRETRT1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GRENADE1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GUN11".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GUN13".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"EYESSIR1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GUN27".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"HEAL2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"HYDROD1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"INVUL2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KABOOM1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KABOOM12".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KABOOM15".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SPLASH9".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KABOOM22".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"AACANON3".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TANDETH1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MGUNINF1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MISSILE1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MISSILE6".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MISSILE7".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"x".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"PILLBOX1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RABEEP1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RAMENU1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SILENCER".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TANK5".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TANK6".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TORPEDO1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TURRET1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TSLACHG2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TESLA1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SQUISHY2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SCOLDY1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RADARON2".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RADARDN1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"PLACBLDG".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KABOOM30".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KABOOM25".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"x".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DOGW7".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DOGW3PX".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CRMBLE2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CASHUP1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CASHDN1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BUILD5".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP9".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP6".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP5".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP17".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP13".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP12".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP11".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"H2OBOMB2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CASHTURN".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TUFFGUY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"ROKROLL1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"LAUGH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CMON1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BOMBIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GOTIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"KEEPEM1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"ONIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"LEFTY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"YEAH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"YES1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"YO1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"WALLKIL2".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"x".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"GUN5".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SUBSHOW1".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"EINAH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"EINOK1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"EINYES1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MINE1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SCOMND1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SYESSIR1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SINDEED1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SONWAY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SKING1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MRESPON1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MYESSIR1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MAFFIRM1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MMOVOUT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BEEPSLCT".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SYEAH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"ANTDIE".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"ANTBITE".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SMOUT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SOKAY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"x".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SWHAT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SAFFIRM1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"STAVCMDR".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"STAVCRSE".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"STAVYES".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"STAVMOV".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BUZZY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RAMBO1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RAMBO2".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RAMBO3".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MYES1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MHOWDY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MRISE1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MHUH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MHEAR1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MLAFF1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MBOSS1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MYEEHAW1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MHOTDIG1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MWRENCH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JBURN1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JCHRGE1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JCRISP1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JDANCE1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JJUICE1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JJUMP1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JLIGHT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JPOWER1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JSHOCK1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"JYES1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CHROTNK1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"FIXIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MADCHRG2".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MADEXPLO".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"SHKTROP1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BEACON".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
        ]
    });
pub unsafe fn Voc_From_Name_36(mut name: *const libc::c_char) -> VocType {
    if (name).is_null() {
        return (VocType_VOC_NONE);
    }
    {
        let mut voc: VocType = VocType_VOC_FIRST;
        'loop_: while ((voc as i32) < (VocType_VOC_COUNT as i32)) {
            'for_body: {
                if ((unsafe {
                    stricmp_37(
                        name,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_35))
                            [(voc) as usize]
                            .Name,
                    )
                }) == (0))
                {
                    return (voc);
                }
            }
            voc = (((voc as i32) + (1)) as VocType);
        }
    }
    return (VocType_VOC_NONE);
}
pub unsafe fn Voc_Name_38(mut voc: VocType) -> *const libc::c_char {
    if ((voc as i32) == (VocType_VOC_NONE as i32)) {
        return (c"none").as_ptr();
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_35))[(voc) as usize]
        .Name);
}
pub unsafe fn Sound_Effect_39(
    mut voc: VocType,
    mut coord: u32,
    mut variation: i32,
    mut house: HousesType,
) {
    (unsafe { On_Sound_Effect_40((voc as i32), variation, coord, (house as i32)) });
}
pub unsafe fn Sound_Effect_41(
    mut voc: VocType,
    mut volume: i32,
    mut variation: i32,
    mut pan_value: i16,
    mut house: HousesType,
) -> i32 {
    pan_value;
    let mut coord: u32 = 0_u32;
    (unsafe { On_Sound_Effect_40((voc as i32), variation, coord, (house as i32)) });
    return (-1_i32);
}
pub static mut Speech_42: std::cell::LazyCell<[*const libc::c_char; 116]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"MISNWON1".as_ptr(),
            c"MISNLST1".as_ptr(),
            c"PROGRES1".as_ptr(),
            c"CONSCMP1".as_ptr(),
            c"UNITRDY1".as_ptr(),
            c"NEWOPT1".as_ptr(),
            c"NODEPLY1".as_ptr(),
            c"STRCKIL1".as_ptr(),
            c"NOPOWR1".as_ptr(),
            c"NOFUNDS1".as_ptr(),
            c"BCT1".as_ptr(),
            c"REINFOR1".as_ptr(),
            c"CANCLD1".as_ptr(),
            c"ABLDGIN1".as_ptr(),
            c"LOPOWER1".as_ptr(),
            c"NOFUNDS1".as_ptr(),
            c"BASEATK1".as_ptr(),
            c"NOBUILD1".as_ptr(),
            c"PRIBLDG1".as_ptr(),
            c"TANK01".as_ptr(),
            c"none".as_ptr(),
            c"UNITLST1".as_ptr(),
            c"SLCTTGT1".as_ptr(),
            c"ENMYAPP1".as_ptr(),
            c"SILOND1".as_ptr(),
            c"ONHOLD1".as_ptr(),
            c"REPAIR1".as_ptr(),
            c"none".as_ptr(),
            c"none".as_ptr(),
            c"AUNITL1".as_ptr(),
            c"none".as_ptr(),
            c"AAPPRO1".as_ptr(),
            c"AARRIVE1".as_ptr(),
            c"none".as_ptr(),
            c"none".as_ptr(),
            c"BLDGINF1".as_ptr(),
            c"CHROCHR1".as_ptr(),
            c"CHRORDY1".as_ptr(),
            c"CHROYES1".as_ptr(),
            c"CMDCNTR1".as_ptr(),
            c"CNTLDED1".as_ptr(),
            c"CONVYAP1".as_ptr(),
            c"CONVLST1".as_ptr(),
            c"XPLOPLC1".as_ptr(),
            c"CREDIT1".as_ptr(),
            c"NAVYLST1".as_ptr(),
            c"SATLNCH1".as_ptr(),
            c"PULSE1".as_ptr(),
            c"none".as_ptr(),
            c"SOVFAPP1".as_ptr(),
            c"SOVREIN1".as_ptr(),
            c"TRAIN1".as_ptr(),
            c"AREADY1".as_ptr(),
            c"ALAUNCH1".as_ptr(),
            c"AARRIVN1".as_ptr(),
            c"AARRIVS1".as_ptr(),
            c"AARIVE1".as_ptr(),
            c"AARRIVW1".as_ptr(),
            c"1OBJMET1".as_ptr(),
            c"2OBJMET1".as_ptr(),
            c"3OBJMET1".as_ptr(),
            c"IRONCHG1".as_ptr(),
            c"IRONRDY1".as_ptr(),
            c"KOSYRES1".as_ptr(),
            c"OBJNMET1".as_ptr(),
            c"FLAREN1".as_ptr(),
            c"FLARES1".as_ptr(),
            c"FLAREE1".as_ptr(),
            c"FLAREW1".as_ptr(),
            c"SPYPLN1".as_ptr(),
            c"TANYAF1".as_ptr(),
            c"ARMORUP1".as_ptr(),
            c"FIREPO1".as_ptr(),
            c"UNITSPD1".as_ptr(),
            c"MTIMEIN1".as_ptr(),
            c"UNITFUL1".as_ptr(),
            c"UNITREP1".as_ptr(),
            c"40MINR".as_ptr(),
            c"30MINR".as_ptr(),
            c"20MINR".as_ptr(),
            c"10MINR".as_ptr(),
            c"5MINR".as_ptr(),
            c"4MINR".as_ptr(),
            c"3MINR".as_ptr(),
            c"2MINR".as_ptr(),
            c"1MINR".as_ptr(),
            c"TIMERNO1".as_ptr(),
            c"UNITSLD1".as_ptr(),
            c"TIMERGO1".as_ptr(),
            c"TARGRES1".as_ptr(),
            c"TARGFRE1".as_ptr(),
            c"TANYAR1".as_ptr(),
            c"STRUSLD1".as_ptr(),
            c"SOVFORC1".as_ptr(),
            c"SOVEMP1".as_ptr(),
            c"SOVEFAL1".as_ptr(),
            c"OPTERM1".as_ptr(),
            c"OBJRCH1".as_ptr(),
            c"OBJNRCH1".as_ptr(),
            c"OBJMET1".as_ptr(),
            c"MERCR1".as_ptr(),
            c"MERCF1".as_ptr(),
            c"KOSYFRE1".as_ptr(),
            c"FLARE1".as_ptr(),
            c"COMNDOR1".as_ptr(),
            c"COMNDOF1".as_ptr(),
            c"BLDGPRG1".as_ptr(),
            c"ATPREP1".as_ptr(),
            c"ASELECT1".as_ptr(),
            c"APREP1".as_ptr(),
            c"ATLNCH1".as_ptr(),
            c"AFALLEN1".as_ptr(),
            c"AAVAIL1".as_ptr(),
            c"AARRIVE1".as_ptr(),
            c"SAVE1".as_ptr(),
            c"LOAD1".as_ptr(),
        ]
    });
pub static mut CurrentVoice_43: std::cell::LazyCell<VoxType> =
    std::cell::LazyCell::new(|| unsafe { VoxType_VOX_NONE });
pub unsafe fn Speech_Name_44(mut speech: VoxType) -> *const libc::c_char {
    if ((speech as i32) == (VoxType_VOX_NONE as i32)) {
        return (c"none").as_ptr();
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Speech_42))[(speech) as usize]);
}
pub unsafe fn Speak_45(mut voice: VoxType, mut house: *mut HouseClass, mut coord: u32) {
    if ((voice as i32) == (VoxType_VOX_NONE as i32)) {
        return;
    }
    (unsafe { On_Speech_46((voice as i32), house) });
    if (coord != 0) {
        (unsafe { On_Ping_47((house).cast_const(), coord) });
    }
}
pub unsafe fn Speak_AI_48() {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_3)) as i32)
        != (VoxType_VOX_NONE as i32))
    {
        (unsafe {
            On_Speech_46(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_3)) as i32),
                std::ptr::null_mut(),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_3)) = VoxType_VOX_NONE;
    }
}
pub unsafe fn Stop_Speaking_49() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_3)) = VoxType_VOX_NONE;
    (unsafe {
        Stop_Sample_Playing_22(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_4)).as_mut_ptr()
                as *const ::libc::c_void),
        )
    });
}
pub unsafe fn Is_Speaking_50() -> bool {
    (unsafe { Speak_AI_48() });
    if ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Quiet_5)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_7)) as i32) != (0)))
        && ((((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_3)) as i32)
            != (VoxType_VOX_NONE as i32))
            || ((unsafe {
                Is_Sample_Playing_21(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_4)).as_mut_ptr()
                        as *const ::libc::c_void),
                )
            }) != 0))
    {
        return (true);
    }
    return (false);
}
pub static mut Record_51: std::cell::LazyCell<CNC_Audio_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Audio_Record>::default() });
pub static mut CNC_Audio_Sample_52: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16] });
pub static mut Special_0: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { <SpecialClass>::default() });
pub static mut Options_1: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { <GameOptionsClass>::default() });
pub static mut SoundOn_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut Debug_Quiet_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SpeakQueue_3: std::cell::LazyCell<VoxType> =
    std::cell::LazyCell::new(|| unsafe { VoxType_VOX_NONE });
pub static mut CNC_Speech_Buffer_53: std::cell::LazyCell<[[u8; 64]; 2]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 64]; 2] });
pub static mut SpeechBuffer_4: std::cell::LazyCell<[*mut ::libc::c_void; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Speech_Buffer_53))[(0) as usize]
                .as_mut_ptr() as *mut ::libc::c_void),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Speech_Buffer_53))[(1) as usize]
                .as_mut_ptr() as *mut ::libc::c_void),
        ]
    });
pub unsafe fn CNC_Audio_Record_Get_54() -> *const CNC_Audio_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
        as *mut CNC_Audio_Record)
        .cast_const();
}
pub unsafe fn CNC_Audio_Record_Reset_55() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
            as *mut CNC_Audio_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Audio_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
            as *mut CNC_Audio_Record) as *mut ::libc::c_void)
    };
}
pub unsafe fn _makepath_56(
    mut buffer: *mut libc::c_char,
    mut drive: *const libc::c_char,
    mut dir: *const libc::c_char,
    mut fname: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    let mut p: *mut libc::c_char = buffer;
    if (!(drive).is_null()) && ((*drive) != 0) {
        'loop_: while ((*drive) != 0) {
            (*p.postfix_inc()) = (*drive.postfix_inc());
        }
        (*p.postfix_inc()) = (':' as libc::c_char);
    }
    if (!(dir).is_null()) && ((*dir) != 0) {
        'loop_: while ((*dir) != 0) {
            (*p.postfix_inc()) = (*dir.postfix_inc());
        }
        (*p.postfix_inc()) = ('\\' as libc::c_char);
    }
    if !(fname).is_null() {
        'loop_: while ((*fname) != 0) {
            (*p.postfix_inc()) = (*fname.postfix_inc());
        }
    }
    if !(ext).is_null() {
        'loop_: while ((*ext) != 0) {
            (*p.postfix_inc()) = (*ext.postfix_inc());
        }
    }
    (*p) = (0 as libc::c_char);
}
pub unsafe fn stricmp_37(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_57((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_57((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_57((((*a) as u8) as i32)) })
        - (unsafe { tolower_57((((*b) as u8) as i32)) }));
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
            .RetrieveCalls
            .postfix_inc();
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
                        .RetrieveName
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
                strncpy_58(___dest, filename, ___n)
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).RetrieveName
                [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
                (0 as libc::c_char);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Audio_Sample_52)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
pub unsafe fn On_Sound_Effect_40(
    mut sound_index: i32,
    mut variation: i32,
    mut coord: u32,
    mut house: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
        .OnSoundCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).SoundIndex = sound_index;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).Variation = variation;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).Coord = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).SoundHouse = house;
}
pub unsafe fn On_Speech_46(mut speech_index: i32, mut house: *mut HouseClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
        .OnSpeechCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).SpeechIndex = speech_index;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).SpeechHouse =
        (house as *mut ::libc::c_void);
}
pub unsafe fn On_Ping_47(mut player_ptr: *const HouseClass, mut coord: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51))
        .OnPingCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).PingHouse =
        (player_ptr as *mut ::libc::c_void);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_51)).PingCoord = coord;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const SoundType_6);
    std::cell::LazyCell::force(&*&raw const SampleType_7);
    std::cell::LazyCell::force(&*&raw const SoundEffectName_35);
    std::cell::LazyCell::force(&*&raw const Speech_42);
    std::cell::LazyCell::force(&*&raw const CurrentVoice_43);
    std::cell::LazyCell::force(&*&raw const Record_51);
    std::cell::LazyCell::force(&*&raw const CNC_Audio_Sample_52);
    std::cell::LazyCell::force(&*&raw const Special_0);
    std::cell::LazyCell::force(&*&raw const Options_1);
    std::cell::LazyCell::force(&*&raw const SoundOn_2);
    std::cell::LazyCell::force(&*&raw const Debug_Quiet_5);
    std::cell::LazyCell::force(&*&raw const SpeakQueue_3);
    std::cell::LazyCell::force(&*&raw const CNC_Speech_Buffer_53);
    std::cell::LazyCell::force(&*&raw const SpeechBuffer_4);
}
