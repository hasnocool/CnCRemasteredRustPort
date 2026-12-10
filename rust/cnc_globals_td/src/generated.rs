use std::ffi::{c_char, c_void};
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
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ThemeType = c_char;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_AIRSTRIKE: ThemeType = 0;
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub type ScenarioVarType = c_char;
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
pub type TheaterType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct NewConfigType {
    pub DigitCard: u32,
    pub Port: u32,
    pub IRQ: u32,
    pub DMA: u32,
    pub BitsPerSample: u32,
    pub Channels: u32,
    pub Speed: u32,
    pub Reverse: bool,
    pub Language: [c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MPlayerScoreType {
    pub Name: [c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftClass {
    pub _stub: i32,
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub _stub: i32,
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub _stub: i32,
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletClass {
    pub _stub: i32,
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryClass {
    pub _stub: i32,
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub _stub: i32,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub _stub: i32,
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayClass {
    pub _stub: i32,
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub _stub: i32,
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub _stub: i32,
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub _stub: i32,
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateClass {
    pub _stub: i32,
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainClass {
    pub _stub: i32,
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub _stub: i32,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub _stub: i32,
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsClass {
    pub _stub: i32,
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LogicClass {
    pub _stub: i32,
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ThemeClass {
    pub _stub: i32,
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub _stub: i32,
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub _stub: i32,
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CreditClass {
    pub _stub: i32,
}
impl Default for CreditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CreditClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub _stub: i32,
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub _stub: i32,
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub _stub: i32,
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWMouseClass {
    pub _stub: i32,
}
impl Default for WWMouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWKeyboardClass {
    pub _stub: i32,
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWKeyboardClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WinTimerClass {
    pub _stub: i32,
}
impl Default for WinTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WinTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MixFileClass {
    pub _stub: i32,
}
impl Default for MixFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MixFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub _stub: i32,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MessageListClass {
    pub _stub: i32,
}
impl Default for MessageListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    pub _stub: i32,
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NodeNameType {
    pub _stub: i32,
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub _stub: i32,
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
pub const MonoClass_MonoClassPageEnums_SEGMENT: MonoClass_MonoClassPageEnums = 45056;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MonoClass {
    pub _stub: i32,
}
impl Default for MonoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MonoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_0 {
    pub Aircraft: *mut AircraftClass,
    pub Anim: *mut AnimClass,
    pub Building: *mut BuildingClass,
    pub Bullet: *mut BulletClass,
    pub Infantry: *mut InfantryClass,
    pub Unit: *mut UnitClass,
    pub All: *mut c_void,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TrapObjectType {
    pub Ptr: anon_0,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: *const c_char,
    pub _stub: i32,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Name).write(filename);
        (&raw mut (*this)._stub).write(0);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TimerClass {
    pub _stub: i32,
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CountDownTimerClass {
    pub TimerType: BaseTimerEnum,
    pub SetValue: i64,
    pub On: i32,
}
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut set: i64, mut on: i32) {
        (&raw mut (*this).TimerType).write(timer);
        (&raw mut (*this).SetValue).write(set);
        (&raw mut (*this).On).write(on);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TCountDownTimerClass {
    pub Started: i64,
    pub DelayTime: i64,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i64) {
        (&raw mut (*this).Started).write(0_i64);
        (&raw mut (*this).DelayTime).write(set);
    }
}
impl Default for TCountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct(&raw mut __v, 0_i64);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Ptr: *mut c_void,
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut ptr: *mut c_void,
    ) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).Ptr).write(ptr);
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GlobalPacketType {
    pub _stub: i32,
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GlobalPacketType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CommHeaderType {
    pub _stub: i32,
}
impl Default for CommHeaderType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CommHeaderType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_1 = u32;
pub const anon_1_COMMAND_AND_CONQUER: anon_1 = 43521;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXGlobalConnClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct SelectedObjectsType {
    pub _stub: i32,
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_UnitClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_UnitClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_FactoryClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_FactoryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_FactoryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TerrainClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TerrainClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TerrainClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TemplateClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TemplateClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TemplateClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_SmudgeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_SmudgeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_SmudgeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_OverlayClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_OverlayClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_OverlayClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_InfantryClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_InfantryClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BulletClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_BulletClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BulletClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_BuildingClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_BuildingClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AnimClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AnimClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_AircraftClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_AircraftClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TriggerClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TriggerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TriggerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TeamTypeClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_TeamClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_TeamClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_TeamClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass_HouseClass_ {
    pub ActiveCount: i32,
}
impl Default for TFixedIHeapClass_HouseClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass_HouseClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__256_ {
    pub ActiveCount: i32,
}
impl Default for QueueClass_EventClass__256_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__256_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QueueClass_EventClass__2048_ {
    pub ActiveCount: i32,
}
impl Default for QueueClass_EventClass__2048_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: QueueClass_EventClass__2048_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub ActiveCount: i32,
}
impl Default for DynamicVectorClass_TriggerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_char_ptr_ {
    pub ActiveCount: i32,
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_int_ {
    pub ActiveCount: i32,
}
impl Default for DynamicVectorClass_int_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_int_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    pub ActiveCount: i32,
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Quiet_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Quiet_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Quiet_2_SyncCell<T> {}
unsafe impl<T> Send for Debug_Quiet_2_SyncCell<T> {}

unsafe fn __static_init_Debug_Quiet_2() -> Debug_Quiet_2_SyncCell<bool> {
    Debug_Quiet_2_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Quiet_2: std::sync::OnceLock<Debug_Quiet_2_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_2_get() -> &'static bool {
    &Debug_Quiet_2.get_or_init(|| unsafe { __static_init_Debug_Quiet_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Quiet_2_get_mut() -> &'static mut bool {
    let cell = Debug_Quiet_2.get_or_init(|| unsafe { __static_init_Debug_Quiet_2() });
    &mut (*(cell as *const Debug_Quiet_2_SyncCell<bool> as *mut Debug_Quiet_2_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Cheat_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Cheat_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Cheat_3_SyncCell<T> {}
unsafe impl<T> Send for Debug_Cheat_3_SyncCell<T> {}

unsafe fn __static_init_Debug_Cheat_3() -> Debug_Cheat_3_SyncCell<bool> {
    Debug_Cheat_3_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Cheat_3: std::sync::OnceLock<Debug_Cheat_3_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Cheat_3_get() -> &'static bool {
    &Debug_Cheat_3.get_or_init(|| unsafe { __static_init_Debug_Cheat_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Cheat_3_get_mut() -> &'static mut bool {
    let cell = Debug_Cheat_3.get_or_init(|| unsafe { __static_init_Debug_Cheat_3() });
    &mut (*(cell as *const Debug_Cheat_3_SyncCell<bool> as *mut Debug_Cheat_3_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Remap_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Remap_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Remap_4_SyncCell<T> {}
unsafe impl<T> Send for Debug_Remap_4_SyncCell<T> {}

unsafe fn __static_init_Debug_Remap_4() -> Debug_Remap_4_SyncCell<bool> {
    Debug_Remap_4_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Remap_4: std::sync::OnceLock<Debug_Remap_4_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Remap_4_get() -> &'static bool {
    &Debug_Remap_4.get_or_init(|| unsafe { __static_init_Debug_Remap_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Remap_4_get_mut() -> &'static mut bool {
    let cell = Debug_Remap_4.get_or_init(|| unsafe { __static_init_Debug_Remap_4() });
    &mut (*(cell as *const Debug_Remap_4_SyncCell<bool> as *mut Debug_Remap_4_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Icon_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Icon_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Icon_5_SyncCell<T> {}
unsafe impl<T> Send for Debug_Icon_5_SyncCell<T> {}

unsafe fn __static_init_Debug_Icon_5() -> Debug_Icon_5_SyncCell<bool> {
    Debug_Icon_5_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Icon_5: std::sync::OnceLock<Debug_Icon_5_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Icon_5_get() -> &'static bool {
    &Debug_Icon_5.get_or_init(|| unsafe { __static_init_Debug_Icon_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Icon_5_get_mut() -> &'static mut bool {
    let cell = Debug_Icon_5.get_or_init(|| unsafe { __static_init_Debug_Icon_5() });
    &mut (*(cell as *const Debug_Icon_5_SyncCell<bool> as *mut Debug_Icon_5_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_6_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_6_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_6() -> Debug_Flag_6_SyncCell<bool> {
    Debug_Flag_6_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_6: std::sync::OnceLock<Debug_Flag_6_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_6_get() -> &'static bool {
    &Debug_Flag_6.get_or_init(|| unsafe { __static_init_Debug_Flag_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_6_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_6.get_or_init(|| unsafe { __static_init_Debug_Flag_6() });
    &mut (*(cell as *const Debug_Flag_6_SyncCell<bool> as *mut Debug_Flag_6_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Lose_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Lose_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Lose_7_SyncCell<T> {}
unsafe impl<T> Send for Debug_Lose_7_SyncCell<T> {}

unsafe fn __static_init_Debug_Lose_7() -> Debug_Lose_7_SyncCell<bool> {
    Debug_Lose_7_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Lose_7: std::sync::OnceLock<Debug_Lose_7_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Lose_7_get() -> &'static bool {
    &Debug_Lose_7.get_or_init(|| unsafe { __static_init_Debug_Lose_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Lose_7_get_mut() -> &'static mut bool {
    let cell = Debug_Lose_7.get_or_init(|| unsafe { __static_init_Debug_Lose_7() });
    &mut (*(cell as *const Debug_Lose_7_SyncCell<bool> as *mut Debug_Lose_7_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Win_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Win_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Win_8_SyncCell<T> {}
unsafe impl<T> Send for Debug_Win_8_SyncCell<T> {}

unsafe fn __static_init_Debug_Win_8() -> Debug_Win_8_SyncCell<bool> {
    Debug_Win_8_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Win_8: std::sync::OnceLock<Debug_Win_8_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Win_8_get() -> &'static bool {
    &Debug_Win_8.get_or_init(|| unsafe { __static_init_Debug_Win_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Win_8_get_mut() -> &'static mut bool {
    let cell = Debug_Win_8.get_or_init(|| unsafe { __static_init_Debug_Win_8() });
    &mut (*(cell as *const Debug_Win_8_SyncCell<bool> as *mut Debug_Win_8_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_9_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_9_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_9() -> Debug_Map_9_SyncCell<bool> {
    Debug_Map_9_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_9: std::sync::OnceLock<Debug_Map_9_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_9_get() -> &'static bool {
    &Debug_Map_9.get_or_init(|| unsafe { __static_init_Debug_Map_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_9_get_mut() -> &'static mut bool {
    let cell = Debug_Map_9.get_or_init(|| unsafe { __static_init_Debug_Map_9() });
    &mut (*(cell as *const Debug_Map_9_SyncCell<bool> as *mut Debug_Map_9_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Passable_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Passable_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Passable_10_SyncCell<T> {}
unsafe impl<T> Send for Debug_Passable_10_SyncCell<T> {}

unsafe fn __static_init_Debug_Passable_10() -> Debug_Passable_10_SyncCell<bool> {
    Debug_Passable_10_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Passable_10: std::sync::OnceLock<Debug_Passable_10_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Passable_10_get() -> &'static bool {
    &Debug_Passable_10.get_or_init(|| unsafe { __static_init_Debug_Passable_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Passable_10_get_mut() -> &'static mut bool {
    let cell = Debug_Passable_10.get_or_init(|| unsafe { __static_init_Debug_Passable_10() });
    &mut (*(cell as *const Debug_Passable_10_SyncCell<bool> as *mut Debug_Passable_10_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_11_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_11_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_11() -> Debug_Unshroud_11_SyncCell<bool> {
    Debug_Unshroud_11_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_11: std::sync::OnceLock<Debug_Unshroud_11_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_11_get() -> &'static bool {
    &Debug_Unshroud_11.get_or_init(|| unsafe { __static_init_Debug_Unshroud_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_11_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_11.get_or_init(|| unsafe { __static_init_Debug_Unshroud_11() });
    &mut (*(cell as *const Debug_Unshroud_11_SyncCell<bool> as *mut Debug_Unshroud_11_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Threat_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Threat_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Threat_12_SyncCell<T> {}
unsafe impl<T> Send for Debug_Threat_12_SyncCell<T> {}

unsafe fn __static_init_Debug_Threat_12() -> Debug_Threat_12_SyncCell<bool> {
    Debug_Threat_12_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Threat_12: std::sync::OnceLock<Debug_Threat_12_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Threat_12_get() -> &'static bool {
    &Debug_Threat_12.get_or_init(|| unsafe { __static_init_Debug_Threat_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Threat_12_get_mut() -> &'static mut bool {
    let cell = Debug_Threat_12.get_or_init(|| unsafe { __static_init_Debug_Threat_12() });
    &mut (*(cell as *const Debug_Threat_12_SyncCell<bool> as *mut Debug_Threat_12_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Find_Path_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Find_Path_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Find_Path_13_SyncCell<T> {}
unsafe impl<T> Send for Debug_Find_Path_13_SyncCell<T> {}

unsafe fn __static_init_Debug_Find_Path_13() -> Debug_Find_Path_13_SyncCell<bool> {
    Debug_Find_Path_13_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Find_Path_13: std::sync::OnceLock<Debug_Find_Path_13_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Find_Path_13_get() -> &'static bool {
    &Debug_Find_Path_13.get_or_init(|| unsafe { __static_init_Debug_Find_Path_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Find_Path_13_get_mut() -> &'static mut bool {
    let cell = Debug_Find_Path_13.get_or_init(|| unsafe { __static_init_Debug_Find_Path_13() });
    &mut (*(cell as *const Debug_Find_Path_13_SyncCell<bool> as *mut Debug_Find_Path_13_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Check_Map_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Check_Map_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Check_Map_14_SyncCell<T> {}
unsafe impl<T> Send for Debug_Check_Map_14_SyncCell<T> {}

unsafe fn __static_init_Debug_Check_Map_14() -> Debug_Check_Map_14_SyncCell<bool> {
    Debug_Check_Map_14_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Check_Map_14: std::sync::OnceLock<Debug_Check_Map_14_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Check_Map_14_get() -> &'static bool {
    &Debug_Check_Map_14.get_or_init(|| unsafe { __static_init_Debug_Check_Map_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Check_Map_14_get_mut() -> &'static mut bool {
    let cell = Debug_Check_Map_14.get_or_init(|| unsafe { __static_init_Debug_Check_Map_14() });
    &mut (*(cell as *const Debug_Check_Map_14_SyncCell<bool> as *mut Debug_Check_Map_14_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Playtest_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Playtest_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Playtest_15_SyncCell<T> {}
unsafe impl<T> Send for Debug_Playtest_15_SyncCell<T> {}

unsafe fn __static_init_Debug_Playtest_15() -> Debug_Playtest_15_SyncCell<bool> {
    Debug_Playtest_15_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Playtest_15: std::sync::OnceLock<Debug_Playtest_15_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_15_get() -> &'static bool {
    &Debug_Playtest_15.get_or_init(|| unsafe { __static_init_Debug_Playtest_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Playtest_15_get_mut() -> &'static mut bool {
    let cell = Debug_Playtest_15.get_or_init(|| unsafe { __static_init_Debug_Playtest_15() });
    &mut (*(cell as *const Debug_Playtest_15_SyncCell<bool> as *mut Debug_Playtest_15_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct In_Debugger_16_SyncCell<T>(T);
impl<T> std::ops::Deref for In_Debugger_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for In_Debugger_16_SyncCell<T> {}
unsafe impl<T> Send for In_Debugger_16_SyncCell<T> {}

unsafe fn __static_init_In_Debugger_16() -> In_Debugger_16_SyncCell<i32> {
    In_Debugger_16_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static In_Debugger_16: std::sync::OnceLock<In_Debugger_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn In_Debugger_16_get() -> &'static i32 {
    &In_Debugger_16.get_or_init(|| unsafe { __static_init_In_Debugger_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn In_Debugger_16_get_mut() -> &'static mut i32 {
    let cell = In_Debugger_16.get_or_init(|| unsafe { __static_init_In_Debugger_16() });
    &mut (*(cell as *const In_Debugger_16_SyncCell<i32> as *mut In_Debugger_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Heap_Dump_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Heap_Dump_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Heap_Dump_17_SyncCell<T> {}
unsafe impl<T> Send for Debug_Heap_Dump_17_SyncCell<T> {}

unsafe fn __static_init_Debug_Heap_Dump_17() -> Debug_Heap_Dump_17_SyncCell<bool> {
    Debug_Heap_Dump_17_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Heap_Dump_17: std::sync::OnceLock<Debug_Heap_Dump_17_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Heap_Dump_17_get() -> &'static bool {
    &Debug_Heap_Dump_17.get_or_init(|| unsafe { __static_init_Debug_Heap_Dump_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Heap_Dump_17_get_mut() -> &'static mut bool {
    let cell = Debug_Heap_Dump_17.get_or_init(|| unsafe { __static_init_Debug_Heap_Dump_17() });
    &mut (*(cell as *const Debug_Heap_Dump_17_SyncCell<bool> as *mut Debug_Heap_Dump_17_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Smart_Print_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Smart_Print_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Smart_Print_18_SyncCell<T> {}
unsafe impl<T> Send for Debug_Smart_Print_18_SyncCell<T> {}

unsafe fn __static_init_Debug_Smart_Print_18() -> Debug_Smart_Print_18_SyncCell<bool> {
    Debug_Smart_Print_18_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Smart_Print_18: std::sync::OnceLock<Debug_Smart_Print_18_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Smart_Print_18_get() -> &'static bool {
    &Debug_Smart_Print_18.get_or_init(|| unsafe { __static_init_Debug_Smart_Print_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Smart_Print_18_get_mut() -> &'static mut bool {
    let cell = Debug_Smart_Print_18.get_or_init(|| unsafe { __static_init_Debug_Smart_Print_18() });
    &mut (*(cell as *const Debug_Smart_Print_18_SyncCell<bool> as *mut Debug_Smart_Print_18_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Trap_Check_Heap_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Trap_Check_Heap_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Trap_Check_Heap_19_SyncCell<T> {}
unsafe impl<T> Send for Debug_Trap_Check_Heap_19_SyncCell<T> {}

unsafe fn __static_init_Debug_Trap_Check_Heap_19() -> Debug_Trap_Check_Heap_19_SyncCell<bool> {
    Debug_Trap_Check_Heap_19_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Trap_Check_Heap_19: std::sync::OnceLock<Debug_Trap_Check_Heap_19_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Trap_Check_Heap_19_get() -> &'static bool {
    &Debug_Trap_Check_Heap_19.get_or_init(|| unsafe { __static_init_Debug_Trap_Check_Heap_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Trap_Check_Heap_19_get_mut() -> &'static mut bool {
    let cell = Debug_Trap_Check_Heap_19.get_or_init(|| unsafe { __static_init_Debug_Trap_Check_Heap_19() });
    &mut (*(cell as *const Debug_Trap_Check_Heap_19_SyncCell<bool> as *mut Debug_Trap_Check_Heap_19_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Instant_Build_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Instant_Build_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Instant_Build_20_SyncCell<T> {}
unsafe impl<T> Send for Debug_Instant_Build_20_SyncCell<T> {}

unsafe fn __static_init_Debug_Instant_Build_20() -> Debug_Instant_Build_20_SyncCell<bool> {
    Debug_Instant_Build_20_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Instant_Build_20: std::sync::OnceLock<Debug_Instant_Build_20_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Instant_Build_20_get() -> &'static bool {
    &Debug_Instant_Build_20.get_or_init(|| unsafe { __static_init_Debug_Instant_Build_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Instant_Build_20_get_mut() -> &'static mut bool {
    let cell = Debug_Instant_Build_20.get_or_init(|| unsafe { __static_init_Debug_Instant_Build_20() });
    &mut (*(cell as *const Debug_Instant_Build_20_SyncCell<bool> as *mut Debug_Instant_Build_20_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Force_Crash_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Force_Crash_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Force_Crash_21_SyncCell<T> {}
unsafe impl<T> Send for Debug_Force_Crash_21_SyncCell<T> {}

unsafe fn __static_init_Debug_Force_Crash_21() -> Debug_Force_Crash_21_SyncCell<bool> {
    Debug_Force_Crash_21_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Force_Crash_21: std::sync::OnceLock<Debug_Force_Crash_21_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_21_get() -> &'static bool {
    &Debug_Force_Crash_21.get_or_init(|| unsafe { __static_init_Debug_Force_Crash_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_21_get_mut() -> &'static mut bool {
    let cell = Debug_Force_Crash_21.get_or_init(|| unsafe { __static_init_Debug_Force_Crash_21() });
    &mut (*(cell as *const Debug_Force_Crash_21_SyncCell<bool> as *mut Debug_Force_Crash_21_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_22_SyncCell<T> {}
unsafe impl<T> Send for Units_22_SyncCell<T> {}

unsafe fn __static_init_Units_22() -> Units_22_SyncCell<TFixedIHeapClass_UnitClass_> {
    Units_22_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_UnitClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Units_22: std::sync::OnceLock<Units_22_SyncCell<TFixedIHeapClass_UnitClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_22_get() -> &'static TFixedIHeapClass_UnitClass_ {
    &Units_22.get_or_init(|| unsafe { __static_init_Units_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_22_get_mut() -> &'static mut TFixedIHeapClass_UnitClass_ {
    let cell = Units_22.get_or_init(|| unsafe { __static_init_Units_22() });
    &mut (*(cell as *const Units_22_SyncCell<TFixedIHeapClass_UnitClass_> as *mut Units_22_SyncCell<TFixedIHeapClass_UnitClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_23_SyncCell<T> {}
unsafe impl<T> Send for Factories_23_SyncCell<T> {}

unsafe fn __static_init_Factories_23() -> Factories_23_SyncCell<TFixedIHeapClass_FactoryClass_> {
    Factories_23_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_FactoryClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Factories_23: std::sync::OnceLock<Factories_23_SyncCell<TFixedIHeapClass_FactoryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_23_get() -> &'static TFixedIHeapClass_FactoryClass_ {
    &Factories_23.get_or_init(|| unsafe { __static_init_Factories_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_23_get_mut() -> &'static mut TFixedIHeapClass_FactoryClass_ {
    let cell = Factories_23.get_or_init(|| unsafe { __static_init_Factories_23() });
    &mut (*(cell as *const Factories_23_SyncCell<TFixedIHeapClass_FactoryClass_> as *mut Factories_23_SyncCell<TFixedIHeapClass_FactoryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Terrains_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Terrains_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Terrains_24_SyncCell<T> {}
unsafe impl<T> Send for Terrains_24_SyncCell<T> {}

unsafe fn __static_init_Terrains_24() -> Terrains_24_SyncCell<TFixedIHeapClass_TerrainClass_> {
    Terrains_24_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TerrainClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Terrains_24: std::sync::OnceLock<Terrains_24_SyncCell<TFixedIHeapClass_TerrainClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Terrains_24_get() -> &'static TFixedIHeapClass_TerrainClass_ {
    &Terrains_24.get_or_init(|| unsafe { __static_init_Terrains_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Terrains_24_get_mut() -> &'static mut TFixedIHeapClass_TerrainClass_ {
    let cell = Terrains_24.get_or_init(|| unsafe { __static_init_Terrains_24() });
    &mut (*(cell as *const Terrains_24_SyncCell<TFixedIHeapClass_TerrainClass_> as *mut Terrains_24_SyncCell<TFixedIHeapClass_TerrainClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Templates_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Templates_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Templates_25_SyncCell<T> {}
unsafe impl<T> Send for Templates_25_SyncCell<T> {}

unsafe fn __static_init_Templates_25() -> Templates_25_SyncCell<TFixedIHeapClass_TemplateClass_> {
    Templates_25_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TemplateClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Templates_25: std::sync::OnceLock<Templates_25_SyncCell<TFixedIHeapClass_TemplateClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Templates_25_get() -> &'static TFixedIHeapClass_TemplateClass_ {
    &Templates_25.get_or_init(|| unsafe { __static_init_Templates_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Templates_25_get_mut() -> &'static mut TFixedIHeapClass_TemplateClass_ {
    let cell = Templates_25.get_or_init(|| unsafe { __static_init_Templates_25() });
    &mut (*(cell as *const Templates_25_SyncCell<TFixedIHeapClass_TemplateClass_> as *mut Templates_25_SyncCell<TFixedIHeapClass_TemplateClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Smudges_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Smudges_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Smudges_26_SyncCell<T> {}
unsafe impl<T> Send for Smudges_26_SyncCell<T> {}

unsafe fn __static_init_Smudges_26() -> Smudges_26_SyncCell<TFixedIHeapClass_SmudgeClass_> {
    Smudges_26_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_SmudgeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Smudges_26: std::sync::OnceLock<Smudges_26_SyncCell<TFixedIHeapClass_SmudgeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Smudges_26_get() -> &'static TFixedIHeapClass_SmudgeClass_ {
    &Smudges_26.get_or_init(|| unsafe { __static_init_Smudges_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Smudges_26_get_mut() -> &'static mut TFixedIHeapClass_SmudgeClass_ {
    let cell = Smudges_26.get_or_init(|| unsafe { __static_init_Smudges_26() });
    &mut (*(cell as *const Smudges_26_SyncCell<TFixedIHeapClass_SmudgeClass_> as *mut Smudges_26_SyncCell<TFixedIHeapClass_SmudgeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Overlays_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Overlays_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Overlays_27_SyncCell<T> {}
unsafe impl<T> Send for Overlays_27_SyncCell<T> {}

unsafe fn __static_init_Overlays_27() -> Overlays_27_SyncCell<TFixedIHeapClass_OverlayClass_> {
    Overlays_27_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_OverlayClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Overlays_27: std::sync::OnceLock<Overlays_27_SyncCell<TFixedIHeapClass_OverlayClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Overlays_27_get() -> &'static TFixedIHeapClass_OverlayClass_ {
    &Overlays_27.get_or_init(|| unsafe { __static_init_Overlays_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Overlays_27_get_mut() -> &'static mut TFixedIHeapClass_OverlayClass_ {
    let cell = Overlays_27.get_or_init(|| unsafe { __static_init_Overlays_27() });
    &mut (*(cell as *const Overlays_27_SyncCell<TFixedIHeapClass_OverlayClass_> as *mut Overlays_27_SyncCell<TFixedIHeapClass_OverlayClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_28_SyncCell<T> {}
unsafe impl<T> Send for Infantry_28_SyncCell<T> {}

unsafe fn __static_init_Infantry_28() -> Infantry_28_SyncCell<TFixedIHeapClass_InfantryClass_> {
    Infantry_28_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_InfantryClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Infantry_28: std::sync::OnceLock<Infantry_28_SyncCell<TFixedIHeapClass_InfantryClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_28_get() -> &'static TFixedIHeapClass_InfantryClass_ {
    &Infantry_28.get_or_init(|| unsafe { __static_init_Infantry_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_28_get_mut() -> &'static mut TFixedIHeapClass_InfantryClass_ {
    let cell = Infantry_28.get_or_init(|| unsafe { __static_init_Infantry_28() });
    &mut (*(cell as *const Infantry_28_SyncCell<TFixedIHeapClass_InfantryClass_> as *mut Infantry_28_SyncCell<TFixedIHeapClass_InfantryClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_29_SyncCell<T> {}
unsafe impl<T> Send for Bullets_29_SyncCell<T> {}

unsafe fn __static_init_Bullets_29() -> Bullets_29_SyncCell<TFixedIHeapClass_BulletClass_> {
    Bullets_29_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BulletClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bullets_29: std::sync::OnceLock<Bullets_29_SyncCell<TFixedIHeapClass_BulletClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_29_get() -> &'static TFixedIHeapClass_BulletClass_ {
    &Bullets_29.get_or_init(|| unsafe { __static_init_Bullets_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_29_get_mut() -> &'static mut TFixedIHeapClass_BulletClass_ {
    let cell = Bullets_29.get_or_init(|| unsafe { __static_init_Bullets_29() });
    &mut (*(cell as *const Bullets_29_SyncCell<TFixedIHeapClass_BulletClass_> as *mut Bullets_29_SyncCell<TFixedIHeapClass_BulletClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_30_SyncCell<T> {}
unsafe impl<T> Send for Buildings_30_SyncCell<T> {}

unsafe fn __static_init_Buildings_30() -> Buildings_30_SyncCell<TFixedIHeapClass_BuildingClass_> {
    Buildings_30_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_BuildingClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_30: std::sync::OnceLock<Buildings_30_SyncCell<TFixedIHeapClass_BuildingClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_30_get() -> &'static TFixedIHeapClass_BuildingClass_ {
    &Buildings_30.get_or_init(|| unsafe { __static_init_Buildings_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_30_get_mut() -> &'static mut TFixedIHeapClass_BuildingClass_ {
    let cell = Buildings_30.get_or_init(|| unsafe { __static_init_Buildings_30() });
    &mut (*(cell as *const Buildings_30_SyncCell<TFixedIHeapClass_BuildingClass_> as *mut Buildings_30_SyncCell<TFixedIHeapClass_BuildingClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_31_SyncCell<T> {}
unsafe impl<T> Send for Anims_31_SyncCell<T> {}

unsafe fn __static_init_Anims_31() -> Anims_31_SyncCell<TFixedIHeapClass_AnimClass_> {
    Anims_31_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AnimClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Anims_31: std::sync::OnceLock<Anims_31_SyncCell<TFixedIHeapClass_AnimClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_31_get() -> &'static TFixedIHeapClass_AnimClass_ {
    &Anims_31.get_or_init(|| unsafe { __static_init_Anims_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_31_get_mut() -> &'static mut TFixedIHeapClass_AnimClass_ {
    let cell = Anims_31.get_or_init(|| unsafe { __static_init_Anims_31() });
    &mut (*(cell as *const Anims_31_SyncCell<TFixedIHeapClass_AnimClass_> as *mut Anims_31_SyncCell<TFixedIHeapClass_AnimClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_32_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_32_SyncCell<T> {}

unsafe fn __static_init_Aircraft_32() -> Aircraft_32_SyncCell<TFixedIHeapClass_AircraftClass_> {
    Aircraft_32_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_AircraftClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Aircraft_32: std::sync::OnceLock<Aircraft_32_SyncCell<TFixedIHeapClass_AircraftClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_32_get() -> &'static TFixedIHeapClass_AircraftClass_ {
    &Aircraft_32.get_or_init(|| unsafe { __static_init_Aircraft_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_32_get_mut() -> &'static mut TFixedIHeapClass_AircraftClass_ {
    let cell = Aircraft_32.get_or_init(|| unsafe { __static_init_Aircraft_32() });
    &mut (*(cell as *const Aircraft_32_SyncCell<TFixedIHeapClass_AircraftClass_> as *mut Aircraft_32_SyncCell<TFixedIHeapClass_AircraftClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_33_SyncCell<T> {}
unsafe impl<T> Send for Triggers_33_SyncCell<T> {}

unsafe fn __static_init_Triggers_33() -> Triggers_33_SyncCell<TFixedIHeapClass_TriggerClass_> {
    Triggers_33_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TriggerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Triggers_33: std::sync::OnceLock<Triggers_33_SyncCell<TFixedIHeapClass_TriggerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_33_get() -> &'static TFixedIHeapClass_TriggerClass_ {
    &Triggers_33.get_or_init(|| unsafe { __static_init_Triggers_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_33_get_mut() -> &'static mut TFixedIHeapClass_TriggerClass_ {
    let cell = Triggers_33.get_or_init(|| unsafe { __static_init_Triggers_33() });
    &mut (*(cell as *const Triggers_33_SyncCell<TFixedIHeapClass_TriggerClass_> as *mut Triggers_33_SyncCell<TFixedIHeapClass_TriggerClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTypes_34_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTypes_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTypes_34_SyncCell<T> {}
unsafe impl<T> Send for TeamTypes_34_SyncCell<T> {}

unsafe fn __static_init_TeamTypes_34() -> TeamTypes_34_SyncCell<TFixedIHeapClass_TeamTypeClass_> {
    TeamTypes_34_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TeamTypeClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TeamTypes_34: std::sync::OnceLock<TeamTypes_34_SyncCell<TFixedIHeapClass_TeamTypeClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_34_get() -> &'static TFixedIHeapClass_TeamTypeClass_ {
    &TeamTypes_34.get_or_init(|| unsafe { __static_init_TeamTypes_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTypes_34_get_mut() -> &'static mut TFixedIHeapClass_TeamTypeClass_ {
    let cell = TeamTypes_34.get_or_init(|| unsafe { __static_init_TeamTypes_34() });
    &mut (*(cell as *const TeamTypes_34_SyncCell<TFixedIHeapClass_TeamTypeClass_> as *mut TeamTypes_34_SyncCell<TFixedIHeapClass_TeamTypeClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_35_SyncCell<T> {}
unsafe impl<T> Send for Teams_35_SyncCell<T> {}

unsafe fn __static_init_Teams_35() -> Teams_35_SyncCell<TFixedIHeapClass_TeamClass_> {
    Teams_35_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_TeamClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Teams_35: std::sync::OnceLock<Teams_35_SyncCell<TFixedIHeapClass_TeamClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_35_get() -> &'static TFixedIHeapClass_TeamClass_ {
    &Teams_35.get_or_init(|| unsafe { __static_init_Teams_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_35_get_mut() -> &'static mut TFixedIHeapClass_TeamClass_ {
    let cell = Teams_35.get_or_init(|| unsafe { __static_init_Teams_35() });
    &mut (*(cell as *const Teams_35_SyncCell<TFixedIHeapClass_TeamClass_> as *mut Teams_35_SyncCell<TFixedIHeapClass_TeamClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_36_SyncCell<T> {}
unsafe impl<T> Send for Houses_36_SyncCell<T> {}

unsafe fn __static_init_Houses_36() -> Houses_36_SyncCell<TFixedIHeapClass_HouseClass_> {
    Houses_36_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass_HouseClass_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Houses_36: std::sync::OnceLock<Houses_36_SyncCell<TFixedIHeapClass_HouseClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_36_get() -> &'static TFixedIHeapClass_HouseClass_ {
    &Houses_36.get_or_init(|| unsafe { __static_init_Houses_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_36_get_mut() -> &'static mut TFixedIHeapClass_HouseClass_ {
    let cell = Houses_36.get_or_init(|| unsafe { __static_init_Houses_36() });
    &mut (*(cell as *const Houses_36_SyncCell<TFixedIHeapClass_HouseClass_> as *mut Houses_36_SyncCell<TFixedIHeapClass_HouseClass_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsV107_37_SyncCell<T>(T);
impl<T> std::ops::Deref for IsV107_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsV107_37_SyncCell<T> {}
unsafe impl<T> Send for IsV107_37_SyncCell<T> {}

unsafe fn __static_init_IsV107_37() -> IsV107_37_SyncCell<bool> {
    IsV107_37_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsV107_37: std::sync::OnceLock<IsV107_37_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsV107_37_get() -> &'static bool {
    &IsV107_37.get_or_init(|| unsafe { __static_init_IsV107_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsV107_37_get_mut() -> &'static mut bool {
    let cell = IsV107_37.get_or_init(|| unsafe { __static_init_IsV107_37() });
    &mut (*(cell as *const IsV107_37_SyncCell<bool> as *mut IsV107_37_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverridePath_38_SyncCell<T>(T);
impl<T> std::ops::Deref for OverridePath_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverridePath_38_SyncCell<T> {}
unsafe impl<T> Send for OverridePath_38_SyncCell<T> {}

unsafe fn __static_init_OverridePath_38() -> OverridePath_38_SyncCell<[c_char; 128]> {
    OverridePath_38_SyncCell(unsafe { std::mem::transmute(*b".\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") })
}

/// The static, initialised exactly once.
pub static OverridePath_38: std::sync::OnceLock<OverridePath_38_SyncCell<[c_char; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverridePath_38_get() -> &'static [c_char; 128] {
    &OverridePath_38.get_or_init(|| unsafe { __static_init_OverridePath_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverridePath_38_get_mut() -> &'static mut [c_char; 128] {
    let cell = OverridePath_38.get_or_init(|| unsafe { __static_init_OverridePath_38() });
    &mut (*(cell as *const OverridePath_38_SyncCell<[c_char; 128]> as *mut OverridePath_38_SyncCell<[c_char; 128]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_39_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_39_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_39_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_39() -> CurrentObject_39_SyncCell<SelectedObjectsType> {
    CurrentObject_39_SyncCell(unsafe { 
        {
            let mut __v: SelectedObjectsType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CurrentObject_39: std::sync::OnceLock<CurrentObject_39_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_39_get() -> &'static SelectedObjectsType {
    &CurrentObject_39.get_or_init(|| unsafe { __static_init_CurrentObject_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_39_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_39.get_or_init(|| unsafe { __static_init_CurrentObject_39() });
    &mut (*(cell as *const CurrentObject_39_SyncCell<SelectedObjectsType> as *mut CurrentObject_39_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VersionText_40_SyncCell<T>(T);
impl<T> std::ops::Deref for VersionText_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VersionText_40_SyncCell<T> {}
unsafe impl<T> Send for VersionText_40_SyncCell<T> {}

unsafe fn __static_init_VersionText_40() -> VersionText_40_SyncCell<[c_char; 16]> {
    VersionText_40_SyncCell(unsafe {  [(0 as c_char); 16] 
    })
}

/// The static, initialised exactly once.
pub static VersionText_40: std::sync::OnceLock<VersionText_40_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VersionText_40_get() -> &'static [c_char; 16] {
    &VersionText_40.get_or_init(|| unsafe { __static_init_VersionText_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VersionText_40_get_mut() -> &'static mut [c_char; 16] {
    let cell = VersionText_40.get_or_init(|| unsafe { __static_init_VersionText_40() });
    &mut (*(cell as *const VersionText_40_SyncCell<[c_char; 16]> as *mut VersionText_40_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PreserveVQAScreen_41_SyncCell<T>(T);
impl<T> std::ops::Deref for PreserveVQAScreen_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PreserveVQAScreen_41_SyncCell<T> {}
unsafe impl<T> Send for PreserveVQAScreen_41_SyncCell<T> {}

unsafe fn __static_init_PreserveVQAScreen_41() -> PreserveVQAScreen_41_SyncCell<i32> {
    PreserveVQAScreen_41_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static PreserveVQAScreen_41: std::sync::OnceLock<PreserveVQAScreen_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PreserveVQAScreen_41_get() -> &'static i32 {
    &PreserveVQAScreen_41.get_or_init(|| unsafe { __static_init_PreserveVQAScreen_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PreserveVQAScreen_41_get_mut() -> &'static mut i32 {
    let cell = PreserveVQAScreen_41.get_or_init(|| unsafe { __static_init_PreserveVQAScreen_41() });
    &mut (*(cell as *const PreserveVQAScreen_41_SyncCell<i32> as *mut PreserveVQAScreen_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BreakoutAllowed_42_SyncCell<T>(T);
impl<T> std::ops::Deref for BreakoutAllowed_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BreakoutAllowed_42_SyncCell<T> {}
unsafe impl<T> Send for BreakoutAllowed_42_SyncCell<T> {}

unsafe fn __static_init_BreakoutAllowed_42() -> BreakoutAllowed_42_SyncCell<bool> {
    BreakoutAllowed_42_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static BreakoutAllowed_42: std::sync::OnceLock<BreakoutAllowed_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_42_get() -> &'static bool {
    &BreakoutAllowed_42.get_or_init(|| unsafe { __static_init_BreakoutAllowed_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BreakoutAllowed_42_get_mut() -> &'static mut bool {
    let cell = BreakoutAllowed_42.get_or_init(|| unsafe { __static_init_BreakoutAllowed_42() });
    &mut (*(cell as *const BreakoutAllowed_42_SyncCell<bool> as *mut BreakoutAllowed_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brokeout_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Brokeout_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brokeout_43_SyncCell<T> {}
unsafe impl<T> Send for Brokeout_43_SyncCell<T> {}

unsafe fn __static_init_Brokeout_43() -> Brokeout_43_SyncCell<bool> {
    Brokeout_43_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Brokeout_43: std::sync::OnceLock<Brokeout_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brokeout_43_get() -> &'static bool {
    &Brokeout_43.get_or_init(|| unsafe { __static_init_Brokeout_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brokeout_43_get_mut() -> &'static mut bool {
    let cell = Brokeout_43.get_or_init(|| unsafe { __static_init_Brokeout_43() });
    &mut (*(cell as *const Brokeout_43_SyncCell<bool> as *mut Brokeout_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SlowPalette_44_SyncCell<T>(T);
impl<T> std::ops::Deref for SlowPalette_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SlowPalette_44_SyncCell<T> {}
unsafe impl<T> Send for SlowPalette_44_SyncCell<T> {}

unsafe fn __static_init_SlowPalette_44() -> SlowPalette_44_SyncCell<bool> {
    SlowPalette_44_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static SlowPalette_44: std::sync::OnceLock<SlowPalette_44_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SlowPalette_44_get() -> &'static bool {
    &SlowPalette_44.get_or_init(|| unsafe { __static_init_SlowPalette_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SlowPalette_44_get_mut() -> &'static mut bool {
    let cell = SlowPalette_44.get_or_init(|| unsafe { __static_init_SlowPalette_44() });
    &mut (*(cell as *const SlowPalette_44_SyncCell<bool> as *mut SlowPalette_44_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IntroMovie_45_SyncCell<T>(T);
impl<T> std::ops::Deref for IntroMovie_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IntroMovie_45_SyncCell<T> {}
unsafe impl<T> Send for IntroMovie_45_SyncCell<T> {}

unsafe fn __static_init_IntroMovie_45() -> IntroMovie_45_SyncCell<[c_char; 512]> {
    IntroMovie_45_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static IntroMovie_45: std::sync::OnceLock<IntroMovie_45_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IntroMovie_45_get() -> &'static [c_char; 512] {
    &IntroMovie_45.get_or_init(|| unsafe { __static_init_IntroMovie_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IntroMovie_45_get_mut() -> &'static mut [c_char; 512] {
    let cell = IntroMovie_45.get_or_init(|| unsafe { __static_init_IntroMovie_45() });
    &mut (*(cell as *const IntroMovie_45_SyncCell<[c_char; 512]> as *mut IntroMovie_45_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BriefMovie_46_SyncCell<T>(T);
impl<T> std::ops::Deref for BriefMovie_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BriefMovie_46_SyncCell<T> {}
unsafe impl<T> Send for BriefMovie_46_SyncCell<T> {}

unsafe fn __static_init_BriefMovie_46() -> BriefMovie_46_SyncCell<[c_char; 512]> {
    BriefMovie_46_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static BriefMovie_46: std::sync::OnceLock<BriefMovie_46_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BriefMovie_46_get() -> &'static [c_char; 512] {
    &BriefMovie_46.get_or_init(|| unsafe { __static_init_BriefMovie_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BriefMovie_46_get_mut() -> &'static mut [c_char; 512] {
    let cell = BriefMovie_46.get_or_init(|| unsafe { __static_init_BriefMovie_46() });
    &mut (*(cell as *const BriefMovie_46_SyncCell<[c_char; 512]> as *mut BriefMovie_46_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie_47_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie_47_SyncCell<T> {}
unsafe impl<T> Send for WinMovie_47_SyncCell<T> {}

unsafe fn __static_init_WinMovie_47() -> WinMovie_47_SyncCell<[c_char; 512]> {
    WinMovie_47_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie_47: std::sync::OnceLock<WinMovie_47_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie_47_get() -> &'static [c_char; 512] {
    &WinMovie_47.get_or_init(|| unsafe { __static_init_WinMovie_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie_47_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie_47.get_or_init(|| unsafe { __static_init_WinMovie_47() });
    &mut (*(cell as *const WinMovie_47_SyncCell<[c_char; 512]> as *mut WinMovie_47_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie2_48_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie2_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie2_48_SyncCell<T> {}
unsafe impl<T> Send for WinMovie2_48_SyncCell<T> {}

unsafe fn __static_init_WinMovie2_48() -> WinMovie2_48_SyncCell<[c_char; 512]> {
    WinMovie2_48_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie2_48: std::sync::OnceLock<WinMovie2_48_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie2_48_get() -> &'static [c_char; 512] {
    &WinMovie2_48.get_or_init(|| unsafe { __static_init_WinMovie2_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie2_48_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie2_48.get_or_init(|| unsafe { __static_init_WinMovie2_48() });
    &mut (*(cell as *const WinMovie2_48_SyncCell<[c_char; 512]> as *mut WinMovie2_48_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie3_49_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie3_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie3_49_SyncCell<T> {}
unsafe impl<T> Send for WinMovie3_49_SyncCell<T> {}

unsafe fn __static_init_WinMovie3_49() -> WinMovie3_49_SyncCell<[c_char; 512]> {
    WinMovie3_49_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie3_49: std::sync::OnceLock<WinMovie3_49_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie3_49_get() -> &'static [c_char; 512] {
    &WinMovie3_49.get_or_init(|| unsafe { __static_init_WinMovie3_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie3_49_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie3_49.get_or_init(|| unsafe { __static_init_WinMovie3_49() });
    &mut (*(cell as *const WinMovie3_49_SyncCell<[c_char; 512]> as *mut WinMovie3_49_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinMovie4_50_SyncCell<T>(T);
impl<T> std::ops::Deref for WinMovie4_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinMovie4_50_SyncCell<T> {}
unsafe impl<T> Send for WinMovie4_50_SyncCell<T> {}

unsafe fn __static_init_WinMovie4_50() -> WinMovie4_50_SyncCell<[c_char; 512]> {
    WinMovie4_50_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static WinMovie4_50: std::sync::OnceLock<WinMovie4_50_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinMovie4_50_get() -> &'static [c_char; 512] {
    &WinMovie4_50.get_or_init(|| unsafe { __static_init_WinMovie4_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinMovie4_50_get_mut() -> &'static mut [c_char; 512] {
    let cell = WinMovie4_50.get_or_init(|| unsafe { __static_init_WinMovie4_50() });
    &mut (*(cell as *const WinMovie4_50_SyncCell<[c_char; 512]> as *mut WinMovie4_50_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LoseMovie_51_SyncCell<T>(T);
impl<T> std::ops::Deref for LoseMovie_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LoseMovie_51_SyncCell<T> {}
unsafe impl<T> Send for LoseMovie_51_SyncCell<T> {}

unsafe fn __static_init_LoseMovie_51() -> LoseMovie_51_SyncCell<[c_char; 512]> {
    LoseMovie_51_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static LoseMovie_51: std::sync::OnceLock<LoseMovie_51_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LoseMovie_51_get() -> &'static [c_char; 512] {
    &LoseMovie_51.get_or_init(|| unsafe { __static_init_LoseMovie_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LoseMovie_51_get_mut() -> &'static mut [c_char; 512] {
    let cell = LoseMovie_51.get_or_init(|| unsafe { __static_init_LoseMovie_51() });
    &mut (*(cell as *const LoseMovie_51_SyncCell<[c_char; 512]> as *mut LoseMovie_51_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActionMovie_52_SyncCell<T>(T);
impl<T> std::ops::Deref for ActionMovie_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActionMovie_52_SyncCell<T> {}
unsafe impl<T> Send for ActionMovie_52_SyncCell<T> {}

unsafe fn __static_init_ActionMovie_52() -> ActionMovie_52_SyncCell<[c_char; 512]> {
    ActionMovie_52_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static ActionMovie_52: std::sync::OnceLock<ActionMovie_52_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActionMovie_52_get() -> &'static [c_char; 512] {
    &ActionMovie_52.get_or_init(|| unsafe { __static_init_ActionMovie_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActionMovie_52_get_mut() -> &'static mut [c_char; 512] {
    let cell = ActionMovie_52.get_or_init(|| unsafe { __static_init_ActionMovie_52() });
    &mut (*(cell as *const ActionMovie_52_SyncCell<[c_char; 512]> as *mut ActionMovie_52_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MovieThemeName_53_SyncCell<T>(T);
impl<T> std::ops::Deref for MovieThemeName_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MovieThemeName_53_SyncCell<T> {}
unsafe impl<T> Send for MovieThemeName_53_SyncCell<T> {}

unsafe fn __static_init_MovieThemeName_53() -> MovieThemeName_53_SyncCell<[c_char; 512]> {
    MovieThemeName_53_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static MovieThemeName_53: std::sync::OnceLock<MovieThemeName_53_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MovieThemeName_53_get() -> &'static [c_char; 512] {
    &MovieThemeName_53.get_or_init(|| unsafe { __static_init_MovieThemeName_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MovieThemeName_53_get_mut() -> &'static mut [c_char; 512] {
    let cell = MovieThemeName_53.get_or_init(|| unsafe { __static_init_MovieThemeName_53() });
    &mut (*(cell as *const MovieThemeName_53_SyncCell<[c_char; 512]> as *mut MovieThemeName_53_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BriefingText_54_SyncCell<T>(T);
impl<T> std::ops::Deref for BriefingText_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BriefingText_54_SyncCell<T> {}
unsafe impl<T> Send for BriefingText_54_SyncCell<T> {}

unsafe fn __static_init_BriefingText_54() -> BriefingText_54_SyncCell<[c_char; 512]> {
    BriefingText_54_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static BriefingText_54: std::sync::OnceLock<BriefingText_54_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BriefingText_54_get() -> &'static [c_char; 512] {
    &BriefingText_54.get_or_init(|| unsafe { __static_init_BriefingText_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BriefingText_54_get_mut() -> &'static mut [c_char; 512] {
    let cell = BriefingText_54.get_or_init(|| unsafe { __static_init_BriefingText_54() });
    &mut (*(cell as *const BriefingText_54_SyncCell<[c_char; 512]> as *mut BriefingText_54_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TransitTheme_55_SyncCell<T>(T);
impl<T> std::ops::Deref for TransitTheme_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TransitTheme_55_SyncCell<T> {}
unsafe impl<T> Send for TransitTheme_55_SyncCell<T> {}

unsafe fn __static_init_TransitTheme_55() -> TransitTheme_55_SyncCell<ThemeType> {
    TransitTheme_55_SyncCell(unsafe {  ThemeType_THEME_NONE 
    })
}

/// The static, initialised exactly once.
pub static TransitTheme_55: std::sync::OnceLock<TransitTheme_55_SyncCell<ThemeType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TransitTheme_55_get() -> &'static ThemeType {
    &TransitTheme_55.get_or_init(|| unsafe { __static_init_TransitTheme_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TransitTheme_55_get_mut() -> &'static mut ThemeType {
    let cell = TransitTheme_55.get_or_init(|| unsafe { __static_init_TransitTheme_55() });
    &mut (*(cell as *const TransitTheme_55_SyncCell<ThemeType> as *mut TransitTheme_55_SyncCell<ThemeType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Views_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Views_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Views_56_SyncCell<T> {}
unsafe impl<T> Send for Views_56_SyncCell<T> {}

unsafe fn __static_init_Views_56() -> Views_56_SyncCell<[i16; 4]> {
    Views_56_SyncCell(unsafe {  [0_i16; 4] 
    })
}

/// The static, initialised exactly once.
pub static Views_56: std::sync::OnceLock<Views_56_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Views_56_get() -> &'static [i16; 4] {
    &Views_56.get_or_init(|| unsafe { __static_init_Views_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Views_56_get_mut() -> &'static mut [i16; 4] {
    let cell = Views_56.get_or_init(|| unsafe { __static_init_Views_56() });
    &mut (*(cell as *const Views_56_SyncCell<[i16; 4]> as *mut Views_56_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakQueue_57_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakQueue_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakQueue_57_SyncCell<T> {}
unsafe impl<T> Send for SpeakQueue_57_SyncCell<T> {}

unsafe fn __static_init_SpeakQueue_57() -> SpeakQueue_57_SyncCell<VoxType> {
    SpeakQueue_57_SyncCell(unsafe {  VoxType_VOX_NONE 
    })
}

/// The static, initialised exactly once.
pub static SpeakQueue_57: std::sync::OnceLock<SpeakQueue_57_SyncCell<VoxType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakQueue_57_get() -> &'static VoxType {
    &SpeakQueue_57.get_or_init(|| unsafe { __static_init_SpeakQueue_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakQueue_57_get_mut() -> &'static mut VoxType {
    let cell = SpeakQueue_57.get_or_init(|| unsafe { __static_init_SpeakQueue_57() });
    &mut (*(cell as *const SpeakQueue_57_SyncCell<VoxType> as *mut SpeakQueue_57_SyncCell<VoxType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoresPresent_58_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoresPresent_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoresPresent_58_SyncCell<T> {}
unsafe impl<T> Send for ScoresPresent_58_SyncCell<T> {}

unsafe fn __static_init_ScoresPresent_58() -> ScoresPresent_58_SyncCell<bool> {
    ScoresPresent_58_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ScoresPresent_58: std::sync::OnceLock<ScoresPresent_58_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_58_get() -> &'static bool {
    &ScoresPresent_58.get_or_init(|| unsafe { __static_init_ScoresPresent_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoresPresent_58_get_mut() -> &'static mut bool {
    let cell = ScoresPresent_58.get_or_init(|| unsafe { __static_init_ScoresPresent_58() });
    &mut (*(cell as *const ScoresPresent_58_SyncCell<bool> as *mut ScoresPresent_58_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowVoice_59_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowVoice_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowVoice_59_SyncCell<T> {}
unsafe impl<T> Send for AllowVoice_59_SyncCell<T> {}

unsafe fn __static_init_AllowVoice_59() -> AllowVoice_59_SyncCell<bool> {
    AllowVoice_59_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static AllowVoice_59: std::sync::OnceLock<AllowVoice_59_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_59_get() -> &'static bool {
    &AllowVoice_59.get_or_init(|| unsafe { __static_init_AllowVoice_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowVoice_59_get_mut() -> &'static mut bool {
    let cell = AllowVoice_59.get_or_init(|| unsafe { __static_init_AllowVoice_59() });
    &mut (*(cell as *const AllowVoice_59_SyncCell<bool> as *mut AllowVoice_59_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateCount_60_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateCount_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateCount_60_SyncCell<T> {}
unsafe impl<T> Send for CrateCount_60_SyncCell<T> {}

unsafe fn __static_init_CrateCount_60() -> CrateCount_60_SyncCell<i32> {
    CrateCount_60_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static CrateCount_60: std::sync::OnceLock<CrateCount_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateCount_60_get() -> &'static i32 {
    &CrateCount_60.get_or_init(|| unsafe { __static_init_CrateCount_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateCount_60_get_mut() -> &'static mut i32 {
    let cell = CrateCount_60.get_or_init(|| unsafe { __static_init_CrateCount_60() });
    &mut (*(cell as *const CrateCount_60_SyncCell<i32> as *mut CrateCount_60_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateTimer_61_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateTimer_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateTimer_61_SyncCell<T> {}
unsafe impl<T> Send for CrateTimer_61_SyncCell<T> {}

unsafe fn __static_init_CrateTimer_61() -> CrateTimer_61_SyncCell<TCountDownTimerClass> {
    CrateTimer_61_SyncCell(unsafe { 
        {
            let mut __v: TCountDownTimerClass = std::mem::zeroed();
            TCountDownTimerClass::construct(&raw mut __v, 0_i64);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CrateTimer_61: std::sync::OnceLock<CrateTimer_61_SyncCell<TCountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateTimer_61_get() -> &'static TCountDownTimerClass {
    &CrateTimer_61.get_or_init(|| unsafe { __static_init_CrateTimer_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateTimer_61_get_mut() -> &'static mut TCountDownTimerClass {
    let cell = CrateTimer_61.get_or_init(|| unsafe { __static_init_CrateTimer_61() });
    &mut (*(cell as *const CrateTimer_61_SyncCell<TCountDownTimerClass> as *mut CrateTimer_61_SyncCell<TCountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CrateMaker_62_SyncCell<T>(T);
impl<T> std::ops::Deref for CrateMaker_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CrateMaker_62_SyncCell<T> {}
unsafe impl<T> Send for CrateMaker_62_SyncCell<T> {}

unsafe fn __static_init_CrateMaker_62() -> CrateMaker_62_SyncCell<bool> {
    CrateMaker_62_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static CrateMaker_62: std::sync::OnceLock<CrateMaker_62_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CrateMaker_62_get() -> &'static bool {
    &CrateMaker_62.get_or_init(|| unsafe { __static_init_CrateMaker_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CrateMaker_62_get_mut() -> &'static mut bool {
    let cell = CrateMaker_62.get_or_init(|| unsafe { __static_init_CrateMaker_62() });
    &mut (*(cell as *const CrateMaker_62_SyncCell<bool> as *mut CrateMaker_62_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_63_SyncCell<T> {}
unsafe impl<T> Send for Frame_63_SyncCell<T> {}

unsafe fn __static_init_Frame_63() -> Frame_63_SyncCell<i64> {
    Frame_63_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static Frame_63: std::sync::OnceLock<Frame_63_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_63_get() -> &'static i64 {
    &Frame_63.get_or_init(|| unsafe { __static_init_Frame_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_63_get_mut() -> &'static mut i64 {
    let cell = Frame_63.get_or_init(|| unsafe { __static_init_Frame_63() });
    &mut (*(cell as *const Frame_63_SyncCell<i64> as *mut Frame_63_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerWins_64_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerWins_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerWins_64_SyncCell<T> {}
unsafe impl<T> Send for PlayerWins_64_SyncCell<T> {}

unsafe fn __static_init_PlayerWins_64() -> PlayerWins_64_SyncCell<bool> {
    PlayerWins_64_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerWins_64: std::sync::OnceLock<PlayerWins_64_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_64_get() -> &'static bool {
    &PlayerWins_64.get_or_init(|| unsafe { __static_init_PlayerWins_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerWins_64_get_mut() -> &'static mut bool {
    let cell = PlayerWins_64.get_or_init(|| unsafe { __static_init_PlayerWins_64() });
    &mut (*(cell as *const PlayerWins_64_SyncCell<bool> as *mut PlayerWins_64_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerLoses_65_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerLoses_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerLoses_65_SyncCell<T> {}
unsafe impl<T> Send for PlayerLoses_65_SyncCell<T> {}

unsafe fn __static_init_PlayerLoses_65() -> PlayerLoses_65_SyncCell<bool> {
    PlayerLoses_65_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerLoses_65: std::sync::OnceLock<PlayerLoses_65_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_65_get() -> &'static bool {
    &PlayerLoses_65.get_or_init(|| unsafe { __static_init_PlayerLoses_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerLoses_65_get_mut() -> &'static mut bool {
    let cell = PlayerLoses_65.get_or_init(|| unsafe { __static_init_PlayerLoses_65() });
    &mut (*(cell as *const PlayerLoses_65_SyncCell<bool> as *mut PlayerLoses_65_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerRestarts_66_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerRestarts_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerRestarts_66_SyncCell<T> {}
unsafe impl<T> Send for PlayerRestarts_66_SyncCell<T> {}

unsafe fn __static_init_PlayerRestarts_66() -> PlayerRestarts_66_SyncCell<bool> {
    PlayerRestarts_66_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerRestarts_66: std::sync::OnceLock<PlayerRestarts_66_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerRestarts_66_get() -> &'static bool {
    &PlayerRestarts_66.get_or_init(|| unsafe { __static_init_PlayerRestarts_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerRestarts_66_get_mut() -> &'static mut bool {
    let cell = PlayerRestarts_66.get_or_init(|| unsafe { __static_init_PlayerRestarts_66() });
    &mut (*(cell as *const PlayerRestarts_66_SyncCell<bool> as *mut PlayerRestarts_66_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerAborts_67_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerAborts_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerAborts_67_SyncCell<T> {}
unsafe impl<T> Send for PlayerAborts_67_SyncCell<T> {}

unsafe fn __static_init_PlayerAborts_67() -> PlayerAborts_67_SyncCell<bool> {
    PlayerAborts_67_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static PlayerAborts_67: std::sync::OnceLock<PlayerAborts_67_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerAborts_67_get() -> &'static bool {
    &PlayerAborts_67.get_or_init(|| unsafe { __static_init_PlayerAborts_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerAborts_67_get_mut() -> &'static mut bool {
    let cell = PlayerAborts_67.get_or_init(|| unsafe { __static_init_PlayerAborts_67() });
    &mut (*(cell as *const PlayerAborts_67_SyncCell<bool> as *mut PlayerAborts_67_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeechBuffer_68_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeechBuffer_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeechBuffer_68_SyncCell<T> {}
unsafe impl<T> Send for SpeechBuffer_68_SyncCell<T> {}

unsafe fn __static_init_SpeechBuffer_68() -> SpeechBuffer_68_SyncCell<*mut c_void> {
    SpeechBuffer_68_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static SpeechBuffer_68: std::sync::OnceLock<SpeechBuffer_68_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_68_get() -> &'static *mut c_void {
    &SpeechBuffer_68.get_or_init(|| unsafe { __static_init_SpeechBuffer_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeechBuffer_68_get_mut() -> &'static mut *mut c_void {
    let cell = SpeechBuffer_68.get_or_init(|| unsafe { __static_init_SpeechBuffer_68() });
    &mut (*(cell as *const SpeechBuffer_68_SyncCell<*mut c_void> as *mut SpeechBuffer_68_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpareTicks_69_SyncCell<T>(T);
impl<T> std::ops::Deref for SpareTicks_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpareTicks_69_SyncCell<T> {}
unsafe impl<T> Send for SpareTicks_69_SyncCell<T> {}

unsafe fn __static_init_SpareTicks_69() -> SpareTicks_69_SyncCell<i64> {
    SpareTicks_69_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static SpareTicks_69: std::sync::OnceLock<SpareTicks_69_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpareTicks_69_get() -> &'static i64 {
    &SpareTicks_69.get_or_init(|| unsafe { __static_init_SpareTicks_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpareTicks_69_get_mut() -> &'static mut i64 {
    let cell = SpareTicks_69.get_or_init(|| unsafe { __static_init_SpareTicks_69() });
    &mut (*(cell as *const SpareTicks_69_SyncCell<i64> as *mut SpareTicks_69_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EndCountDown_70_SyncCell<T>(T);
impl<T> std::ops::Deref for EndCountDown_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EndCountDown_70_SyncCell<T> {}
unsafe impl<T> Send for EndCountDown_70_SyncCell<T> {}

unsafe fn __static_init_EndCountDown_70() -> EndCountDown_70_SyncCell<i32> {
    EndCountDown_70_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static EndCountDown_70: std::sync::OnceLock<EndCountDown_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EndCountDown_70_get() -> &'static i32 {
    &EndCountDown_70.get_or_init(|| unsafe { __static_init_EndCountDown_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EndCountDown_70_get_mut() -> &'static mut i32 {
    let cell = EndCountDown_70.get_or_init(|| unsafe { __static_init_EndCountDown_70() });
    &mut (*(cell as *const EndCountDown_70_SyncCell<i32> as *mut EndCountDown_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SabotagedType_71_SyncCell<T>(T);
impl<T> std::ops::Deref for SabotagedType_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SabotagedType_71_SyncCell<T> {}
unsafe impl<T> Send for SabotagedType_71_SyncCell<T> {}

unsafe fn __static_init_SabotagedType_71() -> SabotagedType_71_SyncCell<StructType> {
    SabotagedType_71_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static SabotagedType_71: std::sync::OnceLock<SabotagedType_71_SyncCell<StructType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SabotagedType_71_get() -> &'static StructType {
    &SabotagedType_71.get_or_init(|| unsafe { __static_init_SabotagedType_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SabotagedType_71_get_mut() -> &'static mut StructType {
    let cell = SabotagedType_71.get_or_init(|| unsafe { __static_init_SabotagedType_71() });
    &mut (*(cell as *const SabotagedType_71_SyncCell<StructType> as *mut SabotagedType_71_SyncCell<StructType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TempleIoned_72_SyncCell<T>(T);
impl<T> std::ops::Deref for TempleIoned_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TempleIoned_72_SyncCell<T> {}
unsafe impl<T> Send for TempleIoned_72_SyncCell<T> {}

unsafe fn __static_init_TempleIoned_72() -> TempleIoned_72_SyncCell<bool> {
    TempleIoned_72_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static TempleIoned_72: std::sync::OnceLock<TempleIoned_72_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TempleIoned_72_get() -> &'static bool {
    &TempleIoned_72.get_or_init(|| unsafe { __static_init_TempleIoned_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TempleIoned_72_get_mut() -> &'static mut bool {
    let cell = TempleIoned_72.get_or_init(|| unsafe { __static_init_TempleIoned_72() });
    &mut (*(cell as *const TempleIoned_72_SyncCell<bool> as *mut TempleIoned_72_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoArray_73_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoArray_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoArray_73_SyncCell<T> {}
unsafe impl<T> Send for MonoArray_73_SyncCell<T> {}

unsafe fn __static_init_MonoArray_73() -> MonoArray_73_SyncCell<[MonoClass; 16]> {
    MonoArray_73_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: MonoClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static MonoArray_73: std::sync::OnceLock<MonoArray_73_SyncCell<[MonoClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoArray_73_get() -> &'static [MonoClass; 16] {
    &MonoArray_73.get_or_init(|| unsafe { __static_init_MonoArray_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoArray_73_get_mut() -> &'static mut [MonoClass; 16] {
    let cell = MonoArray_73.get_or_init(|| unsafe { __static_init_MonoArray_73() });
    &mut (*(cell as *const MonoArray_73_SyncCell<[MonoClass; 16]> as *mut MonoArray_73_SyncCell<[MonoClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoPage_74_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoPage_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoPage_74_SyncCell<T> {}
unsafe impl<T> Send for MonoPage_74_SyncCell<T> {}

unsafe fn __static_init_MonoPage_74() -> MonoPage_74_SyncCell<i32> {
    MonoPage_74_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MonoPage_74: std::sync::OnceLock<MonoPage_74_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoPage_74_get() -> &'static i32 {
    &MonoPage_74.get_or_init(|| unsafe { __static_init_MonoPage_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoPage_74_get_mut() -> &'static mut i32 {
    let cell = MonoPage_74.get_or_init(|| unsafe { __static_init_MonoPage_74() });
    &mut (*(cell as *const MonoPage_74_SyncCell<i32> as *mut MonoPage_74_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameInFocus_75_SyncCell<T>(T);
impl<T> std::ops::Deref for GameInFocus_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameInFocus_75_SyncCell<T> {}
unsafe impl<T> Send for GameInFocus_75_SyncCell<T> {}

unsafe fn __static_init_GameInFocus_75() -> GameInFocus_75_SyncCell<bool> {
    GameInFocus_75_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static GameInFocus_75: std::sync::OnceLock<GameInFocus_75_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_75_get() -> &'static bool {
    &GameInFocus_75.get_or_init(|| unsafe { __static_init_GameInFocus_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_75_get_mut() -> &'static mut bool {
    let cell = GameInFocus_75.get_or_init(|| unsafe { __static_init_GameInFocus_75() });
    &mut (*(cell as *const GameInFocus_75_SyncCell<bool> as *mut GameInFocus_75_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterData_76_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterData_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterData_76_SyncCell<T> {}
unsafe impl<T> Send for TheaterData_76_SyncCell<T> {}

unsafe fn __static_init_TheaterData_76() -> TheaterData_76_SyncCell<*mut MixFileClass> {
    TheaterData_76_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterData_76: std::sync::OnceLock<TheaterData_76_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_76_get() -> &'static *mut MixFileClass {
    &TheaterData_76.get_or_init(|| unsafe { __static_init_TheaterData_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterData_76_get_mut() -> &'static mut *mut MixFileClass {
    let cell = TheaterData_76.get_or_init(|| unsafe { __static_init_TheaterData_76() });
    &mut (*(cell as *const TheaterData_76_SyncCell<*mut MixFileClass> as *mut TheaterData_76_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheaterIcons_77_SyncCell<T>(T);
impl<T> std::ops::Deref for TheaterIcons_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheaterIcons_77_SyncCell<T> {}
unsafe impl<T> Send for TheaterIcons_77_SyncCell<T> {}

unsafe fn __static_init_TheaterIcons_77() -> TheaterIcons_77_SyncCell<*mut MixFileClass> {
    TheaterIcons_77_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TheaterIcons_77: std::sync::OnceLock<TheaterIcons_77_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheaterIcons_77_get() -> &'static *mut MixFileClass {
    &TheaterIcons_77.get_or_init(|| unsafe { __static_init_TheaterIcons_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheaterIcons_77_get_mut() -> &'static mut *mut MixFileClass {
    let cell = TheaterIcons_77.get_or_init(|| unsafe { __static_init_TheaterIcons_77() });
    &mut (*(cell as *const TheaterIcons_77_SyncCell<*mut MixFileClass> as *mut TheaterIcons_77_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LowTheaterData_78_SyncCell<T>(T);
impl<T> std::ops::Deref for LowTheaterData_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LowTheaterData_78_SyncCell<T> {}
unsafe impl<T> Send for LowTheaterData_78_SyncCell<T> {}

unsafe fn __static_init_LowTheaterData_78() -> LowTheaterData_78_SyncCell<*mut MixFileClass> {
    LowTheaterData_78_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static LowTheaterData_78: std::sync::OnceLock<LowTheaterData_78_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LowTheaterData_78_get() -> &'static *mut MixFileClass {
    &LowTheaterData_78.get_or_init(|| unsafe { __static_init_LowTheaterData_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LowTheaterData_78_get_mut() -> &'static mut *mut MixFileClass {
    let cell = LowTheaterData_78.get_or_init(|| unsafe { __static_init_LowTheaterData_78() });
    &mut (*(cell as *const LowTheaterData_78_SyncCell<*mut MixFileClass> as *mut LowTheaterData_78_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MoviesMix_79_SyncCell<T>(T);
impl<T> std::ops::Deref for MoviesMix_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MoviesMix_79_SyncCell<T> {}
unsafe impl<T> Send for MoviesMix_79_SyncCell<T> {}

unsafe fn __static_init_MoviesMix_79() -> MoviesMix_79_SyncCell<*mut MixFileClass> {
    MoviesMix_79_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MoviesMix_79: std::sync::OnceLock<MoviesMix_79_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_79_get() -> &'static *mut MixFileClass {
    &MoviesMix_79.get_or_init(|| unsafe { __static_init_MoviesMix_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MoviesMix_79_get_mut() -> &'static mut *mut MixFileClass {
    let cell = MoviesMix_79.get_or_init(|| unsafe { __static_init_MoviesMix_79() });
    &mut (*(cell as *const MoviesMix_79_SyncCell<*mut MixFileClass> as *mut MoviesMix_79_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GeneralMix_80_SyncCell<T>(T);
impl<T> std::ops::Deref for GeneralMix_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GeneralMix_80_SyncCell<T> {}
unsafe impl<T> Send for GeneralMix_80_SyncCell<T> {}

unsafe fn __static_init_GeneralMix_80() -> GeneralMix_80_SyncCell<*mut MixFileClass> {
    GeneralMix_80_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GeneralMix_80: std::sync::OnceLock<GeneralMix_80_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_80_get() -> &'static *mut MixFileClass {
    &GeneralMix_80.get_or_init(|| unsafe { __static_init_GeneralMix_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GeneralMix_80_get_mut() -> &'static mut *mut MixFileClass {
    let cell = GeneralMix_80.get_or_init(|| unsafe { __static_init_GeneralMix_80() });
    &mut (*(cell as *const GeneralMix_80_SyncCell<*mut MixFileClass> as *mut GeneralMix_80_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreMix_81_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreMix_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreMix_81_SyncCell<T> {}
unsafe impl<T> Send for ScoreMix_81_SyncCell<T> {}

unsafe fn __static_init_ScoreMix_81() -> ScoreMix_81_SyncCell<*mut MixFileClass> {
    ScoreMix_81_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ScoreMix_81: std::sync::OnceLock<ScoreMix_81_SyncCell<*mut MixFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_81_get() -> &'static *mut MixFileClass {
    &ScoreMix_81.get_or_init(|| unsafe { __static_init_ScoreMix_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreMix_81_get_mut() -> &'static mut *mut MixFileClass {
    let cell = ScoreMix_81.get_or_init(|| unsafe { __static_init_ScoreMix_81() });
    &mut (*(cell as *const ScoreMix_81_SyncCell<*mut MixFileClass> as *mut ScoreMix_81_SyncCell<*mut MixFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_82_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_82_SyncCell<T> {}
unsafe impl<T> Send for Options_82_SyncCell<T> {}

unsafe fn __static_init_Options_82() -> Options_82_SyncCell<GameOptionsClass> {
    Options_82_SyncCell(unsafe { 
        {
            let mut __v: GameOptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_82: std::sync::OnceLock<Options_82_SyncCell<GameOptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_82_get() -> &'static GameOptionsClass {
    &Options_82.get_or_init(|| unsafe { __static_init_Options_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_82_get_mut() -> &'static mut GameOptionsClass {
    let cell = Options_82.get_or_init(|| unsafe { __static_init_Options_82() });
    &mut (*(cell as *const Options_82_SyncCell<GameOptionsClass> as *mut Options_82_SyncCell<GameOptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_83_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_83_SyncCell<T> {}
unsafe impl<T> Send for Logic_83_SyncCell<T> {}

unsafe fn __static_init_Logic_83() -> Logic_83_SyncCell<LogicClass> {
    Logic_83_SyncCell(unsafe { 
    {
        let mut __v: LogicClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_83: std::sync::OnceLock<Logic_83_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_83_get() -> &'static LogicClass {
    &Logic_83.get_or_init(|| unsafe { __static_init_Logic_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_83_get_mut() -> &'static mut LogicClass {
    let cell = Logic_83.get_or_init(|| unsafe { __static_init_Logic_83() });
    &mut (*(cell as *const Logic_83_SyncCell<LogicClass> as *mut Logic_83_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_84_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_84_SyncCell<T> {}
unsafe impl<T> Send for Theme_84_SyncCell<T> {}

unsafe fn __static_init_Theme_84() -> Theme_84_SyncCell<ThemeClass> {
    Theme_84_SyncCell(unsafe { 
    {
        let mut __v: ThemeClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Theme_84: std::sync::OnceLock<Theme_84_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_84_get() -> &'static ThemeClass {
    &Theme_84.get_or_init(|| unsafe { __static_init_Theme_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_84_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_84.get_or_init(|| unsafe { __static_init_Theme_84() });
    &mut (*(cell as *const Theme_84_SyncCell<ThemeClass> as *mut Theme_84_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_85_SyncCell<T> {}
unsafe impl<T> Send for Map_85_SyncCell<T> {}

unsafe fn __static_init_Map_85() -> Map_85_SyncCell<MouseClass> {
    Map_85_SyncCell(unsafe { 
    {
        let mut __v: MouseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_85: std::sync::OnceLock<Map_85_SyncCell<MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_85_get() -> &'static MouseClass {
    &Map_85.get_or_init(|| unsafe { __static_init_Map_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_85_get_mut() -> &'static mut MouseClass {
    let cell = Map_85.get_or_init(|| unsafe { __static_init_Map_85() });
    &mut (*(cell as *const Map_85_SyncCell<MouseClass> as *mut Map_85_SyncCell<MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Score_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Score_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Score_86_SyncCell<T> {}
unsafe impl<T> Send for Score_86_SyncCell<T> {}

unsafe fn __static_init_Score_86() -> Score_86_SyncCell<ScoreClass> {
    Score_86_SyncCell(unsafe { 
    {
        let mut __v: ScoreClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Score_86: std::sync::OnceLock<Score_86_SyncCell<ScoreClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Score_86_get() -> &'static ScoreClass {
    &Score_86.get_or_init(|| unsafe { __static_init_Score_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Score_86_get_mut() -> &'static mut ScoreClass {
    let cell = Score_86.get_or_init(|| unsafe { __static_init_Score_86() });
    &mut (*(cell as *const Score_86_SyncCell<ScoreClass> as *mut Score_86_SyncCell<ScoreClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreditDisplay_87_SyncCell<T>(T);
impl<T> std::ops::Deref for CreditDisplay_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreditDisplay_87_SyncCell<T> {}
unsafe impl<T> Send for CreditDisplay_87_SyncCell<T> {}

unsafe fn __static_init_CreditDisplay_87() -> CreditDisplay_87_SyncCell<CreditClass> {
    CreditDisplay_87_SyncCell(unsafe { 
        {
            let mut __v: CreditClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CreditDisplay_87: std::sync::OnceLock<CreditDisplay_87_SyncCell<CreditClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreditDisplay_87_get() -> &'static CreditClass {
    &CreditDisplay_87.get_or_init(|| unsafe { __static_init_CreditDisplay_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreditDisplay_87_get_mut() -> &'static mut CreditClass {
    let cell = CreditDisplay_87.get_or_init(|| unsafe { __static_init_CreditDisplay_87() });
    &mut (*(cell as *const CreditDisplay_87_SyncCell<CreditClass> as *mut CreditDisplay_87_SyncCell<CreditClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TutorFlags_88_SyncCell<T>(T);
impl<T> std::ops::Deref for TutorFlags_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TutorFlags_88_SyncCell<T> {}
unsafe impl<T> Send for TutorFlags_88_SyncCell<T> {}

unsafe fn __static_init_TutorFlags_88() -> TutorFlags_88_SyncCell<[i64; 2]> {
    TutorFlags_88_SyncCell(unsafe {  [0_i64; 2] 
    })
}

/// The static, initialised exactly once.
pub static TutorFlags_88: std::sync::OnceLock<TutorFlags_88_SyncCell<[i64; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TutorFlags_88_get() -> &'static [i64; 2] {
    &TutorFlags_88.get_or_init(|| unsafe { __static_init_TutorFlags_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TutorFlags_88_get_mut() -> &'static mut [i64; 2] {
    let cell = TutorFlags_88.get_or_init(|| unsafe { __static_init_TutorFlags_88() });
    &mut (*(cell as *const TutorFlags_88_SyncCell<[i64; 2]> as *mut TutorFlags_88_SyncCell<[i64; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_89_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_89_SyncCell<T> {}
unsafe impl<T> Send for Special_89_SyncCell<T> {}

unsafe fn __static_init_Special_89() -> Special_89_SyncCell<SpecialClass> {
    Special_89_SyncCell(unsafe { 
        {
            let mut __v: SpecialClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Special_89: std::sync::OnceLock<Special_89_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_89_get() -> &'static SpecialClass {
    &Special_89.get_or_init(|| unsafe { __static_init_Special_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_89_get_mut() -> &'static mut SpecialClass {
    let cell = Special_89.get_or_init(|| unsafe { __static_init_Special_89() });
    &mut (*(cell as *const Special_89_SyncCell<SpecialClass> as *mut Special_89_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_90_SyncCell<T> {}
unsafe impl<T> Send for Rule_90_SyncCell<T> {}

unsafe fn __static_init_Rule_90() -> Rule_90_SyncCell<RulesClass> {
    Rule_90_SyncCell(unsafe { 
    {
        let mut __v: RulesClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Rule_90: std::sync::OnceLock<Rule_90_SyncCell<RulesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_90_get() -> &'static RulesClass {
    &Rule_90.get_or_init(|| unsafe { __static_init_Rule_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_90_get_mut() -> &'static mut RulesClass {
    let cell = Rule_90.get_or_init(|| unsafe { __static_init_Rule_90() });
    &mut (*(cell as *const Rule_90_SyncCell<RulesClass> as *mut Rule_90_SyncCell<RulesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_91_SyncCell<T> {}
unsafe impl<T> Send for Whom_91_SyncCell<T> {}

unsafe fn __static_init_Whom_91() -> Whom_91_SyncCell<HousesType> {
    Whom_91_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static Whom_91: std::sync::OnceLock<Whom_91_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_91_get() -> &'static HousesType {
    &Whom_91.get_or_init(|| unsafe { __static_init_Whom_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_91_get_mut() -> &'static mut HousesType {
    let cell = Whom_91.get_or_init(|| unsafe { __static_init_Whom_91() });
    &mut (*(cell as *const Whom_91_SyncCell<HousesType> as *mut Whom_91_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_92_SyncCell<T> {}
unsafe impl<T> Send for Scenario_92_SyncCell<T> {}

unsafe fn __static_init_Scenario_92() -> Scenario_92_SyncCell<u32> {
    Scenario_92_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static Scenario_92: std::sync::OnceLock<Scenario_92_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_92_get() -> &'static u32 {
    &Scenario_92.get_or_init(|| unsafe { __static_init_Scenario_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_92_get_mut() -> &'static mut u32 {
    let cell = Scenario_92.get_or_init(|| unsafe { __static_init_Scenario_92() });
    &mut (*(cell as *const Scenario_92_SyncCell<u32> as *mut Scenario_92_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_93_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_93_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_93_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_93() -> ScenPlayer_93_SyncCell<ScenarioPlayerType> {
    ScenPlayer_93_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_93: std::sync::OnceLock<ScenPlayer_93_SyncCell<ScenarioPlayerType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_93_get() -> &'static ScenarioPlayerType {
    &ScenPlayer_93.get_or_init(|| unsafe { __static_init_ScenPlayer_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_93_get_mut() -> &'static mut ScenarioPlayerType {
    let cell = ScenPlayer_93.get_or_init(|| unsafe { __static_init_ScenPlayer_93() });
    &mut (*(cell as *const ScenPlayer_93_SyncCell<ScenarioPlayerType> as *mut ScenPlayer_93_SyncCell<ScenarioPlayerType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenDir_94_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenDir_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenDir_94_SyncCell<T> {}
unsafe impl<T> Send for ScenDir_94_SyncCell<T> {}

unsafe fn __static_init_ScenDir_94() -> ScenDir_94_SyncCell<ScenarioDirType> {
    ScenDir_94_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static ScenDir_94: std::sync::OnceLock<ScenDir_94_SyncCell<ScenarioDirType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_94_get() -> &'static ScenarioDirType {
    &ScenDir_94.get_or_init(|| unsafe { __static_init_ScenDir_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenDir_94_get_mut() -> &'static mut ScenarioDirType {
    let cell = ScenDir_94.get_or_init(|| unsafe { __static_init_ScenDir_94() });
    &mut (*(cell as *const ScenDir_94_SyncCell<ScenarioDirType> as *mut ScenDir_94_SyncCell<ScenarioDirType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenVar_95_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenVar_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenVar_95_SyncCell<T> {}
unsafe impl<T> Send for ScenVar_95_SyncCell<T> {}

unsafe fn __static_init_ScenVar_95() -> ScenVar_95_SyncCell<ScenarioVarType> {
    ScenVar_95_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static ScenVar_95: std::sync::OnceLock<ScenVar_95_SyncCell<ScenarioVarType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenVar_95_get() -> &'static ScenarioVarType {
    &ScenVar_95.get_or_init(|| unsafe { __static_init_ScenVar_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenVar_95_get_mut() -> &'static mut ScenarioVarType {
    let cell = ScenVar_95.get_or_init(|| unsafe { __static_init_ScenVar_95() });
    &mut (*(cell as *const ScenVar_95_SyncCell<ScenarioVarType> as *mut ScenVar_95_SyncCell<ScenarioVarType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioName_96_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioName_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioName_96_SyncCell<T> {}
unsafe impl<T> Send for ScenarioName_96_SyncCell<T> {}

unsafe fn __static_init_ScenarioName_96() -> ScenarioName_96_SyncCell<[c_char; 512]> {
    ScenarioName_96_SyncCell(unsafe {  [(0 as c_char); 512] 
    })
}

/// The static, initialised exactly once.
pub static ScenarioName_96: std::sync::OnceLock<ScenarioName_96_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_96_get() -> &'static [c_char; 512] {
    &ScenarioName_96.get_or_init(|| unsafe { __static_init_ScenarioName_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_96_get_mut() -> &'static mut [c_char; 512] {
    let cell = ScenarioName_96.get_or_init(|| unsafe { __static_init_ScenarioName_96() });
    &mut (*(cell as *const ScenarioName_96_SyncCell<[c_char; 512]> as *mut ScenarioName_96_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CarryOverMoney_97_SyncCell<T>(T);
impl<T> std::ops::Deref for CarryOverMoney_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CarryOverMoney_97_SyncCell<T> {}
unsafe impl<T> Send for CarryOverMoney_97_SyncCell<T> {}

unsafe fn __static_init_CarryOverMoney_97() -> CarryOverMoney_97_SyncCell<i32> {
    CarryOverMoney_97_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static CarryOverMoney_97: std::sync::OnceLock<CarryOverMoney_97_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CarryOverMoney_97_get() -> &'static i32 {
    &CarryOverMoney_97.get_or_init(|| unsafe { __static_init_CarryOverMoney_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CarryOverMoney_97_get_mut() -> &'static mut i32 {
    let cell = CarryOverMoney_97.get_or_init(|| unsafe { __static_init_CarryOverMoney_97() });
    &mut (*(cell as *const CarryOverMoney_97_SyncCell<i32> as *mut CarryOverMoney_97_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CarryOverPercent_98_SyncCell<T>(T);
impl<T> std::ops::Deref for CarryOverPercent_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CarryOverPercent_98_SyncCell<T> {}
unsafe impl<T> Send for CarryOverPercent_98_SyncCell<T> {}

unsafe fn __static_init_CarryOverPercent_98() -> CarryOverPercent_98_SyncCell<i32> {
    CarryOverPercent_98_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static CarryOverPercent_98: std::sync::OnceLock<CarryOverPercent_98_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CarryOverPercent_98_get() -> &'static i32 {
    &CarryOverPercent_98.get_or_init(|| unsafe { __static_init_CarryOverPercent_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CarryOverPercent_98_get_mut() -> &'static mut i32 {
    let cell = CarryOverPercent_98.get_or_init(|| unsafe { __static_init_CarryOverPercent_98() });
    &mut (*(cell as *const CarryOverPercent_98_SyncCell<i32> as *mut CarryOverPercent_98_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CarryOverCap_99_SyncCell<T>(T);
impl<T> std::ops::Deref for CarryOverCap_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CarryOverCap_99_SyncCell<T> {}
unsafe impl<T> Send for CarryOverCap_99_SyncCell<T> {}

unsafe fn __static_init_CarryOverCap_99() -> CarryOverCap_99_SyncCell<i32> {
    CarryOverCap_99_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static CarryOverCap_99: std::sync::OnceLock<CarryOverCap_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CarryOverCap_99_get() -> &'static i32 {
    &CarryOverCap_99.get_or_init(|| unsafe { __static_init_CarryOverCap_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CarryOverCap_99_get_mut() -> &'static mut i32 {
    let cell = CarryOverCap_99.get_or_init(|| unsafe { __static_init_CarryOverCap_99() });
    &mut (*(cell as *const CarryOverCap_99_SyncCell<i32> as *mut CarryOverCap_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_100_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_100_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_100_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_100() -> ScenarioInit_100_SyncCell<i32> {
    ScenarioInit_100_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_100: std::sync::OnceLock<ScenarioInit_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_100_get() -> &'static i32 {
    &ScenarioInit_100.get_or_init(|| unsafe { __static_init_ScenarioInit_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_100_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_100.get_or_init(|| unsafe { __static_init_ScenarioInit_100() });
    &mut (*(cell as *const ScenarioInit_100_SyncCell<i32> as *mut ScenarioInit_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialFlag_101_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialFlag_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialFlag_101_SyncCell<T> {}
unsafe impl<T> Send for SpecialFlag_101_SyncCell<T> {}

unsafe fn __static_init_SpecialFlag_101() -> SpecialFlag_101_SyncCell<bool> {
    SpecialFlag_101_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static SpecialFlag_101: std::sync::OnceLock<SpecialFlag_101_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialFlag_101_get() -> &'static bool {
    &SpecialFlag_101.get_or_init(|| unsafe { __static_init_SpecialFlag_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialFlag_101_get_mut() -> &'static mut bool {
    let cell = SpecialFlag_101.get_or_init(|| unsafe { __static_init_SpecialFlag_101() });
    &mut (*(cell as *const SpecialFlag_101_SyncCell<bool> as *mut SpecialFlag_101_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_102_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_102_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_102_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_102() -> BuildLevel_102_SyncCell<u32> {
    BuildLevel_102_SyncCell(unsafe {  3_u32 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_102: std::sync::OnceLock<BuildLevel_102_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_102_get() -> &'static u32 {
    &BuildLevel_102.get_or_init(|| unsafe { __static_init_BuildLevel_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_102_get_mut() -> &'static mut u32 {
    let cell = BuildLevel_102.get_or_init(|| unsafe { __static_init_BuildLevel_102() });
    &mut (*(cell as *const BuildLevel_102_SyncCell<u32> as *mut BuildLevel_102_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioCRC_103_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioCRC_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioCRC_103_SyncCell<T> {}
unsafe impl<T> Send for ScenarioCRC_103_SyncCell<T> {}

unsafe fn __static_init_ScenarioCRC_103() -> ScenarioCRC_103_SyncCell<u64> {
    ScenarioCRC_103_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static ScenarioCRC_103: std::sync::OnceLock<ScenarioCRC_103_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_103_get() -> &'static u64 {
    &ScenarioCRC_103.get_or_init(|| unsafe { __static_init_ScenarioCRC_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioCRC_103_get_mut() -> &'static mut u64 {
    let cell = ScenarioCRC_103.get_or_init(|| unsafe { __static_init_ScenarioCRC_103() });
    &mut (*(cell as *const ScenarioCRC_103_SyncCell<u64> as *mut ScenarioCRC_103_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SystemStrings_104_SyncCell<T>(T);
impl<T> std::ops::Deref for SystemStrings_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SystemStrings_104_SyncCell<T> {}
unsafe impl<T> Send for SystemStrings_104_SyncCell<T> {}

unsafe fn __static_init_SystemStrings_104() -> SystemStrings_104_SyncCell<*const c_char> {
    SystemStrings_104_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static SystemStrings_104: std::sync::OnceLock<SystemStrings_104_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_104_get() -> &'static *const c_char {
    &SystemStrings_104.get_or_init(|| unsafe { __static_init_SystemStrings_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SystemStrings_104_get_mut() -> &'static mut *const c_char {
    let cell = SystemStrings_104.get_or_init(|| unsafe { __static_init_SystemStrings_104() });
    &mut (*(cell as *const SystemStrings_104_SyncCell<*const c_char> as *mut SystemStrings_104_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_105_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_105_SyncCell<T> {}
unsafe impl<T> Send for GameActive_105_SyncCell<T> {}

unsafe fn __static_init_GameActive_105() -> GameActive_105_SyncCell<bool> {
    GameActive_105_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameActive_105: std::sync::OnceLock<GameActive_105_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_105_get() -> &'static bool {
    &GameActive_105.get_or_init(|| unsafe { __static_init_GameActive_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_105_get_mut() -> &'static mut bool {
    let cell = GameActive_105.get_or_init(|| unsafe { __static_init_GameActive_105() });
    &mut (*(cell as *const GameActive_105_SyncCell<bool> as *mut GameActive_105_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LParam_106_SyncCell<T>(T);
impl<T> std::ops::Deref for LParam_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LParam_106_SyncCell<T> {}
unsafe impl<T> Send for LParam_106_SyncCell<T> {}

unsafe fn __static_init_LParam_106() -> LParam_106_SyncCell<i64> {
    LParam_106_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static LParam_106: std::sync::OnceLock<LParam_106_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LParam_106_get() -> &'static i64 {
    &LParam_106.get_or_init(|| unsafe { __static_init_LParam_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LParam_106_get_mut() -> &'static mut i64 {
    let cell = LParam_106.get_or_init(|| unsafe { __static_init_LParam_106() });
    &mut (*(cell as *const LParam_106_SyncCell<i64> as *mut LParam_106_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Green12FontPtr_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Green12FontPtr_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Green12FontPtr_107_SyncCell<T> {}
unsafe impl<T> Send for Green12FontPtr_107_SyncCell<T> {}

unsafe fn __static_init_Green12FontPtr_107() -> Green12FontPtr_107_SyncCell<*const c_void> {
    Green12FontPtr_107_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Green12FontPtr_107: std::sync::OnceLock<Green12FontPtr_107_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Green12FontPtr_107_get() -> &'static *const c_void {
    &Green12FontPtr_107.get_or_init(|| unsafe { __static_init_Green12FontPtr_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Green12FontPtr_107_get_mut() -> &'static mut *const c_void {
    let cell = Green12FontPtr_107.get_or_init(|| unsafe { __static_init_Green12FontPtr_107() });
    &mut (*(cell as *const Green12FontPtr_107_SyncCell<*const c_void> as *mut Green12FontPtr_107_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Green12GradFontPtr_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Green12GradFontPtr_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Green12GradFontPtr_108_SyncCell<T> {}
unsafe impl<T> Send for Green12GradFontPtr_108_SyncCell<T> {}

unsafe fn __static_init_Green12GradFontPtr_108() -> Green12GradFontPtr_108_SyncCell<*const c_void> {
    Green12GradFontPtr_108_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Green12GradFontPtr_108: std::sync::OnceLock<Green12GradFontPtr_108_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Green12GradFontPtr_108_get() -> &'static *const c_void {
    &Green12GradFontPtr_108.get_or_init(|| unsafe { __static_init_Green12GradFontPtr_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Green12GradFontPtr_108_get_mut() -> &'static mut *const c_void {
    let cell = Green12GradFontPtr_108.get_or_init(|| unsafe { __static_init_Green12GradFontPtr_108() });
    &mut (*(cell as *const Green12GradFontPtr_108_SyncCell<*const c_void> as *mut Green12GradFontPtr_108_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapFontPtr_109_SyncCell<T>(T);
impl<T> std::ops::Deref for MapFontPtr_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapFontPtr_109_SyncCell<T> {}
unsafe impl<T> Send for MapFontPtr_109_SyncCell<T> {}

unsafe fn __static_init_MapFontPtr_109() -> MapFontPtr_109_SyncCell<*const c_void> {
    MapFontPtr_109_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static MapFontPtr_109: std::sync::OnceLock<MapFontPtr_109_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_109_get() -> &'static *const c_void {
    &MapFontPtr_109.get_or_init(|| unsafe { __static_init_MapFontPtr_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapFontPtr_109_get_mut() -> &'static mut *const c_void {
    let cell = MapFontPtr_109.get_or_init(|| unsafe { __static_init_MapFontPtr_109() });
    &mut (*(cell as *const MapFontPtr_109_SyncCell<*const c_void> as *mut MapFontPtr_109_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font3Ptr_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Font3Ptr_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font3Ptr_110_SyncCell<T> {}
unsafe impl<T> Send for Font3Ptr_110_SyncCell<T> {}

unsafe fn __static_init_Font3Ptr_110() -> Font3Ptr_110_SyncCell<*const c_void> {
    Font3Ptr_110_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font3Ptr_110: std::sync::OnceLock<Font3Ptr_110_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_110_get() -> &'static *const c_void {
    &Font3Ptr_110.get_or_init(|| unsafe { __static_init_Font3Ptr_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font3Ptr_110_get_mut() -> &'static mut *const c_void {
    let cell = Font3Ptr_110.get_or_init(|| unsafe { __static_init_Font3Ptr_110() });
    &mut (*(cell as *const Font3Ptr_110_SyncCell<*const c_void> as *mut Font3Ptr_110_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font6Ptr_111_SyncCell<T>(T);
impl<T> std::ops::Deref for Font6Ptr_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font6Ptr_111_SyncCell<T> {}
unsafe impl<T> Send for Font6Ptr_111_SyncCell<T> {}

unsafe fn __static_init_Font6Ptr_111() -> Font6Ptr_111_SyncCell<*const c_void> {
    Font6Ptr_111_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font6Ptr_111: std::sync::OnceLock<Font6Ptr_111_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_111_get() -> &'static *const c_void {
    &Font6Ptr_111.get_or_init(|| unsafe { __static_init_Font6Ptr_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_111_get_mut() -> &'static mut *const c_void {
    let cell = Font6Ptr_111.get_or_init(|| unsafe { __static_init_Font6Ptr_111() });
    &mut (*(cell as *const Font6Ptr_111_SyncCell<*const c_void> as *mut Font6Ptr_111_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font8Ptr_112_SyncCell<T>(T);
impl<T> std::ops::Deref for Font8Ptr_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font8Ptr_112_SyncCell<T> {}
unsafe impl<T> Send for Font8Ptr_112_SyncCell<T> {}

unsafe fn __static_init_Font8Ptr_112() -> Font8Ptr_112_SyncCell<*const c_void> {
    Font8Ptr_112_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Font8Ptr_112: std::sync::OnceLock<Font8Ptr_112_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_112_get() -> &'static *const c_void {
    &Font8Ptr_112.get_or_init(|| unsafe { __static_init_Font8Ptr_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font8Ptr_112_get_mut() -> &'static mut *const c_void {
    let cell = Font8Ptr_112.get_or_init(|| unsafe { __static_init_Font8Ptr_112() });
    &mut (*(cell as *const Font8Ptr_112_SyncCell<*const c_void> as *mut Font8Ptr_112_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontLEDPtr_113_SyncCell<T>(T);
impl<T> std::ops::Deref for FontLEDPtr_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontLEDPtr_113_SyncCell<T> {}
unsafe impl<T> Send for FontLEDPtr_113_SyncCell<T> {}

unsafe fn __static_init_FontLEDPtr_113() -> FontLEDPtr_113_SyncCell<*const c_void> {
    FontLEDPtr_113_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static FontLEDPtr_113: std::sync::OnceLock<FontLEDPtr_113_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_113_get() -> &'static *const c_void {
    &FontLEDPtr_113.get_or_init(|| unsafe { __static_init_FontLEDPtr_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontLEDPtr_113_get_mut() -> &'static mut *const c_void {
    let cell = FontLEDPtr_113.get_or_init(|| unsafe { __static_init_FontLEDPtr_113() });
    &mut (*(cell as *const FontLEDPtr_113_SyncCell<*const c_void> as *mut FontLEDPtr_113_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VCRFontPtr_114_SyncCell<T>(T);
impl<T> std::ops::Deref for VCRFontPtr_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VCRFontPtr_114_SyncCell<T> {}
unsafe impl<T> Send for VCRFontPtr_114_SyncCell<T> {}

unsafe fn __static_init_VCRFontPtr_114() -> VCRFontPtr_114_SyncCell<*const c_void> {
    VCRFontPtr_114_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static VCRFontPtr_114: std::sync::OnceLock<VCRFontPtr_114_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_114_get() -> &'static *const c_void {
    &VCRFontPtr_114.get_or_init(|| unsafe { __static_init_VCRFontPtr_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VCRFontPtr_114_get_mut() -> &'static mut *const c_void {
    let cell = VCRFontPtr_114.get_or_init(|| unsafe { __static_init_VCRFontPtr_114() });
    &mut (*(cell as *const VCRFontPtr_114_SyncCell<*const c_void> as *mut VCRFontPtr_114_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreFontPtr_115_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreFontPtr_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreFontPtr_115_SyncCell<T> {}
unsafe impl<T> Send for ScoreFontPtr_115_SyncCell<T> {}

unsafe fn __static_init_ScoreFontPtr_115() -> ScoreFontPtr_115_SyncCell<*const c_void> {
    ScoreFontPtr_115_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static ScoreFontPtr_115: std::sync::OnceLock<ScoreFontPtr_115_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_115_get() -> &'static *const c_void {
    &ScoreFontPtr_115.get_or_init(|| unsafe { __static_init_ScoreFontPtr_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreFontPtr_115_get_mut() -> &'static mut *const c_void {
    let cell = ScoreFontPtr_115.get_or_init(|| unsafe { __static_init_ScoreFontPtr_115() });
    &mut (*(cell as *const ScoreFontPtr_115_SyncCell<*const c_void> as *mut ScoreFontPtr_115_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GradFont6Ptr_116_SyncCell<T>(T);
impl<T> std::ops::Deref for GradFont6Ptr_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GradFont6Ptr_116_SyncCell<T> {}
unsafe impl<T> Send for GradFont6Ptr_116_SyncCell<T> {}

unsafe fn __static_init_GradFont6Ptr_116() -> GradFont6Ptr_116_SyncCell<*const c_void> {
    GradFont6Ptr_116_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static GradFont6Ptr_116: std::sync::OnceLock<GradFont6Ptr_116_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_116_get() -> &'static *const c_void {
    &GradFont6Ptr_116.get_or_init(|| unsafe { __static_init_GradFont6Ptr_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GradFont6Ptr_116_get_mut() -> &'static mut *const c_void {
    let cell = GradFont6Ptr_116.get_or_init(|| unsafe { __static_init_GradFont6Ptr_116() });
    &mut (*(cell as *const GradFont6Ptr_116_SyncCell<*const c_void> as *mut GradFont6Ptr_116_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_117_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_117_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_117_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_117() -> PlayerPtr_117_SyncCell<*mut HouseClass> {
    PlayerPtr_117_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_117: std::sync::OnceLock<PlayerPtr_117_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_117_get() -> &'static *mut HouseClass {
    &PlayerPtr_117.get_or_init(|| unsafe { __static_init_PlayerPtr_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_117_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_117.get_or_init(|| unsafe { __static_init_PlayerPtr_117() });
    &mut (*(cell as *const PlayerPtr_117_SyncCell<*mut HouseClass> as *mut PlayerPtr_117_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_118_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_118_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_118_SyncCell<T> {}

unsafe fn __static_init_GamePalette_118() -> GamePalette_118_SyncCell<*mut u8> {
    GamePalette_118_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static GamePalette_118: std::sync::OnceLock<GamePalette_118_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_118_get() -> &'static *mut u8 {
    &GamePalette_118.get_or_init(|| unsafe { __static_init_GamePalette_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_118_get_mut() -> &'static mut *mut u8 {
    let cell = GamePalette_118.get_or_init(|| unsafe { __static_init_GamePalette_118() });
    &mut (*(cell as *const GamePalette_118_SyncCell<*mut u8> as *mut GamePalette_118_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlackPalette_119_SyncCell<T>(T);
impl<T> std::ops::Deref for BlackPalette_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlackPalette_119_SyncCell<T> {}
unsafe impl<T> Send for BlackPalette_119_SyncCell<T> {}

unsafe fn __static_init_BlackPalette_119() -> BlackPalette_119_SyncCell<*mut u8> {
    BlackPalette_119_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_119: std::sync::OnceLock<BlackPalette_119_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_119_get() -> &'static *mut u8 {
    &BlackPalette_119.get_or_init(|| unsafe { __static_init_BlackPalette_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_119_get_mut() -> &'static mut *mut u8 {
    let cell = BlackPalette_119.get_or_init(|| unsafe { __static_init_BlackPalette_119() });
    &mut (*(cell as *const BlackPalette_119_SyncCell<*mut u8> as *mut BlackPalette_119_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WhitePalette_120_SyncCell<T>(T);
impl<T> std::ops::Deref for WhitePalette_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WhitePalette_120_SyncCell<T> {}
unsafe impl<T> Send for WhitePalette_120_SyncCell<T> {}

unsafe fn __static_init_WhitePalette_120() -> WhitePalette_120_SyncCell<*mut u8> {
    WhitePalette_120_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_120: std::sync::OnceLock<WhitePalette_120_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_120_get() -> &'static *mut u8 {
    &WhitePalette_120.get_or_init(|| unsafe { __static_init_WhitePalette_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_120_get_mut() -> &'static mut *mut u8 {
    let cell = WhitePalette_120.get_or_init(|| unsafe { __static_init_WhitePalette_120() });
    &mut (*(cell as *const WhitePalette_120_SyncCell<*mut u8> as *mut WhitePalette_120_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_121_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_121_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_121_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_121() -> OriginalPalette_121_SyncCell<*mut u8> {
    OriginalPalette_121_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_121: std::sync::OnceLock<OriginalPalette_121_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_121_get() -> &'static *mut u8 {
    &OriginalPalette_121.get_or_init(|| unsafe { __static_init_OriginalPalette_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_121_get_mut() -> &'static mut *mut u8 {
    let cell = OriginalPalette_121.get_or_init(|| unsafe { __static_init_OriginalPalette_121() });
    &mut (*(cell as *const OriginalPalette_121_SyncCell<*mut u8> as *mut OriginalPalette_121_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Palette_122_SyncCell<T>(T);
impl<T> std::ops::Deref for Palette_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Palette_122_SyncCell<T> {}
unsafe impl<T> Send for Palette_122_SyncCell<T> {}

unsafe fn __static_init_Palette_122() -> Palette_122_SyncCell<*mut u8> {
    Palette_122_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Palette_122: std::sync::OnceLock<Palette_122_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Palette_122_get() -> &'static *mut u8 {
    &Palette_122.get_or_init(|| unsafe { __static_init_Palette_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Palette_122_get_mut() -> &'static mut *mut u8 {
    let cell = Palette_122.get_or_init(|| unsafe { __static_init_Palette_122() });
    &mut (*(cell as *const Palette_122_SyncCell<*mut u8> as *mut Palette_122_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_123_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_123_SyncCell<T> {}
unsafe impl<T> Send for OutList_123_SyncCell<T> {}

unsafe fn __static_init_OutList_123() -> OutList_123_SyncCell<QueueClass_EventClass__256_> {
    OutList_123_SyncCell(unsafe { 
        {
            let mut __v: QueueClass_EventClass__256_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OutList_123: std::sync::OnceLock<OutList_123_SyncCell<QueueClass_EventClass__256_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_123_get() -> &'static QueueClass_EventClass__256_ {
    &OutList_123.get_or_init(|| unsafe { __static_init_OutList_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_123_get_mut() -> &'static mut QueueClass_EventClass__256_ {
    let cell = OutList_123.get_or_init(|| unsafe { __static_init_OutList_123() });
    &mut (*(cell as *const OutList_123_SyncCell<QueueClass_EventClass__256_> as *mut OutList_123_SyncCell<QueueClass_EventClass__256_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DoList_124_SyncCell<T>(T);
impl<T> std::ops::Deref for DoList_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DoList_124_SyncCell<T> {}
unsafe impl<T> Send for DoList_124_SyncCell<T> {}

unsafe fn __static_init_DoList_124() -> DoList_124_SyncCell<QueueClass_EventClass__2048_> {
    DoList_124_SyncCell(unsafe { 
        {
            let mut __v: QueueClass_EventClass__2048_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DoList_124: std::sync::OnceLock<DoList_124_SyncCell<QueueClass_EventClass__2048_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DoList_124_get() -> &'static QueueClass_EventClass__2048_ {
    &DoList_124.get_or_init(|| unsafe { __static_init_DoList_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DoList_124_get_mut() -> &'static mut QueueClass_EventClass__2048_ {
    let cell = DoList_124.get_or_init(|| unsafe { __static_init_DoList_124() });
    &mut (*(cell as *const DoList_124_SyncCell<QueueClass_EventClass__2048_> as *mut DoList_124_SyncCell<QueueClass_EventClass__2048_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTriggers_125_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTriggers_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTriggers_125_SyncCell<T> {}
unsafe impl<T> Send for CellTriggers_125_SyncCell<T> {}

unsafe fn __static_init_CellTriggers_125() -> CellTriggers_125_SyncCell<DynamicVectorClass_TriggerClass_ptr_> {
    CellTriggers_125_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CellTriggers_125: std::sync::OnceLock<CellTriggers_125_SyncCell<DynamicVectorClass_TriggerClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_125_get() -> &'static DynamicVectorClass_TriggerClass_ptr_ {
    &CellTriggers_125.get_or_init(|| unsafe { __static_init_CellTriggers_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_125_get_mut() -> &'static mut DynamicVectorClass_TriggerClass_ptr_ {
    let cell = CellTriggers_125.get_or_init(|| unsafe { __static_init_CellTriggers_125() });
    &mut (*(cell as *const CellTriggers_125_SyncCell<DynamicVectorClass_TriggerClass_ptr_> as *mut CellTriggers_125_SyncCell<DynamicVectorClass_TriggerClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTriggers_126_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTriggers_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTriggers_126_SyncCell<T> {}
unsafe impl<T> Send for HouseTriggers_126_SyncCell<T> {}

unsafe fn __static_init_HouseTriggers_126() -> HouseTriggers_126_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 10]> {
    HouseTriggers_126_SyncCell(unsafe { 
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTriggers_126: std::sync::OnceLock<HouseTriggers_126_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_126_get() -> &'static [DynamicVectorClass_TriggerClass_ptr_; 10] {
    &HouseTriggers_126.get_or_init(|| unsafe { __static_init_HouseTriggers_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_126_get_mut() -> &'static mut [DynamicVectorClass_TriggerClass_ptr_; 10] {
    let cell = HouseTriggers_126.get_or_init(|| unsafe { __static_init_HouseTriggers_126() });
    &mut (*(cell as *const HouseTriggers_126_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 10]> as *mut HouseTriggers_126_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Waypoint_127_SyncCell<T>(T);
impl<T> std::ops::Deref for Waypoint_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Waypoint_127_SyncCell<T> {}
unsafe impl<T> Send for Waypoint_127_SyncCell<T> {}

unsafe fn __static_init_Waypoint_127() -> Waypoint_127_SyncCell<[i16; 28]> {
    Waypoint_127_SyncCell(unsafe {  [0_i16; 28] 
    })
}

/// The static, initialised exactly once.
pub static Waypoint_127: std::sync::OnceLock<Waypoint_127_SyncCell<[i16; 28]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_127_get() -> &'static [i16; 28] {
    &Waypoint_127.get_or_init(|| unsafe { __static_init_Waypoint_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Waypoint_127_get_mut() -> &'static mut [i16; 28] {
    let cell = Waypoint_127.get_or_init(|| unsafe { __static_init_Waypoint_127() });
    &mut (*(cell as *const Waypoint_127_SyncCell<[i16; 28]> as *mut Waypoint_127_SyncCell<[i16; 28]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_128_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_128_SyncCell<T> {}
unsafe impl<T> Send for Base_128_SyncCell<T> {}

unsafe fn __static_init_Base_128() -> Base_128_SyncCell<BaseClass> {
    Base_128_SyncCell(unsafe { 
    {
        let mut __v: BaseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_128: std::sync::OnceLock<Base_128_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_128_get() -> &'static BaseClass {
    &Base_128.get_or_init(|| unsafe { __static_init_Base_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_128_get_mut() -> &'static mut BaseClass {
    let cell = Base_128.get_or_init(|| unsafe { __static_init_Base_128() });
    &mut (*(cell as *const Base_128_SyncCell<BaseClass> as *mut Base_128_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_129_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_129_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_129_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_129() -> GameToPlay_129_SyncCell<GameType> {
    GameToPlay_129_SyncCell(unsafe {  GameType_GAME_NORMAL 
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_129: std::sync::OnceLock<GameToPlay_129_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_129_get() -> &'static GameType {
    &GameToPlay_129.get_or_init(|| unsafe { __static_init_GameToPlay_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_129_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_129.get_or_init(|| unsafe { __static_init_GameToPlay_129() });
    &mut (*(cell as *const GameToPlay_129_SyncCell<GameType> as *mut GameToPlay_129_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CommProtocol_130_SyncCell<T>(T);
impl<T> std::ops::Deref for CommProtocol_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CommProtocol_130_SyncCell<T> {}
unsafe impl<T> Send for CommProtocol_130_SyncCell<T> {}

unsafe fn __static_init_CommProtocol_130() -> CommProtocol_130_SyncCell<CommProtocolType> {
    CommProtocol_130_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static CommProtocol_130: std::sync::OnceLock<CommProtocol_130_SyncCell<CommProtocolType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CommProtocol_130_get() -> &'static CommProtocolType {
    &CommProtocol_130.get_or_init(|| unsafe { __static_init_CommProtocol_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CommProtocol_130_get_mut() -> &'static mut CommProtocolType {
    let cell = CommProtocol_130.get_or_init(|| unsafe { __static_init_CommProtocol_130() });
    &mut (*(cell as *const CommProtocol_130_SyncCell<CommProtocolType> as *mut CommProtocol_130_SyncCell<CommProtocolType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RecordFile_131_SyncCell<T>(T);
impl<T> std::ops::Deref for RecordFile_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RecordFile_131_SyncCell<T> {}
unsafe impl<T> Send for RecordFile_131_SyncCell<T> {}

unsafe fn __static_init_RecordFile_131() -> RecordFile_131_SyncCell<CCFileClass> {
    RecordFile_131_SyncCell(unsafe { 
        {
            let mut __v: CCFileClass = std::mem::zeroed();
            CCFileClass::construct_1(&raw mut __v, c"RECORD.BIN".as_ptr());
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static RecordFile_131: std::sync::OnceLock<RecordFile_131_SyncCell<CCFileClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RecordFile_131_get() -> &'static CCFileClass {
    &RecordFile_131.get_or_init(|| unsafe { __static_init_RecordFile_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RecordFile_131_get_mut() -> &'static mut CCFileClass {
    let cell = RecordFile_131.get_or_init(|| unsafe { __static_init_RecordFile_131() });
    &mut (*(cell as *const RecordFile_131_SyncCell<CCFileClass> as *mut RecordFile_131_SyncCell<CCFileClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RecordGame_132_SyncCell<T>(T);
impl<T> std::ops::Deref for RecordGame_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RecordGame_132_SyncCell<T> {}
unsafe impl<T> Send for RecordGame_132_SyncCell<T> {}

unsafe fn __static_init_RecordGame_132() -> RecordGame_132_SyncCell<i32> {
    RecordGame_132_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static RecordGame_132: std::sync::OnceLock<RecordGame_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RecordGame_132_get() -> &'static i32 {
    &RecordGame_132.get_or_init(|| unsafe { __static_init_RecordGame_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RecordGame_132_get_mut() -> &'static mut i32 {
    let cell = RecordGame_132.get_or_init(|| unsafe { __static_init_RecordGame_132() });
    &mut (*(cell as *const RecordGame_132_SyncCell<i32> as *mut RecordGame_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SuperRecord_133_SyncCell<T>(T);
impl<T> std::ops::Deref for SuperRecord_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SuperRecord_133_SyncCell<T> {}
unsafe impl<T> Send for SuperRecord_133_SyncCell<T> {}

unsafe fn __static_init_SuperRecord_133() -> SuperRecord_133_SyncCell<i32> {
    SuperRecord_133_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SuperRecord_133: std::sync::OnceLock<SuperRecord_133_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SuperRecord_133_get() -> &'static i32 {
    &SuperRecord_133.get_or_init(|| unsafe { __static_init_SuperRecord_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SuperRecord_133_get_mut() -> &'static mut i32 {
    let cell = SuperRecord_133.get_or_init(|| unsafe { __static_init_SuperRecord_133() });
    &mut (*(cell as *const SuperRecord_133_SyncCell<i32> as *mut SuperRecord_133_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlaybackGame_134_SyncCell<T>(T);
impl<T> std::ops::Deref for PlaybackGame_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlaybackGame_134_SyncCell<T> {}
unsafe impl<T> Send for PlaybackGame_134_SyncCell<T> {}

unsafe fn __static_init_PlaybackGame_134() -> PlaybackGame_134_SyncCell<i32> {
    PlaybackGame_134_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static PlaybackGame_134: std::sync::OnceLock<PlaybackGame_134_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlaybackGame_134_get() -> &'static i32 {
    &PlaybackGame_134.get_or_init(|| unsafe { __static_init_PlaybackGame_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlaybackGame_134_get_mut() -> &'static mut i32 {
    let cell = PlaybackGame_134.get_or_init(|| unsafe { __static_init_PlaybackGame_134() });
    &mut (*(cell as *const PlaybackGame_134_SyncCell<i32> as *mut PlaybackGame_134_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowAttract_135_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowAttract_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowAttract_135_SyncCell<T> {}
unsafe impl<T> Send for AllowAttract_135_SyncCell<T> {}

unsafe fn __static_init_AllowAttract_135() -> AllowAttract_135_SyncCell<i32> {
    AllowAttract_135_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static AllowAttract_135: std::sync::OnceLock<AllowAttract_135_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowAttract_135_get() -> &'static i32 {
    &AllowAttract_135.get_or_init(|| unsafe { __static_init_AllowAttract_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowAttract_135_get_mut() -> &'static mut i32 {
    let cell = AllowAttract_135.get_or_init(|| unsafe { __static_init_AllowAttract_135() });
    &mut (*(cell as *const AllowAttract_135_SyncCell<i32> as *mut AllowAttract_135_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModemGameToPlay_136_SyncCell<T>(T);
impl<T> std::ops::Deref for ModemGameToPlay_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModemGameToPlay_136_SyncCell<T> {}
unsafe impl<T> Send for ModemGameToPlay_136_SyncCell<T> {}

unsafe fn __static_init_ModemGameToPlay_136() -> ModemGameToPlay_136_SyncCell<ModemGameType> {
    ModemGameToPlay_136_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static ModemGameToPlay_136: std::sync::OnceLock<ModemGameToPlay_136_SyncCell<ModemGameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModemGameToPlay_136_get() -> &'static ModemGameType {
    &ModemGameToPlay_136.get_or_init(|| unsafe { __static_init_ModemGameToPlay_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModemGameToPlay_136_get_mut() -> &'static mut ModemGameType {
    let cell = ModemGameToPlay_136.get_or_init(|| unsafe { __static_init_ModemGameToPlay_136() });
    &mut (*(cell as *const ModemGameToPlay_136_SyncCell<ModemGameType> as *mut ModemGameToPlay_136_SyncCell<ModemGameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioIdx_137_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioIdx_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioIdx_137_SyncCell<T> {}
unsafe impl<T> Send for ScenarioIdx_137_SyncCell<T> {}

unsafe fn __static_init_ScenarioIdx_137() -> ScenarioIdx_137_SyncCell<i32> {
    ScenarioIdx_137_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ScenarioIdx_137: std::sync::OnceLock<ScenarioIdx_137_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioIdx_137_get() -> &'static i32 {
    &ScenarioIdx_137.get_or_init(|| unsafe { __static_init_ScenarioIdx_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioIdx_137_get_mut() -> &'static mut i32 {
    let cell = ScenarioIdx_137.get_or_init(|| unsafe { __static_init_ScenarioIdx_137() });
    &mut (*(cell as *const ScenarioIdx_137_SyncCell<i32> as *mut ScenarioIdx_137_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorUsed_138_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorUsed_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorUsed_138_SyncCell<T> {}
unsafe impl<T> Send for ColorUsed_138_SyncCell<T> {}

unsafe fn __static_init_ColorUsed_138() -> ColorUsed_138_SyncCell<[i32; 6]> {
    ColorUsed_138_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static ColorUsed_138: std::sync::OnceLock<ColorUsed_138_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorUsed_138_get() -> &'static [i32; 6] {
    &ColorUsed_138.get_or_init(|| unsafe { __static_init_ColorUsed_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorUsed_138_get_mut() -> &'static mut [i32; 6] {
    let cell = ColorUsed_138.get_or_init(|| unsafe { __static_init_ColorUsed_138() });
    &mut (*(cell as *const ColorUsed_138_SyncCell<[i32; 6]> as *mut ColorUsed_138_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerName_139_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerName_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerName_139_SyncCell<T> {}
unsafe impl<T> Send for MPlayerName_139_SyncCell<T> {}

unsafe fn __static_init_MPlayerName_139() -> MPlayerName_139_SyncCell<[c_char; 12]> {
    MPlayerName_139_SyncCell(unsafe {  [(0 as c_char); 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerName_139: std::sync::OnceLock<MPlayerName_139_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_139_get() -> &'static [c_char; 12] {
    &MPlayerName_139.get_or_init(|| unsafe { __static_init_MPlayerName_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_139_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerName_139.get_or_init(|| unsafe { __static_init_MPlayerName_139() });
    &mut (*(cell as *const MPlayerName_139_SyncCell<[c_char; 12]> as *mut MPlayerName_139_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGColors_140_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGColors_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGColors_140_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGColors_140_SyncCell<T> {}

unsafe fn __static_init_MPlayerGColors_140() -> MPlayerGColors_140_SyncCell<[i32; 6]> {
    MPlayerGColors_140_SyncCell(unsafe {  [5, 127, 135, 26, 4, 202] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGColors_140: std::sync::OnceLock<MPlayerGColors_140_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGColors_140_get() -> &'static [i32; 6] {
    &MPlayerGColors_140.get_or_init(|| unsafe { __static_init_MPlayerGColors_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGColors_140_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerGColors_140.get_or_init(|| unsafe { __static_init_MPlayerGColors_140() });
    &mut (*(cell as *const MPlayerGColors_140_SyncCell<[i32; 6]> as *mut MPlayerGColors_140_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTColors_141_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTColors_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTColors_141_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTColors_141_SyncCell<T> {}

unsafe fn __static_init_MPlayerTColors_141() -> MPlayerTColors_141_SyncCell<[i32; 6]> {
    MPlayerTColors_141_SyncCell(unsafe { 
        [
            (CCPaletteType_CC_GDI_COLOR as i32),
            (CCPaletteType_CC_NOD_COLOR as i32),
            (CCPaletteType_CC_BLUE_GREEN as i32),
            (CCPaletteType_CC_ORANGE as i32),
            (CCPaletteType_CC_GREEN as i32),
            (CCPaletteType_CC_BLUE_GREY as i32),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static MPlayerTColors_141: std::sync::OnceLock<MPlayerTColors_141_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_141_get() -> &'static [i32; 6] {
    &MPlayerTColors_141.get_or_init(|| unsafe { __static_init_MPlayerTColors_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_141_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerTColors_141.get_or_init(|| unsafe { __static_init_MPlayerTColors_141() });
    &mut (*(cell as *const MPlayerTColors_141_SyncCell<[i32; 6]> as *mut MPlayerTColors_141_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerDescriptions_142_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerDescriptions_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerDescriptions_142_SyncCell<T> {}
unsafe impl<T> Send for MPlayerDescriptions_142_SyncCell<T> {}

unsafe fn __static_init_MPlayerDescriptions_142() -> MPlayerDescriptions_142_SyncCell<[[c_char; 40]; 100]> {
    MPlayerDescriptions_142_SyncCell(unsafe {  [[(0 as c_char); 40]; 100] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerDescriptions_142: std::sync::OnceLock<MPlayerDescriptions_142_SyncCell<[[c_char; 40]; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerDescriptions_142_get() -> &'static [[c_char; 40]; 100] {
    &MPlayerDescriptions_142.get_or_init(|| unsafe { __static_init_MPlayerDescriptions_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerDescriptions_142_get_mut() -> &'static mut [[c_char; 40]; 100] {
    let cell = MPlayerDescriptions_142.get_or_init(|| unsafe { __static_init_MPlayerDescriptions_142() });
    &mut (*(cell as *const MPlayerDescriptions_142_SyncCell<[[c_char; 40]; 100]> as *mut MPlayerDescriptions_142_SyncCell<[[c_char; 40]; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerScenarios_143_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerScenarios_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerScenarios_143_SyncCell<T> {}
unsafe impl<T> Send for MPlayerScenarios_143_SyncCell<T> {}

unsafe fn __static_init_MPlayerScenarios_143() -> MPlayerScenarios_143_SyncCell<DynamicVectorClass_char_ptr_> {
    MPlayerScenarios_143_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_char_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MPlayerScenarios_143: std::sync::OnceLock<MPlayerScenarios_143_SyncCell<DynamicVectorClass_char_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScenarios_143_get() -> &'static DynamicVectorClass_char_ptr_ {
    &MPlayerScenarios_143.get_or_init(|| unsafe { __static_init_MPlayerScenarios_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScenarios_143_get_mut() -> &'static mut DynamicVectorClass_char_ptr_ {
    let cell = MPlayerScenarios_143.get_or_init(|| unsafe { __static_init_MPlayerScenarios_143() });
    &mut (*(cell as *const MPlayerScenarios_143_SyncCell<DynamicVectorClass_char_ptr_> as *mut MPlayerScenarios_143_SyncCell<DynamicVectorClass_char_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerFilenum_144_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerFilenum_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerFilenum_144_SyncCell<T> {}
unsafe impl<T> Send for MPlayerFilenum_144_SyncCell<T> {}

unsafe fn __static_init_MPlayerFilenum_144() -> MPlayerFilenum_144_SyncCell<DynamicVectorClass_int_> {
    MPlayerFilenum_144_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_int_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MPlayerFilenum_144: std::sync::OnceLock<MPlayerFilenum_144_SyncCell<DynamicVectorClass_int_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerFilenum_144_get() -> &'static DynamicVectorClass_int_ {
    &MPlayerFilenum_144.get_or_init(|| unsafe { __static_init_MPlayerFilenum_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerFilenum_144_get_mut() -> &'static mut DynamicVectorClass_int_ {
    let cell = MPlayerFilenum_144.get_or_init(|| unsafe { __static_init_MPlayerFilenum_144() });
    &mut (*(cell as *const MPlayerFilenum_144_SyncCell<DynamicVectorClass_int_> as *mut MPlayerFilenum_144_SyncCell<DynamicVectorClass_int_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMax_145_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMax_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMax_145_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMax_145_SyncCell<T> {}

unsafe fn __static_init_MPlayerMax_145() -> MPlayerMax_145_SyncCell<i32> {
    MPlayerMax_145_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMax_145: std::sync::OnceLock<MPlayerMax_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_145_get() -> &'static i32 {
    &MPlayerMax_145.get_or_init(|| unsafe { __static_init_MPlayerMax_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_145_get_mut() -> &'static mut i32 {
    let cell = MPlayerMax_145.get_or_init(|| unsafe { __static_init_MPlayerMax_145() });
    &mut (*(cell as *const MPlayerMax_145_SyncCell<i32> as *mut MPlayerMax_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerPrefColor_146_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerPrefColor_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerPrefColor_146_SyncCell<T> {}
unsafe impl<T> Send for MPlayerPrefColor_146_SyncCell<T> {}

unsafe fn __static_init_MPlayerPrefColor_146() -> MPlayerPrefColor_146_SyncCell<i32> {
    MPlayerPrefColor_146_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerPrefColor_146: std::sync::OnceLock<MPlayerPrefColor_146_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_146_get() -> &'static i32 {
    &MPlayerPrefColor_146.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_146_get_mut() -> &'static mut i32 {
    let cell = MPlayerPrefColor_146.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_146() });
    &mut (*(cell as *const MPlayerPrefColor_146_SyncCell<i32> as *mut MPlayerPrefColor_146_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerColorIdx_147_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerColorIdx_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerColorIdx_147_SyncCell<T> {}
unsafe impl<T> Send for MPlayerColorIdx_147_SyncCell<T> {}

unsafe fn __static_init_MPlayerColorIdx_147() -> MPlayerColorIdx_147_SyncCell<i32> {
    MPlayerColorIdx_147_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerColorIdx_147: std::sync::OnceLock<MPlayerColorIdx_147_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_147_get() -> &'static i32 {
    &MPlayerColorIdx_147.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_147_get_mut() -> &'static mut i32 {
    let cell = MPlayerColorIdx_147.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_147() });
    &mut (*(cell as *const MPlayerColorIdx_147_SyncCell<i32> as *mut MPlayerColorIdx_147_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouse_148_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouse_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouse_148_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouse_148_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouse_148() -> MPlayerHouse_148_SyncCell<HousesType> {
    MPlayerHouse_148_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouse_148: std::sync::OnceLock<MPlayerHouse_148_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_148_get() -> &'static HousesType {
    &MPlayerHouse_148.get_or_init(|| unsafe { __static_init_MPlayerHouse_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_148_get_mut() -> &'static mut HousesType {
    let cell = MPlayerHouse_148.get_or_init(|| unsafe { __static_init_MPlayerHouse_148() });
    &mut (*(cell as *const MPlayerHouse_148_SyncCell<HousesType> as *mut MPlayerHouse_148_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerLocalID_149_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerLocalID_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerLocalID_149_SyncCell<T> {}
unsafe impl<T> Send for MPlayerLocalID_149_SyncCell<T> {}

unsafe fn __static_init_MPlayerLocalID_149() -> MPlayerLocalID_149_SyncCell<u8> {
    MPlayerLocalID_149_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static MPlayerLocalID_149: std::sync::OnceLock<MPlayerLocalID_149_SyncCell<u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_149_get() -> &'static u8 {
    &MPlayerLocalID_149.get_or_init(|| unsafe { __static_init_MPlayerLocalID_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_149_get_mut() -> &'static mut u8 {
    let cell = MPlayerLocalID_149.get_or_init(|| unsafe { __static_init_MPlayerLocalID_149() });
    &mut (*(cell as *const MPlayerLocalID_149_SyncCell<u8> as *mut MPlayerLocalID_149_SyncCell<u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCount_150_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCount_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCount_150_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCount_150_SyncCell<T> {}

unsafe fn __static_init_MPlayerCount_150() -> MPlayerCount_150_SyncCell<i32> {
    MPlayerCount_150_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCount_150: std::sync::OnceLock<MPlayerCount_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_150_get() -> &'static i32 {
    &MPlayerCount_150.get_or_init(|| unsafe { __static_init_MPlayerCount_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_150_get_mut() -> &'static mut i32 {
    let cell = MPlayerCount_150.get_or_init(|| unsafe { __static_init_MPlayerCount_150() });
    &mut (*(cell as *const MPlayerCount_150_SyncCell<i32> as *mut MPlayerCount_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBases_151_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBases_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBases_151_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBases_151_SyncCell<T> {}

unsafe fn __static_init_MPlayerBases_151() -> MPlayerBases_151_SyncCell<i32> {
    MPlayerBases_151_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerBases_151: std::sync::OnceLock<MPlayerBases_151_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_151_get() -> &'static i32 {
    &MPlayerBases_151.get_or_init(|| unsafe { __static_init_MPlayerBases_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_151_get_mut() -> &'static mut i32 {
    let cell = MPlayerBases_151.get_or_init(|| unsafe { __static_init_MPlayerBases_151() });
    &mut (*(cell as *const MPlayerBases_151_SyncCell<i32> as *mut MPlayerBases_151_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCredits_152_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCredits_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCredits_152_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCredits_152_SyncCell<T> {}

unsafe fn __static_init_MPlayerCredits_152() -> MPlayerCredits_152_SyncCell<i32> {
    MPlayerCredits_152_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCredits_152: std::sync::OnceLock<MPlayerCredits_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_152_get() -> &'static i32 {
    &MPlayerCredits_152.get_or_init(|| unsafe { __static_init_MPlayerCredits_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_152_get_mut() -> &'static mut i32 {
    let cell = MPlayerCredits_152.get_or_init(|| unsafe { __static_init_MPlayerCredits_152() });
    &mut (*(cell as *const MPlayerCredits_152_SyncCell<i32> as *mut MPlayerCredits_152_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTiberium_153_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTiberium_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTiberium_153_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTiberium_153_SyncCell<T> {}

unsafe fn __static_init_MPlayerTiberium_153() -> MPlayerTiberium_153_SyncCell<i32> {
    MPlayerTiberium_153_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerTiberium_153: std::sync::OnceLock<MPlayerTiberium_153_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_153_get() -> &'static i32 {
    &MPlayerTiberium_153.get_or_init(|| unsafe { __static_init_MPlayerTiberium_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_153_get_mut() -> &'static mut i32 {
    let cell = MPlayerTiberium_153.get_or_init(|| unsafe { __static_init_MPlayerTiberium_153() });
    &mut (*(cell as *const MPlayerTiberium_153_SyncCell<i32> as *mut MPlayerTiberium_153_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGoodies_154_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGoodies_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGoodies_154_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGoodies_154_SyncCell<T> {}

unsafe fn __static_init_MPlayerGoodies_154() -> MPlayerGoodies_154_SyncCell<i32> {
    MPlayerGoodies_154_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGoodies_154: std::sync::OnceLock<MPlayerGoodies_154_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_154_get() -> &'static i32 {
    &MPlayerGoodies_154.get_or_init(|| unsafe { __static_init_MPlayerGoodies_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_154_get_mut() -> &'static mut i32 {
    let cell = MPlayerGoodies_154.get_or_init(|| unsafe { __static_init_MPlayerGoodies_154() });
    &mut (*(cell as *const MPlayerGoodies_154_SyncCell<i32> as *mut MPlayerGoodies_154_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGhosts_155_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGhosts_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGhosts_155_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGhosts_155_SyncCell<T> {}

unsafe fn __static_init_MPlayerGhosts_155() -> MPlayerGhosts_155_SyncCell<i32> {
    MPlayerGhosts_155_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGhosts_155: std::sync::OnceLock<MPlayerGhosts_155_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_155_get() -> &'static i32 {
    &MPlayerGhosts_155.get_or_init(|| unsafe { __static_init_MPlayerGhosts_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_155_get_mut() -> &'static mut i32 {
    let cell = MPlayerGhosts_155.get_or_init(|| unsafe { __static_init_MPlayerGhosts_155() });
    &mut (*(cell as *const MPlayerGhosts_155_SyncCell<i32> as *mut MPlayerGhosts_155_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerSolo_156_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerSolo_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerSolo_156_SyncCell<T> {}
unsafe impl<T> Send for MPlayerSolo_156_SyncCell<T> {}

unsafe fn __static_init_MPlayerSolo_156() -> MPlayerSolo_156_SyncCell<i32> {
    MPlayerSolo_156_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerSolo_156: std::sync::OnceLock<MPlayerSolo_156_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_156_get() -> &'static i32 {
    &MPlayerSolo_156.get_or_init(|| unsafe { __static_init_MPlayerSolo_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_156_get_mut() -> &'static mut i32 {
    let cell = MPlayerSolo_156.get_or_init(|| unsafe { __static_init_MPlayerSolo_156() });
    &mut (*(cell as *const MPlayerSolo_156_SyncCell<i32> as *mut MPlayerSolo_156_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerUnitCount_157_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerUnitCount_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerUnitCount_157_SyncCell<T> {}
unsafe impl<T> Send for MPlayerUnitCount_157_SyncCell<T> {}

unsafe fn __static_init_MPlayerUnitCount_157() -> MPlayerUnitCount_157_SyncCell<i32> {
    MPlayerUnitCount_157_SyncCell(unsafe {  10 
    })
}

/// The static, initialised exactly once.
pub static MPlayerUnitCount_157: std::sync::OnceLock<MPlayerUnitCount_157_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_157_get() -> &'static i32 {
    &MPlayerUnitCount_157.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_157_get_mut() -> &'static mut i32 {
    let cell = MPlayerUnitCount_157.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_157() });
    &mut (*(cell as *const MPlayerUnitCount_157_SyncCell<i32> as *mut MPlayerUnitCount_157_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCountMin_158_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCountMin_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCountMin_158_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCountMin_158_SyncCell<T> {}

unsafe fn __static_init_MPlayerCountMin_158() -> MPlayerCountMin_158_SyncCell<[i32; 2]> {
    MPlayerCountMin_158_SyncCell(unsafe {  [1, 0] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCountMin_158: std::sync::OnceLock<MPlayerCountMin_158_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMin_158_get() -> &'static [i32; 2] {
    &MPlayerCountMin_158.get_or_init(|| unsafe { __static_init_MPlayerCountMin_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMin_158_get_mut() -> &'static mut [i32; 2] {
    let cell = MPlayerCountMin_158.get_or_init(|| unsafe { __static_init_MPlayerCountMin_158() });
    &mut (*(cell as *const MPlayerCountMin_158_SyncCell<[i32; 2]> as *mut MPlayerCountMin_158_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCountMax_159_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCountMax_159_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCountMax_159_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCountMax_159_SyncCell<T> {}

unsafe fn __static_init_MPlayerCountMax_159() -> MPlayerCountMax_159_SyncCell<[i32; 2]> {
    MPlayerCountMax_159_SyncCell(unsafe {  [50, 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCountMax_159: std::sync::OnceLock<MPlayerCountMax_159_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMax_159_get() -> &'static [i32; 2] {
    &MPlayerCountMax_159.get_or_init(|| unsafe { __static_init_MPlayerCountMax_159() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMax_159_get_mut() -> &'static mut [i32; 2] {
    let cell = MPlayerCountMax_159.get_or_init(|| unsafe { __static_init_MPlayerCountMax_159() });
    &mut (*(cell as *const MPlayerCountMax_159_SyncCell<[i32; 2]> as *mut MPlayerCountMax_159_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMaxAhead_160_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMaxAhead_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMaxAhead_160_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMaxAhead_160_SyncCell<T> {}

unsafe fn __static_init_MPlayerMaxAhead_160() -> MPlayerMaxAhead_160_SyncCell<u64> {
    MPlayerMaxAhead_160_SyncCell(unsafe {  3_u64 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMaxAhead_160: std::sync::OnceLock<MPlayerMaxAhead_160_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_160_get() -> &'static u64 {
    &MPlayerMaxAhead_160.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_160_get_mut() -> &'static mut u64 {
    let cell = MPlayerMaxAhead_160.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_160() });
    &mut (*(cell as *const MPlayerMaxAhead_160_SyncCell<u64> as *mut MPlayerMaxAhead_160_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FrameSendRate_161_SyncCell<T>(T);
impl<T> std::ops::Deref for FrameSendRate_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FrameSendRate_161_SyncCell<T> {}
unsafe impl<T> Send for FrameSendRate_161_SyncCell<T> {}

unsafe fn __static_init_FrameSendRate_161() -> FrameSendRate_161_SyncCell<u64> {
    FrameSendRate_161_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static FrameSendRate_161: std::sync::OnceLock<FrameSendRate_161_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FrameSendRate_161_get() -> &'static u64 {
    &FrameSendRate_161.get_or_init(|| unsafe { __static_init_FrameSendRate_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FrameSendRate_161_get_mut() -> &'static mut u64 {
    let cell = FrameSendRate_161.get_or_init(|| unsafe { __static_init_FrameSendRate_161() });
    &mut (*(cell as *const FrameSendRate_161_SyncCell<u64> as *mut FrameSendRate_161_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerID_162_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerID_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerID_162_SyncCell<T> {}
unsafe impl<T> Send for MPlayerID_162_SyncCell<T> {}

unsafe fn __static_init_MPlayerID_162() -> MPlayerID_162_SyncCell<[u8; 6]> {
    MPlayerID_162_SyncCell(unsafe {  [0_u8; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerID_162: std::sync::OnceLock<MPlayerID_162_SyncCell<[u8; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_162_get() -> &'static [u8; 6] {
    &MPlayerID_162.get_or_init(|| unsafe { __static_init_MPlayerID_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_162_get_mut() -> &'static mut [u8; 6] {
    let cell = MPlayerID_162.get_or_init(|| unsafe { __static_init_MPlayerID_162() });
    &mut (*(cell as *const MPlayerID_162_SyncCell<[u8; 6]> as *mut MPlayerID_162_SyncCell<[u8; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouses_163_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouses_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouses_163_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouses_163_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouses_163() -> MPlayerHouses_163_SyncCell<[HousesType; 6]> {
    MPlayerHouses_163_SyncCell(unsafe {  [(0 as c_char); 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouses_163: std::sync::OnceLock<MPlayerHouses_163_SyncCell<[HousesType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_163_get() -> &'static [HousesType; 6] {
    &MPlayerHouses_163.get_or_init(|| unsafe { __static_init_MPlayerHouses_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_163_get_mut() -> &'static mut [HousesType; 6] {
    let cell = MPlayerHouses_163.get_or_init(|| unsafe { __static_init_MPlayerHouses_163() });
    &mut (*(cell as *const MPlayerHouses_163_SyncCell<[HousesType; 6]> as *mut MPlayerHouses_163_SyncCell<[HousesType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNames_164_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNames_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNames_164_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNames_164_SyncCell<T> {}

unsafe fn __static_init_MPlayerNames_164() -> MPlayerNames_164_SyncCell<[[c_char; 12]; 6]> {
    MPlayerNames_164_SyncCell(unsafe {  [[(0 as c_char); 12]; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerNames_164: std::sync::OnceLock<MPlayerNames_164_SyncCell<[[c_char; 12]; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_164_get() -> &'static [[c_char; 12]; 6] {
    &MPlayerNames_164.get_or_init(|| unsafe { __static_init_MPlayerNames_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_164_get_mut() -> &'static mut [[c_char; 12]; 6] {
    let cell = MPlayerNames_164.get_or_init(|| unsafe { __static_init_MPlayerNames_164() });
    &mut (*(cell as *const MPlayerNames_164_SyncCell<[[c_char; 12]; 6]> as *mut MPlayerNames_164_SyncCell<[[c_char; 12]; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_165_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_165_SyncCell<T> {}
unsafe impl<T> Send for Messages_165_SyncCell<T> {}

unsafe fn __static_init_Messages_165() -> Messages_165_SyncCell<MessageListClass> {
    Messages_165_SyncCell(unsafe { 
        {
            let mut __v: MessageListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Messages_165: std::sync::OnceLock<Messages_165_SyncCell<MessageListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_165_get() -> &'static MessageListClass {
    &Messages_165.get_or_init(|| unsafe { __static_init_Messages_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_165_get_mut() -> &'static mut MessageListClass {
    let cell = Messages_165.get_or_init(|| unsafe { __static_init_Messages_165() });
    &mut (*(cell as *const Messages_165_SyncCell<MessageListClass> as *mut Messages_165_SyncCell<MessageListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MessageAddress_166_SyncCell<T>(T);
impl<T> std::ops::Deref for MessageAddress_166_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MessageAddress_166_SyncCell<T> {}
unsafe impl<T> Send for MessageAddress_166_SyncCell<T> {}

unsafe fn __static_init_MessageAddress_166() -> MessageAddress_166_SyncCell<IPXAddressClass> {
    MessageAddress_166_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MessageAddress_166: std::sync::OnceLock<MessageAddress_166_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MessageAddress_166_get() -> &'static IPXAddressClass {
    &MessageAddress_166.get_or_init(|| unsafe { __static_init_MessageAddress_166() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MessageAddress_166_get_mut() -> &'static mut IPXAddressClass {
    let cell = MessageAddress_166.get_or_init(|| unsafe { __static_init_MessageAddress_166() });
    &mut (*(cell as *const MessageAddress_166_SyncCell<IPXAddressClass> as *mut MessageAddress_166_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastMessage_167_SyncCell<T>(T);
impl<T> std::ops::Deref for LastMessage_167_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastMessage_167_SyncCell<T> {}
unsafe impl<T> Send for LastMessage_167_SyncCell<T> {}

unsafe fn __static_init_LastMessage_167() -> LastMessage_167_SyncCell<[c_char; 84]> {
    LastMessage_167_SyncCell(unsafe {  [(0 as c_char); 84] 
    })
}

/// The static, initialised exactly once.
pub static LastMessage_167: std::sync::OnceLock<LastMessage_167_SyncCell<[c_char; 84]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastMessage_167_get() -> &'static [c_char; 84] {
    &LastMessage_167.get_or_init(|| unsafe { __static_init_LastMessage_167() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastMessage_167_get_mut() -> &'static mut [c_char; 84] {
    let cell = LastMessage_167.get_or_init(|| unsafe { __static_init_LastMessage_167() });
    &mut (*(cell as *const LastMessage_167_SyncCell<[c_char; 84]> as *mut LastMessage_167_SyncCell<[c_char; 84]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBlitz_168_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBlitz_168_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBlitz_168_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBlitz_168_SyncCell<T> {}

unsafe fn __static_init_MPlayerBlitz_168() -> MPlayerBlitz_168_SyncCell<i32> {
    MPlayerBlitz_168_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerBlitz_168: std::sync::OnceLock<MPlayerBlitz_168_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBlitz_168_get() -> &'static i32 {
    &MPlayerBlitz_168.get_or_init(|| unsafe { __static_init_MPlayerBlitz_168() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBlitz_168_get_mut() -> &'static mut i32 {
    let cell = MPlayerBlitz_168.get_or_init(|| unsafe { __static_init_MPlayerBlitz_168() });
    &mut (*(cell as *const MPlayerBlitz_168_SyncCell<i32> as *mut MPlayerBlitz_168_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerObiWan_169_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerObiWan_169_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerObiWan_169_SyncCell<T> {}
unsafe impl<T> Send for MPlayerObiWan_169_SyncCell<T> {}

unsafe fn __static_init_MPlayerObiWan_169() -> MPlayerObiWan_169_SyncCell<i32> {
    MPlayerObiWan_169_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerObiWan_169: std::sync::OnceLock<MPlayerObiWan_169_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerObiWan_169_get() -> &'static i32 {
    &MPlayerObiWan_169.get_or_init(|| unsafe { __static_init_MPlayerObiWan_169() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerObiWan_169_get_mut() -> &'static mut i32 {
    let cell = MPlayerObiWan_169.get_or_init(|| unsafe { __static_init_MPlayerObiWan_169() });
    &mut (*(cell as *const MPlayerObiWan_169_SyncCell<i32> as *mut MPlayerObiWan_169_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerScore_170_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerScore_170_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerScore_170_SyncCell<T> {}
unsafe impl<T> Send for MPlayerScore_170_SyncCell<T> {}

unsafe fn __static_init_MPlayerScore_170() -> MPlayerScore_170_SyncCell<[MPlayerScoreType; 8]> {
    MPlayerScore_170_SyncCell(unsafe {  [<MPlayerScoreType>::default(); 8] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerScore_170: std::sync::OnceLock<MPlayerScore_170_SyncCell<[MPlayerScoreType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScore_170_get() -> &'static [MPlayerScoreType; 8] {
    &MPlayerScore_170.get_or_init(|| unsafe { __static_init_MPlayerScore_170() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScore_170_get_mut() -> &'static mut [MPlayerScoreType; 8] {
    let cell = MPlayerScore_170.get_or_init(|| unsafe { __static_init_MPlayerScore_170() });
    &mut (*(cell as *const MPlayerScore_170_SyncCell<[MPlayerScoreType; 8]> as *mut MPlayerScore_170_SyncCell<[MPlayerScoreType; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGamesPlayed_171_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGamesPlayed_171_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGamesPlayed_171_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGamesPlayed_171_SyncCell<T> {}

unsafe fn __static_init_MPlayerGamesPlayed_171() -> MPlayerGamesPlayed_171_SyncCell<i32> {
    MPlayerGamesPlayed_171_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGamesPlayed_171: std::sync::OnceLock<MPlayerGamesPlayed_171_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGamesPlayed_171_get() -> &'static i32 {
    &MPlayerGamesPlayed_171.get_or_init(|| unsafe { __static_init_MPlayerGamesPlayed_171() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGamesPlayed_171_get_mut() -> &'static mut i32 {
    let cell = MPlayerGamesPlayed_171.get_or_init(|| unsafe { __static_init_MPlayerGamesPlayed_171() });
    &mut (*(cell as *const MPlayerGamesPlayed_171_SyncCell<i32> as *mut MPlayerGamesPlayed_171_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNumScores_172_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNumScores_172_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNumScores_172_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNumScores_172_SyncCell<T> {}

unsafe fn __static_init_MPlayerNumScores_172() -> MPlayerNumScores_172_SyncCell<i32> {
    MPlayerNumScores_172_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerNumScores_172: std::sync::OnceLock<MPlayerNumScores_172_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNumScores_172_get() -> &'static i32 {
    &MPlayerNumScores_172.get_or_init(|| unsafe { __static_init_MPlayerNumScores_172() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNumScores_172_get_mut() -> &'static mut i32 {
    let cell = MPlayerNumScores_172.get_or_init(|| unsafe { __static_init_MPlayerNumScores_172() });
    &mut (*(cell as *const MPlayerNumScores_172_SyncCell<i32> as *mut MPlayerNumScores_172_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerWinner_173_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerWinner_173_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerWinner_173_SyncCell<T> {}
unsafe impl<T> Send for MPlayerWinner_173_SyncCell<T> {}

unsafe fn __static_init_MPlayerWinner_173() -> MPlayerWinner_173_SyncCell<i32> {
    MPlayerWinner_173_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerWinner_173: std::sync::OnceLock<MPlayerWinner_173_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerWinner_173_get() -> &'static i32 {
    &MPlayerWinner_173.get_or_init(|| unsafe { __static_init_MPlayerWinner_173() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerWinner_173_get_mut() -> &'static mut i32 {
    let cell = MPlayerWinner_173.get_or_init(|| unsafe { __static_init_MPlayerWinner_173() });
    &mut (*(cell as *const MPlayerWinner_173_SyncCell<i32> as *mut MPlayerWinner_173_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCurGame_174_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCurGame_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCurGame_174_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCurGame_174_SyncCell<T> {}

unsafe fn __static_init_MPlayerCurGame_174() -> MPlayerCurGame_174_SyncCell<i32> {
    MPlayerCurGame_174_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCurGame_174: std::sync::OnceLock<MPlayerCurGame_174_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCurGame_174_get() -> &'static i32 {
    &MPlayerCurGame_174.get_or_init(|| unsafe { __static_init_MPlayerCurGame_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCurGame_174_get_mut() -> &'static mut i32 {
    let cell = MPlayerCurGame_174.get_or_init(|| unsafe { __static_init_MPlayerCurGame_174() });
    &mut (*(cell as *const MPlayerCurGame_174_SyncCell<i32> as *mut MPlayerCurGame_174_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheirProcessTime_175_SyncCell<T>(T);
impl<T> std::ops::Deref for TheirProcessTime_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheirProcessTime_175_SyncCell<T> {}
unsafe impl<T> Send for TheirProcessTime_175_SyncCell<T> {}

unsafe fn __static_init_TheirProcessTime_175() -> TheirProcessTime_175_SyncCell<[i32; 5]> {
    TheirProcessTime_175_SyncCell(unsafe {  [0_i32; 5] 
    })
}

/// The static, initialised exactly once.
pub static TheirProcessTime_175: std::sync::OnceLock<TheirProcessTime_175_SyncCell<[i32; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheirProcessTime_175_get() -> &'static [i32; 5] {
    &TheirProcessTime_175.get_or_init(|| unsafe { __static_init_TheirProcessTime_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheirProcessTime_175_get_mut() -> &'static mut [i32; 5] {
    let cell = TheirProcessTime_175.get_or_init(|| unsafe { __static_init_TheirProcessTime_175() });
    &mut (*(cell as *const TheirProcessTime_175_SyncCell<[i32; 5]> as *mut TheirProcessTime_175_SyncCell<[i32; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DesiredFrameRate_176_SyncCell<T>(T);
impl<T> std::ops::Deref for DesiredFrameRate_176_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DesiredFrameRate_176_SyncCell<T> {}
unsafe impl<T> Send for DesiredFrameRate_176_SyncCell<T> {}

unsafe fn __static_init_DesiredFrameRate_176() -> DesiredFrameRate_176_SyncCell<i32> {
    DesiredFrameRate_176_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static DesiredFrameRate_176: std::sync::OnceLock<DesiredFrameRate_176_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DesiredFrameRate_176_get() -> &'static i32 {
    &DesiredFrameRate_176.get_or_init(|| unsafe { __static_init_DesiredFrameRate_176() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DesiredFrameRate_176_get_mut() -> &'static mut i32 {
    let cell = DesiredFrameRate_176.get_or_init(|| unsafe { __static_init_DesiredFrameRate_176() });
    &mut (*(cell as *const DesiredFrameRate_176_SyncCell<i32> as *mut DesiredFrameRate_176_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlobalPacketNames_177_SyncCell<T>(T);
impl<T> std::ops::Deref for GlobalPacketNames_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlobalPacketNames_177_SyncCell<T> {}
unsafe impl<T> Send for GlobalPacketNames_177_SyncCell<T> {}

unsafe fn __static_init_GlobalPacketNames_177() -> GlobalPacketNames_177_SyncCell<[*mut c_char; 12]> {
    GlobalPacketNames_177_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static GlobalPacketNames_177: std::sync::OnceLock<GlobalPacketNames_177_SyncCell<[*mut c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlobalPacketNames_177_get() -> &'static [*mut c_char; 12] {
    &GlobalPacketNames_177.get_or_init(|| unsafe { __static_init_GlobalPacketNames_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlobalPacketNames_177_get_mut() -> &'static mut [*mut c_char; 12] {
    let cell = GlobalPacketNames_177.get_or_init(|| unsafe { __static_init_GlobalPacketNames_177() });
    &mut (*(cell as *const GlobalPacketNames_177_SyncCell<[*mut c_char; 12]> as *mut GlobalPacketNames_177_SyncCell<[*mut c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SerialPacketNames_178_SyncCell<T>(T);
impl<T> std::ops::Deref for SerialPacketNames_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SerialPacketNames_178_SyncCell<T> {}
unsafe impl<T> Send for SerialPacketNames_178_SyncCell<T> {}

unsafe fn __static_init_SerialPacketNames_178() -> SerialPacketNames_178_SyncCell<[*mut c_char; 108]> {
    SerialPacketNames_178_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static SerialPacketNames_178: std::sync::OnceLock<SerialPacketNames_178_SyncCell<[*mut c_char; 108]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SerialPacketNames_178_get() -> &'static [*mut c_char; 108] {
    &SerialPacketNames_178.get_or_init(|| unsafe { __static_init_SerialPacketNames_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SerialPacketNames_178_get_mut() -> &'static mut [*mut c_char; 108] {
    let cell = SerialPacketNames_178.get_or_init(|| unsafe { __static_init_SerialPacketNames_178() });
    &mut (*(cell as *const SerialPacketNames_178_SyncCell<[*mut c_char; 108]> as *mut SerialPacketNames_178_SyncCell<[*mut c_char; 108]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapFrame_179_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapFrame_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapFrame_179_SyncCell<T> {}
unsafe impl<T> Send for TrapFrame_179_SyncCell<T> {}

unsafe fn __static_init_TrapFrame_179() -> TrapFrame_179_SyncCell<i64> {
    TrapFrame_179_SyncCell(unsafe {  2147483647_i64 
    })
}

/// The static, initialised exactly once.
pub static TrapFrame_179: std::sync::OnceLock<TrapFrame_179_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapFrame_179_get() -> &'static i64 {
    &TrapFrame_179.get_or_init(|| unsafe { __static_init_TrapFrame_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapFrame_179_get_mut() -> &'static mut i64 {
    let cell = TrapFrame_179.get_or_init(|| unsafe { __static_init_TrapFrame_179() });
    &mut (*(cell as *const TrapFrame_179_SyncCell<i64> as *mut TrapFrame_179_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapObjType_180_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapObjType_180_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapObjType_180_SyncCell<T> {}
unsafe impl<T> Send for TrapObjType_180_SyncCell<T> {}

unsafe fn __static_init_TrapObjType_180() -> TrapObjType_180_SyncCell<RTTIType> {
    TrapObjType_180_SyncCell(unsafe {  RTTIType_RTTI_NONE 
    })
}

/// The static, initialised exactly once.
pub static TrapObjType_180: std::sync::OnceLock<TrapObjType_180_SyncCell<RTTIType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapObjType_180_get() -> &'static RTTIType {
    &TrapObjType_180.get_or_init(|| unsafe { __static_init_TrapObjType_180() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapObjType_180_get_mut() -> &'static mut RTTIType {
    let cell = TrapObjType_180.get_or_init(|| unsafe { __static_init_TrapObjType_180() });
    &mut (*(cell as *const TrapObjType_180_SyncCell<RTTIType> as *mut TrapObjType_180_SyncCell<RTTIType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapObject_181_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapObject_181_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapObject_181_SyncCell<T> {}
unsafe impl<T> Send for TrapObject_181_SyncCell<T> {}

unsafe fn __static_init_TrapObject_181() -> TrapObject_181_SyncCell<TrapObjectType> {
    TrapObject_181_SyncCell(unsafe { 
        TrapObjectType {
            Ptr: anon_0 {
                Aircraft: std::ptr::null_mut(),
            },
        }
    
    })
}

/// The static, initialised exactly once.
pub static TrapObject_181: std::sync::OnceLock<TrapObject_181_SyncCell<TrapObjectType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapObject_181_get() -> &'static TrapObjectType {
    &TrapObject_181.get_or_init(|| unsafe { __static_init_TrapObject_181() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapObject_181_get_mut() -> &'static mut TrapObjectType {
    let cell = TrapObject_181.get_or_init(|| unsafe { __static_init_TrapObject_181() });
    &mut (*(cell as *const TrapObject_181_SyncCell<TrapObjectType> as *mut TrapObject_181_SyncCell<TrapObjectType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapCoord_182_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapCoord_182_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapCoord_182_SyncCell<T> {}
unsafe impl<T> Send for TrapCoord_182_SyncCell<T> {}

unsafe fn __static_init_TrapCoord_182() -> TrapCoord_182_SyncCell<u64> {
    TrapCoord_182_SyncCell(unsafe {  0_u64 
    })
}

/// The static, initialised exactly once.
pub static TrapCoord_182: std::sync::OnceLock<TrapCoord_182_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapCoord_182_get() -> &'static u64 {
    &TrapCoord_182.get_or_init(|| unsafe { __static_init_TrapCoord_182() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapCoord_182_get_mut() -> &'static mut u64 {
    let cell = TrapCoord_182.get_or_init(|| unsafe { __static_init_TrapCoord_182() });
    &mut (*(cell as *const TrapCoord_182_SyncCell<u64> as *mut TrapCoord_182_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapThis_183_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapThis_183_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapThis_183_SyncCell<T> {}
unsafe impl<T> Send for TrapThis_183_SyncCell<T> {}

unsafe fn __static_init_TrapThis_183() -> TrapThis_183_SyncCell<*mut c_void> {
    TrapThis_183_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TrapThis_183: std::sync::OnceLock<TrapThis_183_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapThis_183_get() -> &'static *mut c_void {
    &TrapThis_183.get_or_init(|| unsafe { __static_init_TrapThis_183() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapThis_183_get_mut() -> &'static mut *mut c_void {
    let cell = TrapThis_183.get_or_init(|| unsafe { __static_init_TrapThis_183() });
    &mut (*(cell as *const TrapThis_183_SyncCell<*mut c_void> as *mut TrapThis_183_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapCell_184_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapCell_184_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapCell_184_SyncCell<T> {}
unsafe impl<T> Send for TrapCell_184_SyncCell<T> {}

unsafe fn __static_init_TrapCell_184() -> TrapCell_184_SyncCell<*mut CellClass> {
    TrapCell_184_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TrapCell_184: std::sync::OnceLock<TrapCell_184_SyncCell<*mut CellClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapCell_184_get() -> &'static *mut CellClass {
    &TrapCell_184.get_or_init(|| unsafe { __static_init_TrapCell_184() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapCell_184_get_mut() -> &'static mut *mut CellClass {
    let cell = TrapCell_184.get_or_init(|| unsafe { __static_init_TrapCell_184() });
    &mut (*(cell as *const TrapCell_184_SyncCell<*mut CellClass> as *mut TrapCell_184_SyncCell<*mut CellClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TrapCheckHeap_185_SyncCell<T>(T);
impl<T> std::ops::Deref for TrapCheckHeap_185_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TrapCheckHeap_185_SyncCell<T> {}
unsafe impl<T> Send for TrapCheckHeap_185_SyncCell<T> {}

unsafe fn __static_init_TrapCheckHeap_185() -> TrapCheckHeap_185_SyncCell<i32> {
    TrapCheckHeap_185_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TrapCheckHeap_185: std::sync::OnceLock<TrapCheckHeap_185_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TrapCheckHeap_185_get() -> &'static i32 {
    &TrapCheckHeap_185.get_or_init(|| unsafe { __static_init_TrapCheckHeap_185() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TrapCheckHeap_185_get_mut() -> &'static mut i32 {
    let cell = TrapCheckHeap_185.get_or_init(|| unsafe { __static_init_TrapCheckHeap_185() });
    &mut (*(cell as *const TrapCheckHeap_185_SyncCell<i32> as *mut TrapCheckHeap_185_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_186_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_186_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_186_SyncCell<T> {}
unsafe impl<T> Send for Ipx_186_SyncCell<T> {}

unsafe fn __static_init_Ipx_186() -> Ipx_186_SyncCell<IPXManagerClass> {
    Ipx_186_SyncCell(unsafe { 
        {
            let mut __v: IPXManagerClass = std::mem::zeroed();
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
    
    })
}

/// The static, initialised exactly once.
pub static Ipx_186: std::sync::OnceLock<Ipx_186_SyncCell<IPXManagerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_186_get() -> &'static IPXManagerClass {
    &Ipx_186.get_or_init(|| unsafe { __static_init_Ipx_186() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_186_get_mut() -> &'static mut IPXManagerClass {
    let cell = Ipx_186.get_or_init(|| unsafe { __static_init_Ipx_186() });
    &mut (*(cell as *const Ipx_186_SyncCell<IPXManagerClass> as *mut Ipx_186_SyncCell<IPXManagerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame1_187_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame1_187_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame1_187_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame1_187_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame1_187() -> NewMaxAheadFrame1_187_SyncCell<i32> {
    NewMaxAheadFrame1_187_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame1_187: std::sync::OnceLock<NewMaxAheadFrame1_187_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_187_get() -> &'static i32 {
    &NewMaxAheadFrame1_187.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_187() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame1_187_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame1_187.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame1_187() });
    &mut (*(cell as *const NewMaxAheadFrame1_187_SyncCell<i32> as *mut NewMaxAheadFrame1_187_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMaxAheadFrame2_188_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMaxAheadFrame2_188_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMaxAheadFrame2_188_SyncCell<T> {}
unsafe impl<T> Send for NewMaxAheadFrame2_188_SyncCell<T> {}

unsafe fn __static_init_NewMaxAheadFrame2_188() -> NewMaxAheadFrame2_188_SyncCell<i32> {
    NewMaxAheadFrame2_188_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static NewMaxAheadFrame2_188: std::sync::OnceLock<NewMaxAheadFrame2_188_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_188_get() -> &'static i32 {
    &NewMaxAheadFrame2_188.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_188() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMaxAheadFrame2_188_get_mut() -> &'static mut i32 {
    let cell = NewMaxAheadFrame2_188.get_or_init(|| unsafe { __static_init_NewMaxAheadFrame2_188() });
    &mut (*(cell as *const NewMaxAheadFrame2_188_SyncCell<i32> as *mut NewMaxAheadFrame2_188_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsBridge_189_SyncCell<T>(T);
impl<T> std::ops::Deref for IsBridge_189_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsBridge_189_SyncCell<T> {}
unsafe impl<T> Send for IsBridge_189_SyncCell<T> {}

unsafe fn __static_init_IsBridge_189() -> IsBridge_189_SyncCell<i32> {
    IsBridge_189_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IsBridge_189: std::sync::OnceLock<IsBridge_189_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_189_get() -> &'static i32 {
    &IsBridge_189.get_or_init(|| unsafe { __static_init_IsBridge_189() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_189_get_mut() -> &'static mut i32 {
    let cell = IsBridge_189.get_or_init(|| unsafe { __static_init_IsBridge_189() });
    &mut (*(cell as *const IsBridge_189_SyncCell<i32> as *mut IsBridge_189_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BridgeNet_190_SyncCell<T>(T);
impl<T> std::ops::Deref for BridgeNet_190_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BridgeNet_190_SyncCell<T> {}
unsafe impl<T> Send for BridgeNet_190_SyncCell<T> {}

unsafe fn __static_init_BridgeNet_190() -> BridgeNet_190_SyncCell<IPXAddressClass> {
    BridgeNet_190_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BridgeNet_190: std::sync::OnceLock<BridgeNet_190_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_190_get() -> &'static IPXAddressClass {
    &BridgeNet_190.get_or_init(|| unsafe { __static_init_BridgeNet_190() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_190_get_mut() -> &'static mut IPXAddressClass {
    let cell = BridgeNet_190.get_or_init(|| unsafe { __static_init_BridgeNet_190() });
    &mut (*(cell as *const BridgeNet_190_SyncCell<IPXAddressClass> as *mut BridgeNet_190_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetStealth_191_SyncCell<T>(T);
impl<T> std::ops::Deref for NetStealth_191_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetStealth_191_SyncCell<T> {}
unsafe impl<T> Send for NetStealth_191_SyncCell<T> {}

unsafe fn __static_init_NetStealth_191() -> NetStealth_191_SyncCell<bool> {
    NetStealth_191_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NetStealth_191: std::sync::OnceLock<NetStealth_191_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetStealth_191_get() -> &'static bool {
    &NetStealth_191.get_or_init(|| unsafe { __static_init_NetStealth_191() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetStealth_191_get_mut() -> &'static mut bool {
    let cell = NetStealth_191.get_or_init(|| unsafe { __static_init_NetStealth_191() });
    &mut (*(cell as *const NetStealth_191_SyncCell<bool> as *mut NetStealth_191_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetProtect_192_SyncCell<T>(T);
impl<T> std::ops::Deref for NetProtect_192_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetProtect_192_SyncCell<T> {}
unsafe impl<T> Send for NetProtect_192_SyncCell<T> {}

unsafe fn __static_init_NetProtect_192() -> NetProtect_192_SyncCell<bool> {
    NetProtect_192_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static NetProtect_192: std::sync::OnceLock<NetProtect_192_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetProtect_192_get() -> &'static bool {
    &NetProtect_192.get_or_init(|| unsafe { __static_init_NetProtect_192() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetProtect_192_get_mut() -> &'static mut bool {
    let cell = NetProtect_192.get_or_init(|| unsafe { __static_init_NetProtect_192() });
    &mut (*(cell as *const NetProtect_192_SyncCell<bool> as *mut NetProtect_192_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetOpen_193_SyncCell<T>(T);
impl<T> std::ops::Deref for NetOpen_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetOpen_193_SyncCell<T> {}
unsafe impl<T> Send for NetOpen_193_SyncCell<T> {}

unsafe fn __static_init_NetOpen_193() -> NetOpen_193_SyncCell<bool> {
    NetOpen_193_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NetOpen_193: std::sync::OnceLock<NetOpen_193_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetOpen_193_get() -> &'static bool {
    &NetOpen_193.get_or_init(|| unsafe { __static_init_NetOpen_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetOpen_193_get_mut() -> &'static mut bool {
    let cell = NetOpen_193.get_or_init(|| unsafe { __static_init_NetOpen_193() });
    &mut (*(cell as *const NetOpen_193_SyncCell<bool> as *mut NetOpen_193_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGameName_194_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGameName_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGameName_194_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGameName_194_SyncCell<T> {}

unsafe fn __static_init_MPlayerGameName_194() -> MPlayerGameName_194_SyncCell<[c_char; 12]> {
    MPlayerGameName_194_SyncCell(unsafe {  [(0 as c_char); 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGameName_194: std::sync::OnceLock<MPlayerGameName_194_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_194_get() -> &'static [c_char; 12] {
    &MPlayerGameName_194.get_or_init(|| unsafe { __static_init_MPlayerGameName_194() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_194_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerGameName_194.get_or_init(|| unsafe { __static_init_MPlayerGameName_194() });
    &mut (*(cell as *const MPlayerGameName_194_SyncCell<[c_char; 12]> as *mut MPlayerGameName_194_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GPacket_195_SyncCell<T>(T);
impl<T> std::ops::Deref for GPacket_195_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GPacket_195_SyncCell<T> {}
unsafe impl<T> Send for GPacket_195_SyncCell<T> {}

unsafe fn __static_init_GPacket_195() -> GPacket_195_SyncCell<GlobalPacketType> {
    GPacket_195_SyncCell(unsafe { 
        {
            let mut __v: GlobalPacketType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GPacket_195: std::sync::OnceLock<GPacket_195_SyncCell<GlobalPacketType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GPacket_195_get() -> &'static GlobalPacketType {
    &GPacket_195.get_or_init(|| unsafe { __static_init_GPacket_195() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GPacket_195_get_mut() -> &'static mut GlobalPacketType {
    let cell = GPacket_195.get_or_init(|| unsafe { __static_init_GPacket_195() });
    &mut (*(cell as *const GPacket_195_SyncCell<GlobalPacketType> as *mut GPacket_195_SyncCell<GlobalPacketType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GPacketlen_196_SyncCell<T>(T);
impl<T> std::ops::Deref for GPacketlen_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GPacketlen_196_SyncCell<T> {}
unsafe impl<T> Send for GPacketlen_196_SyncCell<T> {}

unsafe fn __static_init_GPacketlen_196() -> GPacketlen_196_SyncCell<i32> {
    GPacketlen_196_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static GPacketlen_196: std::sync::OnceLock<GPacketlen_196_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GPacketlen_196_get() -> &'static i32 {
    &GPacketlen_196.get_or_init(|| unsafe { __static_init_GPacketlen_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GPacketlen_196_get_mut() -> &'static mut i32 {
    let cell = GPacketlen_196.get_or_init(|| unsafe { __static_init_GPacketlen_196() });
    &mut (*(cell as *const GPacketlen_196_SyncCell<i32> as *mut GPacketlen_196_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GAddress_197_SyncCell<T>(T);
impl<T> std::ops::Deref for GAddress_197_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GAddress_197_SyncCell<T> {}
unsafe impl<T> Send for GAddress_197_SyncCell<T> {}

unsafe fn __static_init_GAddress_197() -> GAddress_197_SyncCell<IPXAddressClass> {
    GAddress_197_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GAddress_197: std::sync::OnceLock<GAddress_197_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GAddress_197_get() -> &'static IPXAddressClass {
    &GAddress_197.get_or_init(|| unsafe { __static_init_GAddress_197() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GAddress_197_get_mut() -> &'static mut IPXAddressClass {
    let cell = GAddress_197.get_or_init(|| unsafe { __static_init_GAddress_197() });
    &mut (*(cell as *const GAddress_197_SyncCell<IPXAddressClass> as *mut GAddress_197_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GProductID_198_SyncCell<T>(T);
impl<T> std::ops::Deref for GProductID_198_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GProductID_198_SyncCell<T> {}
unsafe impl<T> Send for GProductID_198_SyncCell<T> {}

unsafe fn __static_init_GProductID_198() -> GProductID_198_SyncCell<u16> {
    GProductID_198_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static GProductID_198: std::sync::OnceLock<GProductID_198_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GProductID_198_get() -> &'static u16 {
    &GProductID_198.get_or_init(|| unsafe { __static_init_GProductID_198() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GProductID_198_get_mut() -> &'static mut u16 {
    let cell = GProductID_198.get_or_init(|| unsafe { __static_init_GProductID_198() });
    &mut (*(cell as *const GProductID_198_SyncCell<u16> as *mut GProductID_198_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MetaPacket_199_SyncCell<T>(T);
impl<T> std::ops::Deref for MetaPacket_199_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MetaPacket_199_SyncCell<T> {}
unsafe impl<T> Send for MetaPacket_199_SyncCell<T> {}

unsafe fn __static_init_MetaPacket_199() -> MetaPacket_199_SyncCell<*mut c_char> {
    MetaPacket_199_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MetaPacket_199: std::sync::OnceLock<MetaPacket_199_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MetaPacket_199_get() -> &'static *mut c_char {
    &MetaPacket_199.get_or_init(|| unsafe { __static_init_MetaPacket_199() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MetaPacket_199_get_mut() -> &'static mut *mut c_char {
    let cell = MetaPacket_199.get_or_init(|| unsafe { __static_init_MetaPacket_199() });
    &mut (*(cell as *const MetaPacket_199_SyncCell<*mut c_char> as *mut MetaPacket_199_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MetaSize_200_SyncCell<T>(T);
impl<T> std::ops::Deref for MetaSize_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MetaSize_200_SyncCell<T> {}
unsafe impl<T> Send for MetaSize_200_SyncCell<T> {}

unsafe fn __static_init_MetaSize_200() -> MetaSize_200_SyncCell<i32> {
    MetaSize_200_SyncCell(unsafe { 
    (((((((546_usize).wrapping_sub((::std::mem::size_of::<CommHeaderType>() as usize))) as usize)
        .wrapping_div((::std::mem::size_of::<EventClass>() as usize))) as usize)
        .wrapping_mul((::std::mem::size_of::<EventClass>() as usize))) as i32)

    })
}

/// The static, initialised exactly once.
pub static MetaSize_200: std::sync::OnceLock<MetaSize_200_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MetaSize_200_get() -> &'static i32 {
    &MetaSize_200.get_or_init(|| unsafe { __static_init_MetaSize_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MetaSize_200_get_mut() -> &'static mut i32 {
    let cell = MetaSize_200.get_or_init(|| unsafe { __static_init_MetaSize_200() });
    &mut (*(cell as *const MetaSize_200_SyncCell<i32> as *mut MetaSize_200_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_201_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_201_SyncCell<T> {}
unsafe impl<T> Send for Seed_201_SyncCell<T> {}

unsafe fn __static_init_Seed_201() -> Seed_201_SyncCell<i32> {
    Seed_201_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Seed_201: std::sync::OnceLock<Seed_201_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_201_get() -> &'static i32 {
    &Seed_201.get_or_init(|| unsafe { __static_init_Seed_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_201_get_mut() -> &'static mut i32 {
    let cell = Seed_201.get_or_init(|| unsafe { __static_init_Seed_201() });
    &mut (*(cell as *const Seed_201_SyncCell<i32> as *mut Seed_201_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandSeedPtr_202_SyncCell<T>(T);
impl<T> std::ops::Deref for RandSeedPtr_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandSeedPtr_202_SyncCell<T> {}
unsafe impl<T> Send for RandSeedPtr_202_SyncCell<T> {}

unsafe fn __static_init_RandSeedPtr_202() -> RandSeedPtr_202_SyncCell<*mut i64> {
    RandSeedPtr_202_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static RandSeedPtr_202: std::sync::OnceLock<RandSeedPtr_202_SyncCell<*mut i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandSeedPtr_202_get() -> &'static *mut i64 {
    &RandSeedPtr_202.get_or_init(|| unsafe { __static_init_RandSeedPtr_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandSeedPtr_202_get_mut() -> &'static mut *mut i64 {
    let cell = RandSeedPtr_202.get_or_init(|| unsafe { __static_init_RandSeedPtr_202() });
    &mut (*(cell as *const RandSeedPtr_202_SyncCell<*mut i64> as *mut RandSeedPtr_202_SyncCell<*mut i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CustomSeed_203_SyncCell<T>(T);
impl<T> std::ops::Deref for CustomSeed_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CustomSeed_203_SyncCell<T> {}
unsafe impl<T> Send for CustomSeed_203_SyncCell<T> {}

unsafe fn __static_init_CustomSeed_203() -> CustomSeed_203_SyncCell<i32> {
    CustomSeed_203_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CustomSeed_203: std::sync::OnceLock<CustomSeed_203_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_203_get() -> &'static i32 {
    &CustomSeed_203.get_or_init(|| unsafe { __static_init_CustomSeed_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_203_get_mut() -> &'static mut i32 {
    let cell = CustomSeed_203.get_or_init(|| unsafe { __static_init_CustomSeed_203() });
    &mut (*(cell as *const CustomSeed_203_SyncCell<i32> as *mut CustomSeed_203_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_204_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_204_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_204_SyncCell<T> {}
unsafe impl<T> Send for WindowList_204_SyncCell<T> {}

unsafe fn __static_init_WindowList_204() -> WindowList_204_SyncCell<[[i32; 8]; 8]> {
    WindowList_204_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static WindowList_204: std::sync::OnceLock<WindowList_204_SyncCell<[[i32; 8]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_204_get() -> &'static [[i32; 8]; 8] {
    &WindowList_204.get_or_init(|| unsafe { __static_init_WindowList_204() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_204_get_mut() -> &'static mut [[i32; 8]; 8] {
    let cell = WindowList_204.get_or_init(|| unsafe { __static_init_WindowList_204() });
    &mut (*(cell as *const WindowList_204_SyncCell<[[i32; 8]; 8]> as *mut WindowList_204_SyncCell<[[i32; 8]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MenuList_205_SyncCell<T>(T);
impl<T> std::ops::Deref for MenuList_205_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MenuList_205_SyncCell<T> {}
unsafe impl<T> Send for MenuList_205_SyncCell<T> {}

unsafe fn __static_init_MenuList_205() -> MenuList_205_SyncCell<[[i32; 8]; 1]> {
    MenuList_205_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static MenuList_205: std::sync::OnceLock<MenuList_205_SyncCell<[[i32; 8]; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MenuList_205_get() -> &'static [[i32; 8]; 1] {
    &MenuList_205.get_or_init(|| unsafe { __static_init_MenuList_205() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MenuList_205_get_mut() -> &'static mut [[i32; 8]; 1] {
    let cell = MenuList_205.get_or_init(|| unsafe { __static_init_MenuList_205() });
    &mut (*(cell as *const MenuList_205_SyncCell<[[i32; 8]; 1]> as *mut MenuList_205_SyncCell<[[i32; 8]; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VisiblePage_206_SyncCell<T>(T);
impl<T> std::ops::Deref for VisiblePage_206_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VisiblePage_206_SyncCell<T> {}
unsafe impl<T> Send for VisiblePage_206_SyncCell<T> {}

unsafe fn __static_init_VisiblePage_206() -> VisiblePage_206_SyncCell<GraphicBufferClass> {
    VisiblePage_206_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static VisiblePage_206: std::sync::OnceLock<VisiblePage_206_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_206_get() -> &'static GraphicBufferClass {
    &VisiblePage_206.get_or_init(|| unsafe { __static_init_VisiblePage_206() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VisiblePage_206_get_mut() -> &'static mut GraphicBufferClass {
    let cell = VisiblePage_206.get_or_init(|| unsafe { __static_init_VisiblePage_206() });
    &mut (*(cell as *const VisiblePage_206_SyncCell<GraphicBufferClass> as *mut VisiblePage_206_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_207_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_207_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_207_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_207_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_207() -> HiddenPage_207_SyncCell<GraphicBufferClass> {
    HiddenPage_207_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_207: std::sync::OnceLock<HiddenPage_207_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_207_get() -> &'static GraphicBufferClass {
    &HiddenPage_207.get_or_init(|| unsafe { __static_init_HiddenPage_207() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_207_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_207.get_or_init(|| unsafe { __static_init_HiddenPage_207() });
    &mut (*(cell as *const HiddenPage_207_SyncCell<GraphicBufferClass> as *mut HiddenPage_207_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_208_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_208_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_208_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_208_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_208() -> SeenBuff_208_SyncCell<GraphicViewPortClass> {
    SeenBuff_208_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*VisiblePage_206_get_mut())
                    as *mut GraphicBufferClass),
                0,
                0,
                1536,
                1536,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_208: std::sync::OnceLock<SeenBuff_208_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_208_get() -> &'static GraphicViewPortClass {
    &SeenBuff_208.get_or_init(|| unsafe { __static_init_SeenBuff_208() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_208_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_208.get_or_init(|| unsafe { __static_init_SeenBuff_208() });
    &mut (*(cell as *const SeenBuff_208_SyncCell<GraphicViewPortClass> as *mut SeenBuff_208_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModeXBuff_209_SyncCell<T>(T);
impl<T> std::ops::Deref for ModeXBuff_209_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModeXBuff_209_SyncCell<T> {}
unsafe impl<T> Send for ModeXBuff_209_SyncCell<T> {}

unsafe fn __static_init_ModeXBuff_209() -> ModeXBuff_209_SyncCell<GraphicBufferClass> {
    ModeXBuff_209_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ModeXBuff_209: std::sync::OnceLock<ModeXBuff_209_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModeXBuff_209_get() -> &'static GraphicBufferClass {
    &ModeXBuff_209.get_or_init(|| unsafe { __static_init_ModeXBuff_209() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModeXBuff_209_get_mut() -> &'static mut GraphicBufferClass {
    let cell = ModeXBuff_209.get_or_init(|| unsafe { __static_init_ModeXBuff_209() });
    &mut (*(cell as *const ModeXBuff_209_SyncCell<GraphicBufferClass> as *mut ModeXBuff_209_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_210_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_210_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_210_SyncCell<T> {}
unsafe impl<T> Send for HidPage_210_SyncCell<T> {}

unsafe fn __static_init_HidPage_210() -> HidPage_210_SyncCell<GraphicViewPortClass> {
    HidPage_210_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            GraphicViewPortClass::construct_1(
                &raw mut __v,
                (&raw mut (*HiddenPage_207_get_mut())
                    as *mut GraphicBufferClass),
                0,
                0,
                1536,
                1536,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_210: std::sync::OnceLock<HidPage_210_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_210_get() -> &'static GraphicViewPortClass {
    &HidPage_210.get_or_init(|| unsafe { __static_init_HidPage_210() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_210_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HidPage_210.get_or_init(|| unsafe { __static_init_HidPage_210() });
    &mut (*(cell as *const HidPage_210_SyncCell<GraphicViewPortClass> as *mut HidPage_210_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SysMemPage_211_SyncCell<T>(T);
impl<T> std::ops::Deref for SysMemPage_211_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SysMemPage_211_SyncCell<T> {}
unsafe impl<T> Send for SysMemPage_211_SyncCell<T> {}

unsafe fn __static_init_SysMemPage_211() -> SysMemPage_211_SyncCell<GraphicBufferClass> {
    SysMemPage_211_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            GraphicBufferClass::construct_1(&raw mut __v, 768, 200, std::ptr::null_mut());
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SysMemPage_211: std::sync::OnceLock<SysMemPage_211_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_211_get() -> &'static GraphicBufferClass {
    &SysMemPage_211.get_or_init(|| unsafe { __static_init_SysMemPage_211() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SysMemPage_211_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SysMemPage_211.get_or_init(|| unsafe { __static_init_SysMemPage_211() });
    &mut (*(cell as *const SysMemPage_211_SyncCell<GraphicBufferClass> as *mut SysMemPage_211_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundOn_212_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundOn_212_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundOn_212_SyncCell<T> {}
unsafe impl<T> Send for SoundOn_212_SyncCell<T> {}

unsafe fn __static_init_SoundOn_212() -> SoundOn_212_SyncCell<i32> {
    SoundOn_212_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static SoundOn_212: std::sync::OnceLock<SoundOn_212_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundOn_212_get() -> &'static i32 {
    &SoundOn_212.get_or_init(|| unsafe { __static_init_SoundOn_212() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundOn_212_get_mut() -> &'static mut i32 {
    let cell = SoundOn_212.get_or_init(|| unsafe { __static_init_SoundOn_212() });
    &mut (*(cell as *const SoundOn_212_SyncCell<i32> as *mut SoundOn_212_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FrameTimer_213_SyncCell<T>(T);
impl<T> std::ops::Deref for FrameTimer_213_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FrameTimer_213_SyncCell<T> {}
unsafe impl<T> Send for FrameTimer_213_SyncCell<T> {}

unsafe fn __static_init_FrameTimer_213() -> FrameTimer_213_SyncCell<CountDownTimerClass> {
    FrameTimer_213_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct(
                &raw mut __v,
                BaseTimerEnum_BT_SYSTEM,
                0_i64,
                (false as i32),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FrameTimer_213: std::sync::OnceLock<FrameTimer_213_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FrameTimer_213_get() -> &'static CountDownTimerClass {
    &FrameTimer_213.get_or_init(|| unsafe { __static_init_FrameTimer_213() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FrameTimer_213_get_mut() -> &'static mut CountDownTimerClass {
    let cell = FrameTimer_213.get_or_init(|| unsafe { __static_init_FrameTimer_213() });
    &mut (*(cell as *const FrameTimer_213_SyncCell<CountDownTimerClass> as *mut FrameTimer_213_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugTimer_214_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugTimer_214_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugTimer_214_SyncCell<T> {}
unsafe impl<T> Send for DebugTimer_214_SyncCell<T> {}

unsafe fn __static_init_DebugTimer_214() -> DebugTimer_214_SyncCell<CountDownTimerClass> {
    DebugTimer_214_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct(
                &raw mut __v,
                BaseTimerEnum_BT_SYSTEM,
                0_i64,
                (false as i32),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DebugTimer_214: std::sync::OnceLock<DebugTimer_214_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugTimer_214_get() -> &'static CountDownTimerClass {
    &DebugTimer_214.get_or_init(|| unsafe { __static_init_DebugTimer_214() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugTimer_214_get_mut() -> &'static mut CountDownTimerClass {
    let cell = DebugTimer_214.get_or_init(|| unsafe { __static_init_DebugTimer_214() });
    &mut (*(cell as *const DebugTimer_214_SyncCell<CountDownTimerClass> as *mut DebugTimer_214_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDownTimer_215_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDownTimer_215_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDownTimer_215_SyncCell<T> {}
unsafe impl<T> Send for CountDownTimer_215_SyncCell<T> {}

unsafe fn __static_init_CountDownTimer_215() -> CountDownTimer_215_SyncCell<CountDownTimerClass> {
    CountDownTimer_215_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct(
                &raw mut __v,
                BaseTimerEnum_BT_SYSTEM,
                0_i64,
                (false as i32),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CountDownTimer_215: std::sync::OnceLock<CountDownTimer_215_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_215_get() -> &'static CountDownTimerClass {
    &CountDownTimer_215.get_or_init(|| unsafe { __static_init_CountDownTimer_215() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_215_get_mut() -> &'static mut CountDownTimerClass {
    let cell = CountDownTimer_215.get_or_init(|| unsafe { __static_init_CountDownTimer_215() });
    &mut (*(cell as *const CountDownTimer_215_SyncCell<CountDownTimerClass> as *mut CountDownTimer_215_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewConfig_216_SyncCell<T>(T);
impl<T> std::ops::Deref for NewConfig_216_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewConfig_216_SyncCell<T> {}
unsafe impl<T> Send for NewConfig_216_SyncCell<T> {}

unsafe fn __static_init_NewConfig_216() -> NewConfig_216_SyncCell<NewConfigType> {
    NewConfig_216_SyncCell(unsafe {  <NewConfigType>::default() 
    })
}

/// The static, initialised exactly once.
pub static NewConfig_216: std::sync::OnceLock<NewConfig_216_SyncCell<NewConfigType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_216_get() -> &'static NewConfigType {
    &NewConfig_216.get_or_init(|| unsafe { __static_init_NewConfig_216() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewConfig_216_get_mut() -> &'static mut NewConfigType {
    let cell = NewConfig_216.get_or_init(|| unsafe { __static_init_NewConfig_216() });
    &mut (*(cell as *const NewConfig_216_SyncCell<NewConfigType> as *mut NewConfig_216_SyncCell<NewConfigType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProcessTimer_217_SyncCell<T>(T);
impl<T> std::ops::Deref for ProcessTimer_217_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProcessTimer_217_SyncCell<T> {}
unsafe impl<T> Send for ProcessTimer_217_SyncCell<T> {}

unsafe fn __static_init_ProcessTimer_217() -> ProcessTimer_217_SyncCell<TimerClass> {
    ProcessTimer_217_SyncCell(unsafe { 
        {
            let mut __v: TimerClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static ProcessTimer_217: std::sync::OnceLock<ProcessTimer_217_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProcessTimer_217_get() -> &'static TimerClass {
    &ProcessTimer_217.get_or_init(|| unsafe { __static_init_ProcessTimer_217() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProcessTimer_217_get_mut() -> &'static mut TimerClass {
    let cell = ProcessTimer_217.get_or_init(|| unsafe { __static_init_ProcessTimer_217() });
    &mut (*(cell as *const ProcessTimer_217_SyncCell<TimerClass> as *mut ProcessTimer_217_SyncCell<TimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProcessTicks_218_SyncCell<T>(T);
impl<T> std::ops::Deref for ProcessTicks_218_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProcessTicks_218_SyncCell<T> {}
unsafe impl<T> Send for ProcessTicks_218_SyncCell<T> {}

unsafe fn __static_init_ProcessTicks_218() -> ProcessTicks_218_SyncCell<i32> {
    ProcessTicks_218_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ProcessTicks_218: std::sync::OnceLock<ProcessTicks_218_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProcessTicks_218_get() -> &'static i32 {
    &ProcessTicks_218.get_or_init(|| unsafe { __static_init_ProcessTicks_218() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProcessTicks_218_get_mut() -> &'static mut i32 {
    let cell = ProcessTicks_218.get_or_init(|| unsafe { __static_init_ProcessTicks_218() });
    &mut (*(cell as *const ProcessTicks_218_SyncCell<i32> as *mut ProcessTicks_218_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ProcessFrames_219_SyncCell<T>(T);
impl<T> std::ops::Deref for ProcessFrames_219_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ProcessFrames_219_SyncCell<T> {}
unsafe impl<T> Send for ProcessFrames_219_SyncCell<T> {}

unsafe fn __static_init_ProcessFrames_219() -> ProcessFrames_219_SyncCell<i32> {
    ProcessFrames_219_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ProcessFrames_219: std::sync::OnceLock<ProcessFrames_219_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ProcessFrames_219_get() -> &'static i32 {
    &ProcessFrames_219.get_or_init(|| unsafe { __static_init_ProcessFrames_219() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ProcessFrames_219_get_mut() -> &'static mut i32 {
    let cell = ProcessFrames_219.get_or_init(|| unsafe { __static_init_ProcessFrames_219() });
    &mut (*(cell as *const ProcessFrames_219_SyncCell<i32> as *mut ProcessFrames_219_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialDialog_220_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialDialog_220_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialDialog_220_SyncCell<T> {}
unsafe impl<T> Send for SpecialDialog_220_SyncCell<T> {}

unsafe fn __static_init_SpecialDialog_220() -> SpecialDialog_220_SyncCell<SpecialDialogType> {
    SpecialDialog_220_SyncCell(unsafe {  SpecialDialogType_SDLG_NONE 
    })
}

/// The static, initialised exactly once.
pub static SpecialDialog_220: std::sync::OnceLock<SpecialDialog_220_SyncCell<SpecialDialogType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialDialog_220_get() -> &'static SpecialDialogType {
    &SpecialDialog_220.get_or_init(|| unsafe { __static_init_SpecialDialog_220() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialDialog_220_get_mut() -> &'static mut SpecialDialogType {
    let cell = SpecialDialog_220.get_or_init(|| unsafe { __static_init_SpecialDialog_220() });
    &mut (*(cell as *const SpecialDialog_220_SyncCell<SpecialDialogType> as *mut SpecialDialog_220_SyncCell<SpecialDialogType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Games_221_SyncCell<T>(T);
impl<T> std::ops::Deref for Games_221_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Games_221_SyncCell<T> {}
unsafe impl<T> Send for Games_221_SyncCell<T> {}

unsafe fn __static_init_Games_221() -> Games_221_SyncCell<DynamicVectorClass_NodeNameType_ptr_> {
    Games_221_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Games_221: std::sync::OnceLock<Games_221_SyncCell<DynamicVectorClass_NodeNameType_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Games_221_get() -> &'static DynamicVectorClass_NodeNameType_ptr_ {
    &Games_221.get_or_init(|| unsafe { __static_init_Games_221() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Games_221_get_mut() -> &'static mut DynamicVectorClass_NodeNameType_ptr_ {
    let cell = Games_221.get_or_init(|| unsafe { __static_init_Games_221() });
    &mut (*(cell as *const Games_221_SyncCell<DynamicVectorClass_NodeNameType_ptr_> as *mut Games_221_SyncCell<DynamicVectorClass_NodeNameType_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Players_222_SyncCell<T>(T);
impl<T> std::ops::Deref for Players_222_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Players_222_SyncCell<T> {}
unsafe impl<T> Send for Players_222_SyncCell<T> {}

unsafe fn __static_init_Players_222() -> Players_222_SyncCell<DynamicVectorClass_NodeNameType_ptr_> {
    Players_222_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Players_222: std::sync::OnceLock<Players_222_SyncCell<DynamicVectorClass_NodeNameType_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Players_222_get() -> &'static DynamicVectorClass_NodeNameType_ptr_ {
    &Players_222.get_or_init(|| unsafe { __static_init_Players_222() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Players_222_get_mut() -> &'static mut DynamicVectorClass_NodeNameType_ptr_ {
    let cell = Players_222.get_or_init(|| unsafe { __static_init_Players_222() });
    &mut (*(cell as *const Players_222_SyncCell<DynamicVectorClass_NodeNameType_ptr_> as *mut Players_222_SyncCell<DynamicVectorClass_NodeNameType_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugFname_223_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugFname_223_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugFname_223_SyncCell<T> {}
unsafe impl<T> Send for DebugFname_223_SyncCell<T> {}

unsafe fn __static_init_DebugFname_223() -> DebugFname_223_SyncCell<*mut c_char> {
    DebugFname_223_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static DebugFname_223: std::sync::OnceLock<DebugFname_223_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugFname_223_get() -> &'static *mut c_char {
    &DebugFname_223.get_or_init(|| unsafe { __static_init_DebugFname_223() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugFname_223_get_mut() -> &'static mut *mut c_char {
    let cell = DebugFname_223.get_or_init(|| unsafe { __static_init_DebugFname_223() });
    &mut (*(cell as *const DebugFname_223_SyncCell<*mut c_char> as *mut DebugFname_223_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugLine_224_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugLine_224_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugLine_224_SyncCell<T> {}
unsafe impl<T> Send for DebugLine_224_SyncCell<T> {}

unsafe fn __static_init_DebugLine_224() -> DebugLine_224_SyncCell<i32> {
    DebugLine_224_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static DebugLine_224: std::sync::OnceLock<DebugLine_224_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugLine_224_get() -> &'static i32 {
    &DebugLine_224.get_or_init(|| unsafe { __static_init_DebugLine_224() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugLine_224_get_mut() -> &'static mut i32 {
    let cell = DebugLine_224.get_or_init(|| unsafe { __static_init_DebugLine_224() });
    &mut (*(cell as *const DebugLine_224_SyncCell<i32> as *mut DebugLine_224_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_225_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_225_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_225_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_225_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_225() -> RequiredCD_225_SyncCell<i32> {
    RequiredCD_225_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_225: std::sync::OnceLock<RequiredCD_225_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_225_get() -> &'static i32 {
    &RequiredCD_225.get_or_init(|| unsafe { __static_init_RequiredCD_225() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_225_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_225.get_or_init(|| unsafe { __static_init_RequiredCD_225() });
    &mut (*(cell as *const RequiredCD_225_SyncCell<i32> as *mut RequiredCD_225_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MouseInstalled_226_SyncCell<T>(T);
impl<T> std::ops::Deref for MouseInstalled_226_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MouseInstalled_226_SyncCell<T> {}
unsafe impl<T> Send for MouseInstalled_226_SyncCell<T> {}

unsafe fn __static_init_MouseInstalled_226() -> MouseInstalled_226_SyncCell<i32> {
    MouseInstalled_226_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MouseInstalled_226: std::sync::OnceLock<MouseInstalled_226_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_226_get() -> &'static i32 {
    &MouseInstalled_226.get_or_init(|| unsafe { __static_init_MouseInstalled_226() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MouseInstalled_226_get_mut() -> &'static mut i32 {
    let cell = MouseInstalled_226.get_or_init(|| unsafe { __static_init_MouseInstalled_226() });
    &mut (*(cell as *const MouseInstalled_226_SyncCell<i32> as *mut MouseInstalled_226_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AreThingiesEnabled_227_SyncCell<T>(T);
impl<T> std::ops::Deref for AreThingiesEnabled_227_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AreThingiesEnabled_227_SyncCell<T> {}
unsafe impl<T> Send for AreThingiesEnabled_227_SyncCell<T> {}

unsafe fn __static_init_AreThingiesEnabled_227() -> AreThingiesEnabled_227_SyncCell<i32> {
    AreThingiesEnabled_227_SyncCell(unsafe {  (false as i32) 
    })
}

/// The static, initialised exactly once.
pub static AreThingiesEnabled_227: std::sync::OnceLock<AreThingiesEnabled_227_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AreThingiesEnabled_227_get() -> &'static i32 {
    &AreThingiesEnabled_227.get_or_init(|| unsafe { __static_init_AreThingiesEnabled_227() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AreThingiesEnabled_227_get_mut() -> &'static mut i32 {
    let cell = AreThingiesEnabled_227.get_or_init(|| unsafe { __static_init_AreThingiesEnabled_227() });
    &mut (*(cell as *const AreThingiesEnabled_227_SyncCell<i32> as *mut AreThingiesEnabled_227_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowsTimer_228_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowsTimer_228_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowsTimer_228_SyncCell<T> {}
unsafe impl<T> Send for WindowsTimer_228_SyncCell<T> {}

unsafe fn __static_init_WindowsTimer_228() -> WindowsTimer_228_SyncCell<*mut WinTimerClass> {
    WindowsTimer_228_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WindowsTimer_228: std::sync::OnceLock<WindowsTimer_228_SyncCell<*mut WinTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_228_get() -> &'static *mut WinTimerClass {
    &WindowsTimer_228.get_or_init(|| unsafe { __static_init_WindowsTimer_228() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_228_get_mut() -> &'static mut *mut WinTimerClass {
    let cell = WindowsTimer_228.get_or_init(|| unsafe { __static_init_WindowsTimer_228() });
    &mut (*(cell as *const WindowsTimer_228_SyncCell<*mut WinTimerClass> as *mut WindowsTimer_228_SyncCell<*mut WinTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Argv_229_SyncCell<T>(T);
impl<T> std::ops::Deref for Argv_229_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Argv_229_SyncCell<T> {}
unsafe impl<T> Send for Argv_229_SyncCell<T> {}

unsafe fn __static_init_Argv_229() -> Argv_229_SyncCell<[*mut c_char; 20]> {
    Argv_229_SyncCell(unsafe {  [std::ptr::null_mut(); 20] 
    })
}

/// The static, initialised exactly once.
pub static Argv_229: std::sync::OnceLock<Argv_229_SyncCell<[*mut c_char; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Argv_229_get() -> &'static [*mut c_char; 20] {
    &Argv_229.get_or_init(|| unsafe { __static_init_Argv_229() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Argv_229_get_mut() -> &'static mut [*mut c_char; 20] {
    let cell = Argv_229.get_or_init(|| unsafe { __static_init_Argv_229() });
    &mut (*(cell as *const Argv_229_SyncCell<[*mut c_char; 20]> as *mut Argv_229_SyncCell<[*mut c_char; 20]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Argc_230_SyncCell<T>(T);
impl<T> std::ops::Deref for Argc_230_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Argc_230_SyncCell<T> {}
unsafe impl<T> Send for Argc_230_SyncCell<T> {}

unsafe fn __static_init_Argc_230() -> Argc_230_SyncCell<i32> {
    Argc_230_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Argc_230: std::sync::OnceLock<Argc_230_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Argc_230_get() -> &'static i32 {
    &Argc_230.get_or_init(|| unsafe { __static_init_Argc_230() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Argc_230_get_mut() -> &'static mut i32 {
    let cell = Argc_230.get_or_init(|| unsafe { __static_init_Argc_230() });
    &mut (*(cell as *const Argc_230_SyncCell<i32> as *mut Argc_230_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Kbd_231_SyncCell<T>(T);
impl<T> std::ops::Deref for Kbd_231_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Kbd_231_SyncCell<T> {}
unsafe impl<T> Send for Kbd_231_SyncCell<T> {}

unsafe fn __static_init_Kbd_231() -> Kbd_231_SyncCell<WWKeyboardClass> {
    Kbd_231_SyncCell(unsafe { 
        {
            let mut __v: WWKeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Kbd_231: std::sync::OnceLock<Kbd_231_SyncCell<WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Kbd_231_get() -> &'static WWKeyboardClass {
    &Kbd_231.get_or_init(|| unsafe { __static_init_Kbd_231() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Kbd_231_get_mut() -> &'static mut WWKeyboardClass {
    let cell = Kbd_231.get_or_init(|| unsafe { __static_init_Kbd_231() });
    &mut (*(cell as *const Kbd_231_SyncCell<WWKeyboardClass> as *mut Kbd_231_SyncCell<WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenWidth_232_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenWidth_232_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenWidth_232_SyncCell<T> {}
unsafe impl<T> Send for ScreenWidth_232_SyncCell<T> {}

unsafe fn __static_init_ScreenWidth_232() -> ScreenWidth_232_SyncCell<i32> {
    ScreenWidth_232_SyncCell(unsafe {  1536 
    })
}

/// The static, initialised exactly once.
pub static ScreenWidth_232: std::sync::OnceLock<ScreenWidth_232_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_232_get() -> &'static i32 {
    &ScreenWidth_232.get_or_init(|| unsafe { __static_init_ScreenWidth_232() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenWidth_232_get_mut() -> &'static mut i32 {
    let cell = ScreenWidth_232.get_or_init(|| unsafe { __static_init_ScreenWidth_232() });
    &mut (*(cell as *const ScreenWidth_232_SyncCell<i32> as *mut ScreenWidth_232_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenHeight_233_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenHeight_233_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenHeight_233_SyncCell<T> {}
unsafe impl<T> Send for ScreenHeight_233_SyncCell<T> {}

unsafe fn __static_init_ScreenHeight_233() -> ScreenHeight_233_SyncCell<i32> {
    ScreenHeight_233_SyncCell(unsafe {  1536 
    })
}

/// The static, initialised exactly once.
pub static ScreenHeight_233: std::sync::OnceLock<ScreenHeight_233_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_233_get() -> &'static i32 {
    &ScreenHeight_233.get_or_init(|| unsafe { __static_init_ScreenHeight_233() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenHeight_233_get_mut() -> &'static mut i32 {
    let cell = ScreenHeight_233.get_or_init(|| unsafe { __static_init_ScreenHeight_233() });
    &mut (*(cell as *const ScreenHeight_233_SyncCell<i32> as *mut ScreenHeight_233_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_234_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_234_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_234_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_234_SyncCell<T> {}

unsafe fn __static_init_WWMouse_234() -> WWMouse_234_SyncCell<*mut WWMouseClass> {
    WWMouse_234_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WWMouse_234: std::sync::OnceLock<WWMouse_234_SyncCell<*mut WWMouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_234_get() -> &'static *mut WWMouseClass {
    &WWMouse_234.get_or_init(|| unsafe { __static_init_WWMouse_234() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_234_get_mut() -> &'static mut *mut WWMouseClass {
    let cell = WWMouse_234.get_or_init(|| unsafe { __static_init_WWMouse_234() });
    &mut (*(cell as *const WWMouse_234_SyncCell<*mut WWMouseClass> as *mut WWMouse_234_SyncCell<*mut WWMouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct hInstance_235_SyncCell<T>(T);
impl<T> std::ops::Deref for hInstance_235_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for hInstance_235_SyncCell<T> {}
unsafe impl<T> Send for hInstance_235_SyncCell<T> {}

unsafe fn __static_init_hInstance_235() -> hInstance_235_SyncCell<*mut c_void> {
    hInstance_235_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static hInstance_235: std::sync::OnceLock<hInstance_235_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn hInstance_235_get() -> &'static *mut c_void {
    &hInstance_235.get_or_init(|| unsafe { __static_init_hInstance_235() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn hInstance_235_get_mut() -> &'static mut *mut c_void {
    let cell = hInstance_235.get_or_init(|| unsafe { __static_init_hInstance_235() });
    &mut (*(cell as *const hInstance_235_SyncCell<*mut c_void> as *mut hInstance_235_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllDone_236_SyncCell<T>(T);
impl<T> std::ops::Deref for AllDone_236_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllDone_236_SyncCell<T> {}
unsafe impl<T> Send for AllDone_236_SyncCell<T> {}

unsafe fn __static_init_AllDone_236() -> AllDone_236_SyncCell<i32> {
    AllDone_236_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static AllDone_236: std::sync::OnceLock<AllDone_236_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllDone_236_get() -> &'static i32 {
    &AllDone_236.get_or_init(|| unsafe { __static_init_AllDone_236() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllDone_236_get_mut() -> &'static mut i32 {
    let cell = AllDone_236.get_or_init(|| unsafe { __static_init_AllDone_236() });
    &mut (*(cell as *const AllDone_236_SyncCell<i32> as *mut AllDone_236_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InMovie_237_SyncCell<T>(T);
impl<T> std::ops::Deref for InMovie_237_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InMovie_237_SyncCell<T> {}
unsafe impl<T> Send for InMovie_237_SyncCell<T> {}

unsafe fn __static_init_InMovie_237() -> InMovie_237_SyncCell<i32> {
    InMovie_237_SyncCell(unsafe {  (false as i32) 
    })
}

/// The static, initialised exactly once.
pub static InMovie_237: std::sync::OnceLock<InMovie_237_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InMovie_237_get() -> &'static i32 {
    &InMovie_237.get_or_init(|| unsafe { __static_init_InMovie_237() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InMovie_237_get_mut() -> &'static mut i32 {
    let cell = InMovie_237.get_or_init(|| unsafe { __static_init_InMovie_237() });
    &mut (*(cell as *const InMovie_237_SyncCell<i32> as *mut InMovie_237_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MMXAvailable_238_SyncCell<T>(T);
impl<T> std::ops::Deref for MMXAvailable_238_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MMXAvailable_238_SyncCell<T> {}
unsafe impl<T> Send for MMXAvailable_238_SyncCell<T> {}

unsafe fn __static_init_MMXAvailable_238() -> MMXAvailable_238_SyncCell<bool> {
    MMXAvailable_238_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static MMXAvailable_238: std::sync::OnceLock<MMXAvailable_238_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_238_get() -> &'static bool {
    &MMXAvailable_238.get_or_init(|| unsafe { __static_init_MMXAvailable_238() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MMXAvailable_238_get_mut() -> &'static mut bool {
    let cell = MMXAvailable_238.get_or_init(|| unsafe { __static_init_MMXAvailable_238() });
    &mut (*(cell as *const MMXAvailable_238_SyncCell<bool> as *mut MMXAvailable_238_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameStatisticsPacketSent_239_SyncCell<T>(T);
impl<T> std::ops::Deref for GameStatisticsPacketSent_239_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameStatisticsPacketSent_239_SyncCell<T> {}
unsafe impl<T> Send for GameStatisticsPacketSent_239_SyncCell<T> {}

unsafe fn __static_init_GameStatisticsPacketSent_239() -> GameStatisticsPacketSent_239_SyncCell<bool> {
    GameStatisticsPacketSent_239_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameStatisticsPacketSent_239: std::sync::OnceLock<GameStatisticsPacketSent_239_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_239_get() -> &'static bool {
    &GameStatisticsPacketSent_239.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_239() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_239_get_mut() -> &'static mut bool {
    let cell = GameStatisticsPacketSent_239.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_239() });
    &mut (*(cell as *const GameStatisticsPacketSent_239_SyncCell<bool> as *mut GameStatisticsPacketSent_239_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ConnectionLost_240_SyncCell<T>(T);
impl<T> std::ops::Deref for ConnectionLost_240_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ConnectionLost_240_SyncCell<T> {}
unsafe impl<T> Send for ConnectionLost_240_SyncCell<T> {}

unsafe fn __static_init_ConnectionLost_240() -> ConnectionLost_240_SyncCell<bool> {
    ConnectionLost_240_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ConnectionLost_240: std::sync::OnceLock<ConnectionLost_240_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ConnectionLost_240_get() -> &'static bool {
    &ConnectionLost_240.get_or_init(|| unsafe { __static_init_ConnectionLost_240() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ConnectionLost_240_get_mut() -> &'static mut bool {
    let cell = ConnectionLost_240.get_or_init(|| unsafe { __static_init_ConnectionLost_240() });
    &mut (*(cell as *const ConnectionLost_240_SyncCell<bool> as *mut ConnectionLost_240_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_241_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_241_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_241_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_241_SyncCell<T> {}

unsafe fn __static_init_LastTheater_241() -> LastTheater_241_SyncCell<TheaterType> {
    LastTheater_241_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_241: std::sync::OnceLock<LastTheater_241_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_241_get() -> &'static TheaterType {
    &LastTheater_241.get_or_init(|| unsafe { __static_init_LastTheater_241() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_241_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_241.get_or_init(|| unsafe { __static_init_LastTheater_241() });
    &mut (*(cell as *const LastTheater_241_SyncCell<TheaterType> as *mut LastTheater_241_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_242_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_242_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_242_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_242_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_242() -> RunningAsDLL_242_SyncCell<bool> {
    RunningAsDLL_242_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_242: std::sync::OnceLock<RunningAsDLL_242_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_242_get() -> &'static bool {
    &RunningAsDLL_242.get_or_init(|| unsafe { __static_init_RunningAsDLL_242() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_242_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_242.get_or_init(|| unsafe { __static_init_RunningAsDLL_242() });
    &mut (*(cell as *const RunningAsDLL_242_SyncCell<bool> as *mut RunningAsDLL_242_SyncCell<bool>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Debug_Quiet_2_get();
    *Debug_Cheat_3_get();
    *Debug_Remap_4_get();
    *Debug_Icon_5_get();
    *Debug_Flag_6_get();
    *Debug_Lose_7_get();
    *Debug_Win_8_get();
    *Debug_Map_9_get();
    *Debug_Passable_10_get();
    *Debug_Unshroud_11_get();
    *Debug_Threat_12_get();
    *Debug_Find_Path_13_get();
    *Debug_Check_Map_14_get();
    *Debug_Playtest_15_get();
    *In_Debugger_16_get();
    *Debug_Heap_Dump_17_get();
    *Debug_Smart_Print_18_get();
    *Debug_Trap_Check_Heap_19_get();
    *Debug_Instant_Build_20_get();
    *Debug_Force_Crash_21_get();
    *Units_22_get();
    *Factories_23_get();
    *Terrains_24_get();
    *Templates_25_get();
    *Smudges_26_get();
    *Overlays_27_get();
    *Infantry_28_get();
    *Bullets_29_get();
    *Buildings_30_get();
    *Anims_31_get();
    *Aircraft_32_get();
    *Triggers_33_get();
    *TeamTypes_34_get();
    *Teams_35_get();
    *Houses_36_get();
    *IsV107_37_get();
    *OverridePath_38_get();
    *CurrentObject_39_get();
    *VersionText_40_get();
    *PreserveVQAScreen_41_get();
    *BreakoutAllowed_42_get();
    *Brokeout_43_get();
    *SlowPalette_44_get();
    *IntroMovie_45_get();
    *BriefMovie_46_get();
    *WinMovie_47_get();
    *WinMovie2_48_get();
    *WinMovie3_49_get();
    *WinMovie4_50_get();
    *LoseMovie_51_get();
    *ActionMovie_52_get();
    *MovieThemeName_53_get();
    *BriefingText_54_get();
    *TransitTheme_55_get();
    *Views_56_get();
    *SpeakQueue_57_get();
    *ScoresPresent_58_get();
    *AllowVoice_59_get();
    *CrateCount_60_get();
    *CrateTimer_61_get();
    *CrateMaker_62_get();
    *Frame_63_get();
    *PlayerWins_64_get();
    *PlayerLoses_65_get();
    *PlayerRestarts_66_get();
    *PlayerAborts_67_get();
    *SpeechBuffer_68_get();
    *SpareTicks_69_get();
    *EndCountDown_70_get();
    *SabotagedType_71_get();
    *TempleIoned_72_get();
    *MonoArray_73_get();
    *MonoPage_74_get();
    *GameInFocus_75_get();
    *TheaterData_76_get();
    *TheaterIcons_77_get();
    *LowTheaterData_78_get();
    *MoviesMix_79_get();
    *GeneralMix_80_get();
    *ScoreMix_81_get();
    *Options_82_get();
    *Logic_83_get();
    *Theme_84_get();
    *Map_85_get();
    *Score_86_get();
    *CreditDisplay_87_get();
    *TutorFlags_88_get();
    *Special_89_get();
    *Rule_90_get();
    *Whom_91_get();
    *Scenario_92_get();
    *ScenPlayer_93_get();
    *ScenDir_94_get();
    *ScenVar_95_get();
    *ScenarioName_96_get();
    *CarryOverMoney_97_get();
    *CarryOverPercent_98_get();
    *CarryOverCap_99_get();
    *ScenarioInit_100_get();
    *SpecialFlag_101_get();
    *BuildLevel_102_get();
    *ScenarioCRC_103_get();
    *SystemStrings_104_get();
    *GameActive_105_get();
    *LParam_106_get();
    *Green12FontPtr_107_get();
    *Green12GradFontPtr_108_get();
    *MapFontPtr_109_get();
    *Font3Ptr_110_get();
    *Font6Ptr_111_get();
    *Font8Ptr_112_get();
    *FontLEDPtr_113_get();
    *VCRFontPtr_114_get();
    *ScoreFontPtr_115_get();
    *GradFont6Ptr_116_get();
    *PlayerPtr_117_get();
    *GamePalette_118_get();
    *BlackPalette_119_get();
    *WhitePalette_120_get();
    *OriginalPalette_121_get();
    *Palette_122_get();
    *OutList_123_get();
    *DoList_124_get();
    *CellTriggers_125_get();
    *HouseTriggers_126_get();
    *Waypoint_127_get();
    *Base_128_get();
    *GameToPlay_129_get();
    *CommProtocol_130_get();
    *RecordFile_131_get();
    *RecordGame_132_get();
    *SuperRecord_133_get();
    *PlaybackGame_134_get();
    *AllowAttract_135_get();
    *ModemGameToPlay_136_get();
    *ScenarioIdx_137_get();
    *ColorUsed_138_get();
    *MPlayerName_139_get();
    *MPlayerGColors_140_get();
    *MPlayerTColors_141_get();
    *MPlayerDescriptions_142_get();
    *MPlayerScenarios_143_get();
    *MPlayerFilenum_144_get();
    *MPlayerMax_145_get();
    *MPlayerPrefColor_146_get();
    *MPlayerColorIdx_147_get();
    *MPlayerHouse_148_get();
    *MPlayerLocalID_149_get();
    *MPlayerCount_150_get();
    *MPlayerBases_151_get();
    *MPlayerCredits_152_get();
    *MPlayerTiberium_153_get();
    *MPlayerGoodies_154_get();
    *MPlayerGhosts_155_get();
    *MPlayerSolo_156_get();
    *MPlayerUnitCount_157_get();
    *MPlayerCountMin_158_get();
    *MPlayerCountMax_159_get();
    *MPlayerMaxAhead_160_get();
    *FrameSendRate_161_get();
    *MPlayerID_162_get();
    *MPlayerHouses_163_get();
    *MPlayerNames_164_get();
    *Messages_165_get();
    *MessageAddress_166_get();
    *LastMessage_167_get();
    *MPlayerBlitz_168_get();
    *MPlayerObiWan_169_get();
    *MPlayerScore_170_get();
    *MPlayerGamesPlayed_171_get();
    *MPlayerNumScores_172_get();
    *MPlayerWinner_173_get();
    *MPlayerCurGame_174_get();
    *TheirProcessTime_175_get();
    *DesiredFrameRate_176_get();
    *GlobalPacketNames_177_get();
    *SerialPacketNames_178_get();
    *TrapFrame_179_get();
    *TrapObjType_180_get();
    *TrapObject_181_get();
    *TrapCoord_182_get();
    *TrapThis_183_get();
    *TrapCell_184_get();
    *TrapCheckHeap_185_get();
    *Ipx_186_get();
    *NewMaxAheadFrame1_187_get();
    *NewMaxAheadFrame2_188_get();
    *IsBridge_189_get();
    *BridgeNet_190_get();
    *NetStealth_191_get();
    *NetProtect_192_get();
    *NetOpen_193_get();
    *MPlayerGameName_194_get();
    *GPacket_195_get();
    *GPacketlen_196_get();
    *GAddress_197_get();
    *GProductID_198_get();
    *MetaPacket_199_get();
    *MetaSize_200_get();
    *Seed_201_get();
    *RandSeedPtr_202_get();
    *CustomSeed_203_get();
    *WindowList_204_get();
    *MenuList_205_get();
    *VisiblePage_206_get();
    *HiddenPage_207_get();
    *SeenBuff_208_get();
    *ModeXBuff_209_get();
    *HidPage_210_get();
    *SysMemPage_211_get();
    *SoundOn_212_get();
    *FrameTimer_213_get();
    *DebugTimer_214_get();
    *CountDownTimer_215_get();
    *NewConfig_216_get();
    *ProcessTimer_217_get();
    *ProcessTicks_218_get();
    *ProcessFrames_219_get();
    *SpecialDialog_220_get();
    *Games_221_get();
    *Players_222_get();
    *DebugFname_223_get();
    *DebugLine_224_get();
    *RequiredCD_225_get();
    *MouseInstalled_226_get();
    *AreThingiesEnabled_227_get();
    *WindowsTimer_228_get();
    *Argv_229_get();
    *Argc_230_get();
    *Kbd_231_get();
    *ScreenWidth_232_get();
    *ScreenHeight_233_get();
    *WWMouse_234_get();
    *hInstance_235_get();
    *AllDone_236_get();
    *InMovie_237_get();
    *MMXAvailable_238_get();
    *GameStatisticsPacketSent_239_get();
    *ConnectionLost_240_get();
    *LastTheater_241_get();
    *RunningAsDLL_242_get();
}
