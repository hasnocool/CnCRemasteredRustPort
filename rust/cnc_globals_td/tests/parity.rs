//! Parity pins for the shipped `GLOBALS.CPP` definitions: every value here
//! is spelled in the vendor unit (or derived from a shipped enum/ctor), and
//! the same pins live in `cpp/harness/globals_td_diff.cpp` against the C++
//! half. One sequential test owns all reads and mutations so parallel test
//! threads cannot interleave writes to the shared globals.

use cnc_globals_td::*;
use std::ffi::{c_char, CStr};

#[test]
fn shipped_initialisers_and_mutations() {
    // Snapshot shape: 683 slots, `GLOBALS.CPP` declaration order.
    let snap = snapshot();
    assert_eq!(snap.len(), 683);

    // Scalar initialisers spelled in the unit.
    assert_eq!(unsafe { *ScreenWidth_232_get() }, 1536);
    assert_eq!(unsafe { *ScreenHeight_233_get() }, 1536);
    assert!(unsafe { *BreakoutAllowed_42_get() });
    assert!(unsafe { *SlowPalette_44_get() });
    assert!(unsafe { *AllowVoice_59_get() });
    assert!(unsafe { *GameInFocus_75_get() });
    assert!(!unsafe { *TempleIoned_72_get() });
    assert!(!unsafe { *SpecialFlag_101_get() });
    assert!(unsafe { *NetProtect_192_get() });
    assert!(!unsafe { *NetStealth_191_get() });
    assert!(!unsafe { *NetOpen_193_get() });
    assert!(!unsafe { *IsV107_37_get() });
    assert_eq!(unsafe { *SpeakQueue_57_get() }, -1); // VOX_NONE
    assert_eq!(unsafe { *Frame_63_get() }, 0);
    assert_eq!(unsafe { *BuildLevel_102_get() }, 3);
    assert_eq!(unsafe { *Seed_201_get() }, 0);
    assert_eq!(unsafe { *CustomSeed_203_get() }, 0);
    assert_eq!(unsafe { *LastTheater_241_get() }, -1); // THEATER_NONE
    assert_eq!(unsafe { *SpecialDialog_220_get() }, 0); // SDLG_NONE
    assert_eq!(unsafe { *TransitTheme_55_get() }, -1); // THEME_NONE
    assert_eq!(unsafe { *GameToPlay_129_get() }, 0); // GAME_NORMAL
    assert_eq!(unsafe { *RequiredCD_225_get() }, -1);
    assert_eq!(unsafe { *MPlayerMax_145_get() }, 6);
    assert_eq!(unsafe { *MPlayerUnitCount_157_get() }, 10);
    assert_eq!(unsafe { *MPlayerMaxAhead_160_get() }, 3);
    assert_eq!(unsafe { *TrapFrame_179_get() }, 0x7fff_ffff);
    assert_eq!(unsafe { *TrapObjType_180_get() }, 0); // RTTI_NONE
    assert_eq!(unsafe { *MetaSize_200_get() }, 540);
    assert_eq!(unsafe { *AreThingiesEnabled_227_get() }, 0);
    assert_eq!(unsafe { *InMovie_237_get() }, 0); // FALSE

    // PATCH block: OverridePath is "." zero-padded to 128.
    let path = unsafe { OverridePath_38_get() };
    assert_eq!(path[0], b'.' as c_char);
    assert!(path[1..].iter().all(|b| *b == 0));

    // Argument-built globals record their arguments.
    let sysmem = unsafe { SysMemPage_211_get() };
    assert_eq!((sysmem.Width, sysmem.Height), (768, 200));
    assert!(sysmem.Ptr.is_null());
    let seen = unsafe { SeenBuff_208_get() };
    assert!(std::ptr::eq(seen.Buffer, unsafe { VisiblePage_206_get() }));
    assert_eq!(
        (seen.X, seen.Y, seen.Width, seen.Height),
        (0, 0, 1536, 1536)
    );
    let hid = unsafe { HidPage_210_get() };
    assert!(std::ptr::eq(hid.Buffer, unsafe { HiddenPage_207_get() }));
    assert_eq!((hid.Width, hid.Height), (1536, 1536));
    let record = unsafe { RecordFile_131_get() };
    assert!(!record.Name.is_null());
    assert_eq!(
        unsafe { CStr::from_ptr(record.Name) }.to_str().unwrap(),
        "RECORD.BIN"
    );
    let timer = unsafe { FrameTimer_213_get() };
    assert_eq!(timer.TimerType, 0); // BT_SYSTEM
    assert_eq!((timer.SetValue, timer.On), (0, 0));
    let crate_timer = unsafe { CrateTimer_61_get() };
    assert_eq!((crate_timer.Started, crate_timer.DelayTime), (0, 0));

    // `Ipx`: sizeof GlobalPacketType, the CommHeader/EventClass-rounded
    // channel size, 10/8 queues, VIRGIN_SOCKET (0x8813) and
    // COMMAND_AND_CONQUER (0xaa01).
    let ipx = unsafe { Ipx_186_get() };
    assert_eq!(
        (ipx.Arg1, ipx.Arg2, ipx.Arg3, ipx.Arg4, ipx.Arg5, ipx.Arg6),
        (4, 540, 10, 8, 0x8813, 0xaa01)
    );

    // WindowList/MenuList with the wwstd color enum
    // (WHITE=15, BLACK=12, PINK=6, GREY=13, LTGREY=14).
    assert_eq!(window_list(0, 2), Some(40));
    assert_eq!(window_list(0, 3), Some(200));
    assert_eq!(window_list(0, 4), Some(15));
    assert_eq!(window_list(0, 5), Some(12));
    assert_eq!(window_list(2, 5), Some(14));
    assert_eq!(window_list(3, 2), Some(16));
    assert_eq!(window_list(3, 3), Some(42));
    assert_eq!(window_list(3, 4), Some(14));
    assert_eq!(window_list(3, 5), Some(13)); // DKGREY == GREY
    let menu = unsafe { MenuList_205_get() };
    assert_eq!(menu[0], [1, 3, 12, 3, 0, 15, 6, 0]);

    // Multiplayer colour tables: GColors spelled numerically, TColors
    // through CCPaletteType (YELLOW=5, RED=8, CYAN=2, PURPLE=1, GREEN=3,
    // LTBLUE=10).
    let gcolors = unsafe { MPlayerGColors_140_get() };
    assert_eq!(*gcolors, [5, 127, 135, 26, 4, 202]);
    let tcolors = unsafe { MPlayerTColors_141_get() };
    assert_eq!(*tcolors, [5, 8, 2, 1, 3, 10]);

    // Packet-name tables: 12 global names, 108 serial names ending in
    // LAST_COMMAND.
    let global_names = unsafe { GlobalPacketNames_177_get() };
    assert_eq!(global_names.len(), 12);
    assert!(!global_names[0].is_null());
    assert_eq!(
        unsafe { CStr::from_ptr(global_names[0]) }.to_str().unwrap(),
        "Game?"
    );
    let serial_names = unsafe { SerialPacketNames_178_get() };
    assert_eq!(serial_names.len(), 108);
    assert!(!serial_names[107].is_null());
    assert_eq!(
        unsafe { CStr::from_ptr(serial_names[107]) }
            .to_str()
            .unwrap(),
        "LAST_COMMAND"
    );

    // Null pointers, zero counters, zero arrays.
    assert!(unsafe { *WWMouse_234_get() }.is_null());
    assert!(unsafe { *PlayerPtr_117_get() }.is_null());
    assert!(unsafe { *TheaterData_76_get() }.is_null());
    assert!(unsafe { *WindowsTimer_228_get() }.is_null());
    assert!(unsafe { *MetaPacket_199_get() }.is_null());
    assert!(unsafe { *TrapCell_184_get() }.is_null());
    assert!(unsafe { *SpeechBuffer_68_get() }.is_null());
    assert_eq!(unsafe { Units_22_get().ActiveCount }, 0);
    assert_eq!(unsafe { OutList_123_get().ActiveCount }, 0);
    assert_eq!(unsafe { DoList_124_get().ActiveCount }, 0);
    assert_eq!(unsafe { MonoArray_73_get().len() }, 16);
    assert_eq!(unsafe { HouseTriggers_126_get().len() }, 10);
    assert!(unsafe { Waypoint_127_get().iter().all(|c| *c == 0) });
    assert!(unsafe { Views_56_get().iter().all(|c| *c == 0) });
    assert!(unsafe { GlobalPacketNames_177_get().iter().all(|p| !p.is_null()) });

    // Mutation round-trip through the safe API.
    set_frame(12345);
    assert_eq!(frame(), 12345);
    set_seed(-7);
    assert_eq!(seed(), -7);
    set_debug_cheat(true);
    assert!(debug_cheat());
    set_speak_queue(3);
    assert_eq!(speak_queue(), 3);
    set_build_level(4);
    assert_eq!(build_level(), 4);
    set_is_v107(true);
    assert!(is_v107());
    assert!(set_window_list(2, 3, 999));
    assert_eq!(window_list(2, 3), Some(999));
    assert!(set_mplayer_gcolor(1, 42));
    assert_eq!(mplayer_gcolor(1), Some(42));
    let mutated = snapshot();
    assert_eq!(mutated.len(), 683);
}

#[test]
fn out_of_range_accessors() {
    assert_eq!(window_list(8, 0), None);
    assert_eq!(window_list(0, 8), None);
    assert!(!set_window_list(8, 0, 1));
    assert_eq!(mplayer_gcolor(6), None);
    assert!(!set_mplayer_gcolor(6, 1));
}
