//! The C ABI and the differential-harness snapshot.
//!
//! The snapshot flattens the whole live set in `GLOBALS.CPP` declaration
//! order; `cpp/harness/globals_td_diff.cpp` builds the identical array on
//! the C++ side and the harness compares element by element. Booleans and
//! pointer-null flags are `0`/`1`, enums are their shipped integer values,
//! pointer slots record nullness only (addresses differ across sides by
//! construction), char arrays record a `(len, byte-sum, nonzero-count)`
//! summary, and the class globals record the fields their stub
//! constructors write.

use std::ffi::{c_char, c_void};

use crate::*;

/// One `i64` per snapshot slot (see the module doc: 683).
pub const SNAPSHOT_LEN: usize = 683;

fn push_bool(values: &mut Vec<i64>, value: bool) {
    values.push(value as i64);
}

fn push_ptr<T>(values: &mut Vec<i64>, value: *const T) {
    values.push((!value.is_null()) as i64);
}

/// `(len, unsigned byte sum, nonzero count)` for a char-array slot.
fn push_summary(values: &mut Vec<i64>, bytes: impl Iterator<Item = i64>) {
    let mut len: i64 = 0;
    let mut sum: i64 = 0;
    let mut nonzero: i64 = 0;
    for byte in bytes {
        len += 1;
        sum += (byte as u8) as i64;
        if byte != 0 {
            nonzero += 1;
        }
    }
    values.push(len);
    values.push(sum);
    values.push(nonzero);
}

fn push_buffer(values: &mut Vec<i64>, buffer: &GraphicBufferClass) {
    values.push(buffer.Width as i64);
    values.push(buffer.Height as i64);
    push_ptr(values, buffer.Ptr);
}

fn push_viewport(values: &mut Vec<i64>, viewport: &GraphicViewPortClass) {
    push_ptr(values, viewport.Buffer);
    values.push(viewport.X as i64);
    values.push(viewport.Y as i64);
    values.push(viewport.Width as i64);
    values.push(viewport.Height as i64);
}

fn push_countdown(values: &mut Vec<i64>, timer: &CountDownTimerClass) {
    values.push(timer.TimerType as i64);
    values.push(timer.SetValue as i64);
    values.push(timer.On as i64);
}

/// The whole live set, `GLOBALS.CPP` declaration order.
pub fn snapshot_values() -> Vec<i64> {
    let mut v: Vec<i64> = Vec::with_capacity(SNAPSHOT_LEN);
    unsafe {
        push_bool(&mut v, *Debug_Quiet_2_get());
        push_bool(&mut v, *Debug_Cheat_3_get());
        push_bool(&mut v, *Debug_Remap_4_get());
        push_bool(&mut v, *Debug_Icon_5_get());
        push_bool(&mut v, *Debug_Flag_6_get());
        push_bool(&mut v, *Debug_Lose_7_get());
        push_bool(&mut v, *Debug_Win_8_get());
        push_bool(&mut v, *Debug_Map_9_get());
        push_bool(&mut v, *Debug_Passable_10_get());
        push_bool(&mut v, *Debug_Unshroud_11_get());
        push_bool(&mut v, *Debug_Threat_12_get());
        push_bool(&mut v, *Debug_Find_Path_13_get());
        push_bool(&mut v, *Debug_Check_Map_14_get());
        push_bool(&mut v, *Debug_Playtest_15_get());
        v.push(*In_Debugger_16_get() as i64);
        push_bool(&mut v, *Debug_Heap_Dump_17_get());
        push_bool(&mut v, *Debug_Smart_Print_18_get());
        push_bool(&mut v, *Debug_Trap_Check_Heap_19_get());
        push_bool(&mut v, *Debug_Instant_Build_20_get());
        push_bool(&mut v, *Debug_Force_Crash_21_get());

        v.push(Units_22_get().ActiveCount as i64);
        v.push(Factories_23_get().ActiveCount as i64);
        v.push(Terrains_24_get().ActiveCount as i64);
        v.push(Templates_25_get().ActiveCount as i64);
        v.push(Smudges_26_get().ActiveCount as i64);
        v.push(Overlays_27_get().ActiveCount as i64);
        v.push(Infantry_28_get().ActiveCount as i64);
        v.push(Bullets_29_get().ActiveCount as i64);
        v.push(Buildings_30_get().ActiveCount as i64);
        v.push(Anims_31_get().ActiveCount as i64);
        v.push(Aircraft_32_get().ActiveCount as i64);
        v.push(Triggers_33_get().ActiveCount as i64);
        v.push(TeamTypes_34_get().ActiveCount as i64);
        v.push(Teams_35_get().ActiveCount as i64);
        v.push(Houses_36_get().ActiveCount as i64);

        push_bool(&mut v, *IsV107_37_get());
        push_summary(&mut v, OverridePath_38_get().iter().map(|b| *b as i64));

        v.push(CurrentObject_39_get()._stub as i64);
        push_summary(&mut v, VersionText_40_get().iter().map(|b| *b as i64));

        v.push(*PreserveVQAScreen_41_get() as i64);
        push_bool(&mut v, *BreakoutAllowed_42_get());
        push_bool(&mut v, *Brokeout_43_get());
        push_bool(&mut v, *SlowPalette_44_get());

        push_summary(&mut v, IntroMovie_45_get().iter().map(|b| *b as i64));
        push_summary(&mut v, BriefMovie_46_get().iter().map(|b| *b as i64));
        push_summary(&mut v, WinMovie_47_get().iter().map(|b| *b as i64));
        push_summary(&mut v, WinMovie2_48_get().iter().map(|b| *b as i64));
        push_summary(&mut v, WinMovie3_49_get().iter().map(|b| *b as i64));
        push_summary(&mut v, WinMovie4_50_get().iter().map(|b| *b as i64));
        push_summary(&mut v, LoseMovie_51_get().iter().map(|b| *b as i64));
        push_summary(&mut v, ActionMovie_52_get().iter().map(|b| *b as i64));
        push_summary(&mut v, MovieThemeName_53_get().iter().map(|b| *b as i64));
        push_summary(&mut v, BriefingText_54_get().iter().map(|b| *b as i64));

        v.push(*TransitTheme_55_get() as i64);
        for cell in Views_56_get().iter() {
            v.push(*cell as i64);
        }
        v.push(*SpeakQueue_57_get() as i64);
        push_bool(&mut v, *ScoresPresent_58_get());
        push_bool(&mut v, *AllowVoice_59_get());

        v.push(*CrateCount_60_get() as i64);
        v.push(CrateTimer_61_get().Started as i64);
        v.push(CrateTimer_61_get().DelayTime as i64);
        push_bool(&mut v, *CrateMaker_62_get());

        v.push(*Frame_63_get() as i64);
        push_bool(&mut v, *PlayerWins_64_get());
        push_bool(&mut v, *PlayerLoses_65_get());
        push_bool(&mut v, *PlayerRestarts_66_get());
        push_bool(&mut v, *PlayerAborts_67_get());

        push_ptr(&mut v, *SpeechBuffer_68_get());
        v.push(*SpareTicks_69_get() as i64);
        v.push(*EndCountDown_70_get() as i64);
        v.push(*SabotagedType_71_get() as i64);
        push_bool(&mut v, *TempleIoned_72_get());

        for mono in MonoArray_73_get().iter() {
            v.push(mono._stub as i64);
        }
        v.push(*MonoPage_74_get() as i64);

        push_bool(&mut v, *GameInFocus_75_get());
        push_ptr(&mut v, *TheaterData_76_get());
        push_ptr(&mut v, *TheaterIcons_77_get());
        push_ptr(&mut v, *LowTheaterData_78_get());
        push_ptr(&mut v, *MoviesMix_79_get());
        push_ptr(&mut v, *GeneralMix_80_get());
        push_ptr(&mut v, *ScoreMix_81_get());

        v.push(Options_82_get()._stub as i64);
        v.push(Logic_83_get()._stub as i64);
        v.push(Theme_84_get()._stub as i64);
        v.push(Map_85_get()._stub as i64);
        v.push(Score_86_get()._stub as i64);
        v.push(CreditDisplay_87_get()._stub as i64);
        for flag in TutorFlags_88_get().iter() {
            v.push(*flag as i64);
        }
        v.push(Special_89_get()._stub as i64);
        v.push(Rule_90_get()._stub as i64);

        v.push(*Whom_91_get() as i64);
        v.push(*Scenario_92_get() as i64);
        v.push(*ScenPlayer_93_get() as i64);
        v.push(*ScenDir_94_get() as i64);
        v.push(*ScenVar_95_get() as i64);
        push_summary(&mut v, ScenarioName_96_get().iter().map(|b| *b as i64));
        v.push(*CarryOverMoney_97_get() as i64);
        v.push(*CarryOverPercent_98_get() as i64);
        v.push(*CarryOverCap_99_get() as i64);
        v.push(*ScenarioInit_100_get() as i64);
        push_bool(&mut v, *SpecialFlag_101_get());

        v.push(*BuildLevel_102_get() as i64);
        v.push(*ScenarioCRC_103_get() as i64);
        push_ptr(&mut v, *SystemStrings_104_get());
        push_bool(&mut v, *GameActive_105_get());
        v.push(*LParam_106_get() as i64);

        push_ptr(&mut v, *Green12FontPtr_107_get());
        push_ptr(&mut v, *Green12GradFontPtr_108_get());
        push_ptr(&mut v, *MapFontPtr_109_get());
        push_ptr(&mut v, *Font3Ptr_110_get());
        push_ptr(&mut v, *Font6Ptr_111_get());
        push_ptr(&mut v, *Font8Ptr_112_get());
        push_ptr(&mut v, *FontLEDPtr_113_get());
        push_ptr(&mut v, *VCRFontPtr_114_get());
        push_ptr(&mut v, *ScoreFontPtr_115_get());
        push_ptr(&mut v, *GradFont6Ptr_116_get());

        push_ptr(&mut v, *PlayerPtr_117_get());
        push_ptr(&mut v, *GamePalette_118_get());
        push_ptr(&mut v, *BlackPalette_119_get());
        push_ptr(&mut v, *WhitePalette_120_get());
        push_ptr(&mut v, *OriginalPalette_121_get());
        push_ptr(&mut v, *Palette_122_get());

        v.push(OutList_123_get().ActiveCount as i64);
        v.push(DoList_124_get().ActiveCount as i64);
        v.push(CellTriggers_125_get().ActiveCount as i64);
        for vec in HouseTriggers_126_get().iter() {
            v.push(vec.ActiveCount as i64);
        }
        for cell in Waypoint_127_get().iter() {
            v.push(*cell as i64);
        }

        v.push(Base_128_get()._stub as i64);
        v.push(*GameToPlay_129_get() as i64);
        v.push(*CommProtocol_130_get() as i64);

        let record = RecordFile_131_get();
        push_ptr(&mut v, record.Name);
        if record.Name.is_null() {
            push_summary(&mut v, std::iter::empty());
        } else {
            let bytes = std::ffi::CStr::from_ptr(record.Name).to_bytes();
            push_summary(&mut v, bytes.iter().map(|b| *b as i64));
        }
        v.push(*RecordGame_132_get() as i64);
        v.push(*SuperRecord_133_get() as i64);
        v.push(*PlaybackGame_134_get() as i64);
        v.push(*AllowAttract_135_get() as i64);

        v.push(*ModemGameToPlay_136_get() as i64);
        v.push(*ScenarioIdx_137_get() as i64);
        for used in ColorUsed_138_get().iter() {
            v.push(*used as i64);
        }
        push_summary(&mut v, MPlayerName_139_get().iter().map(|b| *b as i64));
        for color in MPlayerGColors_140_get().iter() {
            v.push(*color as i64);
        }
        for color in MPlayerTColors_141_get().iter() {
            v.push(*color as i64);
        }
        push_summary(
            &mut v,
            MPlayerDescriptions_142_get()
                .iter()
                .flat_map(|row| row.iter())
                .map(|b| *b as i64),
        );
        v.push(MPlayerScenarios_143_get().ActiveCount as i64);
        v.push(MPlayerFilenum_144_get().ActiveCount as i64);

        v.push(*MPlayerMax_145_get() as i64);
        v.push(*MPlayerPrefColor_146_get() as i64);
        v.push(*MPlayerColorIdx_147_get() as i64);
        v.push(*MPlayerHouse_148_get() as i64);
        v.push(*MPlayerLocalID_149_get() as i64);
        v.push(*MPlayerCount_150_get() as i64);
        v.push(*MPlayerBases_151_get() as i64);
        v.push(*MPlayerCredits_152_get() as i64);
        v.push(*MPlayerTiberium_153_get() as i64);
        v.push(*MPlayerGoodies_154_get() as i64);
        v.push(*MPlayerGhosts_155_get() as i64);
        v.push(*MPlayerSolo_156_get() as i64);
        v.push(*MPlayerUnitCount_157_get() as i64);
        for value in MPlayerCountMin_158_get().iter() {
            v.push(*value as i64);
        }
        for value in MPlayerCountMax_159_get().iter() {
            v.push(*value as i64);
        }
        v.push(*MPlayerMaxAhead_160_get() as i64);
        v.push(*FrameSendRate_161_get() as i64);
        for id in MPlayerID_162_get().iter() {
            v.push(*id as i64);
        }
        for house in MPlayerHouses_163_get().iter() {
            v.push(*house as i64);
        }
        push_summary(
            &mut v,
            MPlayerNames_164_get()
                .iter()
                .flat_map(|row| row.iter())
                .map(|b| *b as i64),
        );

        v.push(Messages_165_get()._stub as i64);
        v.push(MessageAddress_166_get()._stub as i64);
        push_summary(&mut v, LastMessage_167_get().iter().map(|b| *b as i64));
        v.push(*MPlayerBlitz_168_get() as i64);
        v.push(*MPlayerObiWan_169_get() as i64);

        for score in MPlayerScore_170_get().iter() {
            push_summary(&mut v, score.Name.iter().map(|b| *b as i64));
            v.push(score.Wins as i64);
            for kills in score.Kills.iter() {
                v.push(*kills as i64);
            }
            v.push(score.Color as i64);
        }
        v.push(*MPlayerGamesPlayed_171_get() as i64);
        v.push(*MPlayerNumScores_172_get() as i64);
        v.push(*MPlayerWinner_173_get() as i64);
        v.push(*MPlayerCurGame_174_get() as i64);
        for time in TheirProcessTime_175_get().iter() {
            v.push(*time as i64);
        }
        v.push(*DesiredFrameRate_176_get() as i64);

        for ptr in GlobalPacketNames_177_get().iter() {
            push_ptr(&mut v, *ptr);
        }
        for ptr in SerialPacketNames_178_get().iter() {
            push_ptr(&mut v, *ptr);
        }

        v.push(*TrapFrame_179_get() as i64);
        v.push(*TrapObjType_180_get() as i64);
        push_ptr(&mut v, TrapObject_181_get().Ptr.All);
        v.push(*TrapCoord_182_get() as i64);
        push_ptr(&mut v, *TrapThis_183_get());
        push_ptr(&mut v, *TrapCell_184_get());
        v.push(*TrapCheckHeap_185_get() as i64);

        let ipx = Ipx_186_get();
        v.push(ipx.Arg1 as i64);
        v.push(ipx.Arg2 as i64);
        v.push(ipx.Arg3 as i64);
        v.push(ipx.Arg4 as i64);
        v.push(ipx.Arg5 as i64);
        v.push(ipx.Arg6 as i64);

        v.push(*NewMaxAheadFrame1_187_get() as i64);
        v.push(*NewMaxAheadFrame2_188_get() as i64);
        v.push(*IsBridge_189_get() as i64);
        v.push(BridgeNet_190_get()._stub as i64);
        push_bool(&mut v, *NetStealth_191_get());
        push_bool(&mut v, *NetProtect_192_get());
        push_bool(&mut v, *NetOpen_193_get());
        push_summary(&mut v, MPlayerGameName_194_get().iter().map(|b| *b as i64));

        v.push(GPacket_195_get()._stub as i64);
        v.push(*GPacketlen_196_get() as i64);
        v.push(GAddress_197_get()._stub as i64);
        v.push(*GProductID_198_get() as i64);
        push_ptr(&mut v, *MetaPacket_199_get());
        v.push(*MetaSize_200_get() as i64);

        v.push(*Seed_201_get() as i64);
        push_ptr(&mut v, *RandSeedPtr_202_get());
        v.push(*CustomSeed_203_get() as i64);

        for row in WindowList_204_get().iter() {
            for cell in row.iter() {
                v.push(*cell as i64);
            }
        }
        for row in MenuList_205_get().iter() {
            for cell in row.iter() {
                v.push(*cell as i64);
            }
        }

        push_buffer(&mut v, VisiblePage_206_get());
        push_buffer(&mut v, HiddenPage_207_get());
        push_viewport(&mut v, SeenBuff_208_get());
        push_buffer(&mut v, ModeXBuff_209_get());
        push_viewport(&mut v, HidPage_210_get());
        push_buffer(&mut v, SysMemPage_211_get());

        v.push(*SoundOn_212_get() as i64);
        push_countdown(&mut v, FrameTimer_213_get());
        push_countdown(&mut v, DebugTimer_214_get());
        push_countdown(&mut v, CountDownTimer_215_get());

        let config = NewConfig_216_get();
        v.push(config.DigitCard as i64);
        v.push(config.Port as i64);
        v.push(config.IRQ as i64);
        v.push(config.DMA as i64);
        v.push(config.BitsPerSample as i64);
        v.push(config.Channels as i64);
        v.push(config.Speed as i64);
        push_bool(&mut v, config.Reverse);
        for ch in config.Language.iter() {
            v.push(*ch as i64);
        }

        v.push(ProcessTimer_217_get()._stub as i64);
        v.push(*ProcessTicks_218_get() as i64);
        v.push(*ProcessFrames_219_get() as i64);
        v.push(*SpecialDialog_220_get() as i64);

        v.push(Games_221_get().ActiveCount as i64);
        v.push(Players_222_get().ActiveCount as i64);
        push_ptr(&mut v, *DebugFname_223_get());
        v.push(*DebugLine_224_get() as i64);
        v.push(*RequiredCD_225_get() as i64);
        v.push(*MouseInstalled_226_get() as i64);
        v.push(*AreThingiesEnabled_227_get() as i64);
        push_ptr(&mut v, *WindowsTimer_228_get());
        for ptr in Argv_229_get().iter() {
            push_ptr(&mut v, *ptr);
        }
        v.push(*Argc_230_get() as i64);
        v.push(Kbd_231_get()._stub as i64);

        v.push(*ScreenWidth_232_get() as i64);
        v.push(*ScreenHeight_233_get() as i64);
        push_ptr(&mut v, *WWMouse_234_get());
        push_ptr(&mut v, *hInstance_235_get());
        v.push(*AllDone_236_get() as i64);
        v.push(*InMovie_237_get() as i64);
        push_bool(&mut v, *MMXAvailable_238_get());
        push_bool(&mut v, *GameStatisticsPacketSent_239_get());
        push_bool(&mut v, *ConnectionLost_240_get());
        v.push(*LastTheater_241_get() as i64);
        push_bool(&mut v, *RunningAsDLL_242_get());
    }
    debug_assert_eq!(v.len(), SNAPSHOT_LEN);
    v
}

fn write_snapshot(out: *mut i64, len: i32, values: &[i64]) -> i32 {
    if out.is_null() || len < values.len() as i32 {
        return -1;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, values.len());
    }
    values.len() as i32
}

/// The snapshot slot count.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_snapshot_len() -> i32 {
    SNAPSHOT_LEN as i32
}

/// The full live-set snapshot, in `snapshot_values` order.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_snapshot(out: *mut i64, len: i32) -> i32 {
    write_snapshot(out, len, &snapshot_values())
}

/// Set `Frame`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_frame(value: i64) {
    unsafe { *Frame_63_get_mut() = value as i32 }
}

/// Set `Seed`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_seed(value: i32) {
    unsafe { *Seed_201_get_mut() = value }
}

/// Set `Debug_Cheat`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_debug_cheat(value: i32) {
    unsafe { *Debug_Cheat_3_get_mut() = value != 0 }
}

/// Set `ScreenWidth`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_screen_width(value: i32) {
    unsafe { *ScreenWidth_232_get_mut() = value }
}

/// Set `BuildLevel`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_build_level(value: u32) {
    unsafe { *BuildLevel_102_get_mut() = value }
}

/// Set `SpeakQueue`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_speak_queue(value: i32) {
    unsafe { *SpeakQueue_57_get_mut() = value as i8 }
}

/// Set one `WindowList` cell; returns 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_window_list(row: i32, col: i32, value: i32) -> i32 {
    if row < 0 || col < 0 {
        return 0;
    }
    crate::set_window_list(row as usize, col as usize, value) as i32
}

/// Set one `MPlayerGColors` entry; returns 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_mplayer_gcolor(index: i32, value: i32) -> i32 {
    if index < 0 {
        return 0;
    }
    crate::set_mplayer_gcolor(index as usize, value) as i32
}

/// Set `OutList.ActiveCount`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_outlist_active(value: i32) {
    unsafe { OutList_123_get_mut().ActiveCount = value }
}

/// Set one heap's `ActiveCount` (declaration order, 0..14); 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_td_set_heap_active(index: i32, value: i32) -> i32 {
    unsafe {
        match index {
            0 => Units_22_get_mut().ActiveCount = value,
            1 => Factories_23_get_mut().ActiveCount = value,
            2 => Terrains_24_get_mut().ActiveCount = value,
            3 => Templates_25_get_mut().ActiveCount = value,
            4 => Smudges_26_get_mut().ActiveCount = value,
            5 => Overlays_27_get_mut().ActiveCount = value,
            6 => Infantry_28_get_mut().ActiveCount = value,
            7 => Bullets_29_get_mut().ActiveCount = value,
            8 => Buildings_30_get_mut().ActiveCount = value,
            9 => Anims_31_get_mut().ActiveCount = value,
            10 => Aircraft_32_get_mut().ActiveCount = value,
            11 => Triggers_33_get_mut().ActiveCount = value,
            12 => TeamTypes_34_get_mut().ActiveCount = value,
            13 => Teams_35_get_mut().ActiveCount = value,
            14 => Houses_36_get_mut().ActiveCount = value,
            _ => return 0,
        }
    }
    1
}

/// Unused import guard for the C++-visible `c_void`.
#[allow(dead_code)]
fn _assert_c_void(_: *mut c_void) {}

/// Unused import guard for the C++-visible `c_char`.
#[allow(dead_code)]
fn _assert_c_char(_: *const c_char) {}
