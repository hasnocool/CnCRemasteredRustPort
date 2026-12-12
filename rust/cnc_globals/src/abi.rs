//! The C ABI and the differential-harness snapshot.
//!
//! The snapshot flattens the whole live set in `GLOBALS.CPP` declaration
//! order; `cpp/harness/globals_diff.cpp` builds the identical array on the
//! C++ side and the harness compares element by element. Booleans and
//! pointer-null flags are `0`/`1`, enums are their shipped integer values,
//! `fixed` values are their 32-bit `Raw`, pointer slots record nullness
//! only (addresses differ across sides by construction), and the class
//! globals record the fields their stub constructors write.

use std::ffi::{c_char, c_void};

use crate::*;

/// One `i64` per snapshot slot (see the module doc: 4916).
pub const SNAPSHOT_LEN: usize = 4916;

fn push_bool(values: &mut Vec<i64>, value: bool) {
    values.push(value as i64);
}

fn push_ptr<T>(values: &mut Vec<i64>, value: *const T) {
    values.push((!value.is_null()) as i64);
}

fn push_palette(values: &mut Vec<i64>, palette: &PaletteClass) {
    values.push(palette.Red as i64);
    values.push(palette.Green as i64);
    values.push(palette.Blue as i64);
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

fn push_remap(values: &mut Vec<i64>, remap: &RemapControlType) {
    values.push(remap.BrightColor as i64);
    values.push(remap.Color as i64);
    for byte in remap.RemapTable {
        values.push(byte as i64);
    }
    for byte in remap.FontRemap {
        values.push(byte as i64);
    }
    values.push(remap.Shadow as i64);
    values.push(remap.Background as i64);
    values.push(remap.Corners as i64);
    values.push(remap.Highlight as i64);
    values.push(remap.Box as i64);
    values.push(remap.Bright as i64);
    values.push(remap.Underline as i64);
    values.push(remap.Bar as i64);
}

/// The whole live set, `GLOBALS.CPP` declaration order.
pub fn snapshot_values() -> Vec<i64> {
    let mut v: Vec<i64> = Vec::with_capacity(SNAPSHOT_LEN);
    unsafe {
        push_bool(&mut v, *IsVQ640_38_get());
        v.push(*GameVersion_39_get() as i64);
        push_bool(&mut v, *Debug_MotionCapture_40_get());
        push_bool(&mut v, *Debug_Rotate_41_get());
        push_bool(&mut v, *Debug_Quiet_42_get());
        push_bool(&mut v, *Debug_Cheat_43_get());
        push_bool(&mut v, *Debug_Remap_44_get());
        push_bool(&mut v, *Debug_Icon_45_get());
        push_bool(&mut v, *Debug_Flag_46_get());
        push_bool(&mut v, *Debug_Lose_47_get());
        push_bool(&mut v, *Debug_Win_48_get());
        push_bool(&mut v, *Debug_Map_49_get());
        push_bool(&mut v, *Debug_Passable_50_get());
        push_bool(&mut v, *Debug_Unshroud_51_get());
        push_bool(&mut v, *Debug_Threat_52_get());
        push_bool(&mut v, *Debug_Find_Path_53_get());
        push_bool(&mut v, *Debug_Check_Map_54_get());
        push_bool(&mut v, *Debug_Playtest_55_get());
        push_bool(&mut v, *Debug_Heap_Dump_56_get());
        push_bool(&mut v, *Debug_Smart_Print_57_get());
        push_bool(&mut v, *Debug_Trap_Check_Heap_58_get());
        push_bool(&mut v, *Debug_Modem_Dump_59_get());
        push_bool(&mut v, *Debug_Print_Events_60_get());
        push_bool(&mut v, *Debug_Force_Crash_61_get());

        push_bool(&mut v, *FormMove_92_get());
        v.push(*FormSpeed_93_get() as i64);
        v.push(*FormMaxSpeed_94_get() as i64);
        for house in TeamFormData_91_get().iter() {
            for speed in house.TeamMaxSpeed {
                v.push(speed as i64);
            }
            for speed in house.TeamSpeed {
                v.push(speed as i64);
            }
        }

        push_bool(&mut v, *IsTanyaDead_96_get());
        push_bool(&mut v, *SaveTanya_97_get());
        push_bool(&mut v, *AntsEnabled_98_get());
        push_bool(&mut v, *NewUnitsEnabled_99_get());
        push_bool(&mut v, *SecretUnitsEnabled_100_get());
        v.push(*MTankDistance_101_get() as i64);
        push_bool(&mut v, *OverrideNewUnitsEnabled_102_get());
        v.push(*CarrierLaunchDelay_103_get() as i64);
        v.push(*NewINIFormat_104_get() as i64);
        push_bool(&mut v, *TimeQuake_105_get());
        push_bool(&mut v, *PendingTimeQuake_106_get());
        v.push(*TimeQuakeCenter_107_get() as i64);
        v.push(fixed_raw(*QuakeUnitDamage_108_get()) as i64);
        v.push(fixed_raw(*QuakeBuildingDamage_109_get()) as i64);
        v.push(*QuakeInfantryDamage_110_get() as i64);
        v.push(*QuakeDelay_111_get() as i64);
        v.push(fixed_raw(*ChronoTankDuration_112_get()) as i64);
        v.push(fixed_raw(*EngineerDamage_113_get()) as i64);
        v.push(fixed_raw(*EngineerCaptureLevel_114_get()) as i64);

        v.push(*Hard_Error_Occured_115_get() as i64);
        push_ptr(&mut v, *WWMouse_116_get());
        push_buffer(&mut v, SysMemPage_117_get());
        push_ptr(&mut v, *WindowsTimer_118_get());
        v.push(*ScreenWidth_119_get() as i64);
        v.push(*ScreenHeight_120_get() as i64);
        push_buffer(&mut v, ModeXBuff_121_get());
        push_bool(&mut v, *InMovie_122_get());
        push_ptr(&mut v, *hInstance_123_get());
        v.push(*AllDone_124_get() as i64);
        push_bool(&mut v, *GameInFocus_125_get());

        v.push(FastKey_126_get()._stub as i64);

        for ptr in NameOverride_127_get().iter() {
            push_ptr(&mut v, *ptr);
        }
        for id in NameIDOverride_128_get().iter() {
            v.push(*id as i64);
        }

        for mc in MissionControl_129_get().iter() {
            v.push(mc.Mission as i64);
            push_bool(&mut v, mc.IsNoThreat);
            push_bool(&mut v, mc.IsZombie);
            push_bool(&mut v, mc.IsRecruitable);
            push_bool(&mut v, mc.IsParalyzed);
            push_bool(&mut v, mc.IsRetaliate);
            push_bool(&mut v, mc.IsScatter);
            v.push(fixed_raw(mc.Rate) as i64);
            v.push(fixed_raw(mc.AARate) as i64);
        }

        for ptr in TutorialText_130_get().iter() {
            push_ptr(&mut v, *ptr);
        }

        v.push(RuleINI_131_get()._stub as i64);
        v.push(AftermathINI_132_get()._stub as i64);
        v.push(Rule_133_get()._stub as i64);
        push_ptr(&mut v, *Keyboard_134_get());

        for remap in ColorRemaps_135_get().iter() {
            push_remap(&mut v, remap);
        }
        push_remap(&mut v, MetalScheme_136_get());
        push_remap(&mut v, GreyScheme_137_get());

        v.push(NonCriticalRandomNumber_138_get()._stub as i64);
        v.push(CryptRandom_139_get()._stub as i64);
        v.push(CurrentObject_140_get()._stub as i64);

        v.push(*PreserveVQAScreen_141_get() as i64);
        push_bool(&mut v, *BreakoutAllowed_142_get());
        push_bool(&mut v, *Brokeout_143_get());
        push_bool(&mut v, *SlowPalette_144_get());

        v.push(Scen_145_get()._stub as i64);
        v.push(*SpeakQueue_146_get() as i64);
        push_bool(&mut v, *ScoresPresent_147_get());
        push_bool(&mut v, *AllowVoice_148_get());
        v.push(*Frame_149_get() as i64);

        push_bool(&mut v, *PlayerWins_150_get());
        push_bool(&mut v, *PlayerLoses_151_get());
        push_bool(&mut v, *PlayerRestarts_152_get());
        push_bool(&mut v, *PlayerAborts_153_get());

        for ptr in SpeechBuffer_154_get().iter() {
            push_ptr(&mut v, *ptr);
        }
        for vox in SpeechRecord_155_get().iter() {
            v.push(*vox as i64);
        }

        push_ptr(&mut v, *TheaterBuffer_156_get());
        v.push(*SpareTicks_157_get() as i64);
        v.push(*PathCount_158_get() as i64);
        v.push(*CellCount_159_get() as i64);
        v.push(*TargetScan_160_get() as i64);
        v.push(*SidebarRedraws_161_get() as i64);

        for mono in MonoArray_162_get().iter() {
            v.push(mono._stub as i64);
        }
        v.push(*MonoPage_163_get() as i64);

        push_ptr(&mut v, *TheaterData_164_get());
        push_ptr(&mut v, *MoviesMix_165_get());
        push_ptr(&mut v, *GeneralMix_166_get());
        push_ptr(&mut v, *ScoreMix_167_get());
        push_ptr(&mut v, *MainMix_168_get());
        push_ptr(&mut v, *ConquerMix_169_get());

        v.push(Options_170_get()._stub as i64);
        v.push(Logic_171_get()._stub as i64);
        v.push(Theme_172_get()._stub as i64);
        v.push(Map_173_get()._stub as i64);
        v.push(Score_174_get()._stub as i64);
        v.push(CreditDisplay_175_get()._stub as i64);
        v.push(Special_176_get()._stub as i64);

        push_bool(&mut v, *PassedProximity_177_get());
        v.push(*Whom_178_get() as i64);
        v.push(*ScenarioInit_179_get() as i64);
        push_bool(&mut v, *SpecialFlag_180_get());
        v.push(*BuildLevel_181_get() as i64);

        push_ptr(&mut v, *SystemStrings_182_get());
        push_ptr(&mut v, *DebugStrings_183_get());
        push_bool(&mut v, *GameActive_184_get());
        v.push(*LParam_185_get() as i64);

        push_ptr(&mut v, *Metal12FontPtr_186_get());
        push_ptr(&mut v, *MapFontPtr_187_get());
        push_ptr(&mut v, *TypeFontPtr_188_get());
        push_ptr(&mut v, *Font3Ptr_189_get());
        push_ptr(&mut v, *Font6Ptr_190_get());
        push_ptr(&mut v, *EditorFont_191_get());
        push_ptr(&mut v, *Font8Ptr_192_get());
        push_ptr(&mut v, *FontLEDPtr_193_get());
        push_ptr(&mut v, *VCRFontPtr_194_get());
        push_ptr(&mut v, *ScoreFontPtr_195_get());
        push_ptr(&mut v, *GradFont6Ptr_196_get());

        push_ptr(&mut v, *PlayerPtr_197_get());

        push_palette(&mut v, CCPalette_198_get());
        push_palette(&mut v, GamePalette_199_get());
        push_palette(&mut v, BlackPalette_200_get());
        push_palette(&mut v, WhitePalette_201_get());
        push_palette(&mut v, OriginalPalette_202_get());
        push_palette(&mut v, ScorePalette_203_get());

        v.push(OutList_204_get().ActiveCount as i64);
        v.push(DoList_205_get().ActiveCount as i64);

        for vec in HouseTriggers_206_get().iter() {
            v.push(vec.ActiveCount as i64);
        }
        v.push(MapTriggers_207_get().ActiveCount as i64);
        v.push(*MapTriggerID_208_get() as i64);
        v.push(LogicTriggers_209_get().ActiveCount as i64);
        v.push(*LogicTriggerID_210_get() as i64);

        v.push(Base_211_get()._stub as i64);
        push_ptr(&mut v, *Carryover_212_get());
        v.push(*ScenarioCRC_213_get() as i64);
        v.push(Session_214_get()._stub as i64);

        v.push(*NewMaxAheadFrame1_215_get() as i64);
        v.push(*NewMaxAheadFrame2_216_get() as i64);
        push_bool(&mut v, *bAftermathMultiplayer_217_get());

        let ipx = Ipx_218_get();
        v.push(ipx.Arg1 as i64);
        v.push(ipx.Arg2 as i64);
        v.push(ipx.Arg3 as i64);
        v.push(ipx.Arg4 as i64);
        v.push(ipx.Arg5 as i64);
        v.push(ipx.Arg6 as i64);

        v.push(*Seed_219_get() as i64);
        v.push(*CustomSeed_220_get() as i64);

        for row in WindowList_221_get().iter() {
            for cell in row.iter() {
                v.push(*cell as i64);
            }
        }
        for row in MenuList_222_get().iter() {
            for cell in row.iter() {
                v.push(*cell as i64);
            }
        }

        push_buffer(&mut v, VisiblePage_223_get());
        push_buffer(&mut v, HiddenPage_224_get());
        push_viewport(&mut v, SeenBuff_225_get());
        push_viewport(&mut v, HidPage_226_get());

        v.push(*SoundOn_227_get() as i64);
        v.push(FrameTimer_228_get()._stub as i64);
        v.push(CountDownTimer_229_get()._stub as i64);

        let config = NewConfig_230_get();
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

        v.push(*LastTheater_231_get() as i64);
        v.push(*SpecialDialog_232_get() as i64);
        v.push(*RequiredCD_233_get() as i64);
        v.push(*CurrentCD_234_get() as i64);
        v.push(*MouseInstalled_235_get() as i64);

        v.push(*LogLevel_236_get() as i64);
        for time in LogLevelTime_237_get().iter() {
            v.push(*time as i64);
        }
        v.push(*LogLastTime_238_get() as i64);
        push_bool(&mut v, *LogDump_Print_239_get());

        v.push(TickCount_240_get()._stub as i64);
        push_bool(&mut v, *InDebugger_241_get());
        v.push(*ReadyToQuit_242_get() as i64);
        v.push(*UnitBuildPenalty_243_get() as i64);
        push_bool(&mut v, *bAutoSonarPulse_244_get());
        push_bool(&mut v, *MMXAvailable_245_get());
        push_bool(&mut v, *RunningAsDLL_246_get());
        push_bool(&mut v, *RunningFromEditor_247_get());

        v.push(Aircraft_62_get().ActiveCount as i64);
        v.push(Anims_63_get().ActiveCount as i64);
        v.push(Buildings_64_get().ActiveCount as i64);
        v.push(Bullets_65_get().ActiveCount as i64);
        v.push(Factories_66_get().ActiveCount as i64);
        v.push(Houses_67_get().ActiveCount as i64);
        v.push(Infantry_68_get().ActiveCount as i64);
        v.push(Overlays_69_get().ActiveCount as i64);
        v.push(Smudges_70_get().ActiveCount as i64);
        v.push(Teams_71_get().ActiveCount as i64);
        v.push(TeamTypes_72_get().ActiveCount as i64);
        v.push(Templates_73_get().ActiveCount as i64);
        v.push(Terrains_74_get().ActiveCount as i64);
        v.push(Triggers_75_get().ActiveCount as i64);
        v.push(Units_76_get().ActiveCount as i64);
        v.push(Vessels_77_get().ActiveCount as i64);
        v.push(TriggerTypes_78_get().ActiveCount as i64);
        v.push(HouseTypes_79_get().ActiveCount as i64);
        v.push(BuildingTypes_80_get().ActiveCount as i64);
        v.push(AircraftTypes_81_get().ActiveCount as i64);
        v.push(InfantryTypes_82_get().ActiveCount as i64);
        v.push(BulletTypes_83_get().ActiveCount as i64);
        v.push(AnimTypes_84_get().ActiveCount as i64);
        v.push(UnitTypes_85_get().ActiveCount as i64);
        v.push(VesselTypes_86_get().ActiveCount as i64);
        v.push(TemplateTypes_87_get().ActiveCount as i64);
        v.push(TerrainTypes_88_get().ActiveCount as i64);
        v.push(OverlayTypes_89_get().ActiveCount as i64);
        v.push(SmudgeTypes_90_get().ActiveCount as i64);

        let staging = _staging_buffer_95_get();
        v.push(staging.len() as i64);
        v.push(staging.iter().map(|b| *b as i64).sum());
        v.push(staging.iter().filter(|b| **b != 0).count() as i64);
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
pub unsafe extern "C" fn cnc_globals_snapshot_len() -> i32 {
    SNAPSHOT_LEN as i32
}

/// The full live-set snapshot, in `snapshot_values` order.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_snapshot(out: *mut i64, len: i32) -> i32 {
    write_snapshot(out, len, &snapshot_values())
}

/// Set `Frame`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_frame(value: i64) {
    unsafe { *Frame_149_get_mut() = value as i32 }
}

/// Set `Seed`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_seed(value: i32) {
    unsafe { *Seed_219_get_mut() = value }
}

/// Set `Debug_Cheat`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_debug_cheat(value: i32) {
    unsafe { *Debug_Cheat_43_get_mut() = value != 0 }
}

/// Set `ScreenWidth`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_screen_width(value: i32) {
    unsafe { *ScreenWidth_119_get_mut() = value }
}

/// Set `BuildLevel`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_build_level(value: i32) {
    unsafe { *BuildLevel_181_get_mut() = value }
}

/// Set `SpeakQueue`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_speak_queue(value: i32) {
    unsafe { *SpeakQueue_146_get_mut() = value as i8 }
}

/// Set one `WindowList` cell; returns 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_window_list(row: i32, col: i32, value: i32) -> i32 {
    if crate::set_window_list(row as usize, col as usize, value) {
        1
    } else {
        0
    }
}

/// Set one `TeamFormData` speed; returns 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_team_speed(house: i32, index: i32, value: i32) -> i32 {
    if crate::set_team_speed(house as usize, index as usize, value as i8) {
        1
    } else {
        0
    }
}

/// Set one `ColorRemaps` normal color; returns 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_color_remap_color(index: i32, value: i32) -> i32 {
    if index < 0 || index as usize >= 11 {
        return 0;
    }
    unsafe { ColorRemaps_135_get_mut()[index as usize].Color = value as u8 }
    1
}

/// Set `OutList.ActiveCount`.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_outlist_active(value: i32) {
    unsafe { OutList_204_get_mut().ActiveCount = value }
}

/// Set one heap's `ActiveCount` (declaration order, 0..29); 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_heap_active(index: i32, value: i32) -> i32 {
    unsafe {
        match index {
            0 => Aircraft_62_get_mut().ActiveCount = value,
            1 => Anims_63_get_mut().ActiveCount = value,
            2 => Buildings_64_get_mut().ActiveCount = value,
            3 => Bullets_65_get_mut().ActiveCount = value,
            4 => Factories_66_get_mut().ActiveCount = value,
            5 => Houses_67_get_mut().ActiveCount = value,
            6 => Infantry_68_get_mut().ActiveCount = value,
            7 => Overlays_69_get_mut().ActiveCount = value,
            8 => Smudges_70_get_mut().ActiveCount = value,
            9 => Teams_71_get_mut().ActiveCount = value,
            10 => TeamTypes_72_get_mut().ActiveCount = value,
            11 => Templates_73_get_mut().ActiveCount = value,
            12 => Terrains_74_get_mut().ActiveCount = value,
            13 => Triggers_75_get_mut().ActiveCount = value,
            14 => Units_76_get_mut().ActiveCount = value,
            15 => Vessels_77_get_mut().ActiveCount = value,
            16 => TriggerTypes_78_get_mut().ActiveCount = value,
            17 => HouseTypes_79_get_mut().ActiveCount = value,
            18 => BuildingTypes_80_get_mut().ActiveCount = value,
            19 => AircraftTypes_81_get_mut().ActiveCount = value,
            20 => InfantryTypes_82_get_mut().ActiveCount = value,
            21 => BulletTypes_83_get_mut().ActiveCount = value,
            22 => AnimTypes_84_get_mut().ActiveCount = value,
            23 => UnitTypes_85_get_mut().ActiveCount = value,
            24 => VesselTypes_86_get_mut().ActiveCount = value,
            25 => TemplateTypes_87_get_mut().ActiveCount = value,
            26 => TerrainTypes_88_get_mut().ActiveCount = value,
            27 => OverlayTypes_89_get_mut().ActiveCount = value,
            28 => SmudgeTypes_90_get_mut().ActiveCount = value,
            _ => return 0,
        }
    }
    1
}

/// Rebuild one `MissionControl` entry's `Rate` from ASCII; 0 out of range.
#[no_mangle]
pub unsafe extern "C" fn cnc_globals_set_mission_rate(index: i32, ascii: *const c_char) -> i32 {
    if index < 0 || index as usize >= 23 {
        return 0;
    }
    unsafe {
        let mc = MissionControl_129_get_mut();
        fixed::construct_4(&raw mut mc[index as usize].Rate, ascii);
    }
    1
}

/// Unused import guard for the C++-visible `c_void`.
#[allow(dead_code)]
fn _assert_c_void(_: *mut c_void) {}
