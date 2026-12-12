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
pub unsafe fn ABS_0(mut a: i32) -> i32 {
    return if ((a) < (0)) { -a } else { a };
}
pub type VocType = libc::c_char;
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
pub const VoxType_VOX_DEAD_GDI: VoxType = 7;
pub const VoxType_VOX_DEAD_NOD: VoxType = 8;
pub const VoxType_VOX_DEAD_CIV: VoxType = 9;
pub const VoxType_VOX_NO_CASH: VoxType = 10;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 11;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 12;
pub const VoxType_VOX_CANCELED: VoxType = 13;
pub const VoxType_VOX_BUILDING: VoxType = 14;
pub const VoxType_VOX_LOW_POWER: VoxType = 15;
pub const VoxType_VOX_NO_POWER: VoxType = 16;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 17;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 18;
pub const VoxType_VOX_INCOMING_MISSILE: VoxType = 19;
pub const VoxType_VOX_ENEMY_PLANES: VoxType = 20;
pub const VoxType_VOX_INCOMING_NUKE: VoxType = 21;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 22;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 23;
pub const VoxType_VOX_NOD_CAPTURED: VoxType = 24;
pub const VoxType_VOX_GDI_CAPTURED: VoxType = 25;
pub const VoxType_VOX_ION_CHARGING: VoxType = 26;
pub const VoxType_VOX_ION_READY: VoxType = 27;
pub const VoxType_VOX_NUKE_AVAILABLE: VoxType = 28;
pub const VoxType_VOX_NUKE_LAUNCHED: VoxType = 29;
pub const VoxType_VOX_UNIT_LOST: VoxType = 30;
pub const VoxType_VOX_STRUCTURE_LOST: VoxType = 31;
pub const VoxType_VOX_NEED_HARVESTER: VoxType = 32;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 33;
pub const VoxType_VOX_AIRSTRIKE_READY: VoxType = 34;
pub const VoxType_VOX_NOT_READY: VoxType = 35;
pub const VoxType_VOX_TRANSPORT_SIGHTED: VoxType = 36;
pub const VoxType_VOX_TRANSPORT_LOADED: VoxType = 37;
pub const VoxType_VOX_PREPARE: VoxType = 38;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 39;
pub const VoxType_VOX_SUSPENDED: VoxType = 40;
pub const VoxType_VOX_REPAIRING: VoxType = 41;
pub const VoxType_VOX_ENEMY_STRUCTURE: VoxType = 42;
pub const VoxType_VOX_GDI_STRUCTURE: VoxType = 43;
pub const VoxType_VOX_NOD_STRUCTURE: VoxType = 44;
pub const VoxType_VOX_ENEMY_UNIT: VoxType = 45;
pub const VoxType_VOX_COUNT: VoxType = 46;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type VolType = u8;
pub const VolType_VOL_OFF: VolType = 0;
pub const VolType_VOL_0: VolType = 0;
pub const VolType_VOL_1: VolType = 25;
pub const VolType_VOL_2: VolType = 50;
pub const VolType_VOL_3: VolType = 76;
pub const VolType_VOL_4: VolType = 102;
pub const VolType_VOL_5: VolType = 128;
pub const VolType_VOL_6: VolType = 154;
pub const VolType_VOL_7: VolType = 180;
pub const VolType_VOL_8: VolType = 204;
pub const VolType_VOL_9: VolType = 230;
pub const VolType_VOL_10: VolType = 255;
pub const VolType_VOL_FULL: VolType = 255;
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
    pub OnSpeechCalls: i32,
    pub SpeechIndex: i32,
    pub SpeechHouse: *mut ::libc::c_void,
    pub OnPingCalls: i32,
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
                OnSpeechCalls: 0_i32,
                SpeechIndex: 0_i32,
                SpeechHouse: std::ptr::null_mut(),
                OnPingCalls: 0_i32,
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
pub const ContextType_IN_JUV: ContextType = 1;
pub const ContextType_IN_VAR: ContextType = 2;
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
pub static mut SoundEffectName_35: std::cell::LazyCell<[SoundEffectNameStruct; 109]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            SoundEffectNameStruct {
                Name: c"BOMBIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CMON1".as_ptr(),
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
                Name: c"LAUGH1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"LEFTY1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NOPRBLM1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"ONIT1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"RAMYELL1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"ROKROLL1".as_ptr(),
                Priority: 20,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"TUFFGUY1".as_ptr(),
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
                Name: c"2DANGR1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"ACKNO".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"AFFIRM1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"AWAIT1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"MOVOUT1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"NEGATV1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"NOPROB".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"READY".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"REPORT1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"RITAWAY".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"ROGER".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"UGOTIT".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"UNIT1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"VEHIC1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"YESSIR1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_VAR,
            },
            SoundEffectNameStruct {
                Name: c"BAZOOK1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"BOMB1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"BUTTON".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"COMCNTR1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"CONSTRU2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"CRUMBLE".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"FLAMER2".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"GUN18".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"GUN19".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"GUN20".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"GUN5".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"GUN8".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"GUNCLIP1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"HVYDOOR1".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"HVYGUN10".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"ION1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"MGUN11".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"MGUN2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"NUKEMISL".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"NUKEXPLO".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"OBELRAY1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"OBELPOWR".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"POWRDN1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"RAMGUN2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"ROCKET1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"ROCKET2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"SAMMOTR2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"SCOLD2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"SIDBAR1C".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"SIDBAR2C".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"SQUISH2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TNKFIRE2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TNKFIRE3".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TNKFIRE4".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TNKFIRE6".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TONE15".as_ptr(),
                Priority: 0,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TONE16".as_ptr(),
                Priority: 0,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TONE2".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TONE5".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TOSS".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TRANS1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TREEBRN1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"TURRFIR5".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"XPLOBIG4".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"XPLOBIG6".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"XPLOBIG7".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"XPLODE".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"XPLOS".as_ptr(),
                Priority: 4,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"XPLOSML2".as_ptr(),
                Priority: 5,
                Where: ContextType_IN_JUV,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL3".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL4".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL5".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL6".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL7".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL10".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL11".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"NUYELL12".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"YELL1".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MYES1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MCOMND1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MHELLO1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MHMMM1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MPLAN3".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MCOURSE1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MYESYES1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MTIBER1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"MTHANKS1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"CASHTURN".as_ptr(),
                Priority: 1,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BLEEP2".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DINOMOUT".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DINOYES".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DINOATK1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"DINODIE1".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
            SoundEffectNameStruct {
                Name: c"BEACON".as_ptr(),
                Priority: 10,
                Where: ContextType_IN_NOVAR,
            },
        ]
    });
pub unsafe fn Sound_Effect_36(mut voc: VocType, mut coord: u32, mut variation: i32) {
    (unsafe { On_Sound_Effect_37((voc as i32), variation, coord) });
}
pub unsafe fn Sound_Effect_38(
    mut voc: VocType,
    mut volume: VolType,
    mut variation: i32,
    mut pan_value: i16,
) -> i32 {
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    if (((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Options_2)).Volume != 0))
        || ((voc as i32) == (VocType_VOC_NONE as i32)))
        || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundOn_3)) != 0)))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_7)) as i32)
            == (Sample_Type_SAMPLE_NONE as i32))
    {
        return (-1_i32);
    }
    let mut ext: *const libc::c_char = c".AUD".as_ptr();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_1)).IsJuvenile != 0)
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_35))[(voc) as usize]
            .Where as i32)
            == (ContextType_IN_JUV as i32))
    {
        ext = c".JUV".as_ptr();
    } else {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_35))[(voc) as usize]
            .Where as i32)
            == (ContextType_IN_VAR as i32))
        {
            if ((variation) < (0)) {
                if (((unsafe { ABS_0(variation) }) % (2)) != 0) {
                    ext = c".V00".as_ptr();
                } else {
                    ext = c".V02".as_ptr();
                }
            } else {
                if (((variation) % (2)) != 0) {
                    ext = c".V01".as_ptr();
                } else {
                    ext = c".V03".as_ptr();
                }
            }
        }
    }
    (unsafe {
        _makepath_39(
            name.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_35))[(voc) as usize]
                .Name,
            ext,
        )
    });
    let mut ptr: *const ::libc::c_void =
        (unsafe { MixFileClass::Retrieve((name.as_mut_ptr()).cast_const()) });
    if !(ptr).is_null() {
        return (unsafe {
            let _priority: i32 = ((unsafe {
                Fixed_To_Cardinal_8(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundEffectName_35))
                        [(voc) as usize]
                        .Priority as u32),
                    ((volume as i32) as u32),
                )
            }) as i32);
            let _volume: i32 = (volume as i32);
            Play_Sample_23(ptr, _priority, _volume, pan_value)
        });
    }
    return (-1_i32);
}
pub static mut Speech_40: std::cell::LazyCell<[*const libc::c_char; 46]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"ACCOM1".as_ptr(),
            c"FAIL1".as_ptr(),
            c"BLDG1".as_ptr(),
            c"CONSTRU1".as_ptr(),
            c"UNITREDY".as_ptr(),
            c"NEWOPT1".as_ptr(),
            c"DEPLOY1".as_ptr(),
            c"GDIDEAD1".as_ptr(),
            c"NODDEAD1".as_ptr(),
            c"CIVDEAD1".as_ptr(),
            c"NOCASH1".as_ptr(),
            c"BATLCON1".as_ptr(),
            c"REINFOR1".as_ptr(),
            c"CANCEL1".as_ptr(),
            c"BLDGING1".as_ptr(),
            c"LOPOWER1".as_ptr(),
            c"NOPOWER1".as_ptr(),
            c"MOCASH1".as_ptr(),
            c"BASEATK1".as_ptr(),
            c"INCOME1".as_ptr(),
            c"ENEMYA".as_ptr(),
            c"NUKE1".as_ptr(),
            c"NOBUILD1".as_ptr(),
            c"PRIBLDG1".as_ptr(),
            c"NODCAPT1".as_ptr(),
            c"GDICAPT1".as_ptr(),
            c"IONCHRG1".as_ptr(),
            c"IONREDY1".as_ptr(),
            c"NUKAVAIL".as_ptr(),
            c"NUKLNCH1".as_ptr(),
            c"UNITLOST".as_ptr(),
            c"STRCLOST".as_ptr(),
            c"NEEDHARV".as_ptr(),
            c"SELECT1".as_ptr(),
            c"AIRREDY1".as_ptr(),
            c"NOREDY1".as_ptr(),
            c"TRANSSEE".as_ptr(),
            c"TRANLOAD".as_ptr(),
            c"ENMYAPP1".as_ptr(),
            c"SILOS1".as_ptr(),
            c"ONHOLD1".as_ptr(),
            c"REPAIR1".as_ptr(),
            c"ESTRUCX".as_ptr(),
            c"GSTRUC1".as_ptr(),
            c"NSTRUC1".as_ptr(),
            c"ENMYUNIT".as_ptr(),
        ]
    });
pub static mut CurrentVoice_41: std::cell::LazyCell<VoxType> =
    std::cell::LazyCell::new(|| unsafe { VoxType_VOX_NONE });
pub unsafe fn Speak_42(mut voice: VoxType, mut house: *mut HouseClass, mut coord: u32) {
    if ((voice as i32) == (VoxType_VOX_NONE as i32)) {
        return;
    }
    (unsafe { On_Speech_43((voice as i32), house) });
    if (coord != 0) {
        (unsafe { On_Ping_44((house).cast_const(), coord) });
    }
}
pub unsafe fn Speak_AI_45() {}
pub unsafe fn Stop_Speaking_46() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_4)) = VoxType_VOX_NONE;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_7)) as i32) != (0)) {
        (unsafe {
            Stop_Sample_Playing_22(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_5)).cast_const(),
            )
        });
    }
}
pub unsafe fn Is_Speaking_47() -> bool {
    (unsafe { Speak_AI_45() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut SampleType_7)) as i32) != (0))
        && ((((*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakQueue_4)) as i32)
            != (VoxType_VOX_NONE as i32))
            || ((unsafe {
                Is_Sample_Playing_21(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeechBuffer_5)).cast_const(),
                )
            }) != 0))
    {
        return (true);
    }
    return (false);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub static mut Record_48: std::cell::LazyCell<CNC_Audio_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Audio_Record>::default() });
pub static mut CNC_Audio_Sample_49: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16] });
pub static mut Special_1: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe { <SpecialClass>::default() });
pub static mut Options_2: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe { <GameOptionsClass>::default() });
pub static mut SoundOn_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut SpeakQueue_4: std::cell::LazyCell<VoxType> =
    std::cell::LazyCell::new(|| unsafe { VoxType_VOX_NONE });
pub static mut CNC_Speech_Buffer_50: std::cell::LazyCell<[u8; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 64] });
pub static mut SpeechBuffer_5: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Speech_Buffer_50)).as_mut_ptr()
            as *mut ::libc::c_void)
    });
pub unsafe fn CNC_Audio_Record_Get_51() -> *const CNC_Audio_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
        as *mut CNC_Audio_Record)
        .cast_const();
}
pub unsafe fn CNC_Audio_Record_Reset_52() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
            as *mut CNC_Audio_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Audio_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
            as *mut CNC_Audio_Record) as *mut ::libc::c_void)
    };
}
pub unsafe fn _makepath_39(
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
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
            .RetrieveCalls
            .postfix_inc();
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
                        .RetrieveName
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
                strncpy_53(___dest, filename, ___n)
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).RetrieveName
                [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
                (0 as libc::c_char);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Audio_Sample_49)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
pub unsafe fn On_Sound_Effect_37(mut sound_index: i32, mut variation: i32, mut coord: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
        .OnSoundCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).SoundIndex = sound_index;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).Variation = variation;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).Coord = coord;
}
pub unsafe fn On_Speech_43(mut speech_index: i32, mut house: *mut HouseClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
        .OnSpeechCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).SpeechIndex = speech_index;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).SpeechHouse =
        (house as *mut ::libc::c_void);
}
pub unsafe fn On_Ping_44(mut player_ptr: *const HouseClass, mut coord: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48))
        .OnPingCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_48)).PingCoord = coord;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const SoundType_6);
    std::cell::LazyCell::force(&*&raw const SampleType_7);
    std::cell::LazyCell::force(&*&raw const SoundEffectName_35);
    std::cell::LazyCell::force(&*&raw const Speech_40);
    std::cell::LazyCell::force(&*&raw const CurrentVoice_41);
    std::cell::LazyCell::force(&*&raw const Record_48);
    std::cell::LazyCell::force(&*&raw const CNC_Audio_Sample_49);
    std::cell::LazyCell::force(&*&raw const Special_1);
    std::cell::LazyCell::force(&*&raw const Options_2);
    std::cell::LazyCell::force(&*&raw const SoundOn_3);
    std::cell::LazyCell::force(&*&raw const SpeakQueue_4);
    std::cell::LazyCell::force(&*&raw const CNC_Speech_Buffer_50);
    std::cell::LazyCell::force(&*&raw const SpeechBuffer_5);
}
