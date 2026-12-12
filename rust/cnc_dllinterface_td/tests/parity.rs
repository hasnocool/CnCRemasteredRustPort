//! Parity pins for `cnc_dllinterface_td` (TIBERIANDAWN/DLLInterface.cpp).
//!
//! Every expected value below is the shipped behaviour read off the
//! pristine source (the differential harness
//! `cpp/harness/dllinterface_td_diff.cpp` additionally compares both
//! sides over the same batteries). The stub recorders are the
//! translated closure, so recorder reads here are the same reads the
//! harness makes.

use cnc_dllinterface_td::*;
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
        // CNC_DLL_API_VERSION (0x102 = 258) for every input.
        for v in [0u32, 1, 0x100, 0x102, 258, 0xFFFF_FFFF] {
            assert_eq!(CNC_Version_279(v), 258, "version_in={v:#x}");
            assert_eq!(cnc_dllinterface_td_version(v), 258, "wrapper v={v:#x}");
        }
    });
}

#[test]
fn coord_packing_td_6bit() {
    with_lock(|| unsafe {
        // TD FUNCTION.H: XY_Cell packs (y<<6)|x (6-bit cells);
        // Cell_X masks 0x3F, Cell_Y shifts right 6.
        let cell = XY_Cell_8(5, 9);
        assert_eq!(cell, (9 << 6) | 5);
        assert_eq!(Cell_X_12(cell), 5);
        assert_eq!(Cell_Y_13(cell), 9);
        // XY_Coord(x, y) = MAKE_LONG(y, x): low word y, high word x.
        // Coord_X reads LOW_WORD and Coord_Y reads HIGH_WORD, so the
        // shipped TD helpers return Coord_X(XY_Coord(x,y)) == y and
        // Coord_Y(XY_Coord(x,y)) == x.
        let c = XY_Coord_9(3, 7);
        assert_eq!(c, 0x0003_0007);
        assert_eq!(Coord_X_10(c), 7);
        assert_eq!(Coord_Y_11(c), 3);
    });
}

#[test]
fn rand_lcg_sequence() {
    with_lock(|| unsafe {
        // Deterministic LCG shared with the C++ stub: seed 0 (the stub
        // timeGetTime() returns 0), first values hand-computed from

        // state = state * 1103515245 + 12345, out = (state >> 16) & 0x7FFF.
        cnc_dllinterface_td_srand(0);
        assert_eq!(cnc_dllinterface_td_rand(), 0);
        assert_eq!(cnc_dllinterface_td_rand(), 21468);
        cnc_dllinterface_td_srand(1);
        assert_eq!(cnc_dllinterface_td_rand(), 16838);
    });
}

#[test]
fn pack1_wire_sizes() {
    with_lock(|| {
        // DLLInterface.h wire structs sit under `#pragma pack(1)`:
        // CNCStaticCellStruct = char[32] + int = 36 bytes.
        assert_eq!(std::mem::size_of::<CNCStaticCellStruct>(), 36);
        // CNCSpiedInfoStruct = 3 * int = 12 bytes.
        assert_eq!(std::mem::size_of::<CNCSpiedInfoStruct>(), 12);
        // CNCPlayerInfoStruct packed sum: 64+1+4+8+4+4+1+1+1+4+1+4+4
        // + 32*12 + 4+4 + 16384*1 + 4+4+1 = 16886 bytes.
        assert_eq!(std::mem::size_of::<CNCPlayerInfoStruct>(), 16886);
    });
}
#[test]
fn palette_round_trip() {
    with_lock(|| unsafe {
        // CNC_Get_Palette copies the 256x3 CurrentPalette.
        let mut pattern = [[0u8; 3]; 256];
        for (i, px) in pattern.iter_mut().enumerate() {
            for (j, b) in px.iter_mut().enumerate() {
                *b = ((i * 7 + j * 13 + 3) & 0xFF) as u8;
            }
        }
        let mut out = [[0xAAu8; 3]; 256];
        cnc_dllinterface_td_set_current_palette(pattern.as_mut_ptr() as *mut u8);
        assert!(cnc_dllinterface_td_get_palette(&mut out));
        assert_eq!(out, pattern);
    });
}

#[test]
fn difficulty_round_trip() {
    with_lock(|| unsafe {
        // GAME_NORMAL (default): Set_Scenario_Difficulty records
        // into Stub_SetDifficultyLast verbatim.
        for d in [-1i32, 0, 1, 2, 3] {
            cnc_dllinterface_td_set_difficulty(d);
            assert_eq!(cnc_dllinterface_td_stub_set_difficulty_last(), d, "d={d}");
        }
    });
}

#[test]
fn visible_page_null_and_stub_buffer() {
    with_lock(|| unsafe {
        // Null buffer: false, width/height untouched. With a buffer
        // the stub graphic buffer has no backing store: also false.
        let (mut w, mut h) = (111u32, 222u32);
        assert!(!cnc_dllinterface_td_get_visible_page(
            std::ptr::null_mut(),
            &mut w,
            &mut h
        ));
        assert_eq!((w, h), (111, 222));
        let mut buf = [0xAAu8; 64];
        assert!(!cnc_dllinterface_td_get_visible_page(
            buf.as_mut_ptr(),
            &mut w,
            &mut h
        ));
        assert_eq!((w, h), (111, 222));
        assert_eq!(buf, [0xAAu8; 64]);
    });
}

#[test]
fn multiplayer_data_invalid_counts() {
    with_lock(|| unsafe {
        let mut options: CNCMultiplayerOptionsStruct = std::mem::zeroed();
        let mut players: [CNCPlayerInfoStruct; 1] = [std::mem::zeroed(); 1];
        for (num, max) in [(0, 8), (-3, 8), (9, 8), (1, 0)] {
            assert!(
                !cnc_dllinterface_td_set_multiplayer_data(
                    0,
                    &mut options,
                    num,
                    players.as_mut_ptr(),
                    max,
                ),
                "num={num} max={max}"
            );
        }
    });
}

#[test]
fn clear_and_select_object() {
    with_lock(|| unsafe {
        // GAME_NORMAL: player context resolves; empty stub object
        // lists mean selection finds nothing.
        for id in [0u64, 1, 12345, u64::MAX] {
            assert!(cnc_dllinterface_td_clear_object_selection(id), "id={id}");
        }
        for t in [
            DllObjectTypeEnum_INFANTRY as i32,
            DllObjectTypeEnum_UNIT as i32,
            DllObjectTypeEnum_AIRCRAFT as i32,
            DllObjectTypeEnum_BUILDING as i32,
            DllObjectTypeEnum_VESSEL as i32,
            999,
        ] {
            assert!(!cnc_dllinterface_td_select_object(0, t, 42), "type={t}");
        }
    });
}

#[test]
fn set_home_cell_stores_xy_cell() {
    with_lock(|| unsafe {
        // GAME_NORMAL: MultiplayerStartPositions[0] = XY_Cell(x, y)
        // with TD 6-bit packing (y<<6)|x.
        for (x, y) in [(0, 0), (3, 7), (63, 63), (10, 20)] {
            cnc_dllinterface_td_set_home_cell(x, y, 0);
            assert_eq!(
                cnc_dllinterface_td_multiplayer_start_position0(),
                XY_Cell_8(x, y) as i32,
                "x={x} y={y}"
            );
        }
    });
}

#[test]
fn get_game_state_default_paths() {
    with_lock(|| unsafe {
        // GAME_STATE_NONE (0) and unknown states: false, buffer
        // untouched.
        let mut buf = [0xAAu8; 32];
        assert!(!cnc_dllinterface_td_get_game_state(
            0,
            0,
            buf.as_mut_ptr(),
            32
        ));
        assert_eq!(buf, [0xAAu8; 32]);
        assert!(!cnc_dllinterface_td_get_game_state(
            999,
            0,
            buf.as_mut_ptr(),
            32
        ));
        assert_eq!(buf, [0xAAu8; 32]);
    });
}

#[test]
fn human_team_wins_sets_player_wins() {
    with_lock(|| unsafe {
        // No multiplayer players: Force_Human_Team_Wins only sets
        // PlayerWins = true.
        assert!(!cnc_dllinterface_td_player_wins());
        cnc_dllinterface_td_handle_human_team_wins(0);
        assert!(cnc_dllinterface_td_player_wins());
    });
}

#[test]
fn wire_size_offset_wrappers() {
    with_lock(|| unsafe {
        // Index order shared with lib.rs / the harness.
        assert_eq!(cnc_dllinterface_td_wire_size(0), 36);
        assert_eq!(cnc_dllinterface_td_wire_size(26), 12);
        assert_eq!(cnc_dllinterface_td_wire_size(27), 16886);
        assert_eq!(cnc_dllinterface_td_wire_size(999), 0);
        assert_eq!(cnc_dllinterface_td_wire_offset(5), 64);
        assert_eq!(cnc_dllinterface_td_wire_offset(999), 0);
    });
}
