#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn scenario translation.

Routes every stub global onto crate statics, every stub method/free
hook onto crate::rec_* impls (mirroring scenstub.cpp), and the shipped
`exit(0)` onto the recorder. Usage: patch_scenario_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

IMPLS = """
impl GraphicViewPortClass {
    pub unsafe fn Clear(this: *mut Self) {}
}
impl HouseClass {
    pub unsafe fn Assign_Handicap(this: *mut Self, difficulty: DiffType) {
        crate::rec_assign_handicap(difficulty)
    }
    pub unsafe fn Init() {
        crate::rec_class_init(0)
    }
}
impl CDTimerClass {
    pub unsafe fn Set(this: *mut Self, duration: i32) {
        crate::rec_timer_set(duration)
    }
    pub unsafe fn Time(this: *mut Self) -> bool {
        crate::rec_timer_time()
    }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, theme: ThemeType) {
        crate::rec_theme_queue(theme)
    }
}
impl OptionsClass {
    pub unsafe fn Set(this: *mut Self) {
        crate::rec_options_set()
    }
}
impl ScoreClass {
    pub unsafe fn Init(this: *mut Self) {
        crate::rec_score_init()
    }
    pub unsafe fn Presentation(this: *mut Self) {
        crate::rec_score_presentation()
    }
}
impl LogicClass {
    pub unsafe fn Init(this: *mut Self) {
        crate::rec_logic_init()
    }
}
impl MapClass {
    pub unsafe fn Set_View_Dimensions(this: *mut Self, x: i32, y: i32, w: i32, h: i32) {
        crate::rec_map_set_view(x, y, w, h)
    }
    pub unsafe fn Get_Tab_Height(this: *const Self) -> i32 {
        crate::rec_map_get_tab_height()
    }
    pub unsafe fn Set_Default_Mouse(this: *mut Self, mouse: MouseType) {
        crate::rec_map_set_default_mouse(mouse)
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, flag: bool) {
        crate::rec_map_flag_redraw(flag)
    }
    pub unsafe fn Player_Names(this: *mut Self, flag: i32) {
        crate::rec_map_player_names(flag)
    }
    pub unsafe fn Init_Clear(this: *mut Self) {
        crate::rec_map_init_clear()
    }
    pub unsafe fn Render(this: *mut Self) {
        crate::rec_map_render()
    }
}
impl BaseNodeListClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        crate::rec_base_node_count()
    }
    pub unsafe fn Delete(this: *mut Self, index: i32) {
        crate::rec_base_node_delete(index)
    }
}
impl BaseClass {
    pub unsafe fn Get_Node(this: *const Self, index: i32) -> *mut BaseNodeClass {
        crate::rec_base_get_node(index)
    }
    pub unsafe fn Init(this: *mut Self) {
        crate::rec_base_init()
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(type_: StructType) -> *mut BuildingTypeClass {
        crate::rec_building_type_as_reference(type_)
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(type_: UnitType) -> *mut UnitTypeClass {
        crate::rec_unit_type_as_reference(type_)
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(type_: AircraftType) -> *mut AircraftTypeClass {
        crate::rec_aircraft_type_as_reference(type_)
    }
}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(type_: InfantryType) -> *mut InfantryTypeClass {
        crate::rec_infantry_type_as_reference(type_)
    }
}
impl BuildingClass {
    pub unsafe fn Update_Buildables(this: *mut Self) {
        crate::rec_building_update_buildables()
    }
    pub unsafe fn Limbo(this: *mut Self) {
        crate::rec_building_limbo(this)
    }
    pub unsafe fn Init() {
        crate::rec_class_init(7)
    }
}
impl BuildingListClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        crate::rec_buildings_count()
    }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut BuildingClass {
        crate::rec_buildings_ptr(index)
    }
}
impl ObjectClass {
    pub unsafe fn Init() {
        crate::rec_class_init(1)
    }
}
impl TeamTypeClass {
    pub unsafe fn Init() {
        crate::rec_class_init(2)
    }
}
impl TeamClass {
    pub unsafe fn Init() {
        crate::rec_class_init(3)
    }
}
impl TriggerClass {
    pub unsafe fn Init() {
        crate::rec_class_init(4)
    }
}
impl AircraftClass {
    pub unsafe fn Init() {
        crate::rec_class_init(5)
    }
}
impl AnimClass {
    pub unsafe fn Init() {
        crate::rec_class_init(6)
    }
}
impl BulletClass {
    pub unsafe fn Init() {
        crate::rec_class_init(8)
    }
}
impl InfantryClass {
    pub unsafe fn Init() {
        crate::rec_class_init(9)
    }
}
impl OverlayClass {
    pub unsafe fn Init() {
        crate::rec_class_init(10)
    }
}
impl SmudgeClass {
    pub unsafe fn Init() {
        crate::rec_class_init(11)
    }
}
impl TemplateClass {
    pub unsafe fn Init() {
        crate::rec_class_init(12)
    }
}
impl TerrainClass {
    pub unsafe fn Init() {
        crate::rec_class_init(13)
    }
}
impl UnitClass {
    pub unsafe fn Init() {
        crate::rec_class_init(14)
    }
}
impl FactoryClass {
    pub unsafe fn Init() {
        crate::rec_class_init(15)
    }
}
impl CurrentObjectClass {
    pub unsafe fn Clear_All(this: *mut Self) {
        crate::rec_current_object_clear_all()
    }
}
impl Keyboard {
    pub unsafe fn Clear() {
        crate::rec_keyboard_clear()
    }
}
impl CCMessageBox {
    pub unsafe fn construct_1(this: *mut Self, _caption: i32) {}
    pub unsafe fn Process_3(this: *mut Self, msg: i32, b1: i32, b2: i32) -> i32 {
        crate::rec_msgbox_process_int(msg, b1, b2)
    }
    pub unsafe fn Process_4(this: *mut Self, msg: *const c_char, b1: i32, b2: i32) -> i32 {
        crate::rec_msgbox_process_str(msg, b1, b2)
    }
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, _name: *const c_char) {
        crate::rec_ccfile_construct()
    }
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        crate::rec_ccfile_avail()
    }
}
"""

GLOBALS = {
    "Map": "(*crate::map_ptr())",
    "SeenBuff": "(*crate::seen_buff_ptr())",
    "VisiblePage": "(*crate::visible_page_ptr())",
    "PlayerPtr": "crate::rec_player_ptr()",
    "CountDownTimer": "(*crate::countdown_timer_ptr())",
    "Theme": "(*crate::theme_ptr())",
    "Options": "(*crate::options_ptr())",
    "Score": "(*crate::score_ptr())",
    "Logic": "(*crate::logic_ptr())",
    "Base": "(*crate::base_ptr())",
    "Buildings": "(*crate::buildings_ptr())",
    "Special": "(*crate::special_ptr())",
    "Scenario": "(*crate::scenario_ptr())",
    "ScenPlayer": "(*crate::scen_player_ptr())",
    "ScenDir": "(*crate::scen_dir_ptr())",
    "ScenVar": "(*crate::scen_var_ptr())",
    "ScenarioName": "(*crate::scenario_name_ptr())",
    "BriefingText": "(*crate::briefing_text_ptr())",
    "IntroMovie": "(*crate::intro_movie_ptr())",
    "BriefMovie": "(*crate::brief_movie_ptr())",
    "ActionMovie": "(*crate::action_movie_ptr())",
    "WinMovie": "(*crate::win_movie_ptr())",
    "LoseMovie": "(*crate::lose_movie_ptr())",
    "TransitTheme": "(*crate::transit_theme_ptr())",
    "Whom": "(*crate::whom_ptr())",
    "AreThingiesEnabled": "(*crate::are_thingies_enabled_ptr())",
    "GameToPlay": "(*crate::game_to_play_ptr())",
    "GameActive": "(*crate::game_active_ptr())",
    "RequiredCD": "(*crate::required_cd_ptr())",
    "TutorFlags": "(*crate::tutor_flags_ptr())",
    "SabotagedType": "(*crate::sabotaged_type_ptr())",
    "InMainLoop": "(*crate::in_main_loop_ptr())",
    "Palette": "(*crate::palette_ptr())",
    "GamePalette": "(*crate::game_palette_ptr())",
    "MPlayerGameName": "(*crate::mplayer_game_name_ptr())",
    "MPlayerGamesPlayed": "(*crate::mplayer_games_played_ptr())",
    "MPlayerCurGame": "(*crate::mplayer_cur_game_ptr())",
    "PlaybackGame": "(*crate::playback_game_ptr())",
    "RunningAsDLL": "(*crate::running_as_dll_ptr())",
    "PreserveVQAScreen": "(*crate::preserve_vqa_screen_ptr())",
    "EndCountDown": "(*crate::end_count_down_ptr())",
    "CrateCount": "(*crate::crate_count_ptr())",
    "CrateTimer": "(*crate::crate_timer_ptr())",
    "CrateMaker": "(*crate::crate_maker_ptr())",
    "CarryOverMoney": "(*crate::carry_over_money_ptr())",
    "InterpolationPalette": "(*crate::interpolation_palette_ptr())",
    "InterpolationPaletteChanged": "(*crate::interpolation_palette_changed_ptr())",
    "CurrentObject": "(*crate::current_object_ptr())",
}

HOOKS = (
    ("CCDebugString_53", "crate::rec_debug_string"),
    ("Play_Movie_54", "crate::rec_play_movie"),
    ("Play_Movie_55", "crate::rec_play_movie_theme"),
    ("Read_Scenario_Ini_60", "crate::rec_read_scenario_ini"),
    ("Set_Scenario_Name_78", "crate::rec_set_scenario_name"),
    ("GDI_Ending_75", "crate::rec_gdi_ending"),
    ("Nod_Ending_74", "crate::rec_nod_ending"),
    ("Map_Selection_77", "crate::rec_map_selection"),
    ("Multi_Score_Presentation_72", "crate::rec_multi_score_presentation"),
    ("Prog_End_76", "crate::rec_prog_end"),
    ("Fade_Palette_To_79", "crate::rec_fade_palette_to"),
    ("Call_Back_71", "crate::rec_call_back"),
    ("Show_Mouse_73", "crate::rec_show_mouse"),
    ("Hide_Mouse_65", "crate::rec_hide_mouse"),
    ("Get_Mouse_State_82", "crate::rec_get_mouse_state"),
    ("Set_Palette_57", "crate::rec_set_palette"),
    ("Set_Logic_Page_66", "crate::rec_set_logic_page"),
    ("Invalidate_Cached_Icons_63", "crate::rec_invalidate_cached_icons"),
    ("Fancy_Text_Print_67", "crate::rec_fancy_text_print"),
    ("Speak_69", "crate::rec_speak"),
    ("Stop_Speaking_68", "crate::rec_stop_speaking"),
    ("Is_Speaking_70", "crate::rec_is_speaking"),
    ("GlyphX_Debug_Print_62", "crate::rec_glyphx_debug_print"),
)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for needle in ("pub unsafe fn Start_Scenario_51(",
                   "pub unsafe fn Do_Win_64(",
                   "pub unsafe fn Fixup_Scenario_86(",
                   "pub const StructType_STRUCT_AIRSTRIP:",
                   "pub const ThemeType_THEME_AOI:"):
        if needle not in text:
            raise SystemExit("patch_scenario_td: pin missing: %s" % needle)

    def scenario_repl(m):
        return "crate::scenario_init_%s();" % m.group(1)
    text, n = re.subn(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut\s*\*&raw\s+mut\s+ScenarioInit_15\s*,?\s*\)\)\s*\.postfix_(inc|dec)\(\);",
        scenario_repl, text)
    if n == 0:
        raise SystemExit("patch_scenario_td: ScenarioInit sites missing")

    def lazy_repl(m):
        name = m.group(1)
        base = re.sub(r"_\d+$", "", name)
        if base not in GLOBALS:
            raise SystemExit("patch_scenario_td: unrouted global `%s`" % name)
        return GLOBALS[base]
    text = re.sub(
        r"\(\*std::cell::LazyCell::force_mut\(\s*&mut\s*\*&raw\s+mut\s+(\w+),?\s*\)\)",
        lazy_repl, text)
    if "LazyCell::force_mut" in text:
        # Remaining sites are the routed globals' own static cells in
        # generated.rs (their definitions), which is fine; only fail if
        # a call-site global survived unrouted (checked above by name).
        pass

    crt_fixes = (
        ("((*crate::brief_movie_ptr()).as_mut_ptr())\n                        .into(),",
         "CrtArg::Str(((*crate::brief_movie_ptr()).as_mut_ptr())),"),
        ("((*crate::action_movie_ptr()).as_mut_ptr())\n                        .into(),",
         "CrtArg::Str(((*crate::action_movie_ptr()).as_mut_ptr())),"),
        ("Box::new([(root).into()])", "Box::new([CrtArg::Str(root)])"),
    )
    for old, new in crt_fixes:
        if old not in text:
            raise SystemExit("patch_scenario_td: CrtArg site missing: %s" % old[:50])
        text = text.replace(old, new)

    for old, new in HOOKS:
        if old not in text:
            raise SystemExit("patch_scenario_td: hook `%s` missing" % old)
        text = text.replace(old, new)

    if "cpp2rust_exit(0)" not in text:
        raise SystemExit("patch_scenario_td: exit site missing")
    text = text.replace("cpp2rust_exit(0)", "crate::rec_exit(0)")

    anchor = "pub unsafe fn __cpp2rust_init_globals() {"
    if anchor not in text:
        raise SystemExit("patch_scenario_td: init anchor missing")
    text = text.replace(anchor, IMPLS + "\n" + anchor, 1)

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_scenario_td: braces unbalanced")
    dst.write_text(text)
    print("patch_scenario_td: ok")


if __name__ == "__main__":
    main()
