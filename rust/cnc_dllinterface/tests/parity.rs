//! Parity pins for `cnc_dllinterface` (REDALERT/DLLInterface.cpp).
//!
//! Every expected value below is the shipped behaviour read off the
//! pristine source (the differential harness
//! `cpp/harness/dllinterface_diff.cpp` additionally compares both
//! sides over the same batteries). The stub recorders are the
//! translated closure, so recorder reads here are the same reads the
//! harness makes.

use cnc_dllinterface::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn with_lock<R>(body: impl FnOnce() -> R) -> R {
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

#[test]
fn version_always_api_version() {
    with_lock(|| unsafe {
        // CNC_Version ignores its argument and returns
        // CNC_DLL_API_VERSION (0x102) for every input.
        for v in [0u32, 1, 0x100, 0x102, 0xFFFF_FFFF] {
            assert_eq!(CNC_Version_208(v), 0x102, "version_in={v:#x}");
            assert_eq!(cnc_dllinterface_version(v), 0x102, "wrapper v={v:#x}");
        }
    });
}

#[test]
fn coord_packing_round_trip() {
    with_lock(|| unsafe {
        // XY_Coord packs X high, Y low; Coord_X/Y unpack; XY_Cell packs
        // cell X/Y as bytes; Cell_X/Y unpack.
        let c = XY_Coord_109(3, 7);
        assert_eq!(Coord_X_114(c), 3);
        assert_eq!(Coord_Y_115(c), 7);
        let cell = XY_Cell_110(5, 9);
        assert_eq!(Cell_X_112(cell), 5);
        assert_eq!(Cell_Y_113(cell), 9);
    });
}
#[test]
fn rand_lcg_sequence() {
    with_lock(|| unsafe {
        // Deterministic LCG shared with the C++ stub: seed 0 (the stub
        // timeGetTime() returns 0), first values hand-computed from
        // state = state * 1103515245 + 12345, out = (state >> 16) & 0x7FFF.
        cnc_dllinterface_srand(0);
        assert_eq!(cnc_dllinterface_rand(), 0);
        assert_eq!(cnc_dllinterface_rand(), 21468);
        cnc_dllinterface_srand(1);
        assert_eq!(cnc_dllinterface_rand(), 16838);
    });
}

#[test]
fn pack1_wire_sizes_and_offsets() {
    with_lock(|| {
        // Vendor DLLInterface.h is #pragma pack(1); sizes/offsets
        // below are the C++ side's (dllinterface_diff harness
        // compares them live against the stub closure).
        assert_eq!(std::mem::size_of::<EventCallbackStruct>(), 359);
        assert_eq!(std::mem::size_of::<CNCPlayerInfoStruct>(), 16886);
        assert_eq!(std::mem::size_of::<CarryoverObjectStruct>(), 28);
        assert_eq!(
            std::mem::size_of::<EventCallbackStruct__anonymous_union__MovieEvent>(),
            13
        );
        assert_eq!(std::mem::offset_of!(EventCallbackStruct, GlyphXPlayerID), 4);
        assert_eq!(std::mem::offset_of!(EventCallbackStruct, anon_1), 12);
        assert_eq!(
            std::mem::offset_of!(EventCallbackStruct__anonymous_union__MovieEvent, Theme),
            8
        );
        assert_eq!(std::mem::offset_of!(CNCPlayerInfoStruct, House), 64);
        assert_eq!(std::mem::offset_of!(CNCPlayerInfoStruct, ColorIndex), 65);
        assert_eq!(
            std::mem::offset_of!(CNCPlayerInfoStruct, GlyphxPlayerID),
            69
        );
        assert_eq!(std::mem::offset_of!(CNCPlayerInfoStruct, AllyFlags), 88);
        assert_eq!(std::mem::offset_of!(CNCPlayerInfoStruct, SpiedInfo), 101);
        assert_eq!(
            std::mem::offset_of!(CNCPlayerInfoStruct, ActionWithSelectedCount),
            16877
        );
        assert_eq!(
            std::mem::offset_of!(CNCPlayerInfoStruct, IsRadarJammed),
            16885
        );
        assert_eq!(std::mem::offset_of!(CarryoverObjectStruct, RTTI), 8);
        // Win32 long pinning: these fields are i32 in the shipped ABI.
        assert_eq!(std::mem::size_of::<tagSAFEARRAYBOUND>(), 8);
    });
}

#[test]
fn palette_and_difficulty_round_trip() {
    with_lock(|| unsafe {
        // CNC_Get_Palette copies the 256x3 CurrentPalette.
        let mut pattern = [[0u8; 3]; 256];
        for (i, px) in pattern.iter_mut().enumerate() {
            *px = [(i as u8).wrapping_mul(7), 13, 3];
        }
        cnc_dllinterface_set_current_palette(pattern.as_mut_ptr().cast::<u8>());
        let mut out = [[0xAAu8; 3]; 256];
        assert!(cnc_dllinterface_get_palette(&mut out));
        assert_eq!(out, pattern);

        // CNC_Set_Difficulty records into Scen.Difficulty via the
        // stub Set_Scenario_Difficulty (GAME_NORMAL path).
        for d in [-1i32, 0, 1, 2, 3] {
            cnc_dllinterface_set_difficulty(d);
            assert_eq!(
                cnc_dllinterface_scen_difficulty(),
                d as u8 as i32,
                "difficulty={d}"
            );
        }
    });
}

#[test]
fn home_cell_and_player_wins() {
    with_lock(|| unsafe {
        // CNC_Set_Home_Cell in GAME_NORMAL stores XY_Cell(x, y) at
        // MultiplayerStartPositions[0]; XY_Cell packs x high, y low.
        cnc_dllinterface_set_home_cell(3, 7, 0);
        assert_eq!(
            cnc_dllinterface_multiplayer_start_position0(),
            XY_Cell_110(3, 7) as i32
        );

        // CNC_Handle_Human_Team_Wins with no players sets PlayerWins.
        assert!(!cnc_dllinterface_player_wins());
        cnc_dllinterface_handle_human_team_wins(0);
        assert!(cnc_dllinterface_player_wins());
    });
}
