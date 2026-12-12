//! `SessionClass` multiplayer session routines from
//! `REDALERT/SESSION.CPP`, translated.
//!
//! The shipped gates that shape the live body: `FIXIT_MULTI_SAVE`,
//! `FIXIT_CSII` and `FIXIT_VERSION_3` are defined in
//! `REDALERT/DEFINES.H`; `TEN`/`MPATH` are 0, so the TEN/MPATH
//! connection builders are compiled out. `Read_MultiPlayer_Settings`
//! is `#if (0)` and `Write_MultiPlayer_Settings` is `#ifdef NEVER`
//! plus `#if (0)` in the shipped source (both empty);
//! `Compute_Unique_ID` returns 1 with the rest `#if (0)`;
//! `Create_Connections`' body is `#if (0)` (returns 1).
//!
//! **The closure** (`cpp/extracted/session/sessionstub.h`) carries
//! the reached slice over a scripted recorder: byte streams for
//! Pipe/Straw/CCFile save-load, a scripted INI table and
//! `*.PKT`/`*.MPR` directory scan for scenario descriptions, house
//! pointers for `Am_I_Master`, trap-object trackers, and the
//! `MultiMission` entry. `tools/patch_session_output.py` stabilises
//! the recorder names.
//!
//! cpp2rust lowers `SessionClass::SessionClass` into a default
//! constructor that the normaliser drops, so `SessionObj::new`
//! applies the shipped constructor assignments explicitly (mirrored
//! field-for-field from `SESSION.CPP:150-235`).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::{cnc_strstr, sscanf_66, SessionScanArg};
    include!("generated.rs");
}

pub use generated::{
    CCFileClass, GameEnum, HousesType, MultiMission, NodeNameType, Pipe, PlayerColorType,
    SessionClass, SessionStubRecord, Straw,
};

use std::ffi::{c_char, c_void, CString};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// `strstr` (`cnc_support` has no substring search).
pub unsafe fn cnc_strstr(s: *const c_char, needle: *const c_char) -> *mut c_char {
    if s.is_null() || needle.is_null() {
        return std::ptr::null_mut();
    }
    let hay = std::ffi::CStr::from_ptr(s).to_bytes();
    let ned = std::ffi::CStr::from_ptr(needle).to_bytes();
    if ned.is_empty() {
        return s as *mut c_char;
    }
    if ned.len() > hay.len() {
        return std::ptr::null_mut();
    }
    for i in 0..=(hay.len() - ned.len()) {
        if &hay[i..i + ned.len()] == ned {
            return (s as *mut u8).add(i) as *mut c_char;
        }
    }
    std::ptr::null_mut()
}

/// One `sscanf` output slot (the unit's `%03d`/`%02d` into an `int`).
pub enum SessionScanArg {
    IntPtr(*mut i32),
}
impl From<*mut i32> for SessionScanArg {
    fn from(p: *mut i32) -> Self {
        SessionScanArg::IntPtr(p)
    }
}

/// `sscanf(s, "SCM%03d", &x)`: literal prefix, then a decimal int.
pub unsafe fn sscanf_66(s: *const c_char, fmt: *const c_char, args: Box<[SessionScanArg]>) -> i32 {
    if s.is_null() || fmt.is_null() || args.is_empty() {
        return 0;
    }
    let text = std::ffi::CStr::from_ptr(s).to_string_lossy();
    let f = std::ffi::CStr::from_ptr(fmt).to_string_lossy();
    let prefix = f.split('%').next().unwrap_or("");
    let rest = match text.strip_prefix(prefix) {
        Some(r) => r.trim_start(),
        None => return 0,
    };
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    match (digits.parse::<i32>(), &args[0]) {
        (Ok(v), SessionScanArg::IntPtr(p)) => {
            **p = v;
            1
        }
        _ => 0,
    }
}

// --- safe wrapper ------------------------------------------------------------

/// One `SessionClass` object (shipped-constructor state).
pub struct SessionObj {
    raw: *mut SessionClass,
}

impl SessionObj {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<SessionClass>() }));
        unsafe {
            let this = &mut *raw;
            // Shipped SessionClass::SessionClass assignments.
            this.Type = generated::GameEnum_GAME_NORMAL;
            this.CommProtocol = generated::CommProtocolEnum_COMM_PROTOCOL_MULTI_E_COMP;
            this.Options.ScenarioIndex = 0;
            this.Options.Bases = 0;
            this.Options.Credits = 0;
            this.Options.Tiberium = 0;
            this.Options.Goodies = 0;
            this.Options.Ghosts = 0;
            this.Options.UnitCount = 0;
            this.UniqueID = 0;
            this.Handle[0] = 0;
            this.PrefColor = generated::PlayerColorType_PCOLOR_FIRST;
            this.ColorIdx = generated::PlayerColorType_PCOLOR_FIRST;
            this.House = generated::HousesType_HOUSE_GOOD;
            this.ObiWan = 0;
            this.Solo = 0;
            this.MaxPlayers = 8;
            this.NumPlayers = 0;
            this.MaxAhead = 5;
            this.FrameSendRate = 3; // DEFAULT_FRAME_SEND_RATE
            this.LoadGame = 0;
            this.EmergencySave = 0;
            this.LastMessage[0] = 0;
            this.WWChat = 0;
            let recname = CString::new("RECORD.BIN").unwrap();
            generated::CCFileClass::Set_Name(&raw mut this.RecordFile, recname.as_ptr());
            this.Record = 0;
            this.Play = 0;
            this.Attract = 0;
            this.IsBridge = 0;
            this.NetStealth = false;
            this.NetProtect = true;
            this.NetOpen = false;
            this.GameName[0] = 0;
            this.GProductID = 0;
            this.MetaSize = 528; // MAX_IPX_PACKET_SIZE (stub header)
            this.ModemService = 1;
            this.CurPhoneIdx = 0;
            this.SerialDefaults.Port = 0x2f8;
            this.SerialDefaults.IRQ = 3;
            this.SerialDefaults.Baud = 9600;
            this.SerialDefaults.DialMethod = generated::DialMethodType_DIAL_TOUCH_TONE;
            this.SerialDefaults.InitStringIndex = 0;
            this.SerialDefaults.CallWaitStringIndex = 0;
            this.SerialDefaults.CallWaitString[0] = 0;
            this.ModemType = generated::ModemGameType_MODEM_NULL_HOST;
            this.TrapFrame = 0x7fff_ffff;
            this.TrapObjType = -1; // RTTI_NONE (stub)
            this.TrapObject.Ptr.All = std::ptr::null_mut();
            this.TrapCoord = 0;
            this.TrapTarget = 0;
            this.TrapCell = std::ptr::null_mut();
            this.TrapCheckHeap = 0;
            this.TrapPrintCRC = 0;
        }
        Self { raw }
    }

    pub fn raw(&self) -> *mut SessionClass {
        self.raw
    }

    pub fn one_time(&mut self) {
        unsafe { SessionClass::One_Time(self.raw) }
    }

    pub fn init(&mut self) {
        unsafe { SessionClass::Init(self.raw) }
    }

    pub fn create_connections(&mut self) -> i32 {
        unsafe { SessionClass::Create_Connections(self.raw) }
    }

    pub fn am_i_master(&mut self) -> bool {
        unsafe { SessionClass::Am_I_Master(self.raw) }
    }

    pub fn read_multiplayer_settings(&mut self) {
        unsafe { SessionClass::Read_MultiPlayer_Settings(self.raw) }
    }

    pub fn write_multiplayer_settings(&mut self) {
        unsafe { SessionClass::Write_MultiPlayer_Settings(self.raw) }
    }

    pub fn read_scenario_descriptions(&mut self) {
        unsafe { SessionClass::Read_Scenario_Descriptions(self.raw) }
    }

    pub fn free_scenario_descriptions(&mut self) {
        unsafe { SessionClass::Free_Scenario_Descriptions(self.raw) }
    }

    pub fn trap_object(&mut self) {
        unsafe { SessionClass::Trap_Object(self.raw) }
    }

    pub fn compute_unique_id(&mut self) -> u64 {
        unsafe { SessionClass::Compute_Unique_ID(self.raw) as u64 }
    }

    pub fn save_pipe(&self) -> i32 {
        unsafe {
            let mut pipe = Box::new(std::mem::zeroed::<Pipe>());
            SessionClass::Save_12(self.raw, &raw mut *pipe)
        }
    }

    pub fn load_straw(&mut self) -> i32 {
        unsafe {
            let mut straw = Box::new(std::mem::zeroed::<Straw>());
            SessionClass::Load_13(self.raw, &raw mut *straw)
        }
    }

    pub fn save_ccfile(&self) -> i32 {
        unsafe {
            let mut file = Box::new(std::mem::zeroed::<CCFileClass>());
            SessionClass::Save_14(self.raw, &raw mut *file)
        }
    }

    pub fn load_ccfile(&mut self) -> i32 {
        unsafe {
            let mut file = Box::new(std::mem::zeroed::<CCFileClass>());
            SessionClass::Load_15(self.raw, &raw mut *file)
        }
    }
}

impl Drop for SessionObj {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut SessionStubRecord {
    init();
    unsafe { generated::CNC_SESSION_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_SESSION_Record_Reset() }
}

pub fn ini_set(file: &str, section: &str, key: &str, value: &str) {
    let (f, s, k, v) = match (
        CString::new(file),
        CString::new(section),
        CString::new(key),
        CString::new(value),
    ) {
        (Ok(f), Ok(s), Ok(k), Ok(v)) => (f, s, k, v),
        _ => return,
    };
    unsafe { generated::CNC_SESSION_Ini_Set(f.as_ptr(), s.as_ptr(), k.as_ptr(), v.as_ptr()) }
}

pub fn file_set(name: &str, available: i32) {
    let n = match CString::new(name) {
        Ok(n) => n,
        Err(_) => return,
    };
    unsafe { generated::CNC_SESSION_File_Set(n.as_ptr(), available) }
}

pub fn find_add(pattern: &str, filename: &str, altname: &str) {
    let (p, f, a) = match (
        CString::new(pattern),
        CString::new(filename),
        CString::new(altname),
    ) {
        (Ok(p), Ok(f), Ok(a)) => (p, f, a),
        _ => return,
    };
    unsafe { generated::CNC_SESSION_Find_Add(p.as_ptr(), f.as_ptr(), a.as_ptr()) }
}

pub fn straw_set(data: &[u8]) {
    unsafe { generated::CNC_SESSION_Straw_Set(data.as_ptr() as *const c_char, data.len() as i32) }
}

pub fn file_read_set(data: &[u8]) {
    unsafe {
        generated::CNC_SESSION_FileRead_Set(data.as_ptr() as *const c_char, data.len() as i32)
    }
}

pub fn counterstrike_set(value: i32) {
    unsafe { generated::CNC_SESSION_Counterstrike_Set(value) }
}

pub fn aftermath_set(value: i32) {
    unsafe { generated::CNC_SESSION_Aftermath_Set(value) }
}

pub fn house_set(idx: i32, is_human: i32) {
    unsafe { generated::CNC_SESSION_House_Set(idx, is_human) }
}

pub fn player_set(idx: i32) {
    unsafe { generated::CNC_SESSION_Player_Set(idx) }
}

pub fn session_maxplayers_set(value: i32) {
    unsafe { generated::CNC_SESSION_SessionMaxPlayers_Set(value) }
}

pub fn trap_object_set(tracker: i32, idx: i32, coord: i64, target: i64) {
    unsafe { generated::CNC_SESSION_TrapObject_Set(tracker, idx, coord, target) }
}

pub fn trap_count_set(tracker: i32, count: i32) {
    unsafe { generated::CNC_SESSION_TrapCount_Set(tracker, count) }
}

// --- free-function wrappers --------------------------------------------------

pub fn is_mission_counterstrike(name: &str) -> bool {
    let mut buf = match CString::new(name) {
        Ok(c) => c.into_bytes_with_nul(),
        Err(_) => return false,
    };
    unsafe { generated::Is_Mission_Counterstrike(buf.as_mut_ptr() as *mut c_char) }
}

pub fn is_mission_aftermath(name: &str) -> bool {
    let mut buf = match CString::new(name) {
        Ok(c) => c.into_bytes_with_nul(),
        Err(_) => return false,
    };
    unsafe { generated::Is_Mission_Aftermath(buf.as_mut_ptr() as *mut c_char) }
}

pub fn is_mission_126x126(name: &str) -> bool {
    let mut buf = match CString::new(name) {
        Ok(c) => c.into_bytes_with_nul(),
        Err(_) => return false,
    };
    unsafe { generated::Is_Mission_126x126(buf.as_mut_ptr() as *mut c_char) }
}

// --- MultiMission helpers ----------------------------------------------------

pub fn new_multimission(
    filename: &str,
    description: &str,
    digest: Option<&str>,
    official: bool,
    expansion: bool,
) -> *mut MultiMission {
    init();
    let f = match CString::new(filename) {
        Ok(f) => f,
        Err(_) => return std::ptr::null_mut(),
    };
    let d = match CString::new(description) {
        Ok(d) => d,
        Err(_) => return std::ptr::null_mut(),
    };
    let dg = match digest {
        Some(s) => match CString::new(s) {
            Ok(c) => Some(c),
            Err(_) => return std::ptr::null_mut(),
        },
        None => None,
    };
    let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MultiMission>() }));
    unsafe {
        generated::MultiMission::construct(
            raw,
            f.as_ptr(),
            d.as_ptr(),
            dg.as_ref().map(|c| c.as_ptr()).unwrap_or(std::ptr::null()),
            official,
            expansion,
        )
    };
    raw
}

pub fn destroy_multimission(ptr: *mut MultiMission) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

pub fn multimission_draw(
    ptr: *mut MultiMission,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    selected: bool,
    flags: u16,
) {
    unsafe { generated::MultiMission::Draw_It(ptr, 0, x, y, width, height, selected, flags) }
}

/// Players-list node poke: appends a scripted `NodeNameType`.
pub fn players_add_node(
    s: *mut SessionClass,
    name: &str,
    address: i32,
    house: i32,
    color: i32,
    id: i32,
    process_time: i32,
) {
    init();
    unsafe {
        let node = Box::into_raw(Box::new(std::mem::zeroed::<NodeNameType>()));
        let bytes = name.as_bytes();
        let n = bytes.len().min(11);
        for i in 0..n {
            (*node).Name[i] = bytes[i] as c_char;
        }
        (*node).Address = address;
        (*node).House = house;
        (*node).Color = color;
        (*node).ID = id;
        (*node).ProcessTime = process_time;
        generated::DynamicVectorClass_NodeNameType_ptr_::Add(
            &raw mut (*s).Players,
            &raw const node,
        );
    }
}

/// Session field pokes (ids are this crate's own; the C++ harness
/// sets the same fields by name): 0 Type, 1 CommProtocol,
/// 2 Options.ScenarioIndex, 3 Options.Bases, 4 Options.Credits,
/// 5 Options.Tiberium, 6 Options.Goodies, 7 Options.Ghosts,
/// 8 Options.UnitCount, 9 Options.AIPlayers, 10 UniqueID,
/// 11 PrefColor, 12 ColorIdx, 13 House, 14 ObiWan, 15 Solo,
/// 16 MaxPlayers, 17 NumPlayers, 18 MaxAhead, 19 FrameSendRate,
/// 20 DesiredFrameRate, 21 LoadGame, 22 EmergencySave,
/// 23 TrapFrame, 24 TrapObjType, 25 TrapCoord, 26 TrapTarget,
/// 27 TrapCheckHeap, 28 TrapPrintCRC, 29 ScenarioFileLength,
/// 30 RequestCount, 31 WWChat, 32 GamesPlayed, 33 NumScores,
/// 34 Winner, 35 CurGame, 36 IsBridge, 37 NetProtect, 38 NetOpen,
/// 39 MetaSize, 40 ModemService, 41 CurPhoneIdx,
/// 42 SerialDefaults.Port, 43 SerialDefaults.IRQ,
/// 44 SerialDefaults.Baud, 45 SerialDefaults.DialMethod,
/// 46 SerialDefaults.InitStringIndex,
/// 47 SerialDefaults.CallWaitStringIndex, 48 ModemType,
/// 49 GPacketlen, 50 GProductID, 51 ProcessTimer,
/// 52 ProcessTicks, 53 ProcessFrames.
pub fn set_field(s: *mut SessionClass, field: i32, value: i64) {
    unsafe {
        match field {
            0 => (*s).Type = value as u32,
            1 => (*s).CommProtocol = value as u32,
            2 => (*s).Options.ScenarioIndex = value as i32,
            3 => (*s).Options.Bases = value as i32,
            4 => (*s).Options.Credits = value as i32,
            5 => (*s).Options.Tiberium = value as i32,
            6 => (*s).Options.Goodies = value as i32,
            7 => (*s).Options.Ghosts = value as i32,
            8 => (*s).Options.UnitCount = value as i32,
            9 => (*s).Options.AIPlayers = value as i32,
            10 => (*s).UniqueID = value as u32,
            11 => (*s).PrefColor = value as i8,
            12 => (*s).ColorIdx = value as i8,
            13 => (*s).House = value as i8,
            14 => (*s).ObiWan = value as i32,
            15 => (*s).Solo = value as i32,
            16 => (*s).MaxPlayers = value as i32,
            17 => (*s).NumPlayers = value as i32,
            18 => (*s).MaxAhead = value as u32,
            19 => (*s).FrameSendRate = value as u32,
            20 => (*s).DesiredFrameRate = value as i32,
            21 => (*s).LoadGame = value as i32,
            22 => (*s).EmergencySave = value as i32,
            23 => (*s).TrapFrame = value as i32,
            24 => (*s).TrapObjType = value as i32,
            25 => (*s).TrapCoord = value as i32,
            26 => (*s).TrapTarget = value as i32,
            27 => (*s).TrapCheckHeap = value as i32,
            28 => (*s).TrapPrintCRC = value as i32,
            29 => (*s).ScenarioFileLength = value as u32,
            30 => (*s).RequestCount = value as i32,
            31 => (*s).WWChat = value as u32,
            32 => (*s).GamesPlayed = value as i32,
            33 => (*s).NumScores = value as i32,
            34 => (*s).Winner = value as i32,
            35 => (*s).CurGame = value as i32,
            36 => (*s).IsBridge = value as i32,
            37 => (*s).NetProtect = value != 0,
            38 => (*s).NetOpen = value != 0,
            39 => (*s).MetaSize = value as i32,
            40 => (*s).ModemService = value as u32,
            41 => (*s).CurPhoneIdx = value as i32,
            42 => (*s).SerialDefaults.Port = value as i32,
            43 => (*s).SerialDefaults.IRQ = value as i32,
            44 => (*s).SerialDefaults.Baud = value as i32,
            45 => (*s).SerialDefaults.DialMethod = value as u32,
            46 => (*s).SerialDefaults.InitStringIndex = value as i32,
            47 => (*s).SerialDefaults.CallWaitStringIndex = value as i32,
            48 => (*s).ModemType = value as u32,
            49 => (*s).GPacketlen = value as i32,
            50 => (*s).GProductID = value as u16,
            51 => (*s).ProcessTimer = value as i32,
            52 => (*s).ProcessTicks = value as i32,
            53 => (*s).ProcessFrames = value as i32,
            _ => {}
        }
    }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_session_snapshot`).
pub const SNAPSHOT_LEN: usize = 130;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_cstr(ptr: *const c_char) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let mut bytes = Vec::new();
    let mut p = ptr;
    while unsafe { *p } != 0 {
        bytes.push(unsafe { *p } as u8);
        p = unsafe { p.add(1) };
    }
    hash_bytes(&bytes)
}

fn hash_buf(buf: &[c_char]) -> i64 {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    hash_bytes(&buf[..end].iter().map(|&c| c as u8).collect::<Vec<_>>())
}

fn trap_ptr_index(ptr: *mut c_void) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let tables: [*const c_void; 6] = [
            generated::AircraftTable_24_get().as_ptr() as *const c_void,
            generated::AnimTable_25_get().as_ptr() as *const c_void,
            generated::BuildingTable_26_get().as_ptr() as *const c_void,
            generated::BulletTable_27_get().as_ptr() as *const c_void,
            generated::InfantryTable_28_get().as_ptr() as *const c_void,
            generated::UnitTable_29_get().as_ptr() as *const c_void,
        ];
        let sizes = [
            std::mem::size_of::<generated::AircraftClass>(),
            std::mem::size_of::<generated::AnimClass>(),
            std::mem::size_of::<generated::BuildingClass>(),
            std::mem::size_of::<generated::BulletClass>(),
            std::mem::size_of::<generated::InfantryClass>(),
            std::mem::size_of::<generated::UnitClass>(),
        ];
        for (t, base) in tables.iter().enumerate() {
            let off = (ptr as usize).wrapping_sub(*base as usize);
            if off < 8 * sizes[t] && off % sizes[t] == 0 {
                return (t * 16 + off / sizes[t]) as i64;
            }
        }
    }
    -2
}

/// The numeric snapshot: Session fields, scenario-list entries,
/// then the recorder counters and byte-stream hashes.
pub fn snapshot_values(s: *const SessionClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !s.is_null() {
            let this = &*s;
            out[0] = this.Type as i64;
            out[1] = this.CommProtocol as i64;
            out[2] = this.Options.ScenarioIndex as i64;
            out[3] = this.Options.Bases as i64;
            out[4] = this.Options.Credits as i64;
            out[5] = this.Options.Tiberium as i64;
            out[6] = this.Options.Goodies as i64;
            out[7] = this.Options.Ghosts as i64;
            out[8] = this.Options.UnitCount as i64;
            out[9] = this.Options.AIPlayers as i64;
            out[10] = this.UniqueID as i64;
            out[11] = this.PrefColor as i64;
            out[12] = this.ColorIdx as i64;
            out[13] = this.House as i64;
            out[14] = this.ObiWan as i64;
            out[15] = this.Solo as i64;
            out[16] = this.MaxPlayers as i64;
            out[17] = this.NumPlayers as i64;
            out[18] = this.MaxAhead as i64;
            out[19] = this.FrameSendRate as i64;
            out[20] = this.DesiredFrameRate as i64;
            out[21] = this.LoadGame as i64;
            out[22] = this.EmergencySave as i64;
            out[23] = this.TrapFrame as i64;
            out[24] = this.TrapObjType as i64;
            out[25] = this.TrapCoord as i64;
            out[26] = this.TrapTarget as i64;
            out[27] = this.TrapCheckHeap as i64;
            out[28] = this.TrapPrintCRC as i64;
            out[29] = this.ScenarioFileLength as i64;
            out[30] = this.RequestCount as i64;
            out[31] = this.WWChat as i64;
            out[32] = this.GamesPlayed as i64;
            out[33] = this.NumScores as i64;
            out[34] = this.Winner as i64;
            out[35] = this.CurGame as i64;
            out[36] = this.IsBridge as i64;
            out[37] = this.NetProtect as i64;
            out[38] = this.NetOpen as i64;
            out[39] = this.MetaSize as i64;
            out[40] = this.ModemService as i64;
            out[41] = this.CurPhoneIdx as i64;
            out[42] = this.SerialDefaults.Port as i64;
            out[43] = this.SerialDefaults.IRQ as i64;
            out[44] = this.SerialDefaults.Baud as i64;
            out[45] = this.SerialDefaults.DialMethod as i64;
            out[46] = this.SerialDefaults.InitStringIndex as i64;
            out[47] = this.SerialDefaults.CallWaitStringIndex as i64;
            out[48] = this.ModemType as i64;
            out[49] = this.GPacketlen as i64;
            out[50] = this.GProductID as i64;
            out[51] = this.ProcessTimer as i64;
            out[52] = this.ProcessTicks as i64;
            out[53] = this.ProcessFrames as i64;
            out[60] = if this.TrapCell.is_null() { 1 } else { 0 };
            out[63] = if this.TrapObject.Ptr.All.is_null() {
                1
            } else {
                0
            };
            out[64] = trap_ptr_index(this.TrapObject.Ptr.All as *mut c_void);
            out[65] = hash_buf(&this.Handle);
            out[66] = hash_buf(&this.GameName);
            out[67] = hash_buf(&this.LastMessage);
            out[68] = hash_buf(&this.ScenarioFileName);
            out[69] = hash_buf(&this.RecordFile.Name);
            out[70] = hash_buf(&this.SerialDefaults.CallWaitString);
            out[71] = hash_buf(&this.SerialDefaults.ModemName);
            out[72] = hash_buf(&this.Options.ScenarioDescription);
            out[73] = hash_buf(&this.ScenarioDigest);
            out[74] =
                generated::DynamicVectorClass_MultiMission_ptr_::Count(&raw const this.Scenarios)
                    as i64;
            out[75] = generated::DynamicVectorClass_NodeNameType_ptr_::Count(&raw const this.Games)
                as i64;
            out[76] =
                generated::DynamicVectorClass_NodeNameType_ptr_::Count(&raw const this.Players)
                    as i64;
            out[77] =
                generated::DynamicVectorClass_NodeNameType_ptr_::Count(&raw const this.Chat) as i64;
            out[78] = generated::DynamicVectorClass_PhoneEntryClass_ptr_::Count(
                &raw const this.PhoneBook,
            ) as i64;
            out[79] =
                generated::DynamicVectorClass_char_ptr_::Count(&raw const this.InitStrings) as i64;
            for i in 0..2 {
                let mm = *generated::DynamicVectorClass_MultiMission_ptr_::operator_index_5(
                    &raw mut (*(s as *mut SessionClass)).Scenarios,
                    i,
                );
                if !mm.is_null() && (i as i64) < out[74] {
                    out[120 + (i as usize) * 5] =
                        hash_cstr(generated::MultiMission::Description(mm));
                    out[121 + (i as usize) * 5] =
                        hash_cstr(generated::MultiMission::Get_Filename(mm));
                    out[122 + (i as usize) * 5] =
                        hash_cstr(generated::MultiMission::Get_Digest(mm));
                    out[123 + (i as usize) * 5] = generated::MultiMission::Get_Official(mm) as i64;
                    out[124 + (i as usize) * 5] = generated::MultiMission::Get_Expansion(mm) as i64;
                }
            }
        }
        out[80] = generated::CountMin_15_get()[0] as i64;
        out[81] = generated::CountMin_15_get()[1] as i64;
        out[82] = generated::CountMax_16_get()[0] as i64;
        out[83] = generated::CountMax_16_get()[1] as i64;
        out[84] = r.PipePutCalls as i64;
        out[85] = r.PipeLen as i64;
        out[86] = hash_bytes(&r.PipeData[..r.PipeLen.max(0) as usize]);
        out[87] = r.StrawGetCalls as i64;
        out[88] = r.StrawPos as i64;
        out[89] = r.FileWriteCalls as i64;
        out[90] = r.FileWriteLen as i64;
        out[91] = hash_bytes(&r.FileWriteData[..r.FileWriteLen.max(0) as usize]);
        out[92] = r.FileReadCalls as i64;
        out[93] = r.FileReadPos as i64;
        out[94] = r.CCFileIsAvailableCalls as i64;
        out[95] = r.IniLoadCalls as i64;
        out[96] = r.FindFirstCalls as i64;
        out[97] = r.FindNextCalls as i64;
        out[98] = r.CSInstalledCalls as i64;
        out[99] = r.AMInstalledCalls as i64;
        out[100] = r.HouseAsPointerCalls as i64;
        out[101] = r.LastHouseArg as i64;
        out[102] = r.FillRectCalls as i64;
        out[103] = r.LastFillColor as i64;
        out[104] = r.ClipTextCalls as i64;
        out[105] = r.LastClipFlags as i64;
        out[106] = r.LastClipWidth as i64;
        out[107] = r.LastClipSchemeShadow as i64;
        out[108] = r.GetColorSchemeCalls as i64;
        out[109] = hash_buf(&r.LastCCFileName);
        out[110] = hash_buf(&r.LastIniFile);
        out[111] = hash_buf(&r.LastFindPattern);
        out[112] = hash_buf(&r.LastClipText);
        out[113] = r.LastClipX as i64;
        out[114] = r.LastClipY as i64;
        out[115] = r.LastClipBack as i64;
        out[116] = hash_cstr(generated::GlobalPacketNames_17_get()[0]);
        out[117] = hash_cstr(generated::SerialPacketNames_18_get()[0]);
        out[118] = hash_cstr(generated::DialMethodCheck_19_get()[0]);
        out[119] = hash_cstr(generated::CallWaitStrings_20_get()[0]);
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_session_new() -> *mut c_void {
    Box::into_raw(Box::new(SessionObj::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut SessionObj));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_one_time(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).one_time()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_init(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_create_connections(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut SessionObj)).create_connections()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_am_i_master(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut SessionObj)).am_i_master() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_read_multiplayer_settings(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).read_multiplayer_settings()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_write_multiplayer_settings(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).write_multiplayer_settings()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_read_scenario_descriptions(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).read_scenario_descriptions()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_free_scenario_descriptions(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).free_scenario_descriptions()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_trap_object(ptr: *mut c_void) {
    (*(ptr as *mut SessionObj)).trap_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_compute_unique_id(ptr: *mut c_void) -> u64 {
    (*(ptr as *mut SessionObj)).compute_unique_id()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_save_pipe(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut SessionObj)).save_pipe()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_load_straw(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut SessionObj)).load_straw()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_save_ccfile(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut SessionObj)).save_ccfile()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_load_ccfile(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut SessionObj)).load_ccfile()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_record_get() -> *mut SessionStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_ini_set(
    file: *const c_char,
    section: *const c_char,
    key: *const c_char,
    value: *const c_char,
) {
    let to_str = |p: *const c_char| -> Option<String> {
        if p.is_null() {
            None
        } else {
            std::ffi::CStr::from_ptr(p)
                .to_str()
                .ok()
                .map(|s| s.to_owned())
        }
    };
    let (f, s, k, v) = match (to_str(file), to_str(section), to_str(key), to_str(value)) {
        (Some(f), Some(s), Some(k), Some(v)) => (f, s, k, v),
        _ => return,
    };
    ini_set(&f, &s, &k, &v)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_file_set(name: *const c_char, available: i32) {
    if name.is_null() {
        return;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return,
    };
    file_set(n, available)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_find_add(
    pattern: *const c_char,
    filename: *const c_char,
    altname: *const c_char,
) {
    let to_str = |p: *const c_char| -> Option<String> {
        if p.is_null() {
            None
        } else {
            std::ffi::CStr::from_ptr(p)
                .to_str()
                .ok()
                .map(|s| s.to_owned())
        }
    };
    let (p, f, a) = match (to_str(pattern), to_str(filename), to_str(altname)) {
        (Some(p), Some(f), Some(a)) => (p, f, a),
        _ => return,
    };
    find_add(&p, &f, &a)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_straw_set(data: *const c_char, len: i32) {
    straw_set(std::slice::from_raw_parts(
        data as *const u8,
        len.max(0) as usize,
    ))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_file_read_set(data: *const c_char, len: i32) {
    file_read_set(std::slice::from_raw_parts(
        data as *const u8,
        len.max(0) as usize,
    ))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_counterstrike_set(value: i32) {
    counterstrike_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_aftermath_set(value: i32) {
    aftermath_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_house_set(idx: i32, is_human: i32) {
    house_set(idx, is_human)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_player_set(idx: i32) {
    player_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_session_maxplayers_set(value: i32) {
    session_maxplayers_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_trap_object_set(
    tracker: i32,
    idx: i32,
    coord: i64,
    target: i64,
) {
    trap_object_set(tracker, idx, coord, target)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_trap_count_set(tracker: i32, count: i32) {
    trap_count_set(tracker, count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_set_field(ptr: *mut c_void, field: i32, value: i64) {
    set_field((*(ptr as *mut SessionObj)).raw, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_players_add_node(
    ptr: *mut c_void,
    name: *const c_char,
    address: i32,
    house: i32,
    color: i32,
    id: i32,
    process_time: i32,
) {
    if name.is_null() {
        return;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return,
    };
    players_add_node(
        (*(ptr as *mut SessionObj)).raw,
        n,
        address,
        house,
        color,
        id,
        process_time,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_new_multimission(
    filename: *const c_char,
    description: *const c_char,
    digest: *const c_char,
    official: i32,
    expansion: i32,
) -> *mut c_void {
    let to_str = |p: *const c_char| -> Option<String> {
        if p.is_null() {
            None
        } else {
            std::ffi::CStr::from_ptr(p)
                .to_str()
                .ok()
                .map(|s| s.to_owned())
        }
    };
    let f = match to_str(filename) {
        Some(f) => f,
        None => return std::ptr::null_mut(),
    };
    let d = match to_str(description) {
        Some(d) => d,
        None => return std::ptr::null_mut(),
    };
    let dg = if digest.is_null() {
        None
    } else {
        match to_str(digest) {
            Some(d) => Some(d),
            None => return std::ptr::null_mut(),
        }
    };
    new_multimission(&f, &d, dg.as_deref(), official != 0, expansion != 0) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_destroy_multimission(ptr: *mut c_void) {
    destroy_multimission(ptr as *mut MultiMission)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_multimission_draw(
    ptr: *mut c_void,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    selected: i32,
    flags: i32,
) {
    multimission_draw(
        ptr as *mut MultiMission,
        x,
        y,
        width,
        height,
        selected != 0,
        flags as u16,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_is_mission_counterstrike(name: *const c_char) -> i32 {
    if name.is_null() {
        return 0;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return 0,
    };
    is_mission_counterstrike(n) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_is_mission_aftermath(name: *const c_char) -> i32 {
    if name.is_null() {
        return 0;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return 0,
    };
    is_mission_aftermath(n) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_is_mission_126x126(name: *const c_char) -> i32 {
    if name.is_null() {
        return 0;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return 0,
    };
    is_mission_126x126(n) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut SessionObj)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_sizeof() -> i32 {
    std::mem::size_of::<SessionClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_session_unused(_p: *mut c_void) {}
