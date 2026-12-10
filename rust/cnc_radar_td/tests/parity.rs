// Parity pins read off the shipped `TIBERIANDAWN/RADAR.CPP` and the TD
// headers, not guessed:
//
//   `One_Time` dims (`RADAR.CPP:126`): factor 0 -> RadWidth 80,
//   RadX 640-80, RadIWidth 72; factor 1 -> RadWidth 160, RadIWidth 128;
//   activation (`:212`) + `AI` counters (`:1295`): frame 22 activates,
//   deactivation runs to MAX_RADAR_FRAMES 41;
//   zoom geometry (`:665`): 64x64 map -> factor 1 unzoomed with
//   Base (5,3), factor 6 zoomed with Base (0,1);
//   click conversion (`:909`): inside / outside;
//   plotting (`:763`): visible color fill, invisible black.

use cnc_radar_td::{
    ai, anim_frame, base_x, base_y, cell_coord, cell_is_plot, cell_on_radar, cell_x, cell_y,
    click_cell_calc, click_in_radar, coord_cell, is_radar_active, is_radar_existing, is_zoomed,
    lepton_to_cell, logic_pixel, one_time, plot_radar_pixel, radar_activate, radar_pixel, reset,
    set_cell_color, set_cell_visible, set_map_dims, set_player, set_resolution_factor,
    set_seen_width, set_sidebar_active, set_tab_height, set_tac_leptons, set_tac_pixel,
    set_tactical_cell, xy_cell, zoom_factor, zoom_mode, BLACK, GAME_GLYPHX_MULTIPLAYER,
    GAME_NORMAL, HOUSE_GOOD, HOUSE_MULTI4, REFRESH_SIDEBAR, TBLACK,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn setup_common() {
    reset();
    set_seen_width(640);
    set_map_dims(0, 0, 64, 64);
    set_sidebar_active(true);
    set_player(HOUSE_GOOD);
    set_tab_height(15);
    set_resolution_factor(0);
}

#[test]
fn constants_pinned() {
    assert_eq!(REFRESH_SIDEBAR, 32766);
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(GAME_GLYPHX_MULTIPLAYER, 5);
    assert_eq!(HOUSE_GOOD, 0);
    assert_eq!(HOUSE_MULTI4, 6);
    assert_eq!(BLACK, 12);
    assert_eq!(TBLACK, 0);
}

#[test]
fn one_time_dims() {
    let _s = serial();
    setup_common();
    one_time();
    assert_eq!(cnc_radar_td::rad_x(), 560);
    assert_eq!(cnc_radar_td::rad_y(), 14);
    assert_eq!(cnc_radar_td::rad_width(), 80);
    assert_eq!(cnc_radar_td::rad_height(), 70);
    assert_eq!(cnc_radar_td::rad_iwidth(), 72);
    assert_eq!(cnc_radar_td::rad_iheight(), 69);
}

#[test]
fn one_time_dims_factor1() {
    let _s = serial();
    setup_common();
    set_resolution_factor(1);
    one_time();
    assert_eq!(cnc_radar_td::rad_x(), 480);
    assert_eq!(cnc_radar_td::rad_width(), 160);
    assert_eq!(cnc_radar_td::rad_iwidth(), 128);
    assert_eq!(cnc_radar_td::rad_iheight(), 128);
}

#[test]
fn zoom_mode_toggles() {
    let _s = serial();
    setup_common();
    one_time();
    zoom_mode(0);
    assert_eq!(is_zoomed(), 0);
    assert_eq!(zoom_factor(), 1);
    assert_eq!(base_x(), 5);
    assert_eq!(base_y(), 3);
    zoom_mode(0);
    assert_eq!(is_zoomed(), 1);
    assert_eq!(zoom_factor(), 6);
    assert_eq!(base_x(), 0);
    assert_eq!(base_y(), 1);
}

#[test]
fn click_geometry() {
    let _s = serial();
    setup_common();
    one_time();
    zoom_mode(0);
    radar_activate(3);
    let mut x = 560 + 4 + 5 + 10;
    let mut y = 14 + 1 + 3 + 5;
    assert_eq!(click_in_radar(&mut x, &mut y, true), 1);
    assert_eq!((x, y), (10, 5));
    assert_eq!(
        click_cell_calc(560 + 4 + 5 + 10, 14 + 1 + 3 + 5),
        xy_cell(10, 5)
    );
    let mut ox = 560 + 4 + 200;
    let mut oy = 14 + 1;
    assert_eq!(click_in_radar(&mut ox, &mut oy, true), 0);
}

#[test]
fn click_fallback_display_calc() {
    let _s = serial();
    setup_common();
    one_time();
    set_tac_pixel(0, 0);
    set_tac_leptons(32767, 32767);
    set_tactical_cell(0);
    assert_eq!(click_cell_calc(24, 24), xy_cell(1, 1));
    assert_eq!(click_cell_calc(100000, 24), -1);
}

#[test]
fn activation_animation() {
    let _s = serial();
    setup_common();
    one_time();
    assert!(!radar_activate(1));
    let mut key = 0;
    for _ in 0..25 {
        ai(&mut key, 0, 0);
    }
    assert!(is_radar_existing());
    assert!(is_radar_active());
    assert_eq!(anim_frame(), 22);
    radar_activate(0);
    for _ in 0..25 {
        ai(&mut key, 0, 0);
    }
    assert!(!is_radar_active());
    assert_eq!(anim_frame(), 41);
}

#[test]
fn plot_visible_and_invisible() {
    let _s = serial();
    setup_common();
    one_time();
    zoom_mode(0);
    radar_activate(3);
    cnc_radar_td::clear_logic();
    let cell = xy_cell(5, 5);
    set_cell_visible(cell, true);
    set_cell_color(cell, 77, 66);
    plot_radar_pixel(cell);
    let px = 560 + 4 + 5 + 5;
    let py = 14 + 1 + 3 + 5;
    assert_eq!(logic_pixel(px, py), 77);
    let cell2 = xy_cell(6, 5);
    set_cell_visible(cell2, false);
    set_cell_color(cell2, 77, 66);
    plot_radar_pixel(cell2);
    assert_eq!(logic_pixel(px + 1, py), BLACK);
}

#[test]
fn radar_pixel_stack_and_cell_on_radar() {
    let _s = serial();
    setup_common();
    one_time();
    set_map_dims(0, 0, 48, 43);
    zoom_mode(0);
    radar_activate(3);
    assert!(cell_on_radar(xy_cell(47, 0)));
    assert!(!cell_on_radar(xy_cell(48, 0)));
    assert!(!cell_on_radar(-1));
    radar_pixel(0);
    assert!(cell_is_plot(0));
    assert_eq!(cnc_radar_td::pixel_ptr(), 1);
}

#[test]
fn coord_helpers() {
    let _s = serial();
    assert_eq!(xy_cell(5, 7), 5 + (7 << 6));
    assert_eq!(cell_x(-1), 63);
    assert_eq!(cell_y(-1), 63);
    assert_eq!(coord_cell(cell_coord(xy_cell(9, 11))), xy_cell(9, 11));
    assert_eq!(lepton_to_cell(300), 1);
    assert_eq!(lepton_to_cell(200), 1);
}
