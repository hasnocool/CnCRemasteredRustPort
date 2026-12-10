// Parity pins read off the shipped `REDALERT/RADAR.CPP` and the RA
// headers (`DEFINES.H`, `DISPLAY.H`, `SESSION.H`, `GADGET.H`,
// `CONQUER.H`), not guessed:
//
//   `One_Time` dims (`RADAR.CPP:148`): RadWidth 80*2, RadX 640-160;
//   activation (`:244`) + `AI` counters (`:1649`): frame 22 activates,
//   41 deactivates;
//   zoom geometry (`:870`, `:986`): 128x128 map -> factor 1 unzoomed
//   with Base (11,3), factor 3 zoomed with Base (1,0);
//   click conversion (`:1185`): inside / outside / -1;
//   plotting (`:1022`): mapped color fill, unmapped black, our-jam
//   infantry in the player bar color;
//   jam mask (`:2642`): per-player bits, GPS reads false.

use cnc_radar::{
    activate_pulse, add_house_list, ai, anim_frame, base_x, base_y, cell_coord, cell_is_plot,
    cell_jammed, cell_on_radar, cell_x, cell_y, click_cell_calc, click_in_radar, coord_cell,
    get_jammed_house, get_jammed_player, is_radar_active, is_radar_existing, is_zoomable,
    is_zoomed, lepton_to_cell, logic_pixel, make_infantry, one_time, plot_radar_pixel,
    radar_activate, radar_pixel, reset, set_cell_color, set_cell_jammed, set_cell_mapped,
    set_house_flags, set_house_remap, set_jammed_house, set_jammed_player, set_map_dims,
    set_occupier, set_player, set_remap_bar, set_seen_width, set_sidebar_active, set_tac_leptons,
    set_tac_pixel, set_tactical_cell, xy_cell, zoom_factor, zoom_mode, BLACK, GAME_NORMAL,
    HOUSE_GREECE, HOUSE_SPAIN, HOUSE_USSR, INFANTRY_E1, REFRESH_SIDEBAR, TBLACK,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn setup_common() {
    reset();
    set_seen_width(640);
    set_map_dims(0, 0, 128, 128);
    set_sidebar_active(true);
    set_player(HOUSE_SPAIN);
}

#[test]
fn constants_pinned() {
    assert_eq!(REFRESH_SIDEBAR, 32766);
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(HOUSE_SPAIN, 0);
    assert_eq!(HOUSE_USSR, 2);
    assert_eq!(BLACK, 12);
    assert_eq!(TBLACK, 0);
}

#[test]
fn one_time_dims() {
    let _s = serial();
    setup_common();
    one_time();
    assert_eq!(cnc_radar::rad_x(), 480);
    assert_eq!(cnc_radar::rad_y(), 14);
    assert_eq!(cnc_radar::rad_width(), 160);
    assert_eq!(cnc_radar::rad_height(), 140);
    assert_eq!(cnc_radar::rad_iwidth(), 146);
    assert_eq!(cnc_radar::rad_iheight(), 130);
}

#[test]
fn zoom_mode_toggles() {
    let _s = serial();
    setup_common();
    one_time();
    assert!(is_zoomable());
    zoom_mode(0);
    assert_eq!(is_zoomed(), 0);
    assert_eq!(zoom_factor(), 1);
    assert_eq!(base_x(), 11);
    assert_eq!(base_y(), 3);
    zoom_mode(0);
    assert_eq!(is_zoomed(), 1);
    assert_eq!(zoom_factor(), 3);
    assert_eq!(base_x(), 1);
    assert_eq!(base_y(), 0);
}

#[test]
fn click_geometry() {
    let _s = serial();
    setup_common();
    one_time();
    set_map_dims(0, 0, 48, 43);
    zoom_mode(xy_cell(30, 40));
    radar_activate(3);
    let mut x = 480 + 6 + 1 + 31;
    let mut y = 14 + 7 + 0 + 16;
    assert_eq!(click_in_radar(&mut x, &mut y, true), 1);
    assert_eq!((x, y), (10, 5));
    assert_eq!(
        click_cell_calc(480 + 6 + 1 + 31, 14 + 7 + 16),
        xy_cell(10, 5)
    );
    let mut ox = 480 + 6 + 200;
    let mut oy = 14 + 7;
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
    assert_eq!(anim_frame(), 24);
}

#[test]
fn plot_mapped_and_unmapped() {
    let _s = serial();
    setup_common();
    one_time();
    zoom_mode(0);
    radar_activate(3);
    cnc_radar::clear_logic();
    let cell = xy_cell(5, 5);
    set_cell_mapped(cell, true);
    set_cell_color(cell, 77, 66);
    plot_radar_pixel(cell);
    let px = 480 + 6 + 11 + 5;
    let py = 14 + 7 + 3 + 5;
    assert_eq!(logic_pixel(px, py), 77);
    let cell2 = xy_cell(6, 5);
    set_cell_mapped(cell2, false);
    set_cell_color(cell2, 77, 66);
    plot_radar_pixel(cell2);
    assert_eq!(logic_pixel(px + 1, py), BLACK);
}

#[test]
fn plot_us_jamming_infantry() {
    let _s = serial();
    setup_common();
    one_time();
    zoom_mode(0);
    radar_activate(3);
    cnc_radar::clear_logic();
    let cell = xy_cell(5, 5);
    set_cell_mapped(cell, true);
    set_cell_color(cell, TBLACK, 66);
    set_cell_jammed(cell, 1 << HOUSE_SPAIN);
    set_remap_bar(HOUSE_USSR, 55);
    set_house_remap(HOUSE_USSR, HOUSE_USSR);
    let obj = make_infantry(INFANTRY_E1, HOUSE_USSR, cell_coord(cell), true);
    set_occupier(cell, obj);
    plot_radar_pixel(cell);
    let px = 480 + 6 + 11 + 5;
    let py = 14 + 7 + 3 + 5;
    assert_eq!(logic_pixel(px, py), 55);
}

#[test]
fn jam_mask_helpers() {
    let _s = serial();
    setup_common();
    add_house_list(HOUSE_USSR);
    add_house_list(HOUSE_GREECE);
    set_jammed_house(HOUSE_USSR, true);
    set_jammed_player(HOUSE_GREECE, true);
    assert!(get_jammed_house(HOUSE_USSR));
    assert!(get_jammed_player(HOUSE_GREECE));
    assert!(!get_jammed_house(HOUSE_SPAIN));
    set_house_flags(HOUSE_USSR, false, false, true);
    assert!(!get_jammed_player(HOUSE_USSR));
    set_jammed_house(HOUSE_USSR, false);
    assert!(!get_jammed_house(HOUSE_USSR));
}

#[test]
fn radar_pixel_stack_and_cell_on_radar() {
    let _s = serial();
    setup_common();
    one_time();
    set_map_dims(0, 0, 48, 43);
    zoom_mode(0);
    radar_activate(3);
    assert!(cell_on_radar(xy_cell(48, 0)));
    assert!(!cell_on_radar(xy_cell(49, 0)));
    assert!(!cell_on_radar(-1));
    radar_pixel(0);
    assert!(cell_is_plot(0));
    assert_eq!(cnc_radar::pixel_ptr(), 1);
    let _ = activate_pulse();
}

#[test]
fn coord_helpers() {
    let _s = serial();
    assert_eq!(xy_cell(5, 7), 5 + (7 << 7));
    assert_eq!(cell_x(-1), 127);
    assert_eq!(cell_y(-1), 127);
    assert_eq!(coord_cell(cell_coord(xy_cell(9, 11))), xy_cell(9, 11));
    assert_eq!(lepton_to_cell(300), 1);
    assert_eq!(lepton_to_cell(200), 1);
    assert_eq!(cell_jammed(xy_cell(1, 1)), 0);
}
