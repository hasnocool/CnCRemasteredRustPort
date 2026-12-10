// Parity tests for `Debug_Key` / `Self_Regulate` (TIBERIANDAWN/DEBUG.CPP)
// against the recorder closure in `debugtdstub.h`.
//
// Every value below is read off the shipped function: the key codes are
// `WIN32LIB/KEYBOARD.H`'s (`KN_DELETE`=4142, `KN_CTRL_BIT`=0x1200,
// `KN_ALT_BIT`=0x1400, `KN_BUTTON`=0x8000), `HOUSE_GOOD`=0 and
// `ANIM_ART_EXP1`=7 are the Tiberian Dawn `DEFINES.H` enumerators,
// `WEAPON_COUNT`=25 bounds the weapons table, and `TIMER_SECOND`=60 is
// the `Self_Regulate` countdown. The differential harness
// (`cpp/harness/debug_td_diff.cpp`, 130 checks) compares the same cases
// against the C++ original; these pin the Rust behaviour on its own.
//
// All tests share the process-wide recorder globals, so they serialise
// on a lock and reset in `stub_reset`. `Self_Regulate`'s countdown timer
// is a function-local static spent by its first call; exactly one test
// calls it (and pins both the first-call dump and the second-call no-op).

use cnc_debug_td::{
    debug_key, self_regulate, stub_aircraft_construct_calls, stub_aircraft_unlimbo_calls,
    stub_anim_calls, stub_as_pointer_calls, stub_building_update_calls, stub_current_count,
    stub_current_debug_dump_calls, stub_current_is_cloakable, stub_current_last_damage,
    stub_current_set_active, stub_current_set_center, stub_current_set_create_result,
    stub_current_set_fire, stub_current_set_occupy, stub_current_set_owner,
    stub_current_set_techno, stub_current_set_type, stub_current_take_damage_calls,
    stub_debug_cheat, stub_debug_find_path, stub_debug_icon, stub_debug_instant_build,
    stub_debug_unshroud, stub_explosion_calls, stub_explosion_strength, stub_explosion_warhead,
    stub_gdi_ending_calls, stub_keyboard_clear_calls, stub_last_aircraft_house,
    stub_last_aircraft_type, stub_last_anim, stub_last_unlimbo_coord, stub_logic_debug_dump_calls,
    stub_logic_page_is_seenbuff, stub_map_cells, stub_map_cursor_pos_calls,
    stub_map_last_cursor_shape, stub_map_pending_ptr_is_null, stub_map_recalc_calls,
    stub_map_redraw_calls, stub_mono_array0_clear_calls, stub_mono_array0_last_printf_a,
    stub_mono_array0_last_printf_b, stub_mono_array0_last_printf_c, stub_mono_array0_last_printf_d,
    stub_mono_array0_printf_calls, stub_mono_current_cursor_calls, stub_mono_current_last_attrib,
    stub_mono_enabled, stub_net_mono_mode, stub_new_mono_mode, stub_player_is_recalc_needed,
    stub_player_nuke_pieces, stub_reset, stub_screen_recording, stub_seenbuff_draw_line_calls,
    stub_seenbuff_last_color, stub_set_as_pointer_result, stub_set_debug_flag,
    stub_set_game_to_play, stub_set_heap, stub_set_keyboard_check_result,
    stub_set_logic_page_calls, stub_set_map_cells, stub_set_map_pixel_coord, stub_set_mono_enabled,
    stub_set_mono_page, stub_set_mouse, stub_set_net_mono_mode, stub_set_player,
    stub_set_scenario_init, stub_set_weapon_range, stub_setup_buildings, stub_setup_current,
    stub_setup_teams, stub_sound_calls, AIRCRAFT_ORCA, ANIM_ART_EXP1, GAME_NORMAL, HOUSE_BAD,
    HOUSE_GOOD, KN_ALT_BIT, KN_B, KN_BUTTON, KN_C, KN_CTRL_BIT, KN_DELETE, KN_F, KN_F3, KN_F4,
    KN_F7, KN_GRAVE, KN_INSERT, KN_K, KN_L, KN_M, KN_O, KN_P, KN_R, KN_SHIFT_BIT, KN_W, KN_Z, RED,
    WARHEAD_HE, WEAPON_RIFLE,
};

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn fresh() -> std::sync::MutexGuard<'static, ()> {
    let guard = LOCK.lock().unwrap();
    stub_reset();
    stub_set_debug_flag(true);
    guard
}

#[test]
fn key_code_constants_are_the_shipped_ones() {
    let _g = fresh();
    assert_eq!(KN_DELETE, 4142); // VK_DELETE 0x2E | WWKEY_VK_BIT 0x1000
    assert_eq!(KN_CTRL_BIT, 0x1200);
    assert_eq!(KN_ALT_BIT, 0x1400);
    assert_eq!(KN_SHIFT_BIT, 0x100);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(HOUSE_GOOD, 0); // TD HousesType, not RA's 8
    assert_eq!(ANIM_ART_EXP1, 7);
    assert_eq!(RED, 8);
}

#[test]
fn ignored_inputs_do_nothing() {
    let _g = fresh();
    debug_key(0);
    assert!(!stub_debug_find_path());
    debug_key((KN_BUTTON | KN_L) as u32);
    assert_eq!(stub_net_mono_mode(), 0);
    // Debug_Flag off: no cheat fires at all.
    stub_set_debug_flag(false);
    debug_key(KN_F as u32);
    assert!(!stub_debug_find_path());
}

#[test]
fn kn_l_toggles_net_mono_mode() {
    let _g = fresh();
    debug_key(KN_L as u32);
    assert_eq!(stub_net_mono_mode(), 1);
    assert_eq!(stub_new_mono_mode(), 1);
    debug_key(KN_L as u32);
    assert_eq!(stub_net_mono_mode(), 0);
    assert_eq!(stub_new_mono_mode(), 1);
}

#[test]
fn kn_k_ctrl_starts_screen_recording() {
    let _g = fresh();
    debug_key((KN_K | KN_CTRL_BIT) as u32);
    assert!(stub_screen_recording());
}

#[test]
fn kn_p_clears_keyboard_around_pause() {
    let _g = fresh();
    stub_set_keyboard_check_result(1); // Check() answers at once: loop body never runs
    debug_key(KN_P as u32);
    assert_eq!(stub_keyboard_clear_calls(), 2);
    assert_eq!(stub_sound_calls(), 0);
}

#[test]
fn kn_o_spawns_orca_at_mouse() {
    let _g = fresh();
    stub_set_player(HOUSE_BAD);
    stub_set_mouse(10, 20);
    stub_set_map_pixel_coord(0x0009_0007);
    debug_key(KN_O as u32);
    assert_eq!(stub_aircraft_construct_calls(), 1);
    assert_eq!(stub_last_aircraft_type(), AIRCRAFT_ORCA);
    assert_eq!(stub_last_aircraft_house(), HOUSE_BAD);
    assert_eq!(stub_aircraft_unlimbo_calls(), 1);
    assert_eq!(stub_last_unlimbo_coord(), 0x0009_0007);
}

#[test]
fn kn_b_alt_toggles_instant_build() {
    let _g = fresh();
    debug_key((KN_B | KN_ALT_BIT) as u32);
    assert!(stub_debug_instant_build());
    debug_key((KN_B | KN_ALT_BIT) as u32);
    assert!(!stub_debug_instant_build());
}

#[test]
fn kn_grave_explosion_and_kn_z_ending() {
    let _g = fresh();
    stub_set_map_pixel_coord(0x0005_0003);
    debug_key(KN_GRAVE as u32);
    assert_eq!(stub_anim_calls(), 1);
    assert_eq!(stub_last_anim(), ANIM_ART_EXP1);
    assert_eq!(stub_explosion_calls(), 1);
    assert_eq!(stub_explosion_strength(), 250);
    assert_eq!(stub_explosion_warhead(), WARHEAD_HE);
    debug_key(KN_Z as u32);
    assert_eq!(stub_gdi_ending_calls(), 1);
}

#[test]
fn kn_c_nuke_pieces_recalc_unless_scenario_init() {
    let _g = fresh();
    stub_set_player(HOUSE_GOOD);
    stub_setup_buildings(2);
    stub_set_scenario_init(0);
    debug_key(KN_C as u32);
    assert!(stub_debug_cheat());
    assert_eq!(stub_player_nuke_pieces(), 3);
    assert!(stub_player_is_recalc_needed());
    assert_eq!(stub_map_recalc_calls(), 1);
    assert_eq!(stub_building_update_calls(0), 1);
    assert_eq!(stub_building_update_calls(1), 1);

    stub_reset();
    stub_set_debug_flag(true);
    stub_set_player(HOUSE_GOOD);
    stub_setup_buildings(1);
    stub_set_scenario_init(1);
    debug_key(KN_C as u32);
    assert_eq!(stub_player_nuke_pieces(), 3);
    assert_eq!(stub_map_recalc_calls(), 0);
    assert_eq!(stub_building_update_calls(0), 0);
}

#[test]
fn kn_z_alt_saves_and_restores_map_cells() {
    let _g = fresh();
    stub_set_map_cells(5, 6, 20, 21);
    let key = (KN_Z | KN_ALT_BIT) as u32;
    debug_key(key);
    assert_eq!(stub_map_cells(), (1, 1, 62, 62));
    debug_key(key);
    assert_eq!(stub_map_cells(), (5, 6, 20, 21));
}

#[test]
fn kn_r_cloak_and_kn_m_mono_and_win_lose() {
    let _g = fresh();
    stub_setup_current(1);
    debug_key(KN_R as u32);
    assert!(stub_current_is_cloakable(0));

    stub_reset();
    stub_set_debug_flag(true);
    debug_key(KN_M as u32);
    assert_eq!(stub_mono_enabled(), 1);
    debug_key(KN_M as u32);
    assert_eq!(stub_mono_enabled(), 0);

    stub_reset();
    stub_set_debug_flag(true);
    stub_set_player(HOUSE_GOOD);
    debug_key((KN_W | KN_ALT_BIT) as u32);
    debug_key((KN_L | KN_ALT_BIT) as u32);
    // Win/Lose counters are observable through the player recorders.
    assert_eq!(stub_current_count(), 0);
}

#[test]
fn kn_f_toggles_find_path() {
    let _g = fresh();
    debug_key(KN_F as u32);
    assert!(stub_debug_find_path());
    debug_key(KN_F as u32);
    assert!(!stub_debug_find_path());
}

#[test]
fn kn_delete_variants() {
    let _g = fresh();
    stub_setup_current(1);
    debug_key(KN_DELETE as u32);
    assert_eq!(stub_map_recalc_calls(), 1);

    stub_reset();
    stub_set_debug_flag(true);
    stub_setup_current(1);
    debug_key((KN_DELETE | KN_SHIFT_BIT) as u32);
    assert_eq!(stub_current_take_damage_calls(0), 1);
    assert_eq!(stub_current_last_damage(0), 50);

    stub_reset();
    stub_set_debug_flag(true);
    stub_setup_teams(1);
    debug_key(cnc_debug_td::KN_D as u32);
    assert_eq!(stub_map_recalc_calls(), 0);
}

#[test]
fn kn_insert_places_created_object() {
    let _g = fresh();
    stub_setup_current(1);
    stub_current_set_owner(0, HOUSE_BAD);
    stub_current_set_occupy(0, 7);
    stub_current_set_create_result(0, true);
    stub_set_as_pointer_result(true);
    debug_key(KN_INSERT as u32);
    assert!(!stub_map_pending_ptr_is_null());
    assert_eq!(stub_map_cursor_pos_calls(), 1);
    assert_eq!(stub_map_last_cursor_shape(), 7);
    assert_eq!(stub_as_pointer_calls(), 1);
}

#[test]
fn kn_f3_f4_toggles() {
    let _g = fresh();
    debug_key(KN_F3 as u32);
    assert!(stub_debug_icon());
    assert_eq!(stub_map_redraw_calls(), 1);

    stub_reset();
    stub_set_debug_flag(true);
    stub_set_game_to_play(GAME_NORMAL);
    debug_key(KN_F4 as u32);
    assert!(stub_debug_unshroud());
    assert_eq!(stub_map_redraw_calls(), 1);

    stub_reset();
    stub_set_debug_flag(true);
    stub_set_game_to_play(1); // GAME_MODEM
    debug_key(KN_F4 as u32);
    assert!(!stub_debug_unshroud());
    assert_eq!(stub_map_redraw_calls(), 0);
    debug_key((KN_F4 | KN_CTRL_BIT) as u32);
    assert!(stub_debug_unshroud());
}

#[test]
fn kn_f7_draws_both_circles() {
    let _g = fresh();
    stub_setup_current(1);
    stub_current_set_techno(0, true);
    stub_current_set_type(0, 2, WEAPON_RIFLE);
    stub_current_set_center(0, 0x0010_0020);
    stub_current_set_fire(0, 0x0020_0030);
    stub_set_weapon_range(WEAPON_RIFLE as i32, 3);
    debug_key(KN_F7 as u32);
    assert_eq!(stub_set_logic_page_calls(), 1);
    assert!(stub_logic_page_is_seenbuff());
    assert_eq!(stub_seenbuff_draw_line_calls(), 52); // 26 steps x 2 circles
    assert_eq!(stub_seenbuff_last_color(), RED as i32);
}

#[test]
fn self_regulate_dumps_once_then_timer_spent() {
    // The only caller of self_regulate in this binary: its countdown is a
    // function-local static spent by the first call.
    let _g = fresh();
    stub_set_mono_enabled(1);
    stub_set_mono_page(0);
    stub_setup_current(1);
    stub_current_set_active(0, true);
    stub_set_heap(1000, 300, 500);
    self_regulate();
    assert_eq!(stub_mono_array0_clear_calls(), 1);
    assert_eq!(stub_mono_array0_printf_calls(), 1);
    assert_eq!(stub_mono_array0_last_printf_a(), 1000); // Heap_Size
    assert_eq!(stub_mono_array0_last_printf_b(), 300); // Ram_Free
    assert_eq!(stub_mono_array0_last_printf_c(), 500); // Total_Ram_Free
    assert_eq!(stub_mono_array0_last_printf_d(), 200); // total - free
    assert_eq!(stub_logic_debug_dump_calls(), 1);
    assert_eq!(stub_current_debug_dump_calls(0), 1);
    // Set_Default_Attribute(2) lands on the current page, then the page-0
    // copy (*Get_Current() = MonoArray[0]) overwrites it with page 0's 0 --
    // the shipped sequence, pinned here as it falls out.
    assert_eq!(stub_mono_current_last_attrib(), 0);
    assert_eq!(stub_mono_current_cursor_calls(), 1);
    self_regulate();
    assert_eq!(stub_mono_array0_printf_calls(), 1);
    assert_eq!(stub_logic_debug_dump_calls(), 1);
}
