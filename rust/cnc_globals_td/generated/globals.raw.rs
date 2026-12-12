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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub type CCPaletteType = u8;
pub const CCPaletteType_CC_GDI_COLOR: CCPaletteType = 5;
pub const CCPaletteType_CC_NOD_COLOR: CCPaletteType = 8;
pub const CCPaletteType_CC_BLUE_GREEN: CCPaletteType = 2;
pub const CCPaletteType_CC_BLUE_GREY: CCPaletteType = 10;
pub const CCPaletteType_CC_ORANGE: CCPaletteType = 1;
pub const CCPaletteType_CC_GREEN: CCPaletteType = 3;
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
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub type VoxType = libc::c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub type ScenarioDirType = libc::c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type CommProtocolType = u8;
pub const CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP: CommProtocolType = 0;
pub type ModemGameType = u8;
pub const ModemGameType_MODEM_NULL_HOST: ModemGameType = 0;
pub const ModemGameType_MODEM_NULL_JOIN: ModemGameType = 1;
pub const ModemGameType_MODEM_DIALER: ModemGameType = 2;
pub const ModemGameType_MODEM_ANSWERER: ModemGameType = 3;
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type SpecialDialogType = u32;
pub const SpecialDialogType_SDLG_NONE: SpecialDialogType = 0;
pub const SpecialDialogType_SDLG_OPTIONS: SpecialDialogType = 1;
pub const SpecialDialogType_SDLG_SURRENDER: SpecialDialogType = 2;
pub const SpecialDialogType_SDLG_SPECIAL: SpecialDialogType = 3;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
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
pub struct NewConfigType {
    pub DigitCard: u32,
    pub Port: u32,
    pub IRQ: u32,
    pub DMA: u32,
    pub BitsPerSample: u32,
    pub Channels: u32,
    pub Speed: u32,
    pub Reverse: bool,
    pub Language: [libc::c_char; 4],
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
pub struct MPlayerScoreType {
    pub Name: [libc::c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = <AircraftClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TemplateClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = <TemplateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOptionsClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for GameOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LogicClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = <LogicClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ThemeClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for ThemeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = <ThemeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScoreClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CreditClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CreditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CreditClass = <CreditClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWMouseClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for WWMouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for WWMouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMouseClass = <WWMouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWKeyboardClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for WWKeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWKeyboardClass = <WWKeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WinTimerClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for WinTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for WinTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinTimerClass = <WinTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MixFileClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MixFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MixFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MixFileClass = <MixFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MessageListClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MessageListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MessageListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListClass = <MessageListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NodeNameType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for NodeNameType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = <NodeNameType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
pub const MonoClass_MonoClassPageEnums_SEGMENT: MonoClass_MonoClassPageEnums = 45056;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MonoClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for MonoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for MonoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MonoClass = <MonoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_0 {
    pub Aircraft: *mut AircraftClass,
    pub Anim: *mut AnimClass,
    pub Building: *mut BuildingClass,
    pub Bullet: *mut BulletClass,
    pub Infantry: *mut InfantryClass,
    pub Unit: *mut UnitClass,
    pub All: *mut ::libc::c_void,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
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
pub struct TrapObjectType {
    pub Ptr: anon_0,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Name: *const libc::c_char,
    pub _stub: i32,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Name).write(filename);
        (&raw mut (*this)._stub).write(0);
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write(std::ptr::null());
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerClass {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = <TimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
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
pub struct CountDownTimerClass {
    pub TimerType: BaseTimerEnum,
    pub SetValue: i32,
    pub On: i32,
}
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut set: i32, mut on: i32) {
        (&raw mut (*this).TimerType).write(timer);
        (&raw mut (*this).SetValue).write(set);
        (&raw mut (*this).On).write(on);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0);
        (&raw mut (*this).DelayTime).write(set);
    }
}
impl DefaultConstructibleUnsafe for TCountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TCountDownTimerClass::construct(this, 0);
        }
    }
}
impl Default for TCountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
                TCountDownTimerClass::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Ptr: *mut ::libc::c_void,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut ptr: *mut ::libc::c_void,
    ) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).Ptr).write(ptr);
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Buffer: *mut GraphicBufferClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Buffer).write(buffer);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GlobalPacketType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for GlobalPacketType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GlobalPacketType = <GlobalPacketType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CommHeaderType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for CommHeaderType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CommHeaderType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CommHeaderType = <CommHeaderType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_1 = u32;
pub const anon_1_COMMAND_AND_CONQUER: anon_1 = 43521;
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
pub struct IPXGlobalConnClass {}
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
pub struct IPXManagerClass {
    pub Arg1: i32,
    pub Arg2: i32,
    pub Arg3: i32,
    pub Arg4: i32,
    pub Arg5: i32,
    pub Arg6: i32,
}
impl IPXManagerClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut arg1: i32,
        mut arg2: i32,
        mut arg3: i32,
        mut arg4: i32,
        mut arg5: i32,
        mut arg6: i32,
    ) {
        (&raw mut (*this).Arg1).write(arg1);
        (&raw mut (*this).Arg2).write(arg2);
        (&raw mut (*this).Arg3).write(arg3);
        (&raw mut (*this).Arg4).write(arg4);
        (&raw mut (*this).Arg5).write(arg5);
        (&raw mut (*this).Arg6).write(arg6);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SelectedObjectsType {
    pub _stub: i32,
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_UnitClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitClass_ =
                    <TFixedIHeapClass_UnitClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_FactoryClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_FactoryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_FactoryClass_ =
                    <TFixedIHeapClass_FactoryClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TerrainClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TerrainClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TerrainClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainClass_ =
                    <TFixedIHeapClass_TerrainClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TemplateClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TemplateClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TemplateClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TemplateClass_ =
                    <TFixedIHeapClass_TemplateClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_SmudgeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_SmudgeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_SmudgeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeClass_ =
                    <TFixedIHeapClass_SmudgeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_OverlayClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_OverlayClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_OverlayClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_OverlayClass_ =
                    <TFixedIHeapClass_OverlayClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_InfantryClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryClass_ =
                    <TFixedIHeapClass_InfantryClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BulletClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BulletClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_BulletClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletClass_ =
                    <TFixedIHeapClass_BulletClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BuildingClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingClass_ =
                    <TFixedIHeapClass_BuildingClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AnimClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AnimClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimClass_ =
                    <TFixedIHeapClass_AnimClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AircraftClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AircraftClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftClass_ =
                    <TFixedIHeapClass_AircraftClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TriggerClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TriggerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TriggerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TriggerClass_ =
                    <TFixedIHeapClass_TriggerClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TeamTypeClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TeamTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                    <TFixedIHeapClass_TeamTypeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TeamClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TeamClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_TeamClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamClass_ =
                    <TFixedIHeapClass_TeamClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_HouseClass_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_HouseClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for TFixedIHeapClass_HouseClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseClass_ =
                    <TFixedIHeapClass_HouseClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__256_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__256_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__256_ =
                    <QueueClass_EventClass__256_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct QueueClass_EventClass__2048_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for QueueClass_EventClass__2048_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for QueueClass_EventClass__2048_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__2048_ =
                    <QueueClass_EventClass__2048_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_TriggerClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ptr_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    <DynamicVectorClass_char_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_int_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_int_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_int_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_int_ = <DynamicVectorClass_int_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    pub ActiveCount: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_NodeNameType_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                    <DynamicVectorClass_NodeNameType_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut Debug_Quiet_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Cheat_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Remap_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Icon_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Flag_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Lose_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Win_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Map_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Passable_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Unshroud_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Threat_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Find_Path_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Check_Map_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Playtest_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut In_Debugger_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Debug_Heap_Dump_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Smart_Print_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Trap_Check_Heap_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Instant_Build_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Force_Crash_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Units_22: std::cell::LazyCell<TFixedIHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_UnitClass_ = <TFixedIHeapClass_UnitClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Factories_23: std::cell::LazyCell<TFixedIHeapClass_FactoryClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_FactoryClass_ =
                <TFixedIHeapClass_FactoryClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Terrains_24: std::cell::LazyCell<TFixedIHeapClass_TerrainClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TerrainClass_ =
                <TFixedIHeapClass_TerrainClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Templates_25: std::cell::LazyCell<TFixedIHeapClass_TemplateClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TemplateClass_ =
                <TFixedIHeapClass_TemplateClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Smudges_26: std::cell::LazyCell<TFixedIHeapClass_SmudgeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_SmudgeClass_ =
                <TFixedIHeapClass_SmudgeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Overlays_27: std::cell::LazyCell<TFixedIHeapClass_OverlayClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_OverlayClass_ =
                <TFixedIHeapClass_OverlayClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Infantry_28: std::cell::LazyCell<TFixedIHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_InfantryClass_ =
                <TFixedIHeapClass_InfantryClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Bullets_29: std::cell::LazyCell<TFixedIHeapClass_BulletClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_BulletClass_ =
                <TFixedIHeapClass_BulletClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buildings_30: std::cell::LazyCell<TFixedIHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_BuildingClass_ =
                <TFixedIHeapClass_BuildingClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Anims_31: std::cell::LazyCell<TFixedIHeapClass_AnimClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_AnimClass_ = <TFixedIHeapClass_AnimClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Aircraft_32: std::cell::LazyCell<TFixedIHeapClass_AircraftClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_AircraftClass_ =
                <TFixedIHeapClass_AircraftClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Triggers_33: std::cell::LazyCell<TFixedIHeapClass_TriggerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TriggerClass_ =
                <TFixedIHeapClass_TriggerClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TeamTypes_34: std::cell::LazyCell<TFixedIHeapClass_TeamTypeClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                <TFixedIHeapClass_TeamTypeClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Teams_35: std::cell::LazyCell<TFixedIHeapClass_TeamClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_TeamClass_ = <TFixedIHeapClass_TeamClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Houses_36: std::cell::LazyCell<TFixedIHeapClass_HouseClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass_HouseClass_ = <TFixedIHeapClass_HouseClass_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut IsV107_37: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut OverridePath_38: std::cell::LazyCell<[libc::c_char; 128]> = std::cell::LazyCell::new(
    || unsafe {
        std::mem::transmute(*b".\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")
    },
);
pub static mut CurrentObject_39: std::cell::LazyCell<SelectedObjectsType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut VersionText_40: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 16] });
pub static mut PreserveVQAScreen_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut BreakoutAllowed_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut Brokeout_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SlowPalette_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut IntroMovie_45: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut BriefMovie_46: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut WinMovie_47: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut WinMovie2_48: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut WinMovie3_49: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut WinMovie4_50: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut LoseMovie_51: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut ActionMovie_52: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut MovieThemeName_53: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut BriefingText_54: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut TransitTheme_55: std::cell::LazyCell<ThemeType> =
    std::cell::LazyCell::new(|| unsafe { ThemeType_THEME_NONE });
pub static mut Views_56: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 4] });
pub static mut SpeakQueue_57: std::cell::LazyCell<VoxType> =
    std::cell::LazyCell::new(|| unsafe { VoxType_VOX_NONE });
pub static mut ScoresPresent_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut AllowVoice_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut CrateCount_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut CrateTimer_61: std::cell::LazyCell<TCountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TCountDownTimerClass = <TCountDownTimerClass>::zero_init();
            TCountDownTimerClass::construct(&raw mut __v, 0);
            __v
        }
    });
pub static mut CrateMaker_62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Frame_63: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerWins_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerLoses_65: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerRestarts_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerAborts_67: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SpeechBuffer_68: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SpareTicks_69: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut EndCountDown_70: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SabotagedType_71: std::cell::LazyCell<StructType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut TempleIoned_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MonoArray_73: std::cell::LazyCell<[MonoClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: MonoClass = <MonoClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut MonoPage_74: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GameInFocus_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut TheaterData_76: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TheaterIcons_77: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LowTheaterData_78: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MoviesMix_79: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GeneralMix_80: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScoreMix_81: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Options_82: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Logic_83: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: LogicClass = <LogicClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Theme_84: std::cell::LazyCell<ThemeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ThemeClass = <ThemeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Map_85: std::cell::LazyCell<MouseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MouseClass = <MouseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Score_86: std::cell::LazyCell<ScoreClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScoreClass = <ScoreClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CreditDisplay_87: std::cell::LazyCell<CreditClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CreditClass = <CreditClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TutorFlags_88: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 2] });
pub static mut Special_89: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Rule_90: std::cell::LazyCell<RulesClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RulesClass = <RulesClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Whom_91: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut Scenario_92: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ScenPlayer_93: std::cell::LazyCell<ScenarioPlayerType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut ScenDir_94: std::cell::LazyCell<ScenarioDirType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut ScenVar_95: std::cell::LazyCell<ScenarioVarType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut ScenarioName_96: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut CarryOverMoney_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut CarryOverPercent_98: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut CarryOverCap_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ScenarioInit_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SpecialFlag_101: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut BuildLevel_102: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 3_u32 });
pub static mut ScenarioCRC_103: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut SystemStrings_104: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut GameActive_105: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut LParam_106: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Green12FontPtr_107: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Green12GradFontPtr_108: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut MapFontPtr_109: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font3Ptr_110: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font6Ptr_111: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut Font8Ptr_112: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut FontLEDPtr_113: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut VCRFontPtr_114: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ScoreFontPtr_115: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut GradFont6Ptr_116: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut PlayerPtr_117: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GamePalette_118: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut BlackPalette_119: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut WhitePalette_120: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut OriginalPalette_121: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Palette_122: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut OutList_123: std::cell::LazyCell<QueueClass_EventClass__256_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: QueueClass_EventClass__256_ = <QueueClass_EventClass__256_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DoList_124: std::cell::LazyCell<QueueClass_EventClass__2048_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: QueueClass_EventClass__2048_ = <QueueClass_EventClass__2048_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CellTriggers_125: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HouseTriggers_126: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                <DynamicVectorClass_TriggerClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut Waypoint_127: std::cell::LazyCell<[i16; 28]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 28] });
pub static mut Base_128: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut GameToPlay_129: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| unsafe { GameType_GAME_NORMAL });
pub static mut CommProtocol_130: std::cell::LazyCell<CommProtocolType> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut RecordFile_131: std::cell::LazyCell<CCFileClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CCFileClass = <CCFileClass>::zero_init();
            CCFileClass::construct_1(&raw mut __v, c"RECORD.BIN".as_ptr());
            __v
        }
    });
pub static mut RecordGame_132: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SuperRecord_133: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlaybackGame_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AllowAttract_135: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ModemGameToPlay_136: std::cell::LazyCell<ModemGameType> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut ScenarioIdx_137: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ColorUsed_138: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 6] });
pub static mut MPlayerName_139: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 12] });
pub static mut MPlayerGColors_140: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [5, 127, 135, 26, 4, 202] });
pub static mut MPlayerTColors_141: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (CCPaletteType_CC_GDI_COLOR as i32),
            (CCPaletteType_CC_NOD_COLOR as i32),
            (CCPaletteType_CC_BLUE_GREEN as i32),
            (CCPaletteType_CC_ORANGE as i32),
            (CCPaletteType_CC_GREEN as i32),
            (CCPaletteType_CC_BLUE_GREY as i32),
        ]
    });
pub static mut MPlayerDescriptions_142: std::cell::LazyCell<[[libc::c_char; 40]; 100]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 40]; 100] });
pub static mut MPlayerScenarios_143: std::cell::LazyCell<DynamicVectorClass_char_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_char_ptr_ = <DynamicVectorClass_char_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MPlayerFilenum_144: std::cell::LazyCell<DynamicVectorClass_int_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_int_ = <DynamicVectorClass_int_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MPlayerMax_145: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut MPlayerPrefColor_146: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerColorIdx_147: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerHouse_148: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut MPlayerLocalID_149: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut MPlayerCount_150: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerBases_151: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerCredits_152: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerTiberium_153: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerGoodies_154: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerGhosts_155: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerSolo_156: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerUnitCount_157: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut MPlayerCountMin_158: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1, 0] });
pub static mut MPlayerCountMax_159: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [50, 12] });
pub static mut MPlayerMaxAhead_160: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 3_u32 });
pub static mut FrameSendRate_161: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut MPlayerID_162: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 6] });
pub static mut MPlayerHouses_163: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 6] });
pub static mut MPlayerNames_164: std::cell::LazyCell<[[libc::c_char; 12]; 6]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 12]; 6] });
pub static mut Messages_165: std::cell::LazyCell<MessageListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: MessageListClass = <MessageListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MessageAddress_166: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LastMessage_167: std::cell::LazyCell<[libc::c_char; 84]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 84] });
pub static mut MPlayerBlitz_168: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerObiWan_169: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MPlayerScore_170: std::cell::LazyCell<[MPlayerScoreType; 8]> =
    std::cell::LazyCell::new(|| unsafe { [<MPlayerScoreType>::default(); 8] });
pub static mut MPlayerGamesPlayed_171: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerNumScores_172: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerWinner_173: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerCurGame_174: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut TheirProcessTime_175: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 5] });
pub static mut DesiredFrameRate_176: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GlobalPacketNames_177: std::cell::LazyCell<[*mut libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"Game?".as_ptr()).cast_mut(),
            (c"Game!".as_ptr()).cast_mut(),
            (c"Player?".as_ptr()).cast_mut(),
            (c"Player!".as_ptr()).cast_mut(),
            (c"Join?".as_ptr()).cast_mut(),
            (c"Join!".as_ptr()).cast_mut(),
            (c"Reject".as_ptr()).cast_mut(),
            (c"GameOptions".as_ptr()).cast_mut(),
            (c"Sign Off".as_ptr()).cast_mut(),
            (c"GO!".as_ptr()).cast_mut(),
            (c"Message".as_ptr()).cast_mut(),
            (c"Ping".as_ptr()).cast_mut(),
        ]
    });
pub static mut SerialPacketNames_178: std::cell::LazyCell<[*mut libc::c_char; 108]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"".as_ptr()).cast_mut(),
            (c"CONNECT".as_ptr()).cast_mut(),
            (c"GAME_OPTIONS".as_ptr()).cast_mut(),
            (c"SIGN_OFF".as_ptr()).cast_mut(),
            (c"GO".as_ptr()).cast_mut(),
            (c"MESSAGE".as_ptr()).cast_mut(),
            (c"TIMING".as_ptr()).cast_mut(),
            (c"SCORE_SCREEN".as_ptr()).cast_mut(),
            (c"LAST_COMMAND".as_ptr()).cast_mut(),
        ]
    });
pub static mut TrapFrame_179: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2147483647 });
pub static mut TrapObjType_180: std::cell::LazyCell<RTTIType> =
    std::cell::LazyCell::new(|| unsafe { RTTIType_RTTI_NONE });
pub static mut TrapObject_181: std::cell::LazyCell<TrapObjectType> =
    std::cell::LazyCell::new(|| unsafe {
        TrapObjectType {
            Ptr: anon_0 {
                Aircraft: std::ptr::null_mut(),
            },
        }
    });
pub static mut TrapCoord_182: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut TrapThis_183: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TrapCell_184: std::cell::LazyCell<*mut CellClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TrapCheckHeap_185: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Ipx_186: std::cell::LazyCell<IPXManagerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXManagerClass = <IPXManagerClass>::zero_init();
            IPXManagerClass::construct(
                &raw mut __v,
                (::std::mem::size_of::<GlobalPacketType>() as i32),
                (((((((546_usize).wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize)))
                    as usize)
                    .wrapping_div((::std::mem::size_of::<EventClass>() as usize)))
                    as usize)
                    .wrapping_mul((::std::mem::size_of::<EventClass>() as usize)))
                    as i32),
                10,
                8,
                34835,
                (anon_1_COMMAND_AND_CONQUER as i32),
            );
            __v
        }
    });
pub static mut NewMaxAheadFrame1_187: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut NewMaxAheadFrame2_188: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut IsBridge_189: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BridgeNet_190: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut NetStealth_191: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NetProtect_192: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut NetOpen_193: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MPlayerGameName_194: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 12] });
pub static mut GPacket_195: std::cell::LazyCell<GlobalPacketType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GlobalPacketType = <GlobalPacketType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GPacketlen_196: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GAddress_197: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GProductID_198: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 0_u16 });
pub static mut MetaPacket_199: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MetaSize_200: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (((((((546_usize).wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize))) as usize)
        .wrapping_div((::std::mem::size_of::<EventClass>() as usize))) as usize)
        .wrapping_mul((::std::mem::size_of::<EventClass>() as usize))) as i32)
});
pub static mut Seed_201: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RandSeedPtr_202: std::cell::LazyCell<*mut i32> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CustomSeed_203: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_204: std::cell::LazyCell<[[i32; 8]; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                0,
                0,
                40,
                200,
                (ColorType_WHITE as i32),
                (ColorType_BLACK as i32),
                0,
                0,
            ],
            [
                1,
                75,
                38,
                100,
                (ColorType_WHITE as i32),
                (ColorType_BLACK as i32),
                0,
                0,
            ],
            [
                0,
                0,
                40,
                200,
                (ColorType_WHITE as i32),
                (ColorType_LTGREY as i32),
                0,
                0,
            ],
            [
                12,
                ((199) - (42)),
                16,
                42,
                (ColorType_LTGREY as i32),
                (ColorType_GREY as i32),
                0,
                0,
            ],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [5, 30, 30, 140, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
        ]
    });
pub static mut MenuList_205: std::cell::LazyCell<[[i32; 8]; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [[
            1,
            3,
            12,
            3,
            0,
            (ColorType_WHITE as i32),
            (ColorType_PINK as i32),
            0,
        ]]
    });
pub static mut VisiblePage_206: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_207: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_208: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_206))
                    as *mut GraphicBufferClass),
                0,
                0,
                1536,
                1536,
            );
            __v
        }
    });
pub static mut ModeXBuff_209: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_210: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_207))
                    as *mut GraphicBufferClass),
                0,
                0,
                1536,
                1536,
            );
            __v
        }
    });
pub static mut SysMemPage_211: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            GraphicBufferClass::construct_1(&raw mut __v, 768, 200, std::ptr::null_mut());
            __v
        }
    });
pub static mut SoundOn_212: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut FrameTimer_213: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct(
                &raw mut __v,
                BaseTimerEnum_BT_SYSTEM,
                0_i32,
                (false as i32),
            );
            __v
        }
    });
pub static mut DebugTimer_214: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct(
                &raw mut __v,
                BaseTimerEnum_BT_SYSTEM,
                0_i32,
                (false as i32),
            );
            __v
        }
    });
pub static mut CountDownTimer_215: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
            CountDownTimerClass::construct(
                &raw mut __v,
                BaseTimerEnum_BT_SYSTEM,
                0_i32,
                (false as i32),
            );
            __v
        }
    });
pub static mut NewConfig_216: std::cell::LazyCell<NewConfigType> =
    std::cell::LazyCell::new(|| unsafe { <NewConfigType>::default() });
pub static mut ProcessTimer_217: std::cell::LazyCell<TimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ProcessTicks_218: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ProcessFrames_219: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SpecialDialog_220: std::cell::LazyCell<SpecialDialogType> =
    std::cell::LazyCell::new(|| unsafe { SpecialDialogType_SDLG_NONE });
pub static mut Games_221: std::cell::LazyCell<DynamicVectorClass_NodeNameType_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                <DynamicVectorClass_NodeNameType_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Players_222: std::cell::LazyCell<DynamicVectorClass_NodeNameType_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                <DynamicVectorClass_NodeNameType_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DebugFname_223: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut DebugLine_224: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut RequiredCD_225: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut MouseInstalled_226: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut AreThingiesEnabled_227: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (false as i32) });
pub static mut WindowsTimer_228: std::cell::LazyCell<*mut WinTimerClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Argv_229: std::cell::LazyCell<[*mut libc::c_char; 20]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 20] });
pub static mut Argc_230: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Kbd_231: std::cell::LazyCell<WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: WWKeyboardClass = <WWKeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ScreenWidth_232: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1536 });
pub static mut ScreenHeight_233: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1536 });
pub static mut WWMouse_234: std::cell::LazyCell<*mut WWMouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut hInstance_235: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AllDone_236: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut InMovie_237: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (false as i32) });
pub static mut MMXAvailable_238: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut GameStatisticsPacketSent_239: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ConnectionLost_240: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut LastTheater_241: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut RunningAsDLL_242: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Debug_Quiet_2);
    std::cell::LazyCell::force(&*&raw const Debug_Cheat_3);
    std::cell::LazyCell::force(&*&raw const Debug_Remap_4);
    std::cell::LazyCell::force(&*&raw const Debug_Icon_5);
    std::cell::LazyCell::force(&*&raw const Debug_Flag_6);
    std::cell::LazyCell::force(&*&raw const Debug_Lose_7);
    std::cell::LazyCell::force(&*&raw const Debug_Win_8);
    std::cell::LazyCell::force(&*&raw const Debug_Map_9);
    std::cell::LazyCell::force(&*&raw const Debug_Passable_10);
    std::cell::LazyCell::force(&*&raw const Debug_Unshroud_11);
    std::cell::LazyCell::force(&*&raw const Debug_Threat_12);
    std::cell::LazyCell::force(&*&raw const Debug_Find_Path_13);
    std::cell::LazyCell::force(&*&raw const Debug_Check_Map_14);
    std::cell::LazyCell::force(&*&raw const Debug_Playtest_15);
    std::cell::LazyCell::force(&*&raw const In_Debugger_16);
    std::cell::LazyCell::force(&*&raw const Debug_Heap_Dump_17);
    std::cell::LazyCell::force(&*&raw const Debug_Smart_Print_18);
    std::cell::LazyCell::force(&*&raw const Debug_Trap_Check_Heap_19);
    std::cell::LazyCell::force(&*&raw const Debug_Instant_Build_20);
    std::cell::LazyCell::force(&*&raw const Debug_Force_Crash_21);
    std::cell::LazyCell::force(&*&raw const Units_22);
    std::cell::LazyCell::force(&*&raw const Factories_23);
    std::cell::LazyCell::force(&*&raw const Terrains_24);
    std::cell::LazyCell::force(&*&raw const Templates_25);
    std::cell::LazyCell::force(&*&raw const Smudges_26);
    std::cell::LazyCell::force(&*&raw const Overlays_27);
    std::cell::LazyCell::force(&*&raw const Infantry_28);
    std::cell::LazyCell::force(&*&raw const Bullets_29);
    std::cell::LazyCell::force(&*&raw const Buildings_30);
    std::cell::LazyCell::force(&*&raw const Anims_31);
    std::cell::LazyCell::force(&*&raw const Aircraft_32);
    std::cell::LazyCell::force(&*&raw const Triggers_33);
    std::cell::LazyCell::force(&*&raw const TeamTypes_34);
    std::cell::LazyCell::force(&*&raw const Teams_35);
    std::cell::LazyCell::force(&*&raw const Houses_36);
    std::cell::LazyCell::force(&*&raw const IsV107_37);
    std::cell::LazyCell::force(&*&raw const OverridePath_38);
    std::cell::LazyCell::force(&*&raw const CurrentObject_39);
    std::cell::LazyCell::force(&*&raw const VersionText_40);
    std::cell::LazyCell::force(&*&raw const PreserveVQAScreen_41);
    std::cell::LazyCell::force(&*&raw const BreakoutAllowed_42);
    std::cell::LazyCell::force(&*&raw const Brokeout_43);
    std::cell::LazyCell::force(&*&raw const SlowPalette_44);
    std::cell::LazyCell::force(&*&raw const IntroMovie_45);
    std::cell::LazyCell::force(&*&raw const BriefMovie_46);
    std::cell::LazyCell::force(&*&raw const WinMovie_47);
    std::cell::LazyCell::force(&*&raw const WinMovie2_48);
    std::cell::LazyCell::force(&*&raw const WinMovie3_49);
    std::cell::LazyCell::force(&*&raw const WinMovie4_50);
    std::cell::LazyCell::force(&*&raw const LoseMovie_51);
    std::cell::LazyCell::force(&*&raw const ActionMovie_52);
    std::cell::LazyCell::force(&*&raw const MovieThemeName_53);
    std::cell::LazyCell::force(&*&raw const BriefingText_54);
    std::cell::LazyCell::force(&*&raw const TransitTheme_55);
    std::cell::LazyCell::force(&*&raw const Views_56);
    std::cell::LazyCell::force(&*&raw const SpeakQueue_57);
    std::cell::LazyCell::force(&*&raw const ScoresPresent_58);
    std::cell::LazyCell::force(&*&raw const AllowVoice_59);
    std::cell::LazyCell::force(&*&raw const CrateCount_60);
    std::cell::LazyCell::force(&*&raw const CrateTimer_61);
    std::cell::LazyCell::force(&*&raw const CrateMaker_62);
    std::cell::LazyCell::force(&*&raw const Frame_63);
    std::cell::LazyCell::force(&*&raw const PlayerWins_64);
    std::cell::LazyCell::force(&*&raw const PlayerLoses_65);
    std::cell::LazyCell::force(&*&raw const PlayerRestarts_66);
    std::cell::LazyCell::force(&*&raw const PlayerAborts_67);
    std::cell::LazyCell::force(&*&raw const SpeechBuffer_68);
    std::cell::LazyCell::force(&*&raw const SpareTicks_69);
    std::cell::LazyCell::force(&*&raw const EndCountDown_70);
    std::cell::LazyCell::force(&*&raw const SabotagedType_71);
    std::cell::LazyCell::force(&*&raw const TempleIoned_72);
    std::cell::LazyCell::force(&*&raw const MonoArray_73);
    std::cell::LazyCell::force(&*&raw const MonoPage_74);
    std::cell::LazyCell::force(&*&raw const GameInFocus_75);
    std::cell::LazyCell::force(&*&raw const TheaterData_76);
    std::cell::LazyCell::force(&*&raw const TheaterIcons_77);
    std::cell::LazyCell::force(&*&raw const LowTheaterData_78);
    std::cell::LazyCell::force(&*&raw const MoviesMix_79);
    std::cell::LazyCell::force(&*&raw const GeneralMix_80);
    std::cell::LazyCell::force(&*&raw const ScoreMix_81);
    std::cell::LazyCell::force(&*&raw const Options_82);
    std::cell::LazyCell::force(&*&raw const Logic_83);
    std::cell::LazyCell::force(&*&raw const Theme_84);
    std::cell::LazyCell::force(&*&raw const Map_85);
    std::cell::LazyCell::force(&*&raw const Score_86);
    std::cell::LazyCell::force(&*&raw const CreditDisplay_87);
    std::cell::LazyCell::force(&*&raw const TutorFlags_88);
    std::cell::LazyCell::force(&*&raw const Special_89);
    std::cell::LazyCell::force(&*&raw const Rule_90);
    std::cell::LazyCell::force(&*&raw const Whom_91);
    std::cell::LazyCell::force(&*&raw const Scenario_92);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_93);
    std::cell::LazyCell::force(&*&raw const ScenDir_94);
    std::cell::LazyCell::force(&*&raw const ScenVar_95);
    std::cell::LazyCell::force(&*&raw const ScenarioName_96);
    std::cell::LazyCell::force(&*&raw const CarryOverMoney_97);
    std::cell::LazyCell::force(&*&raw const CarryOverPercent_98);
    std::cell::LazyCell::force(&*&raw const CarryOverCap_99);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_100);
    std::cell::LazyCell::force(&*&raw const SpecialFlag_101);
    std::cell::LazyCell::force(&*&raw const BuildLevel_102);
    std::cell::LazyCell::force(&*&raw const ScenarioCRC_103);
    std::cell::LazyCell::force(&*&raw const SystemStrings_104);
    std::cell::LazyCell::force(&*&raw const GameActive_105);
    std::cell::LazyCell::force(&*&raw const LParam_106);
    std::cell::LazyCell::force(&*&raw const Green12FontPtr_107);
    std::cell::LazyCell::force(&*&raw const Green12GradFontPtr_108);
    std::cell::LazyCell::force(&*&raw const MapFontPtr_109);
    std::cell::LazyCell::force(&*&raw const Font3Ptr_110);
    std::cell::LazyCell::force(&*&raw const Font6Ptr_111);
    std::cell::LazyCell::force(&*&raw const Font8Ptr_112);
    std::cell::LazyCell::force(&*&raw const FontLEDPtr_113);
    std::cell::LazyCell::force(&*&raw const VCRFontPtr_114);
    std::cell::LazyCell::force(&*&raw const ScoreFontPtr_115);
    std::cell::LazyCell::force(&*&raw const GradFont6Ptr_116);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_117);
    std::cell::LazyCell::force(&*&raw const GamePalette_118);
    std::cell::LazyCell::force(&*&raw const BlackPalette_119);
    std::cell::LazyCell::force(&*&raw const WhitePalette_120);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_121);
    std::cell::LazyCell::force(&*&raw const Palette_122);
    std::cell::LazyCell::force(&*&raw const OutList_123);
    std::cell::LazyCell::force(&*&raw const DoList_124);
    std::cell::LazyCell::force(&*&raw const CellTriggers_125);
    std::cell::LazyCell::force(&*&raw const HouseTriggers_126);
    std::cell::LazyCell::force(&*&raw const Waypoint_127);
    std::cell::LazyCell::force(&*&raw const Base_128);
    std::cell::LazyCell::force(&*&raw const GameToPlay_129);
    std::cell::LazyCell::force(&*&raw const CommProtocol_130);
    std::cell::LazyCell::force(&*&raw const RecordFile_131);
    std::cell::LazyCell::force(&*&raw const RecordGame_132);
    std::cell::LazyCell::force(&*&raw const SuperRecord_133);
    std::cell::LazyCell::force(&*&raw const PlaybackGame_134);
    std::cell::LazyCell::force(&*&raw const AllowAttract_135);
    std::cell::LazyCell::force(&*&raw const ModemGameToPlay_136);
    std::cell::LazyCell::force(&*&raw const ScenarioIdx_137);
    std::cell::LazyCell::force(&*&raw const ColorUsed_138);
    std::cell::LazyCell::force(&*&raw const MPlayerName_139);
    std::cell::LazyCell::force(&*&raw const MPlayerGColors_140);
    std::cell::LazyCell::force(&*&raw const MPlayerTColors_141);
    std::cell::LazyCell::force(&*&raw const MPlayerDescriptions_142);
    std::cell::LazyCell::force(&*&raw const MPlayerScenarios_143);
    std::cell::LazyCell::force(&*&raw const MPlayerFilenum_144);
    std::cell::LazyCell::force(&*&raw const MPlayerMax_145);
    std::cell::LazyCell::force(&*&raw const MPlayerPrefColor_146);
    std::cell::LazyCell::force(&*&raw const MPlayerColorIdx_147);
    std::cell::LazyCell::force(&*&raw const MPlayerHouse_148);
    std::cell::LazyCell::force(&*&raw const MPlayerLocalID_149);
    std::cell::LazyCell::force(&*&raw const MPlayerCount_150);
    std::cell::LazyCell::force(&*&raw const MPlayerBases_151);
    std::cell::LazyCell::force(&*&raw const MPlayerCredits_152);
    std::cell::LazyCell::force(&*&raw const MPlayerTiberium_153);
    std::cell::LazyCell::force(&*&raw const MPlayerGoodies_154);
    std::cell::LazyCell::force(&*&raw const MPlayerGhosts_155);
    std::cell::LazyCell::force(&*&raw const MPlayerSolo_156);
    std::cell::LazyCell::force(&*&raw const MPlayerUnitCount_157);
    std::cell::LazyCell::force(&*&raw const MPlayerCountMin_158);
    std::cell::LazyCell::force(&*&raw const MPlayerCountMax_159);
    std::cell::LazyCell::force(&*&raw const MPlayerMaxAhead_160);
    std::cell::LazyCell::force(&*&raw const FrameSendRate_161);
    std::cell::LazyCell::force(&*&raw const MPlayerID_162);
    std::cell::LazyCell::force(&*&raw const MPlayerHouses_163);
    std::cell::LazyCell::force(&*&raw const MPlayerNames_164);
    std::cell::LazyCell::force(&*&raw const Messages_165);
    std::cell::LazyCell::force(&*&raw const MessageAddress_166);
    std::cell::LazyCell::force(&*&raw const LastMessage_167);
    std::cell::LazyCell::force(&*&raw const MPlayerBlitz_168);
    std::cell::LazyCell::force(&*&raw const MPlayerObiWan_169);
    std::cell::LazyCell::force(&*&raw const MPlayerScore_170);
    std::cell::LazyCell::force(&*&raw const MPlayerGamesPlayed_171);
    std::cell::LazyCell::force(&*&raw const MPlayerNumScores_172);
    std::cell::LazyCell::force(&*&raw const MPlayerWinner_173);
    std::cell::LazyCell::force(&*&raw const MPlayerCurGame_174);
    std::cell::LazyCell::force(&*&raw const TheirProcessTime_175);
    std::cell::LazyCell::force(&*&raw const DesiredFrameRate_176);
    std::cell::LazyCell::force(&*&raw const GlobalPacketNames_177);
    std::cell::LazyCell::force(&*&raw const SerialPacketNames_178);
    std::cell::LazyCell::force(&*&raw const TrapFrame_179);
    std::cell::LazyCell::force(&*&raw const TrapObjType_180);
    std::cell::LazyCell::force(&*&raw const TrapObject_181);
    std::cell::LazyCell::force(&*&raw const TrapCoord_182);
    std::cell::LazyCell::force(&*&raw const TrapThis_183);
    std::cell::LazyCell::force(&*&raw const TrapCell_184);
    std::cell::LazyCell::force(&*&raw const TrapCheckHeap_185);
    std::cell::LazyCell::force(&*&raw const Ipx_186);
    std::cell::LazyCell::force(&*&raw const NewMaxAheadFrame1_187);
    std::cell::LazyCell::force(&*&raw const NewMaxAheadFrame2_188);
    std::cell::LazyCell::force(&*&raw const IsBridge_189);
    std::cell::LazyCell::force(&*&raw const BridgeNet_190);
    std::cell::LazyCell::force(&*&raw const NetStealth_191);
    std::cell::LazyCell::force(&*&raw const NetProtect_192);
    std::cell::LazyCell::force(&*&raw const NetOpen_193);
    std::cell::LazyCell::force(&*&raw const MPlayerGameName_194);
    std::cell::LazyCell::force(&*&raw const GPacket_195);
    std::cell::LazyCell::force(&*&raw const GPacketlen_196);
    std::cell::LazyCell::force(&*&raw const GAddress_197);
    std::cell::LazyCell::force(&*&raw const GProductID_198);
    std::cell::LazyCell::force(&*&raw const MetaPacket_199);
    std::cell::LazyCell::force(&*&raw const MetaSize_200);
    std::cell::LazyCell::force(&*&raw const Seed_201);
    std::cell::LazyCell::force(&*&raw const RandSeedPtr_202);
    std::cell::LazyCell::force(&*&raw const CustomSeed_203);
    std::cell::LazyCell::force(&*&raw const WindowList_204);
    std::cell::LazyCell::force(&*&raw const MenuList_205);
    std::cell::LazyCell::force(&*&raw const VisiblePage_206);
    std::cell::LazyCell::force(&*&raw const HiddenPage_207);
    std::cell::LazyCell::force(&*&raw const SeenBuff_208);
    std::cell::LazyCell::force(&*&raw const ModeXBuff_209);
    std::cell::LazyCell::force(&*&raw const HidPage_210);
    std::cell::LazyCell::force(&*&raw const SysMemPage_211);
    std::cell::LazyCell::force(&*&raw const SoundOn_212);
    std::cell::LazyCell::force(&*&raw const FrameTimer_213);
    std::cell::LazyCell::force(&*&raw const DebugTimer_214);
    std::cell::LazyCell::force(&*&raw const CountDownTimer_215);
    std::cell::LazyCell::force(&*&raw const NewConfig_216);
    std::cell::LazyCell::force(&*&raw const ProcessTimer_217);
    std::cell::LazyCell::force(&*&raw const ProcessTicks_218);
    std::cell::LazyCell::force(&*&raw const ProcessFrames_219);
    std::cell::LazyCell::force(&*&raw const SpecialDialog_220);
    std::cell::LazyCell::force(&*&raw const Games_221);
    std::cell::LazyCell::force(&*&raw const Players_222);
    std::cell::LazyCell::force(&*&raw const DebugFname_223);
    std::cell::LazyCell::force(&*&raw const DebugLine_224);
    std::cell::LazyCell::force(&*&raw const RequiredCD_225);
    std::cell::LazyCell::force(&*&raw const MouseInstalled_226);
    std::cell::LazyCell::force(&*&raw const AreThingiesEnabled_227);
    std::cell::LazyCell::force(&*&raw const WindowsTimer_228);
    std::cell::LazyCell::force(&*&raw const Argv_229);
    std::cell::LazyCell::force(&*&raw const Argc_230);
    std::cell::LazyCell::force(&*&raw const Kbd_231);
    std::cell::LazyCell::force(&*&raw const ScreenWidth_232);
    std::cell::LazyCell::force(&*&raw const ScreenHeight_233);
    std::cell::LazyCell::force(&*&raw const WWMouse_234);
    std::cell::LazyCell::force(&*&raw const hInstance_235);
    std::cell::LazyCell::force(&*&raw const AllDone_236);
    std::cell::LazyCell::force(&*&raw const InMovie_237);
    std::cell::LazyCell::force(&*&raw const MMXAvailable_238);
    std::cell::LazyCell::force(&*&raw const GameStatisticsPacketSent_239);
    std::cell::LazyCell::force(&*&raw const ConnectionLost_240);
    std::cell::LazyCell::force(&*&raw const LastTheater_241);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_242);
}
