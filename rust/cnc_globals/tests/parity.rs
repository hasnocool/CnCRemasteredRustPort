//! Parity pins for the shipped `GLOBALS.CPP` definitions: every value here
//! is spelled in the vendor unit (or derived from a shipped enum/ctor), and
//! the same pins live in `cpp/harness/globals_diff.cpp` against the C++
//! half. One sequential test owns all reads and mutations so parallel test
//! threads cannot interleave writes to the shared globals.

use cnc_globals::*;

#[test]
fn shipped_initialisers_and_mutations() {
    // Snapshot shape: 4916 slots, `GLOBALS.CPP` declaration order.
    let snap = snapshot();
    assert_eq!(snap.len(), 4916);

    // Scalar initialisers spelled in the unit.
    assert!(!unsafe { *IsVQ640_38_get() });
    assert_eq!(unsafe { *GameVersion_39_get() }, 0);
    assert_eq!(unsafe { *MTankDistance_101_get() }, 15);
    assert_eq!(unsafe { *CarrierLaunchDelay_103_get() }, 60);
    assert_eq!(unsafe { *NewINIFormat_104_get() }, 0);
    assert_eq!(unsafe { *QuakeInfantryDamage_110_get() }, 25);
    assert_eq!(unsafe { *ScreenWidth_119_get() }, 3072);
    assert_eq!(unsafe { *ScreenHeight_120_get() }, 3072);
    assert!(unsafe { *BreakoutAllowed_142_get() });
    assert!(unsafe { *AllowVoice_148_get() });
    assert_eq!(unsafe { *SpeakQueue_146_get() }, -1); // VOX_NONE
    assert_eq!(unsafe { *Frame_149_get() }, 0);
    assert_eq!(unsafe { *MonoPage_163_get() }, 2); // DMONO_STRESS
    assert_eq!(unsafe { *BuildLevel_181_get() }, 10);
    assert_eq!(unsafe { *Seed_219_get() }, 0);
    assert_eq!(unsafe { *CustomSeed_220_get() }, 0);
    assert_eq!(unsafe { *LastTheater_231_get() }, -1); // THEATER_NONE
    assert_eq!(unsafe { *SpecialDialog_232_get() }, 0); // SDLG_NONE
    assert_eq!(unsafe { *RequiredCD_233_get() }, -1);
    assert_eq!(unsafe { *CurrentCD_234_get() }, -1);
    assert_eq!(unsafe { *LogLevel_236_get() }, 0);
    assert_eq!(unsafe { *UnitBuildPenalty_243_get() }, 100);
    assert_eq!(unsafe { *Hard_Error_Occured_115_get() }, 0);

    // `fixed` damages: `fixed(int)` stores the value in `Whole`, so the raw
    // is `value << 16` (`FIXED.H:96`).
    assert_eq!(
        fixed_raw(unsafe { *QuakeUnitDamage_108_get() }),
        0x0300_0000
    );
    assert_eq!(
        fixed_raw(unsafe { *QuakeBuildingDamage_109_get() }),
        0x0300_0000
    );
    assert_eq!(
        fixed_raw(unsafe { *ChronoTankDuration_112_get() }),
        0x0300_0000
    );
    assert_eq!(fixed_raw(unsafe { *EngineerDamage_113_get() }), 0x0055_0000);
    assert_eq!(
        fixed_raw(unsafe { *EngineerCaptureLevel_114_get() }),
        0x0040_0000
    );

    // Argument-built globals record their arguments.
    let sysmem = unsafe { SysMemPage_117_get() };
    assert_eq!((sysmem.Width, sysmem.Height), (356, 200));
    assert!(sysmem.Ptr.is_null());
    let modex = unsafe { ModeXBuff_121_get() };
    assert_eq!((modex.Width, modex.Height), (0, 0));
    assert!(modex.Ptr.is_null());
    let seen = unsafe { SeenBuff_225_get() };
    assert!(std::ptr::eq(seen.Buffer, unsafe { VisiblePage_223_get() }));
    assert_eq!(
        (seen.X, seen.Y, seen.Width, seen.Height),
        (0, 0, 3072, 3072)
    );
    let hid = unsafe { HidPage_226_get() };
    assert!(std::ptr::eq(hid.Buffer, unsafe { HiddenPage_224_get() }));
    assert_eq!((hid.Width, hid.Height), (3072, 3072));
    assert_eq!(unsafe { TickCount_240_get()._stub }, 0);

    // Palettes: black is RGB(0,0,0), white is RGB(MAX_VALUE x3) = 255.
    let black = unsafe { BlackPalette_200_get() };
    assert_eq!((black.Red, black.Green, black.Blue), (0, 0, 0));
    let white = unsafe { WhitePalette_201_get() };
    assert_eq!((white.Red, white.Green, white.Blue), (255, 255, 255));
    let plain = unsafe { CCPalette_198_get() };
    assert_eq!((plain.Red, plain.Green, plain.Blue), (0, 0, 0));

    // `Ipx`: MAX(sizeof GlobalPacketType, sizeof RemoteFileTransferType),
    // the CommHeader/EventClass-rounded channel size, 160/32 queues,
    // VIRGIN_SOCKET (0x8813) and COMMAND_AND_CONQUER0 (0xaa00).
    let ipx = unsafe { Ipx_218_get() };
    assert_eq!(
        (ipx.Arg1, ipx.Arg2, ipx.Arg3, ipx.Arg4, ipx.Arg5, ipx.Arg6),
        (4, 540, 160, 32, 0x8813, 0xaa00)
    );

    // WindowList/MenuList with RESFACTOR=2 and the wwstd color enum
    // (WHITE=15, BLACK=12, PINK=6, GREY=13, LTGREY=14).
    assert_eq!(window_list(0, 2), Some(640)); // 40*8*RESFACTOR
    assert_eq!(window_list(0, 3), Some(400)); // 200*RESFACTOR
    assert_eq!(window_list(0, 4), Some(15));
    assert_eq!(window_list(0, 5), Some(12));
    assert_eq!(window_list(0, 8), Some(0)); // zero-padded ninth column
    assert_eq!(window_list(2, 5), Some(14));
    assert_eq!(window_list(3, 4), Some(14));
    assert_eq!(window_list(3, 5), Some(13)); // DKGREY == GREY

    // MissionControl: the shipped constructor (`MISSION.CPP:529-541`) on
    // every entry -- MISSION_NONE, the three true flags, Rate ".016"
    // (16 * 65536 / 1000 = 1048).
    let mc = unsafe { MissionControl_129_get() };
    assert_eq!(mc.len(), 23);
    for entry in mc.iter() {
        assert_eq!(entry.Mission, -1);
        assert!(!entry.IsNoThreat);
        assert!(!entry.IsZombie);
        assert!(entry.IsRecruitable);
        assert!(!entry.IsParalyzed);
        assert!(entry.IsRetaliate);
        assert!(entry.IsScatter);
        assert_eq!(fixed_raw(entry.Rate), 1048);
        assert_eq!(fixed_raw(entry.AARate), 1048);
    }

    // Null pointers, zero counters, zero staging buffer.
    assert!(unsafe { *WWMouse_116_get() }.is_null());
    assert!(unsafe { *Keyboard_134_get() }.is_null());
    assert!(unsafe { *PlayerPtr_197_get() }.is_null());
    assert!(unsafe { *TheaterData_164_get() }.is_null());
    assert!(unsafe { TutorialText_130_get().iter().all(|p| p.is_null()) });
    assert!(unsafe { NameOverride_127_get().iter().all(|p| p.is_null()) });
    assert_eq!(unsafe { Aircraft_62_get().ActiveCount }, 0);
    assert_eq!(unsafe { OutList_204_get().ActiveCount }, 0);
    assert_eq!(unsafe { DoList_205_get().ActiveCount }, 0);
    let staging = unsafe { _staging_buffer_95_get() };
    assert_eq!(staging.len(), 32000);
    assert!(staging.iter().all(|b| *b == 0));
    assert!(unsafe { LogLevelTime_237_get().iter().all(|t| *t == 0) });

    // Mutation round-trip through the safe API.
    set_frame(12345);
    assert_eq!(frame(), 12345);
    set_seed(-7);
    assert_eq!(seed(), -7);
    set_debug_cheat(true);
    assert!(debug_cheat());
    set_speak_queue(3);
    assert_eq!(speak_queue(), 3);
    assert!(set_window_list(2, 3, 999));
    assert_eq!(window_list(2, 3), Some(999));
    assert!(set_team_speed(3, 4, 2));
    assert_eq!(team_speed(3, 4), Some(2));
    let mutated = snapshot();
    assert_eq!(mutated.len(), 4916);
    // (Frame and the other mutated slots are pinned via the named
    // getters above; the staging length slot is the third from the end.)
    assert_eq!(mutated[4913], 32000); // staging length slot (last segment)
}

#[test]
fn out_of_range_accessors() {
    assert_eq!(window_list(9, 0), None);
    assert_eq!(window_list(0, 9), None);
    assert!(!set_window_list(9, 0, 1));
    assert_eq!(team_speed(20, 0), None);
    assert_eq!(team_speed(0, 10), None);
    assert!(!set_team_speed(20, 0, 1));
}
