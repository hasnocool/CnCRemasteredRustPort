extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type HousesType = libc::c_char;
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
pub type ThemeType = libc::c_char;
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
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_COUNT: StructType = 66;
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_COUNT: WeaponType = 21;
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub unsafe fn operator_post_inc_0(index: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*index);
    (*index) = ((((*index) as i32) + (1)) as InfantryType);
    return old;
}
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_COUNT: UnitType = 23;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCENPLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCENPLAYER_GOOD: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCENPLAYER_BAD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCENPLAYER_COUNT: ScenarioPlayerType = 2;
pub type ScenarioDirType = libc::c_char;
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub ActLike: HousesType,
    pub Credits: i32,
    pub NukePieces: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CDTimerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OptionsClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ScoreClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct LogicClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MapClass {
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BaseNodeClass {
    pub Type: StructType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BaseNodeListClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BaseClass {
    pub Nodes: BaseNodeListClass,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub MaxStrength: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingClass {
    pub IsInLimbo: u32,
    pub House: *mut HouseClass,
    pub Class: *const BuildingTypeClass,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingListClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitTypeClass {
    pub Pre: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftTypeClass {
    pub Primary: WeaponType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct InfantryTypeClass {
    pub IsFraidyCat: bool,
    pub IsAvoidingTiberium: bool,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ObjectClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TeamTypeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TeamClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriggerClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AnimClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BulletClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SmudgeClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TemplateClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TerrainClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct FactoryClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CurrentObjectClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SpecialStub {
    pub IsJurassic: u32,
    pub ModernBalance: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Keyboard {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct CCMessageBox {}
impl CCMessageBox {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CCFileClass {}
impl CCFileClass {}
pub unsafe fn Start_Scenario_51(mut root: *mut libc::c_char, mut briefing: bool) -> bool {
    if !(unsafe { Read_Scenario_52(root) }) {
        (unsafe { CCDebugString_53(c"C&C95 - Failed to read scenario.\n".as_ptr()) });
        return (false);
    }
    (unsafe { CCDebugString_53(c"C&C95 - Scenario read OK.\n".as_ptr()) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) < (20_u32))
        && ((!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_14)).IsJurassic != 0))
            || (!(*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_29))))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) != (1_u32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_28)) as i32)
                == (HousesType_HOUSE_GOOD as i32))
        {
            (unsafe {
                Play_Movie_54(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_22)).as_mut_ptr())
                        .cast_const(),
                )
            });
        }
        if briefing {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PreserveVQAScreen_50)) =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (1_u32)) as i32);
            (unsafe {
                Play_Movie_54(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_23)).as_mut_ptr())
                        .cast_const(),
                )
            });
        }
        (unsafe {
            Play_Movie_55(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_24)).as_mut_ptr())
                    .cast_const(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_27)),
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_27)) as i32)
            == (ThemeType_THEME_NONE as i32))
        {
            (unsafe {
                ThemeClass::Queue_Song(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_7)),
                    ThemeType_THEME_AOI,
                )
            });
        }
    } else {
        (unsafe {
            Play_Movie_54(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_23)).as_mut_ptr())
                    .cast_const(),
            )
        });
        (unsafe {
            Play_Movie_55(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_24)).as_mut_ptr())
                    .cast_const(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_27)),
            )
        });
        let mut buffer: [libc::c_char; 25] = [(0 as libc::c_char); 25];
        (unsafe {
            sprintf_56(
                buffer.as_mut_ptr(),
                c"%s.VQA".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_23)).as_mut_ptr())
                        .into(),
                ]),
            )
        });
        object_unsafe!(file, CCFileClass((buffer.as_mut_ptr()).cast_const()));
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
            == (GameType_GAME_NORMAL as i32))
            && (!(unsafe { CCFileClass::Is_Available(&raw mut file) }))
        {
            (unsafe {
                GraphicViewPortClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_3)),
                )
            });
            (unsafe {
                Set_Palette_57((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_44)))
            });
            let mut oldinmain: bool =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_40));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_40)) = true;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_40)) = oldinmain;
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut TransitTheme_27)) as i32)
                == (ThemeType_THEME_NONE as i32))
            {
                (unsafe {
                    ThemeClass::Queue_Song(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_7)),
                        ThemeType_THEME_AOI,
                    )
                });
            }
        }
    }
    (unsafe { CCDebugString_53(c"C&C95 - About to call Options.Set.\n".as_ptr()) });
    (unsafe {
        OptionsClass::Set(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_8)))
    });
    (unsafe { CCDebugString_53(c"C&C95 - About to return from Start_Scenario.\n".as_ptr()) });
    return (true);
}
pub unsafe fn Set_Scenario_Difficulty_58(mut difficulty: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        == (GameType_GAME_NORMAL as i32))
    {
        'switch: {
            match { difficulty } {
                __v if __v == 0 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_4,
                            ))),
                            DiffType_DIFF_EASY,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 1 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_4,
                            ))),
                            DiffType_DIFF_NORMAL,
                        )
                    });
                    break 'switch;
                }
                __v if __v == 2 => {
                    (unsafe {
                        HouseClass::Assign_Handicap(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_4,
                            ))),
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
pub unsafe fn Read_Scenario_52(mut root: *mut libc::c_char) -> bool {
    (unsafe { CCDebugString_53(c"C&C95 - In Read_Scenario.\n".as_ptr()) });
    (unsafe { Clear_Scenario_59() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_15)).postfix_inc();
    if (unsafe { Read_Scenario_Ini_60(root) }) {
        (unsafe { Fill_In_Data_61() });
        (unsafe {
            let _y: i32 = (unsafe {
                MapClass::Get_Tab_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                )
            });
            let _w: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).MapCellWidth;
            let _h: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).MapCellHeight;
            MapClass::Set_View_Dimensions(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                0,
                _y,
                _w,
                _h,
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) < (5_u32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TutorFlags_37))[(0) as usize] = 0_i32;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TutorFlags_37))[(1) as usize] = 0_i32;
        }
    } else {
        let mut message: [libc::c_char; 200] = [(0 as libc::c_char); 200];
        if !(root).is_null() {
            (unsafe {
                sprintf_56(
                    message.as_mut_ptr(),
                    c"Failed to load scenario %s".as_ptr(),
                    Box::new([(root).into()]),
                )
            });
            (unsafe { GlyphX_Debug_Print_62((message.as_mut_ptr()).cast_const()) });
        } else {
            (unsafe { GlyphX_Debug_Print_62(c"Failed to load scenario".as_ptr()) });
        }
        return (false);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_15)).postfix_dec();
    (unsafe { CCDebugString_53(c"C&C95 - Leaving Read_Scenario.\n".as_ptr()) });
    return (true);
}
pub unsafe fn Fill_In_Data_61() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_15)).postfix_inc();
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                BuildingListClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_12)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    BuildingClass::Update_Buildables(
                        &raw mut (*(unsafe {
                            BuildingListClass::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_12,
                                )),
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            true,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (unsafe {
            MapClass::Player_Names(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                1,
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_15)).postfix_dec();
}
pub unsafe fn Clear_Scenario_59() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_33)) = ((15) * (30));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateCount_34)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateTimer_35)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CrateMaker_36)) = false;
    (unsafe {
        MapClass::Init_Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)))
    });
    (unsafe {
        ScoreClass::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_9)))
    });
    (unsafe {
        LogicClass::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_10)))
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
        BaseClass::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_11)))
    });
    (unsafe {
        CurrentObjectClass::Clear_All(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_13)),
        )
    });
    (unsafe { Invalidate_Cached_Icons_63() });
}
pub unsafe fn Do_Win_64() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Hide_Mouse_65() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_45))[(0) as usize] =
            (0 as libc::c_char);
    }
    let mut x: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacLeptonWidth,
            )
        }) / (2)));
    let mut y: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacPixelY)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacLeptonHeight,
            )
        }) / (2)))
        - (32));
    (unsafe {
        Set_Logic_Page_66(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)))
    });
    (unsafe { Fancy_Text_Print_67(647, x, y, 255_u32, 0_u32, ((256) | (5))) });
    (unsafe { Fancy_Text_Print_67(22, x, ((y) + (30)), 255_u32, 0_u32, ((256) | (5))) });
    (unsafe {
        CDTimerClass::Set(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
            ((60) * (3)),
        )
    });
    (unsafe { Stop_Speaking_68() });
    (unsafe { Speak_69(0) });
    'loop_: while (unsafe {
        CDTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
        )
    }) || (unsafe { Is_Speaking_70() })
    {
        (unsafe { Call_Back_71() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_48)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGamesPlayed_46)).postfix_inc();
            (unsafe { Multi_Score_Presentation_72() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_47)).postfix_inc();
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_47)) >= (4)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_47)) = ((4) - (1));
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_31)) = false;
        (unsafe { Show_Mouse_73() });
        return;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_32)) != (-2_i32)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) >= (20_u32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) < (60_u32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
                == (GameType_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_32)) = 2;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) >= (60_u32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_32)) = -1_i32;
            } else {
                if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).Class).House
                    as i32)
                    == (HousesType_HOUSE_GOOD as i32))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_32)) = 0;
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_32)) = 1;
                }
            }
        }
    }
    (unsafe {
        Play_Movie_54(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_25)).as_mut_ptr())
                .cast_const(),
        )
    });
    (unsafe { Keyboard::Clear() });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_48)) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) >= (20_u32)) {
            (unsafe { Keyboard::Clear() });
            (unsafe {
                ScoreClass::Presentation(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_9)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_31)) = false;
            (unsafe { Show_Mouse_73() });
            return;
        }
        if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).Class).House
            as i32)
            == (HousesType_HOUSE_BAD as i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (13_u32))
        {
            (unsafe { Nod_Ending_74() });
            (unsafe {
                GraphicViewPortClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
                )
            });
            (unsafe { Show_Mouse_73() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_31)) = false;
            return;
        }
        if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).Class).House
            as i32)
            == (HousesType_HOUSE_GOOD as i32))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (15_u32))
        {
            (unsafe { GDI_Ending_75() });
            (unsafe {
                GraphicViewPortClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
                )
            });
            (unsafe { Show_Mouse_73() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_31)) = false;
            return;
        }
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_14)).IsJurassic != 0)
            && (*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_29)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (5_u32))
        {
            (unsafe { Prog_End_76(c"Do_Win - Last Jurassic mission complete".as_ptr()) });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_49)) {
                libcc2rs::cpp2rust_exit(0);
            };
            return;
        }
        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_14)).IsJurassic != 0))
            || (!(*std::cell::LazyCell::force_mut(&mut *&raw mut AreThingiesEnabled_29)))
        {
            (unsafe { Keyboard::Clear() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPaletteChanged_41)) = true;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolationPalette_42)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_43));
            (unsafe {
                ScoreClass::Presentation(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_9)),
                )
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (6_u32))
                && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).Class).House
                    as i32)
                    == (HousesType_HOUSE_GOOD as i32)))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut SabotagedType_38)) as i32)
                    == (StructType_STRUCT_AIRSTRIP as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)).postfix_inc();
            }
            (unsafe { Map_Selection_77() });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)).postfix_inc();
        (unsafe { Keyboard::Clear() });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_39)) =
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).Credits;
    let mut pieces: i32 =
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).NukePieces;
    (unsafe {
        Set_Scenario_Name_78(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_20)).as_mut_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_17)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_18)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_19)),
        )
    });
    (unsafe {
        Start_Scenario_51(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_20)).as_mut_ptr(),
            true,
        )
    });
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).NukePieces = pieces;
    let mut index: i32 = 0_i32;
    if ((((*std::cell::LazyCell::force_mut(&mut *&raw mut SabotagedType_38)) as i32)
        != (StructType_STRUCT_NONE as i32))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (7_u32)))
        && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).Class).House
            as i32)
            == (HousesType_HOUSE_GOOD as i32))
    {
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                BuildingListClass::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_12)),
                )
            }))
        {
            'for_body: {
                let mut building: *mut BuildingClass = (unsafe {
                    BuildingListClass::Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_12)),
                        index,
                    )
                });
                if (((!(building).is_null()) && (!((*building).IsInLimbo != 0)))
                    && (((*building).House)
                        != (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))))
                    && (((*(*building).Class).Type as i32)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut SabotagedType_38))
                            as i32))
                {
                    (unsafe { BuildingClass::Limbo(&raw mut (*building)) });
                    {
                        let __p = building;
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_11)).Nodes,
                )
            }))
        {
            'for_body: {
                let mut node: *mut BaseNodeClass = (unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_11)),
                        index,
                    )
                });
                if (!(node).is_null())
                    && (((*node).Type as i32)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut SabotagedType_38))
                            as i32))
                {
                    (unsafe {
                        BaseNodeListClass::Delete(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_11))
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SabotagedType_38)) = StructType_STRUCT_NONE;
    (unsafe { MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5))) });
    (unsafe {
        Fade_Palette_To_79(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_44)),
            ((60) / (8)),
            Some(Call_Back_71),
        )
    });
    (unsafe { Show_Mouse_73() });
}
pub unsafe fn Do_Lose_80() {
    (unsafe {
        MapClass::Set_Default_Mouse(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Hide_Mouse_65() });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_45))[(0) as usize] =
            (0 as libc::c_char);
    }
    let mut x: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacPixelX)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacLeptonWidth,
            )
        }) / (2)));
    let mut y: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacPixelY)
        + ((unsafe {
            Lepton_To_Pixel_1(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacLeptonHeight,
            )
        }) / (2)))
        - (32));
    (unsafe {
        Set_Logic_Page_66(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)))
    });
    (unsafe { Fancy_Text_Print_67(647, x, y, 255_u32, 0_u32, ((256) | (5))) });
    (unsafe { Fancy_Text_Print_67(23, x, ((y) + (30)), 255_u32, 0_u32, ((256) | (5))) });
    (unsafe {
        CDTimerClass::Set(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
            ((60) * (3)),
        )
    });
    (unsafe { Stop_Speaking_68() });
    (unsafe { Speak_69(1) });
    'loop_: while (unsafe {
        CDTimerClass::Time(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
        )
    }) || (unsafe { Is_Speaking_70() })
    {
        (unsafe { Call_Back_71() });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        != (GameType_GAME_NORMAL as i32))
    {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_48)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGamesPlayed_46)).postfix_inc();
            (unsafe { Multi_Score_Presentation_72() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_47)).postfix_inc();
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_47)) >= (4)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCurGame_47)) = ((4) - (1));
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_31)) = false;
        (unsafe { Show_Mouse_73() });
        return;
    }
    (unsafe {
        Play_Movie_54(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_26)).as_mut_ptr())
                .cast_const(),
        )
    });
    (unsafe { Set_Palette_57((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_44))) });
    (unsafe { Show_Mouse_73() });
    if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_48)))
        && (!({
            let mut __tmp_0: CCMessageBox = <CCMessageBox>::zero_init();
            ((unsafe {
                CCMessageBox::Process_3(
                    &mut (*{
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_0);
                        &mut __tmp_0
                    }),
                    656,
                    18,
                    19,
                )
            }) != 0)
        }))
    {
        (unsafe { Hide_Mouse_65() });
        (unsafe { Keyboard::Clear() });
        (unsafe {
            Start_Scenario_51(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_20)).as_mut_ptr(),
                false,
            )
        });
        (unsafe {
            MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)))
        });
    } else {
        (unsafe { Hide_Mouse_65() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_31)) = false;
    }
    (unsafe {
        Fade_Palette_To_79(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_44)),
            ((60) / (8)),
            Some(Call_Back_71),
        )
    });
    (unsafe { Show_Mouse_73() });
}
pub unsafe fn Do_Restart_81() {
    let mut hidden: bool = ((unsafe { Get_Mouse_State_82() }) != 0);
    if hidden {
        (unsafe { Show_Mouse_73() });
    }
    {
        let mut __tmp_1: CCMessageBox = <CCMessageBox>::zero_init();
        (unsafe {
            CCMessageBox::Process_3(
                &mut (*{
                    DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_1);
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
            MouseType_MOUSE_NORMAL,
        )
    });
    (unsafe { Keyboard::Clear() });
    (unsafe {
        Start_Scenario_51(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_20)).as_mut_ptr(),
            false,
        )
    });
    if hidden {
        (unsafe { Hide_Mouse_65() });
    }
    (unsafe { Keyboard::Clear() });
    (unsafe { MapClass::Render(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5))) });
}
pub unsafe fn Restate_Mission_83(
    mut name: *const libc::c_char,
    mut button1: i32,
    mut button2: i32,
) -> bool {
    if !(name).is_null() {
        let mut brief: bool = true;
        let mut buffer: [libc::c_char; 25] = [(0 as libc::c_char); 25];
        let mut buffer1: [libc::c_char; 25] = [(0 as libc::c_char); 25];
        (unsafe {
            sprintf_56(
                buffer.as_mut_ptr(),
                c"%s.VQA".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_23)).as_mut_ptr())
                        .into(),
                ]),
            )
        });
        (unsafe {
            sprintf_56(
                buffer1.as_mut_ptr(),
                c"%s.VQA".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_24)).as_mut_ptr())
                        .into(),
                ]),
            )
        });
        object_unsafe!(file1, CCFileClass((buffer.as_mut_ptr()).cast_const()));
        object_unsafe!(file2, CCFileClass((buffer1.as_mut_ptr()).cast_const()));
        if (!(unsafe { CCFileClass::Is_Available(&raw mut file1) }))
            && (!(unsafe { CCFileClass::Is_Available(&raw mut file2) }))
        {
            button1 = 37;
            button2 = 0;
            brief = false;
        }
        if (libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_21)).as_mut_ptr())
                .cast_const(),
        ) != 0)
        {
            (unsafe {
                strcpy_85(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _buff_84)).as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_21))
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            let mut hidden: bool = ((unsafe { Get_Mouse_State_82() }) != 0);
            if hidden {
                (unsafe { Show_Mouse_73() });
            }
            if {
                let mut __tmp_2: CCMessageBox = <CCMessageBox>::zero_init();
                ((unsafe {
                    CCMessageBox::Process_4(
                        &mut (*{
                            CCMessageBox::construct_1(&raw mut __tmp_2, 646);
                            &mut __tmp_2
                        }),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut _buff_84)).as_mut_ptr())
                            .cast_const(),
                        button1,
                        button2,
                    )
                }) != 0)
            } {
                if hidden {
                    (unsafe { Hide_Mouse_65() });
                }
                return (true);
            }
            if hidden {
                (unsafe { Hide_Mouse_65() });
            }
            if !(brief) {
                return (true);
            }
            return (false);
        }
    }
    return (false);
}
static mut _buff_84: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub unsafe fn Fixup_Scenario_86() {
    let mut is_scg08ea: bool = (((((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30))
        as i32)
        == (GameType_GAME_NORMAL as i32))
        && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4))).ActLike as i32)
            == (HousesType_HOUSE_GOOD as i32)))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (8_u32)))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_19)) as i32)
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
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_30)) as i32)
        == (GameType_GAME_NORMAL as i32))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_16)) == (72_u32))
    {
        (*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) })).Primary =
            WeaponType_WEAPON_OBELISK_LASER;
    } else {
        (*(unsafe { AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_ORCA) })).Primary =
            WeaponType_WEAPON_DRAGON;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_14)).ModernBalance != 0) {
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
impl DefaultConstructibleUnsafe for CCMessageBox {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("CCMessageBox::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
