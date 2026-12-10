//! The C ABI and the differential-harness snapshots.
//!
//! The harness compares the module's own logic on both sides: the stub
//! recorder (`StubRecord`), the reached globals (Session/Scen/Special/
//! Rule/Options and the debug/seed flags), and the colour-remap tables.
//! The C++ half builds the same arrays in `cpp/harness/init_diff.cpp`.

use std::ffi::{c_char, c_void};

use crate::generated::*;

/// One `i64` per `InitStubRecord` field, declaration order.
pub const STUB_SNAPSHOT_LEN: usize = 37;
/// Session scores (8 names x (Wins, NameLen, 4 Kills)) plus the scalar
/// state listed in `cnc_init_td_state_snapshot`.
pub const STATE_SNAPSHOT_LEN: usize = 284;
/// 13 schemes (11 colours + Grey + Metal) x (256 remap + 32 font + 10).
pub const REMAP_SNAPSHOT_LEN: usize = 13 * 298;

fn write_snapshot(out: *mut i64, len: i32, values: &[i64]) -> i32 {
    if out.is_null() || len < values.len() as i32 {
        return 0;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, values.len());
    }
    values.len() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_obfuscate(s: *const c_char) -> i64 {
    unsafe { Obfuscate_325(s) as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_calculate_crc(buffer: *mut c_void, len: i64) -> i64 {
    unsafe { Calculate_CRC_303(buffer, len as i32) as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_parse_command_line(argc: i32, argv: *mut *mut c_char) -> i32 {
    unsafe { Parse_Command_Line_324(argc, argv) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_init_game(argc: i32, argv: *mut *mut c_char) -> i32 {
    unsafe { Init_Game_306(argc, argv) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_select_game(fade: i32) -> i32 {
    unsafe { Select_Game_315(fade != 0) as i32 }
}


#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_anim_init() {
    unsafe { Anim_Init_310() }
}






#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_save_recording_values(file: *mut CCFileClass) -> i32 {
    let _ = file;
    unsafe { Save_Recording_Values_321() }
    1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_set_record_file(file: *const CCFileClass) {
    if file.is_null() {
        return;
    }
    unsafe {
        *RecordFile_168_get_mut() = std::ptr::read(file);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_load_recording_values(file: *mut CCFileClass) -> i32 {
    let _ = file;
    unsafe { Load_Recording_Values_317() }
    1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_uninit_game() {
    unsafe { Uninit_Game_312() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_record_snapshot(out: *mut u8, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let f = unsafe { RecordFile_168_get() };
    let n = (f.DataLen as i64).min(len as i64).min(f.Data.len() as i64);
    if n <= 0 {
        return 0;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(f.Data.as_ptr(), out, n as usize);
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_file_new(name: *const c_char) -> *mut CCFileClass {
    let mut value: CCFileClass = std::mem::zeroed();
    unsafe {
        CCFileClass::construct_1(&raw mut value, name);
    }
    Box::into_raw(Box::new(value))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_file_free(value: *mut CCFileClass) {
    if !value.is_null() {
        drop(Box::from_raw(value));
    }
}

/// Copy the file's in-memory bytes out; returns the byte count.
#[no_mangle]
/// # Safety
/// `file`/`out` must be valid; `len` is the `out` capacity. Copy length is
/// clamped to both `len` and the source `Data` array length.
pub unsafe extern "C" fn cnc_init_td_file_snapshot(
    file: *const CCFileClass,
    out: *mut u8,
    len: i32,
) -> i32 {
    if file.is_null() || out.is_null() || len <= 0 {
        return 0;
    }
    let n = unsafe {
        (*file)
            .DataLen
            .min(len as i64)
            .min((*file).Data.len() as i64)
    };
    if n <= 0 {
        return 0;
    }
    unsafe {
        std::ptr::copy_nonoverlapping((*file).Data.as_ptr(), out, n as usize);
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_stub_reset() {
    unsafe { Stub_ResetRecord_223() }
}

/// Configure one recorder result field by id (see harness).
#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_stub_set(id: i32, value: i64) {
    let r = unsafe { StubRecord_22_get_mut() };
    match id {
        0 => r.MessageBoxResult = value as i32,
        1 => r.MainMenuResult = value as i32,
        2 => r.DifficultyResult = value as i32,
        3 => r.ForceCDResult = value as i32,
        4 => r.AftermathInstalled = value != 0,
        5 => r.CounterstrikeInstalled = value != 0,
        6 => r.WinsockInitResult = value != 0,
        7 => r.DDEInfo = value != 0,
        8 => r.LoadOptionsResult = value != 0,
        9 => r.StartScenarioResult = value != 0,
        10 => r.ExpansionDialogResult = value != 0,
        11 => r.InitNetworkResult = value != 0,
        12 => r.RemoteConnectResult = value != 0,
        13 => r.RegInstalled = value != 0,
        14 => r.RegValue = value as u32,
        _ => {}
    }
}

/// Configure one reached-global by id (see harness).
#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_set_state(id: i32, value: i64) {
    unsafe {
        match id {
            0 => *Seed_144_get_mut() = value,
            1 => *CustomSeed_145_get_mut() = value as u16,
            2 => (*Session_71_get_mut()).Type = i32::cast_unsigned(value as i32),
            3 => (*Session_71_get_mut()).Play = value != 0,
            4 => (*Session_71_get_mut()).Record = value != 0,
            5 => (*Session_71_get_mut()).LoadGame = value != 0,
            6 => (*Session_71_get_mut()).Attract = value != 0,
            7 => (*Special_66_get_mut()).IsFromInstall = if value != 0 { 1 } else { 0 },
            8 => (*Special_66_get_mut()).IsFromWChat = if value != 0 { 1 } else { 0 },
            9 => *Whom_146_get_mut() = std::mem::transmute(value as i8),
            10 => *BuildLevel_143_get_mut() = value as i32,
            11 => *RequiredCD_151_get_mut() = value as i32,
            12 => *SampleType_153_get_mut() = value as i32,
            13 => *MouseInstalled_137_get_mut() = value != 0,
            14 => *RunningAsDLL_135_get_mut() = value != 0,
            15 => *RunningFromEditor_136_get_mut() = value != 0,
            16 => *Debug_Map_130_get_mut() = value != 0,
            17 => (*Session_71_get_mut()).CurGame = value as i32,
            18 => (*Scen_72_get_mut()).RandomNumber = value,
            19 => *RandNumb_273_get_mut() = value as i32,
            20 => *ScreenHeight_40_get_mut() = value as i32,
            21 => {
                let t = TutorialText_45_get_mut();
                for slot in t.iter_mut() {
                    *slot = std::ptr::null();
                }
            }
            22 => {
                let n = NameOverride_48_get_mut();
                for slot in n.iter_mut() {
                    *slot = std::ptr::null();
                }
                let ids = NameIDOverride_49_get_mut();
                for slot in ids.iter_mut() {
                    *slot = 0;
                }
            }
            23 => (*Session_71_get_mut()).RecordFile.DataLen = 0,
            24 => (*Scen_72_get_mut()).Scenario = value as i32,
            25 => (*Session_71_get_mut()).Type = i32::cast_unsigned(value as i32),
            26 => {
                *SpeechBuffer_43_get_mut() = std::ptr::null_mut();
                *TheaterBuffer_42_get_mut() = std::ptr::null_mut();
            }
            27 => {
                let s = Session_71_get_mut();
                s.MaxPlayers = 0;
                s.GamesPlayed = 0;
                s.NumScores = 0;
                s.ObiWan = false;
                s.ProcessTicks = 0;
                s.ProcessFrames = 0;
                s.DesiredFrameRate = 0;
                s.IsBridge = false;
                s.NetStealth = false;
                s.NetProtect = false;
                s.AllowSolo = 0;
                s.ModemType = 0;
                s.ScenarioIsOfficial = false;
                s.BridgeNet.Net = [0; 4];
                s.BridgeNet.Node = [0; 6];
                s.OptionsFile[0] = 0;
                for score in s.Score.iter_mut() {
                    score.Wins = 0;
                    score.Name[0] = 0;
                    score.Kills = [0; 4];
                }
                s.Messages.InitCount = 0;
                s.Messages.LastWidth = 0;
            }
            28 => {
                let sc = Scen_72_get_mut();
                sc.Theater = std::mem::transmute(0i32);
                sc.CDifficulty = std::mem::transmute(1u8);
                sc.Difficulty = std::mem::transmute(1u8);
                sc.CarryOverMoney = 0;
                sc.Scenario = 0;
                sc.RandomNumber = 0;
                sc.ScenarioName[0] = 0;
                sc.MissionTimer.Remaining = 0;
            }
            29 => {
                SpecialClass::Init(&raw mut *Special_66_get_mut());
            }
            30 => {
                let r = Rule_67_get_mut();
                r.MaxPlayers = 0;
                r.VesselMax = 0;
                r.UnitMax = 0;
                r.FactoryMax = 0;
                r.TerrainMax = 0;
                r.TemplateMax = 0;
                r.SmudgeMax = 0;
                r.OverlayMax = 0;
                r.InfantryMax = 0;
                r.BulletMax = 0;
                r.BuildingMax = 0;
                r.AnimMax = 0;
                r.AircraftMax = 0;
                r.TriggerMax = 0;
                r.TeamTypeMax = 0;
                r.TeamMax = 0;
                r.TrigTypeMax = 0;
                r.ProcessCount = 0;
                let o = Options_68_get_mut();
                o.ScoreVolume = 0;
                o.MultiScoreVolume = 0;
                o.ScenarioIndex = 0;
            }
            31 => {
                let colors = ColorRemaps_24_get_mut();
                for c in colors.iter_mut() {
                    *c = RemapControlType::default();
                }
                *GreyScheme_25_get_mut() = RemapControlType::default();
                *MetalScheme_26_get_mut() = RemapControlType::default();
            }
            33 => {
                let m = Map_73_get_mut();
                m.TacPixelX = 0;
                m.TacPixelY = 0;
                m.TacLeptonWidth = 0;
                m.PendingObjectPtr = 0;
                m.PendingObject = 0;
                m.PendingHouse = std::mem::transmute(-1i8);
            }
            34 => (*Options_68_get_mut()).ScoreVolume = value as i32,
            35 => (*Options_68_get_mut()).MultiScoreVolume = value as i32,
            37 => *Debug_Unshroud_131_get_mut() = value != 0,
            40 => *GameToPlay_173_get_mut() = std::mem::transmute(value as i32),
            41 => *ModemGameToPlay_174_get_mut() = std::mem::transmute(value as i32),
            42 => *MPlayerPrefColor_188_get_mut() = value as i32,
            43 => *MPlayerColorIdx_189_get_mut() = value as i32,
            44 => *MPlayerHouse_190_get_mut() = std::mem::transmute(value as i8),
            45 => *MPlayerLocalID_191_get_mut() = value as u8,
            46 => *MPlayerCount_192_get_mut() = value as i32,
            47 => *MPlayerCredits_194_get_mut() = value as i32,
            48 => *MPlayerTiberium_195_get_mut() = value as i32,
            49 => *MPlayerGoodies_196_get_mut() = value as i32,
            50 => *MPlayerGhosts_197_get_mut() = value as i32,
            51 => *MPlayerUnitCount_199_get_mut() = value as i32,
            52 => *GameInFocus_213_get_mut() = value != 0,
            53 => *MPlayerBases_193_get_mut() = value as i32,
            _ => {}
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_set_scenario_name(name: *const c_char) {
    if name.is_null() {
        return;
    }
    unsafe {
        let sc = Scen_72_get_mut();
        let bytes = std::ffi::CStr::from_ptr(name).to_bytes();
        let n = bytes.len().min(sc.ScenarioName.len() - 1);
        sc.ScenarioName[..n].copy_from_slice(std::slice::from_raw_parts(
            bytes.as_ptr() as *const c_char,
            n,
        ));
        sc.ScenarioName[n] = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_stub_set_pixel(x: i32, y: i32, v: i32) {
    unsafe {
        GraphicBufferClass::Set_Pixel(&raw mut *HidPage_34_get_mut(), x, y, v);
    }
}

fn scheme_values(s: &RemapControlType, out: &mut Vec<i64>) {
    for b in s.RemapTable.iter() {
        out.push(*b as i64);
    }
    for b in s.FontRemap.iter() {
        out.push(*b as i64);
    }
    out.push(s.BrightColor as i64);
    out.push(s.Color as i64);
    out.push(s.Shadow as i64);
    out.push(s.Background as i64);
    out.push(s.Corners as i64);
    out.push(s.Highlight as i64);
    out.push(s.Bright as i64);
    out.push(s.Underline as i64);
    out.push(s.Bar as i64);
    out.push(s.Box as i64);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_remaps_snapshot(out: *mut i64, len: i32) -> i32 {
    let mut values: Vec<i64> = Vec::with_capacity(REMAP_SNAPSHOT_LEN);
    unsafe {
        let colors = ColorRemaps_24_get();
        for c in colors.iter() {
            scheme_values(c, &mut values);
        }
        scheme_values(GreyScheme_25_get(), &mut values);
        scheme_values(MetalScheme_26_get(), &mut values);
    }
    write_snapshot(out, len, &values)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let r = unsafe { StubRecord_22_get() };
    let values: [i64; STUB_SNAPSHOT_LEN] = [
        r.MFCDNews as i64,
        r.MFCDCache as i64,
        r.ThemeQueue as i64,
        r.ThemeFade as i64,
        r.MsgBox as i64,
        r.PlayMovie as i64,
        r.HeapSet as i64,
        r.HeapClear as i64,
        r.CCPtrSet as i64,
        r.InitHeap as i64,
        r.OneTime as i64,
        r.ForceCD as i64,
        r.LastMovie as i64,
        r.LastTheme as i64,
        r.LastMsg1 as i64,
        r.LastMsg2 as i64,
        r.LastMsg3 as i64,
        r.LastHeapSize as i64,
        r.SetSocketCount as i64,
        r.LastSocket as i64,
        r.EmergencyExitCount as i64,
        r.ProgEndCount as i64,
        r.MessageBoxResult as i64,
        r.MainMenuResult as i64,
        r.DifficultyResult as i64,
        r.ForceCDResult as i64,
        r.AftermathInstalled as i64,
        r.CounterstrikeInstalled as i64,
        r.WinsockInitResult as i64,
        r.DDEInfo as i64,
        r.LoadOptionsResult as i64,
        r.StartScenarioResult as i64,
        r.ExpansionDialogResult as i64,
        r.InitNetworkResult as i64,
        r.RemoteConnectResult as i64,
        r.RegInstalled as i64,
        r.RegValue as i64,
    ];
    write_snapshot(out, len, &values)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_state_snapshot(out: *mut i64, len: i32) -> i32 {
    let mut v: Vec<i64> = Vec::with_capacity(STATE_SNAPSHOT_LEN);
    unsafe {
        let s = Session_71_get();
        v.push(s.Type as i64);
        v.push(s.MaxPlayers as i64);
        v.push(s.GamesPlayed as i64);
        v.push(s.NumScores as i64);
        v.push(s.CurGame as i64);
        for i in 0..8 {
            let score = &s.Score[i];
            v.push(score.Wins as i64);
            let mut nl = 0i64;
            for &ch in score.Name.iter() {
                if ch == 0 {
                    break;
                }
                nl += 1;
            }
            v.push(nl);
            for k in 0..4 {
                v.push(score.Kills[k] as i64);
            }
        }
        v.push(s.ObiWan as i64);
        v.push(s.ProcessTicks as i64);
        v.push(s.ProcessFrames as i64);
        v.push(s.DesiredFrameRate as i64);
        v.push(s.Play as i64);
        v.push(s.Record as i64);
        v.push(s.LoadGame as i64);
        v.push(s.Attract as i64);
        v.push(s.IsBridge as i64);
        v.push(s.NetStealth as i64);
        v.push(s.NetProtect as i64);
        v.push(s.AllowSolo as i64);
        v.push(s.ModemType as i64);
        for b in s.BridgeNet.Net.iter() {
            v.push(*b as i64);
        }
        for b in s.BridgeNet.Node.iter() {
            v.push(*b as i64);
        }
        v.push(s.ScenarioIsOfficial as i64);
        let sc = Scen_72_get();
        v.push(sc.Theater as i64);
        v.push(sc.CDifficulty as i64);
        v.push(sc.Difficulty as i64);
        v.push(sc.CarryOverMoney as i64);
        v.push(sc.Scenario as i64);
        v.push(sc.RandomNumber as i64);
        v.push(sc.MissionTimer.Remaining as i64);
        for i in 0..16 {
            v.push(sc.ScenarioName[i] as i64);
        }
        let sp = Special_66_get();
        v.push(sp.IsShadowGrow as i64);
        v.push(sp.IsSpeedBuild as i64);
        v.push(sp.IsFromInstall as i64);
        v.push(sp.IsCaptureTheFlag as i64);
        v.push(sp.IsInert as i64);
        v.push(sp.IsThreePoint as i64);
        v.push(sp.IsTGrowth as i64);
        v.push(sp.IsTSpread as i64);
        v.push(sp.IsFromWChat as i64);
        let rule = Rule_67_get();
        v.push(rule.MaxPlayers as i64);
        v.push(rule.VesselMax as i64);
        v.push(rule.UnitMax as i64);
        v.push(rule.FactoryMax as i64);
        v.push(rule.TerrainMax as i64);
        v.push(rule.TemplateMax as i64);
        v.push(rule.SmudgeMax as i64);
        v.push(rule.OverlayMax as i64);
        v.push(rule.InfantryMax as i64);
        v.push(rule.BulletMax as i64);
        v.push(rule.BuildingMax as i64);
        v.push(rule.AnimMax as i64);
        v.push(rule.AircraftMax as i64);
        v.push(rule.TriggerMax as i64);
        v.push(rule.TeamTypeMax as i64);
        v.push(rule.TeamMax as i64);
        v.push(rule.TrigTypeMax as i64);
        v.push(rule.ProcessCount as i64);
        let opt = Options_68_get();
        v.push(opt.ScoreVolume as i64);
        v.push(opt.MultiScoreVolume as i64);
        v.push(opt.ScenarioIndex as i64);
        v.push(*Debug_Map_130_get() as i64);
        v.push(*Debug_Unshroud_131_get() as i64);
        v.push(*Debug_Flag_132_get() as i64);
        v.push(*Debug_Quiet_133_get() as i64);
        v.push(*Debug_Playtest_134_get() as i64);
        v.push(*GameActive_129_get() as i64);
        v.push(*Frame_138_get() as i64);
        v.push(*PlayerWins_139_get() as i64);
        v.push(*PlayerLoses_140_get() as i64);
        v.push(*IsTanyaDead_141_get() as i64);
        v.push(*SaveTanya_142_get() as i64);
        v.push(*BuildLevel_143_get() as i64);
        v.push(*Seed_144_get() as i64);
        v.push(*CustomSeed_145_get() as i64);
        v.push(*Whom_146_get() as i64);
        v.push(*AntsEnabled_147_get() as i64);
        v.push(*NewUnitsEnabled_148_get() as i64);
        v.push(*SecretUnitsEnabled_149_get() as i64);
        v.push(*bAftermathMultiplayer_150_get() as i64);
        v.push(*RequiredCD_151_get() as i64);
        v.push(*ScreenHeight_40_get() as i64);
        v.push(*CurrentCD_41_get() as i64);
        v.push(*ScoresPresent_152_get() as i64);
        v.push(*SampleType_153_get() as i64);
        v.push(*MouseInstalled_137_get() as i64);
        v.push(*RunningAsDLL_135_get() as i64);
        v.push(*RunningFromEditor_136_get() as i64);
        v.push(*SpawnedFromWChat_154_get() as i64);
        v.push(*Server_128_get() as i64);
        v.push(*NewMaxAheadFrame1_126_get() as i64);
        v.push(*NewMaxAheadFrame2_127_get() as i64);
        v.push(*RandNumb_273_get() as i64);
        v.push(*UnitBuildPenalty_272_get() as i64);
        let cr = CryptRandom_112_get();
        v.push(cr.ByteCount as i64);
        v.push(cr.BitCount as i64);
        v.push(cr.Accum as i64);
        let tut = TutorialText_45_get();
        let mut tut_count = 0i64;
        for slot in tut.iter() {
            if !slot.is_null() {
                tut_count += 1;
            }
        }
        v.push(tut_count);
        let names = NameOverride_48_get();
        let mut name_count = 0i64;
        for slot in names.iter() {
            if !slot.is_null() {
                name_count += 1;
            }
        }
        v.push(name_count);
        v.push(NameIDOverride_49_get()[0] as i64);
        v.push(FastKey_53_get().Value as i64);
    }
        // TD globals (appended; harness mirror in ioobj order).
        v.push(*GameToPlay_173_get() as i64);
        v.push(*ModemGameToPlay_174_get() as i64);
        v.push(*CommProtocol_175_get() as i64);
        v.push(*PlaybackGame_176_get() as i64);
        v.push(*RecordGame_177_get() as i64);
        v.push(*AllowAttract_178_get() as i64);
        v.push(*FrameSendRate_179_get() as i64);
        v.push(*MPlayerMaxAhead_180_get() as i64);
        v.push(*MPlayerPrefColor_188_get() as i64);
        v.push(*MPlayerColorIdx_189_get() as i64);
        v.push(*MPlayerHouse_190_get() as i64);
        v.push(*MPlayerLocalID_191_get() as i64);
        v.push(*MPlayerCount_192_get() as i64);
        v.push(*MPlayerCredits_194_get() as i64);
        v.push(*MPlayerSolo_198_get() as i64);
        v.push(*MPlayerUnitCount_199_get() as i64);
        v.push(*MPlayerBlitz_206_get() as i64);
        v.push(*MPlayerObiWan_207_get() as i64);
        v.push(*MPlayerGamesPlayed_209_get() as i64);
        v.push(*MPlayerNumScores_210_get() as i64);
        v.push(*MPlayerWinner_211_get() as i64);
        v.push(*MPlayerCurGame_212_get() as i64);
        v.push(*GameInFocus_213_get() as i64);
        v.push(*BreakoutAllowed_214_get() as i64);
        v.push(*DesiredFrameRate_215_get() as i64);
        v.push(*CarryOverMoney_216_get() as i64);
        v.push(*IsV107_217_get() as i64);
        v.push(*IsBridge_218_get() as i64);
        v.push(*NetProtect_219_get() as i64);
        v.push(*MMXAvailable_220_get() as i64);
        v.push(*SuperRecord_122_get() as i64);
        v.push(*NetStealth_123_get() as i64);
        v.push(*ProcessTicks_124_get() as i64);
        v.push(*ProcessFrames_125_get() as i64);
        v.push(*AreThingiesEnabled_116_get() as i64);
        v.push(*ScenarioInit_121_get() as i64);
        v.push(*ScenPlayer_169_get() as i64);
        v.push(*ScenDir_170_get() as i64);
        v.push(*Scenario_171_get() as i64);
        {
            let bn = BridgeNet_221_get();
            for b in bn.Net.iter() { v.push(*b as i64); }
            for b in bn.Node.iter() { v.push(*b as i64); }
        }
        {
            let sn = ScenarioName_172_get();
            for i in 0..16 { v.push(sn[i] as i64); }
        }
        v.push(RecordFile_168_get().DataLen as i64);
        v.push(RecordFile_168_get().Pos as i64);
    // Pad/truncate to the declared length so the harness buffer is exact.
    v.resize(STATE_SNAPSHOT_LEN, 0);
    write_snapshot(out, len, &v)
}

/// Reset every reached global and the recorder (the harness's C++ half
/// does the same assignments directly).
#[no_mangle]
pub unsafe extern "C" fn cnc_init_td_reset_all() {
    unsafe {
        *Session_71_get_mut() = SessionClass::default();
        *Scen_72_get_mut() = ScenarioClass::default();
        // ScenarioClass ctor sets both difficulties to DIFF_NORMAL (the
        // generated Default is zeroed).
        (*Scen_72_get_mut()).CDifficulty = std::mem::transmute(1u8);
        (*Scen_72_get_mut()).Difficulty = std::mem::transmute(1u8);
        SpecialClass::Init(&raw mut *Special_66_get_mut());
        *Rule_67_get_mut() = RulesClass::default();
        *Options_68_get_mut() = GameOptionsClass::default();
        *Debug_Map_130_get_mut() = false;
        *Debug_Unshroud_131_get_mut() = false;
        *Debug_Flag_132_get_mut() = false;
        *Debug_Quiet_133_get_mut() = false;
        *Debug_Playtest_134_get_mut() = false;
        *GameActive_129_get_mut() = false;
        *Frame_138_get_mut() = 0;
        *PlayerWins_139_get_mut() = false;
        *PlayerLoses_140_get_mut() = false;
        *IsTanyaDead_141_get_mut() = false;
        *SaveTanya_142_get_mut() = false;
        *BuildLevel_143_get_mut() = 0;
        *Seed_144_get_mut() = 0;
        *CustomSeed_145_get_mut() = 0;
        *Whom_146_get_mut() = std::mem::transmute(8i8);
        *AntsEnabled_147_get_mut() = false;
        *NewUnitsEnabled_148_get_mut() = false;
        *SecretUnitsEnabled_149_get_mut() = false;
        *bAftermathMultiplayer_150_get_mut() = false;
        *RequiredCD_151_get_mut() = 0;
        *ScreenHeight_40_get_mut() = 400;
        *CurrentCD_41_get_mut() = 0;
        *ScoresPresent_152_get_mut() = false;
        *SampleType_153_get_mut() = 0;
        *MouseInstalled_137_get_mut() = true;
        *RunningAsDLL_135_get_mut() = false;
        *RunningFromEditor_136_get_mut() = false;
        *SpawnedFromWChat_154_get_mut() = false;
        *Server_128_get_mut() = false;
        *NewMaxAheadFrame1_126_get_mut() = 0;
        *NewMaxAheadFrame2_127_get_mut() = 0;
        *RandNumb_273_get_mut() = 0;
        *UnitBuildPenalty_272_get_mut() = 0;
        *CryptRandom_112_get_mut() = StubRandomClass::default();
        for slot in TutorialText_45_get_mut().iter_mut() {
            *slot = std::ptr::null();
        }
        for slot in NameOverride_48_get_mut().iter_mut() {
            *slot = std::ptr::null();
        }
        for slot in NameIDOverride_49_get_mut().iter_mut() {
            *slot = 0;
        }
        *HidPage_34_get_mut() = GraphicBufferClass::default();
        *SeenPage_35_get_mut() = GraphicBufferClass::default();
        *VisiblePage_36_get_mut() = GraphicBufferClass::default();
        *HiddenPage_37_get_mut() = GraphicBufferClass::default();
        *Palette_32_get_mut() = crate::malloc_unsafe(768) as *mut u8;
        *CCPalette_27_get_mut() = crate::malloc_unsafe(768) as *mut u8;
        *WhitePalette_28_get_mut() = crate::malloc_unsafe(768) as *mut u8;
        *BlackPalette_29_get_mut() = crate::malloc_unsafe(768) as *mut u8;
        *GamePalette_30_get_mut() = crate::malloc_unsafe(768) as *mut u8;
        *OriginalPalette_31_get_mut() = crate::malloc_unsafe(768) as *mut u8;
        for b in CurrentPalette_33_get_mut().iter_mut() {
            *b = 0;
        }
        *FastKey_53_get_mut() = PKey::default();
        *SlowKey_54_get_mut() = PKey::default();
        *MainMix_60_get_mut() = std::ptr::null_mut();
        *ConquerMix_61_get_mut() = std::ptr::null_mut();
        *GeneralMix_62_get_mut() = std::ptr::null_mut();
        *MoviesMix_63_get_mut() = std::ptr::null_mut();
        *ScoreMix_64_get_mut() = std::ptr::null_mut();
        *SystemStrings_46_get_mut() = std::ptr::null();
        *DebugStrings_47_get_mut() = std::ptr::null();
        *SchemePtr_81_get_mut() = std::ptr::null_mut();
        *Map_73_get_mut() = DisplayClass::default();
        for c in ColorRemaps_24_get_mut().iter_mut() {
            *c = RemapControlType::default();
        }
        *GreyScheme_25_get_mut() = RemapControlType::default();
        *MetalScheme_26_get_mut() = RemapControlType::default();
        *GameToPlay_173_get_mut() = GameType_GAME_NORMAL;
        *ModemGameToPlay_174_get_mut() = ModemGameType_MODEM_NULL_HOST;
        *CommProtocol_175_get_mut() = CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP;
        *PlaybackGame_176_get_mut() = 0;
        *RecordGame_177_get_mut() = 0;
        *AllowAttract_178_get_mut() = 0;
        *FrameSendRate_179_get_mut() = 0;
        *MPlayerMaxAhead_180_get_mut() = 0;
        *MPlayerPrefColor_188_get_mut() = 0;
        *MPlayerColorIdx_189_get_mut() = 0;
        *MPlayerHouse_190_get_mut() = std::mem::transmute(-1i8);
        *MPlayerLocalID_191_get_mut() = 0;
        *MPlayerCount_192_get_mut() = 0;
        *MPlayerBases_193_get_mut() = 0;
        *MPlayerCredits_194_get_mut() = 0;
        *MPlayerTiberium_195_get_mut() = 0;
        *MPlayerGoodies_196_get_mut() = 0;
        *MPlayerGhosts_197_get_mut() = 0;
        *MPlayerSolo_198_get_mut() = 0;
        *MPlayerUnitCount_199_get_mut() = 0;
        *MPlayerBlitz_206_get_mut() = 0;
        *MPlayerObiWan_207_get_mut() = 0;
        *MPlayerGamesPlayed_209_get_mut() = 0;
        *MPlayerNumScores_210_get_mut() = 0;
        *MPlayerWinner_211_get_mut() = 0;
        *MPlayerCurGame_212_get_mut() = 0;
        *GameInFocus_213_get_mut() = false;
        *BreakoutAllowed_214_get_mut() = false;
        *DesiredFrameRate_215_get_mut() = 0;
        *CarryOverMoney_216_get_mut() = 0;
        *IsV107_217_get_mut() = false;
        *IsBridge_218_get_mut() = 0;
        *NetProtect_219_get_mut() = false;
        *MMXAvailable_220_get_mut() = false;
        *SuperRecord_122_get_mut() = 0;
        *NetStealth_123_get_mut() = false;
        *ProcessTicks_124_get_mut() = 0;
        *ProcessFrames_125_get_mut() = 0;
        *AreThingiesEnabled_116_get_mut() = false;
        *ScenarioInit_121_get_mut() = 0;
        *ScenPlayer_169_get_mut() = ScenarioPlayerType_SCEN_PLAYER_NONE;
        *ScenDir_170_get_mut() = ScenarioDirType_SCEN_DIR_NONE;
        *Scenario_171_get_mut() = 0;
        *BridgeNet_221_get_mut() = IPXAddressClass::default();
        ScenarioName_172_get_mut()[0] = 0;
        *RecordFile_168_get_mut() = CCFileClass::default();
        Stub_ResetRecord_223();
    }
}
