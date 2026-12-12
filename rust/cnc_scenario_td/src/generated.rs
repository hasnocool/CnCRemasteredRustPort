use std::ffi::{c_char};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_COUNT: HousesType = 8;
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
pub type ThemeType = c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AOI: ThemeType = 14;
pub const ThemeType_THEME_COUNT: ThemeType = 15;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_IPX: GameType = 1;
pub const GameType_GAME_SERIAL: GameType = 2;
pub const GameType_GAME_MODEM: GameType = 3;
pub const GameType_GAME_COUNT: GameType = 4;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_COUNT: StructType = 66;
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_COUNT: WeaponType = 21;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub unsafe fn operator_post_inc_0(mut index: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*index);
    (*index) = ((((*index) as i32) + (1)) as InfantryType);
    return old;
}
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_COUNT: UnitType = 23;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCENPLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCENPLAYER_GOOD: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCENPLAYER_BAD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCENPLAYER_COUNT: ScenarioPlayerType = 2;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCENDIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCENDIR_NORTH: ScenarioDirType = 0;
pub const ScenarioDirType_SCENDIR_EAST: ScenarioDirType = 1;
pub const ScenarioDirType_SCENDIR_SOUTH: ScenarioDirType = 2;
pub const ScenarioDirType_SCENDIR_WEST: ScenarioDirType = 3;
pub const ScenarioDirType_SCENDIR_COUNT: ScenarioDirType = 4;
pub type MouseType = u8;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_COUNT: MouseType = 1;
pub unsafe fn Lepton_To_Pixel_1(mut lepton: i32) -> i32 {
    return (((((lepton) * (24)) + ((256) / (2)))
        - (if ((lepton) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub ActLike: HousesType,
    pub Credits: i32,
    pub NukePieces: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScoreClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LogicClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseNodeClass {
    pub Type: StructType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseNodeListClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseClass {
    pub Nodes: BaseNodeListClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub MaxStrength: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub IsInLimbo: u32,
    pub House: *mut HouseClass,
    pub Class: *const BuildingTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingListClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub Pre: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub Primary: WeaponType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {
    pub IsFraidyCat: bool,
    pub IsAvoidingTiberium: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FactoryClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CurrentObjectClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialStub {
    pub IsJurassic: u32,
    pub ModernBalance: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBox {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCFileClass {}
pub unsafe fn Start_Scenario_51(mut root: *mut c_char, mut briefing: bool) -> bool {
    if !(unsafe { Read_Scenario_52(root) }) {
        (unsafe { crate::rec_debug_string(c"C&C95 - Failed to read scenario.\n".as_ptr()) });
        return (false);
    }
    (unsafe { crate::rec_debug_string(c"C&C95 - Scenario read OK.\n".as_ptr()) });
    if ((*crate::scenario_ptr()) < (20_u32))
        && ((!((*crate::special_ptr()).IsJurassic != 0))
            || (!(*crate::are_thingies_enabled_ptr())))
    {
        if ((*crate::scenario_ptr()) != (1_u32))
            || (((*crate::whom_ptr()) as i32)
                == (HousesType_HOUSE_GOOD as i32))
        {
            (unsafe {
                crate::rec_play_movie(
                    ((*crate::intro_movie_ptr()).as_mut_ptr())
                        .cast_const(),
                )
            });
        }
        if briefing {
            (*crate::preserve_vqa_screen_ptr()) =
                (((*crate::scenario_ptr()) == (1_u32)) as i32);
            (unsafe {
                crate::rec_play_movie(
                    ((*crate::brief_movie_ptr()).as_mut_ptr())
                        .cast_const(),
                )
            });
        }
        (unsafe {
            crate::rec_play_movie_theme(
                ((*crate::action_movie_ptr()).as_mut_ptr())
                    .cast_const(),
                (*crate::transit_theme_ptr()),
            )
        });
        if (((*crate::transit_theme_ptr()) as i32)
            == (ThemeType_THEME_NONE as i32))
        {
            (unsafe {
                ThemeClass::Queue_Song(
                    &raw mut (*crate::theme_ptr()),
                    ThemeType_THEME_AOI,
                )
            });
        }
    } else {
        (unsafe {
            crate::rec_play_movie(
                ((*crate::brief_movie_ptr()).as_mut_ptr())
                    .cast_const(),
            )
        });
        (unsafe {
            crate::rec_play_movie_theme(
                ((*crate::action_movie_ptr()).as_mut_ptr())
                    .cast_const(),
                (*crate::transit_theme_ptr()),
            )
        });
        let mut buffer: [c_char; 25] = [(0 as c_char); 25];
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s.VQA".as_ptr(),
                Box::new([
                    CrtArg::Str(((*crate::brief_movie_ptr()).as_mut_ptr())),
                ]),
            )
        });
        let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct(&raw mut file, (buffer.as_mut_ptr()).cast_const());
        if (((*crate::game_to_play_ptr()) as i32)
            == (GameType_GAME_NORMAL as i32))
            && (!(unsafe { CCFileClass::Is_Available(&raw mut file) }))
        {
            (unsafe {
                GraphicViewPortClass::Clear(
                    &raw mut (*crate::visible_page_ptr()),
                )
            });
            (unsafe {
                crate::rec_set_palette((*crate::game_palette_ptr()))
            });
            let mut oldinmain: bool =
                (*crate::in_main_loop_ptr());
            (*crate::in_main_loop_ptr()) = true;
            (*crate::in_main_loop_ptr()) = oldinmain;
            if (((*crate::transit_theme_ptr()) as i32)
                == (ThemeType_THEME_NONE as i32))
            {
                (unsafe {
                    ThemeClass::Queue_Song(
                        &raw mut (*crate::theme_ptr()),
                        ThemeType_THEME_AOI,
                    )
                });
            }
        }
    }
    (unsafe { crate::rec_debug_string(c"C&C95 - About to call Options.Set.\n".as_ptr()) });
    (unsafe {
        OptionsClass::Set(&raw mut (*crate::options_ptr()))
    });
    (unsafe { crate::rec_debug_string(c"C&C95 - About to return from Start_Scenario.\n".as_ptr()) });
    return (true);
}
pub unsafe fn Set_Scenario_Difficulty_58(mut difficulty: i32) {
    if (((*crate::game_to_play_ptr()) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        'switch: {
            match { difficulty } {
                __v if __v == 0 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*crate::rec_player_ptr()),
                            DiffType_DIFF_EASY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 1 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*crate::rec_player_ptr()),
                            DiffType_DIFF_NORMAL,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 2 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*crate::rec_player_ptr()),
                            DiffType_DIFF_HARD,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
}
pub unsafe fn Read_Scenario_52(mut root: *mut c_char) -> bool {
    (unsafe { crate::rec_debug_string(c"C&C95 - In Read_Scenario.\n".as_ptr()) });
    (unsafe { Clear_Scenario_59() });
    crate::scenario_init_inc();
    if (unsafe { crate::rec_read_scenario_ini(root) }) {
        (unsafe { Fill_In_Data_61() });
        (unsafe {
            let _y: i32 = (unsafe {
                MapClass::Get_Tab_Height(
                    &raw mut (*crate::map_ptr()),
                )
            });
            let _w: i32 = (*crate::map_ptr()).MapCellWidth;
            let _h: i32 = (*crate::map_ptr()).MapCellHeight;
            MapClass::Set_View_Dimensions(
                &raw mut (*crate::map_ptr()),
                0,
                _y,
                _w,
                _h,
            )
        });
        if ((*crate::scenario_ptr()) < (5_u32)) {
            (*crate::tutor_flags_ptr())[(0) as usize] = 0_i32;
            (*crate::tutor_flags_ptr())[(1) as usize] = 0_i32;
        }
    } else {
        let mut message: [c_char; 200] = [(0 as c_char); 200];
        if !(root).is_null() {
            (unsafe {
                cnc_sprintf(
                    message.as_mut_ptr(),
                    c"Failed to load scenario %s".as_ptr(),
                    Box::new([CrtArg::Str(root)]),
                )
            });
            (unsafe { crate::rec_glyphx_debug_print((message.as_mut_ptr()).cast_const()) });
        } else {
            (unsafe { crate::rec_glyphx_debug_print(c"Failed to load scenario".as_ptr()) });
        }
        return (false);
    }
    crate::scenario_init_dec();
    (unsafe { crate::rec_debug_string(c"C&C95 - Leaving Read_Scenario.\n".as_ptr()) });
    return (true);
}
pub unsafe fn Fill_In_Data_61() {
    crate::scenario_init_inc();
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                BuildingListClass::Count(
                    &raw mut (*crate::buildings_ptr()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    BuildingClass::Update_Buildables(
                        &raw mut (*(unsafe {
                            BuildingListClass::Ptr(
                                &raw mut (*crate::buildings_ptr()),
                                index,
                            )
                        })),
                    )
                });
            }
            index.postfix_inc();
        }
    }
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*crate::map_ptr()),
            true,
        )
    });
    if (((*crate::game_to_play_ptr()) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            MapClass::Player_Names(
                &raw mut (*crate::map_ptr()),
                1,
            )
        });
    }
    crate::scenario_init_dec();
}
pub unsafe fn Clear_Scenario_59() {
    (*crate::end_count_down_ptr()) = ((15) * (30));
    (*crate::crate_count_ptr()) = 0;
    (*crate::crate_timer_ptr()) = 0;
    (*crate::crate_maker_ptr()) = false;
    (unsafe {
        MapClass::Init_Clear(&raw mut (*crate::map_ptr()))
    });
    (unsafe {
        ScoreClass::Init(&raw mut (*crate::score_ptr()))
    });
    (unsafe {
        LogicClass::Init(&raw mut (*crate::logic_ptr()))
    });
    (unsafe { HouseClass::Init() });
    (unsafe { ObjectClass::Init() });
    (unsafe { TeamTypeClass::Init() });
    (unsafe { TeamClass::Init() });
    (unsafe { TriggerClass::Init() });
    (unsafe { AircraftClass::Init() });
    (unsafe { AnimClass::Init() });
    (unsafe { BuildingClass::Init() });
    (unsafe { BulletClass::Init() });
    (unsafe { InfantryClass::Init() });
    (unsafe { OverlayClass::Init() });
    (unsafe { SmudgeClass::Init() });
    (unsafe { TemplateClass::Init() });
    (unsafe { TerrainClass::Init() });
    (unsafe { UnitClass::Init() });
    (unsafe { FactoryClass::Init() });
    (unsafe {
        BaseClass::Init(&raw mut (*crate::base_ptr()))
    });
    (unsafe {
        CurrentObjectClass::Clear_All(
            &raw mut (*crate::current_object_ptr()),
        )
    });
    (unsafe { crate::rec_invalidate_cached_icons() });
}
pub unsafe fn Do_Win_64() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*crate::map_ptr()),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { crate::rec_hide_mouse() });
    if (((*crate::game_to_play_ptr()) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*crate::mplayer_game_name_ptr())[(0) as usize] =
            (0 as c_char);
    }
    let mut x: i32 = (((*crate::map_ptr()).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*crate::map_ptr()).TacLeptonWidth,
            )
        }) / (2)));
    let mut y: i32 = ((((*crate::map_ptr()).TacPixelY)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*crate::map_ptr()).TacLeptonHeight,
            )
        }) / (2)))
        - (32));
    (unsafe {
        crate::rec_set_logic_page(&mut (*crate::seen_buff_ptr()))
    });
    (unsafe { crate::rec_fancy_text_print(647, x, y, 255_u32, 0_u32, ((256) | (5))) });
    (unsafe { crate::rec_fancy_text_print(22, x, ((y) + (30)), 255_u32, 0_u32, ((256) | (5))) });
    (unsafe {
        CDTimerClass::Set(
            &raw mut (*crate::countdown_timer_ptr()),
            ((60) * (3)),
        )
    });
    (unsafe { crate::rec_stop_speaking() });
    (unsafe { crate::rec_speak(0) });
    'loop_: while (unsafe {
        CDTimerClass::Time(
            &raw mut (*crate::countdown_timer_ptr()),
        )
    }) || (unsafe { crate::rec_is_speaking() })
    {
        (unsafe { crate::rec_call_back() });
    }
    if (((*crate::game_to_play_ptr()) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !(*crate::playback_game_ptr()) {
            (*crate::mplayer_games_played_ptr()).postfix_inc();
            (unsafe { crate::rec_multi_score_presentation() });
            (*crate::mplayer_cur_game_ptr()).postfix_inc();
            if ((*crate::mplayer_cur_game_ptr()) >= (4)) {
                (*crate::mplayer_cur_game_ptr()) = ((4) - (1));
            }
        }
        (*crate::game_active_ptr()) = false;
        (unsafe { crate::rec_show_mouse() });
        return;
    }
    if ((*crate::required_cd_ptr()) != (-2_i32)) {
        if (((*crate::scenario_ptr()) >= (20_u32))
            && ((*crate::scenario_ptr()) < (60_u32)))
            && (((*crate::game_to_play_ptr()) as i32)
                == (GameType_GAME_NORMAL as i32))
        {
            (*crate::required_cd_ptr()) = 2;
        } else {
            if ((*crate::scenario_ptr()) >= (60_u32)) {
                (*crate::required_cd_ptr()) = -1_i32;
            } else {
                if (((*(*crate::rec_player_ptr()).Class).House
                    as i32)
                    == (HousesType_HOUSE_GOOD as i32))
                {
                    (*crate::required_cd_ptr()) = 0;
                } else {
                    (*crate::required_cd_ptr()) = 1;
                }
            }
        }
    }
    (unsafe {
        crate::rec_play_movie(
            ((*crate::win_movie_ptr()).as_mut_ptr())
                .cast_const(),
        )
    });
    (unsafe { Keyboard::Clear() });
    if !(*crate::playback_game_ptr()) {
        if ((*crate::scenario_ptr()) >= (20_u32)) {
            (unsafe { Keyboard::Clear() });
            (unsafe {
                ScoreClass::Presentation(
                    &raw mut (*crate::score_ptr()),
                )
            });
            (*crate::game_active_ptr()) = false;
            (unsafe { crate::rec_show_mouse() });
            return;
        }
        if (((*(*crate::rec_player_ptr()).Class).House
            as i32)
            == (HousesType_HOUSE_BAD as i32))
            && ((*crate::scenario_ptr()) == (13_u32))
        {
            (unsafe { crate::rec_nod_ending() });
            (unsafe {
                GraphicViewPortClass::Clear(
                    &raw mut (*crate::seen_buff_ptr()),
                )
            });
            (unsafe { crate::rec_show_mouse() });
            (*crate::game_active_ptr()) = false;
            return;
        }
        if (((*(*crate::rec_player_ptr()).Class).House
            as i32)
            == (HousesType_HOUSE_GOOD as i32))
            && ((*crate::scenario_ptr()) == (15_u32))
        {
            (unsafe { crate::rec_gdi_ending() });
            (unsafe {
                GraphicViewPortClass::Clear(
                    &raw mut (*crate::seen_buff_ptr()),
                )
            });
            (unsafe { crate::rec_show_mouse() });
            (*crate::game_active_ptr()) = false;
            return;
        }
        if (((*crate::special_ptr()).IsJurassic != 0)
            && (*crate::are_thingies_enabled_ptr()))
            && ((*crate::scenario_ptr()) == (5_u32))
        {
            (unsafe { crate::rec_prog_end(c"Do_Win - Last Jurassic mission complete".as_ptr()) });
            if !(*crate::running_as_dll_ptr()) {
                crate::rec_exit(0);
            };
            return;
        }
        if (!((*crate::special_ptr()).IsJurassic != 0))
            || (!(*crate::are_thingies_enabled_ptr()))
        {
            (unsafe { Keyboard::Clear() });
            (*crate::interpolation_palette_changed_ptr()) = true;
            (*crate::interpolation_palette_ptr()) =
                (*crate::palette_ptr());
            (unsafe {
                ScoreClass::Presentation(
                    &raw mut (*crate::score_ptr()),
                )
            });
            if (((*crate::scenario_ptr()) == (6_u32))
                && (((*(*crate::rec_player_ptr()).Class).House
                    as i32)
                    == (HousesType_HOUSE_GOOD as i32)))
                && (((*crate::sabotaged_type_ptr()) as i32)
                    == (StructType_STRUCT_AIRSTRIP as i32))
            {
                (*crate::scenario_ptr()).postfix_inc();
            }
            (unsafe { crate::rec_map_selection() });
        }
        (*crate::scenario_ptr()).postfix_inc();
        (unsafe { Keyboard::Clear() });
    }
    (*crate::carry_over_money_ptr()) =
        (*crate::rec_player_ptr()).Credits;
    let mut pieces: i32 =
        (*crate::rec_player_ptr()).NukePieces;
    (unsafe {
        crate::rec_set_scenario_name(
            (*crate::scenario_name_ptr()).as_mut_ptr(),
            (*crate::scenario_ptr()),
            (*crate::scen_player_ptr()),
            (*crate::scen_dir_ptr()),
            (*crate::scen_var_ptr()),
        )
    });
    (unsafe {
        Start_Scenario_51(
            (*crate::scenario_name_ptr()).as_mut_ptr(),
            true,
        )
    });
    (*crate::rec_player_ptr()).NukePieces = pieces;
    let mut index: i32 = 0_i32;
    if ((((*crate::sabotaged_type_ptr()) as i32)
        != (StructType_STRUCT_NONE as i32))
        && ((*crate::scenario_ptr()) == (7_u32)))
        && (((*(*crate::rec_player_ptr()).Class).House
            as i32)
            == (HousesType_HOUSE_GOOD as i32))
    {
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                BuildingListClass::Count(
                    &raw mut (*crate::buildings_ptr()),
                )
            }))
        {
            'for_body: {
                let mut building: *mut BuildingClass = (unsafe {
                    BuildingListClass::Ptr(
                        &raw mut (*crate::buildings_ptr()),
                        index,
                    )
                });
                if (((!(building).is_null()) && (!((*building).IsInLimbo != 0)))
                    && (((*building).House)
                        != crate::rec_player_ptr()))
                    && (((*(*building).Class).Type as i32)
                        == ((*crate::sabotaged_type_ptr())
                            as i32))
                {
                    (unsafe { BuildingClass::Limbo(&raw mut (*building)) });
                    {
                        let mut __p = building;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                BaseNodeListClass::Count(
                    &raw mut (*crate::base_ptr()).Nodes,
                )
            }))
        {
            'for_body: {
                let mut node: *mut BaseNodeClass = (unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*crate::base_ptr()),
                        index,
                    )
                });
                if (!(node).is_null())
                    && (((*node).Type as i32)
                        == ((*crate::sabotaged_type_ptr())
                            as i32))
                {
                    (unsafe {
                        BaseNodeListClass::Delete(
                            &raw mut (*crate::base_ptr())
                                .Nodes,
                            index,
                        )
                    });
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
    }
    (*crate::sabotaged_type_ptr()) = StructType_STRUCT_NONE;
    (unsafe { MapClass::Render(&raw mut (*crate::map_ptr())) });
    (unsafe {
        crate::rec_fade_palette_to(
            (*crate::game_palette_ptr()),
            ((60) / (8)),
            Some(crate::rec_call_back),
        )
    });
    (unsafe { crate::rec_show_mouse() });
}
pub unsafe fn Do_Lose_80() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*crate::map_ptr()),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { crate::rec_hide_mouse() });
    if (((*crate::game_to_play_ptr()) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*crate::mplayer_game_name_ptr())[(0) as usize] =
            (0 as c_char);
    }
    let mut x: i32 = (((*crate::map_ptr()).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*crate::map_ptr()).TacLeptonWidth,
            )
        }) / (2)));
    let mut y: i32 = ((((*crate::map_ptr()).TacPixelY)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*crate::map_ptr()).TacLeptonHeight,
            )
        }) / (2)))
        - (32));
    (unsafe {
        crate::rec_set_logic_page(&mut (*crate::seen_buff_ptr()))
    });
    (unsafe { crate::rec_fancy_text_print(647, x, y, 255_u32, 0_u32, ((256) | (5))) });
    (unsafe { crate::rec_fancy_text_print(23, x, ((y) + (30)), 255_u32, 0_u32, ((256) | (5))) });
    (unsafe {
        CDTimerClass::Set(
            &raw mut (*crate::countdown_timer_ptr()),
            ((60) * (3)),
        )
    });
    (unsafe { crate::rec_stop_speaking() });
    (unsafe { crate::rec_speak(1) });
    'loop_: while (unsafe {
        CDTimerClass::Time(
            &raw mut (*crate::countdown_timer_ptr()),
        )
    }) || (unsafe { crate::rec_is_speaking() })
    {
        (unsafe { crate::rec_call_back() });
    }
    if (((*crate::game_to_play_ptr()) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !(*crate::playback_game_ptr()) {
            (*crate::mplayer_games_played_ptr()).postfix_inc();
            (unsafe { crate::rec_multi_score_presentation() });
            (*crate::mplayer_cur_game_ptr()).postfix_inc();
            if ((*crate::mplayer_cur_game_ptr()) >= (4)) {
                (*crate::mplayer_cur_game_ptr()) = ((4) - (1));
            }
        }
        (*crate::game_active_ptr()) = false;
        (unsafe { crate::rec_show_mouse() });
        return;
    }
    (unsafe {
        crate::rec_play_movie(
            ((*crate::lose_movie_ptr()).as_mut_ptr())
                .cast_const(),
        )
    });
    (unsafe { crate::rec_set_palette((*crate::game_palette_ptr())) });
    (unsafe { crate::rec_show_mouse() });
    if (!(*crate::playback_game_ptr()))
        && (!({
            let mut __tmp_0: CCMessageBox = std::mem::zeroed();
            ((unsafe {
                CCMessageBox::Process_3(
                    &mut (*{

                        &mut __tmp_0
                    }),
                    656,
                    18,
                    19,
                )
            }) != 0)
        }))
    {
        (unsafe { crate::rec_hide_mouse() });
        (unsafe { Keyboard::Clear() });
        (unsafe {
            Start_Scenario_51(
                (*crate::scenario_name_ptr()).as_mut_ptr(),
                false,
            )
        });
        (unsafe {
            MapClass::Render(&raw mut (*crate::map_ptr()))
        });
    } else {
        (unsafe { crate::rec_hide_mouse() });
        (*crate::game_active_ptr()) = false;
    }
    (unsafe {
        crate::rec_fade_palette_to(
            (*crate::game_palette_ptr()),
            ((60) / (8)),
            Some(crate::rec_call_back),
        )
    });
    (unsafe { crate::rec_show_mouse() });
}
pub unsafe fn Do_Restart_81() {
    let mut hidden: bool = ((unsafe { crate::rec_get_mouse_state() }) != 0);
    if hidden {
        (unsafe { crate::rec_show_mouse() });
    }
    {
        let mut __tmp_1: CCMessageBox = std::mem::zeroed();
        (unsafe {
            CCMessageBox::Process_3(
                &mut (*{

                    &mut __tmp_1
                }),
                706,
                0,
                0,
            )
        })
    };
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*crate::map_ptr()),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Keyboard::Clear() });
    (unsafe {
        Start_Scenario_51(
            (*crate::scenario_name_ptr()).as_mut_ptr(),
            false,
        )
    });
    if hidden {
        (unsafe { crate::rec_hide_mouse() });
    }
    (unsafe { Keyboard::Clear() });
    (unsafe { MapClass::Render(&raw mut (*crate::map_ptr())) });
}
pub unsafe fn Restate_Mission_83(
    mut name: *const c_char,
    mut button1: i32,
    mut button2: i32,
) -> bool {
    if !(name).is_null() {
        let mut brief: bool = true;
        let mut buffer: [c_char; 25] = [(0 as c_char); 25];
        let mut buffer1: [c_char; 25] = [(0 as c_char); 25];
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s.VQA".as_ptr(),
                Box::new([
                    CrtArg::Str(((*crate::brief_movie_ptr()).as_mut_ptr())),
                ]),
            )
        });
        (unsafe {
            cnc_sprintf(
                buffer1.as_mut_ptr(),
                c"%s.VQA".as_ptr(),
                Box::new([
                    CrtArg::Str(((*crate::action_movie_ptr()).as_mut_ptr())),
                ]),
            )
        });
        let mut file1: CCFileClass = std::mem::zeroed();
    CCFileClass::construct(&raw mut file1, (buffer.as_mut_ptr()).cast_const());
        let mut file2: CCFileClass = std::mem::zeroed();
    CCFileClass::construct(&raw mut file2, (buffer1.as_mut_ptr()).cast_const());
        if (!(unsafe { CCFileClass::Is_Available(&raw mut file1) }))
            && (!(unsafe { CCFileClass::Is_Available(&raw mut file2) }))
        {
            button1 = 37;
            button2 = 0;
            brief = false;
        }
        if (cnc_strlen(
            ((*crate::briefing_text_ptr()).as_mut_ptr())
                .cast_const(),
        ) != 0)
        {
            (unsafe {
                cnc_strcpy(
                    (*_buff_84_get_mut()).as_mut_ptr(),
                    ((*crate::briefing_text_ptr())
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            let mut hidden: bool = ((unsafe { crate::rec_get_mouse_state() }) != 0);
            if hidden {
                (unsafe { crate::rec_show_mouse() });
            }
            if {
                let mut __tmp_2: CCMessageBox = std::mem::zeroed();
                ((unsafe {
                    CCMessageBox::Process_4(
                        &mut (*{
                            CCMessageBox::construct_1(&raw mut __tmp_2, 646);
                            &mut __tmp_2
                        }),
                        ((*_buff_84_get_mut()).as_mut_ptr())
                            .cast_const(),
                        button1,
                        button2,
                    )
                }) != 0)
            } {
                if hidden {
                    (unsafe { crate::rec_hide_mouse() });
                }
                return (true);
            }
            if hidden {
                (unsafe { crate::rec_hide_mouse() });
            }
            if !(brief) {
                return (true);
            }
            return (false);
        }
    }
    return (false);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _buff_84_SyncCell<T>(T);
impl<T> std::ops::Deref for _buff_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _buff_84_SyncCell<T> {}
unsafe impl<T> Send for _buff_84_SyncCell<T> {}

unsafe fn __static_init__buff_84() -> _buff_84_SyncCell<[c_char; 512]> {
    _buff_84_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static _buff_84: std::sync::OnceLock<_buff_84_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _buff_84_get() -> &'static [c_char; 512] {
    &_buff_84.get_or_init(|| unsafe { __static_init__buff_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _buff_84_get_mut() -> &'static mut [c_char; 512] {
    let cell = _buff_84.get_or_init(|| unsafe { __static_init__buff_84() });
    &mut (*(cell as *const _buff_84_SyncCell<[c_char; 512]> as *mut _buff_84_SyncCell<[c_char; 512]>)).0
}
pub unsafe fn Fixup_Scenario_86() {
    let mut is_scg08ea: bool = (((((*crate::game_to_play_ptr())
        as i32)
        == (GameType_GAME_NORMAL as i32))
        && (((*crate::rec_player_ptr()).ActLike as i32)
            == (HousesType_HOUSE_GOOD as i32)))
        && ((*crate::scenario_ptr()) == (8_u32)))
        && (((*crate::scen_var_ptr()) as i32)
            == (ScenarioVarType_SCEN_VAR_B as i32));
    {
        let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
        'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
            'for_body: {
                let infantry_type: *mut InfantryTypeClass =
                    (unsafe { InfantryTypeClass::As_Reference(index) });
                if (*infantry_type).IsFraidyCat {
                    (*infantry_type).IsAvoidingTiberium = is_scg08ea;
                }
            }
            (unsafe {
                let _index: *mut InfantryType = &mut index;
                operator_post_inc_0(_index, 0)
            });
        }
    }
    if (((*crate::game_to_play_ptr()) as i32)
        == (GameType_GAME_NORMAL as i32))
        && ((*crate::scenario_ptr()) == (72_u32))
    {
        (*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) })).Primary =
            WeaponType_WEAPON_OBELISK_LASER;
    } else {
        (*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) })).Primary =
            WeaponType_WEAPON_DRAGON;
    }
    if ((*crate::special_ptr()).ModernBalance != 0) {
        (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_WEAP) })).MaxStrength = 520;
        match (
            { ((1_i64) << (12)) },
            &mut ((*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_APC) })).Pre),
        ) {
            (__tmp_3, __tmp_4) => {
                (*__tmp_4) = (((*__tmp_4) as i64) | __tmp_3) as u32;
            }
        };
    } else {
        (*(unsafe { BuildingTypeClass::As_Reference(StructType_STRUCT_WEAP) })).MaxStrength = 400;
        match (
            { !((1_i64) << (12)) },
            &mut ((*(unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_APC) })).Pre),
        ) {
            (__tmp_5, __tmp_6) => {
                (*__tmp_6) = (((*__tmp_6) as i64) & __tmp_5) as u32;
            }
        };
    }
}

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

pub unsafe fn __cpp2rust_init_globals() {}
