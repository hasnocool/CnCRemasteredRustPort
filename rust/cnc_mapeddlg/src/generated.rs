use std::ffi::{c_char, c_void};
pub unsafe fn XY_Cell(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Coord_X(mut coord: i64) -> i16 {
    return ((((coord) & (65535_i64)) as i16) as i16);
}
pub unsafe fn Coord_Y(mut coord: i64) -> i16 {
    return (((((coord) >> (16)) & (65535_i64)) as i16) as i16);
}
pub unsafe fn Coord_XCell(mut coord: i64) -> i32 {
    return (((((unsafe { Coord_X(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell(mut coord: i64) -> i32 {
    return (((((unsafe { Coord_Y(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell(mut coord: i64) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell(coord) });
        let _y: i32 = (unsafe { Coord_YCell(coord) });
        XY_Cell(_x, _y)
    });
}
pub unsafe fn XY_Coord(mut x: i16, mut y: i16) -> i64 {
    return (((((y as u16) as i64) << (16)) | ((x as u16) as i64)) as i64);
}
pub unsafe fn Cell_Coord(mut cell: i32) -> i64 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X(cell) }) << (8)) + (128)) as i16);
        let _y: i16 = ((((unsafe { Cell_Y(cell) }) << (8)) + (128)) as i16);
        XY_Coord(_x, _y)
    });
}
pub type anon_10 = i32;
pub const anon_10_HOUSE_NONE: anon_10 = -1;
pub const anon_10_HOUSE_SPAIN: anon_10 = 0;
pub const anon_10_HOUSE_GREECE: anon_10 = 1;
pub const anon_10_HOUSE_USSR: anon_10 = 2;
pub const anon_10_HOUSE_ENGLAND: anon_10 = 3;
pub const anon_10_HOUSE_UKRAINE: anon_10 = 4;
pub const anon_10_HOUSE_GERMANY: anon_10 = 5;
pub const anon_10_HOUSE_FRANCE: anon_10 = 6;
pub const anon_10_HOUSE_TURKEY: anon_10 = 7;
pub const anon_10_HOUSE_GOOD: anon_10 = 8;
pub const anon_10_HOUSE_BAD: anon_10 = 9;
pub const anon_10_HOUSE_NEUTRAL: anon_10 = 10;
pub const anon_10_HOUSE_JP: anon_10 = 11;
pub const anon_10_HOUSE_MULTI1: anon_10 = 12;
pub const anon_10_HOUSE_MULTI2: anon_10 = 13;
pub const anon_10_HOUSE_COUNT: anon_10 = 14;
pub const anon_10_HOUSE_FIRST: anon_10 = 0;
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_SPAIN: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_GREECE: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_USSR: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 6;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type anon_11 = i32;
pub const anon_11_THEATER_NONE: anon_11 = -1;
pub const anon_11_THEATER_TEMPERATE: anon_11 = 0;
pub const anon_11_THEATER_SNOW: anon_11 = 1;
pub const anon_11_THEATER_INTERIOR: anon_11 = 2;
pub const anon_11_THEATER_COUNT: anon_11 = 3;
pub const anon_11_THEATER_FIRST: anon_11 = 0;
pub type anon_13 = u32;
pub const anon_13_VQ_FIRST: anon_13 = 0;
pub const anon_13_VQ_COUNT: anon_13 = 3;
pub type anon_15 = i32;
pub const anon_15_THEME_NONE: anon_15 = -1;
pub const anon_15_THEME_FIRST: anon_15 = 0;
pub const anon_15_THEME_1: anon_15 = 1;
pub const anon_15_THEME_2: anon_15 = 2;
pub const anon_15_THEME_COUNT: anon_15 = 3;
pub type anon_16 = u32;
pub const anon_16_SOURCE_FIRST: anon_16 = 0;
pub const anon_16_SOURCE_NORTH: anon_16 = 1;
pub const anon_16_SOURCE_SOUTH: anon_16 = 2;
pub const anon_16_SOURCE_WEST: anon_16 = 3;
pub type LandTypeEnum = u32;
pub const LandTypeEnum_LAND_CLEAR: LandTypeEnum = 0;
pub const LandTypeEnum_LAND_WATER: LandTypeEnum = 1;
pub const LandTypeEnum_LAND_TIBERIUM: LandTypeEnum = 2;
pub const LandTypeEnum_LAND_ROCK: LandTypeEnum = 3;
pub const LandTypeEnum_LAND_WALL: LandTypeEnum = 4;
pub const LandTypeEnum_LAND_BEACH: LandTypeEnum = 5;
pub const LandTypeEnum_LAND_ROUGH: LandTypeEnum = 6;
pub const LandTypeEnum_LAND_RIVER: LandTypeEnum = 7;
pub const LandTypeEnum_LAND_COUNT: LandTypeEnum = 8;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TheaterInfo {
    pub Name: [c_char; 32],
}
impl Default for TheaterInfo {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TheaterInfo = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RulesInfo {
    pub MaxIQ: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub IniName: [c_char; 32],
    pub House: i32,
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseStaticClass {
    pub InitialCredits: i32,
    pub TechLevel: i32,
    pub Edge: i32,
    pub MaxUnit: i32,
    pub MaxInfantry: i32,
    pub IQ: i32,
    pub Allies: i64,
}
impl Default for HouseStaticClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseStaticClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Idx: i32,
    pub Class: *const HouseTypeClass,
    pub IsHuman: bool,
    pub IsPlayerControl: bool,
    pub Allies: i64,
    pub RemapColor: i32,
    pub Control: HouseStaticClass,
}
impl HouseClass {
pub unsafe fn construct_1(this: *mut Self, mut house: i32) {
        (&raw mut (*this).Idx).write((house as i32));
        (&raw mut (*this).Class).write(
            (&mut (*HouseTypeTable_22_get_mut())
                [((house) + (1)) as usize] as *mut HouseTypeClass)
                .cast_const(),
        );
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).IsPlayerControl).write(false);
        (&raw mut (*this).Allies).write(0_i64);
        (&raw mut (*this).RemapColor).write(0);
        
        (*record_23_get_mut())
            .HouseCtorCalls
            .postfix_inc();
        (*record_23_get_mut()).LastHouseCtorIdx =
            (house as i32);
        (*HousePtrs_24_get_mut())[((house) + (1)) as usize] =
            this;
    }
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_23_get_mut())
            .HouseAsPointerCalls
            .postfix_inc();
        (*record_23_get_mut()).LastHouseArg = (house as i32);
        if ((house) < (anon_10_HOUSE_FIRST as i32)) || ((house) >= (anon_10_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (*HousePtrs_24_get_mut())
            [((house) + (1)) as usize];
    }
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
pub struct TriggerTypeClass {
    pub Idx: i32,
    pub IniName: [c_char; 32],
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCPtr_TriggerTypeClass_ {
    pub Ptr: *mut TriggerTypeClass,
}
impl CCPtr_TriggerTypeClass_ {
pub unsafe fn construct_1(this: *mut Self, mut p: *mut TriggerTypeClass) {
        (&raw mut (*this).Ptr).write(p);
    }
pub unsafe fn operator_deref(this: *const Self) -> *mut TriggerTypeClass {
        return &mut (*(*this).Ptr);
    }
pub unsafe fn to_pmutTriggerTypeClass(this: *const Self) -> *mut TriggerTypeClass {
        return (*this).Ptr;
    }
}
impl Default for CCPtr_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypesClass {
    pub Count_: i32,
    pub Items: [*mut TriggerTypeClass; 16],
}
impl TriggerTypesClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> CCPtr_TriggerTypeClass_ {
        return {
            let mut __v: CCPtr_TriggerTypeClass_ = std::mem::zeroed();
            CCPtr_TriggerTypeClass_::construct_1(&raw mut __v, (*this).Items[(index) as usize]);
            __v
        };
    }
}
impl Default for TriggerTypesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub Shadow: i32,
    pub Color: i32,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Idx: i32,
    pub OwnerHouse: i32,
}
impl ObjectClass {
    pub unsafe fn Owner(this: *const Self) -> i32 {
        return (*this).OwnerHouse;
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    pub Theater: u8,
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainClass {
    pub Idx: i32,
    pub Class: *mut TerrainTypeClass,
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
pub struct TemplateTypeClass {
    pub Theater: u8,
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BulletTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub TType: i32,
    pub TIcon: i32,
    pub IsWaypoint: i32,
    pub LandTypeVal: i32,
    pub Occupier: *mut ObjectClass,
    pub Terrain: *mut TerrainClass,
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        return (*this).Occupier;
    }
    pub unsafe fn Land_Type(this: *mut Self) -> i32 {
        return (*this).LandTypeVal;
    }
    pub unsafe fn Cell_Terrain(this: *mut Self) -> *mut TerrainClass {
        return (*this).Terrain;
    }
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
pub struct ScenarioClass {
    pub ScenarioName: [c_char; 64],
    pub Scenario: i32,
    pub Theater: i32,
    pub Description: [c_char; 44],
    pub IntroMovie: i32,
    pub BriefMovie: i32,
    pub ActionMovie: i32,
    pub WinMovie: i32,
    pub LoseMovie: i32,
    pub IsToInherit: bool,
    pub IsToCarryOver: bool,
    pub IsTanyaEvac: bool,
    pub IsEndOfGame: bool,
    pub IsInheritTimer: bool,
    pub IsNoSpyPlane: bool,
    pub IsSkipScore: bool,
    pub IsNoMapSel: bool,
    pub IsOneTimeOnly: bool,
    pub IsTruckCrate: bool,
    pub IsMoneyTiberium: bool,
    pub TransitTheme: i32,
    pub Waypoint: [i32; 100],
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NodeNameType_PlayerInfo {
    pub House: i32,
    pub Color: i32,
}
impl Default for NodeNameType_PlayerInfo {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType_PlayerInfo = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NodeNameType {
    pub Name: [c_char; 32],
    pub Player: NodeNameType_PlayerInfo,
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
pub struct PlayerListClass {
    pub Items: [*mut NodeNameType; 8],
    pub Count_: i32,
}
impl PlayerListClass {
    pub unsafe fn Add(this: *mut Self, mut node: *mut NodeNameType) {
        if (((*this).Count_) < (8)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = node;
        }
    }
}
impl Default for PlayerListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Players: PlayerListClass,
    pub NumPlayers: i32,
    pub Handle: [c_char; 32],
    pub House: i32,
    pub ColorIdx: i32,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub House: i32,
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
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl GadgetClass {
pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
        (*record_23_get_mut())
            .TurnOnCalls
            .postfix_inc();
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
        (*record_23_get_mut())
            .TurnOffCalls
            .postfix_inc();
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*record_23_get_mut())
            .FlagListRedrawCalls
            .postfix_inc();
    }
pub unsafe fn Draw_All_7(this: *mut Self) {
        (*record_23_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Draw_All_8(this: *mut Self, mut forced: bool) {
        (*record_23_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_23_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_23_get_mut()).InputPos)
            < ((*record_23_get_mut()).InputSeqLen))
        {
            return (*record_23_get_mut()).InputSeq
                [((*record_23_get_mut())
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*record_23_get_mut())
            .AddTailCalls
            .postfix_inc();
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*SchemeInstance_54_get_mut())
            as *mut RemapControlType);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ControlClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub ButtonId: i32,
    pub TextId: i32,
    pub TextHash: i64,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).TextHash).write(0_i64);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr(text) }));
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr(text) }));
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = 0;
        (*record_23_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
pub type EditClass_EditType = u32;
pub const EditClass_EditType_ALPHANUMERIC: EditClass_EditType = 0;
pub const EditClass_EditType_NUMERIC: EditClass_EditType = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EditClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub ButtonId: i32,
    pub Kind: i32,
    pub Buf: *mut c_char,
}
impl EditClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut buf: *mut c_char,
        mut len: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut kind: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).Kind).write(kind);
        (&raw mut (*this).Buf).write(buf);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .EditCtorCalls
            .postfix_inc();
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut buf: *mut c_char,
        mut len: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).Kind).write(0);
        (&raw mut (*this).Buf).write(buf);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = 0;
        (*record_23_get_mut())
            .EditCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *const c_char, mut maxlen: i32) {
        (*record_23_get_mut())
            .SetTextCalls
            .postfix_inc();
        if ((!((*this).Buf).is_null()) && (!(text).is_null()))
            && ((((*this).Buf).cast_const()) != (text))
        {
            (unsafe {
                cnc_sprintf((*this).Buf as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((text))]))
            });
        }
    }
pub unsafe fn Get_Text(this: *mut Self) -> *const c_char {
        (*record_23_get_mut())
            .GetTextCalls
            .postfix_inc();
        return if !((*this).Buf).is_null() {
            ((*this).Buf).cast_const()
        } else {
            c"".as_ptr()
        };
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Items: [*const c_char; 32],
    pub Count_: i32,
    pub SelectedIndex: i32,
}
impl ListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 32]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .ListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_23_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_23_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (32)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*record_23_get_mut()).ListIndexOverride) >= (0))
        {
            return (*record_23_get_mut()).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*record_23_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSelectedIndex = index;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DropListClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Items: [*const c_char; 64],
    pub Count_: i32,
    pub SelectedIndex: i32,
}
impl DropListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut textbuf: *mut c_char,
        mut maxlen: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .DropListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_23_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_23_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (64)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*record_23_get_mut()).ListIndexOverride) >= (0))
        {
            return (*record_23_get_mut()).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*record_23_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSelectedIndex = index;
    }
pub unsafe fn Collapse(this: *mut Self) {
        (*record_23_get_mut())
            .CollapseCalls
            .postfix_inc();
    }
}
impl Default for DropListClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CheckBoxClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsOn: bool,
}
impl CheckBoxClass {
pub unsafe fn construct(this: *mut Self, mut id: i32, mut x: i32, mut y: i32) {
        (&raw mut (*this).IsOn).write(false);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*record_23_get_mut())
            .CheckBoxCtorCalls
            .postfix_inc();
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = true;
        (*record_23_get_mut())
            .TurnOnCalls
            .postfix_inc();
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = false;
        (*record_23_get_mut())
            .TurnOffCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CheckListClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Items: [*const c_char; 16],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub CheckedMask: i32,
}
impl CheckListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 16]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).CheckedMask).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .CheckListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_23_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_23_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut check: bool) {
        (*record_23_get_mut())
            .CheckItemCalls
            .postfix_inc();
        if check {
            (*this).CheckedMask |= ((1) << (index));
        } else {
            (*this).CheckedMask &= !((1) << (index));
        }
    }
pub unsafe fn Is_Checked(this: *mut Self, mut index: i32) -> bool {
        (*record_23_get_mut())
            .IsCheckedCalls
            .postfix_inc();
        return ((((*this).CheckedMask) & ((1) << (index))) != (0));
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*record_23_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSelectedIndex = index;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SliderClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Value: i32,
    pub Maximum: i32,
}
impl SliderClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Value).write(0);
        (&raw mut (*this).Maximum).write(0);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*record_23_get_mut())
            .SliderCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut maximum: i32) {
        (*this).Maximum = maximum;
        (*record_23_get_mut())
            .SliderSetMaximumCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSliderMaximum = maximum;
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*this).Value = value;
        (*record_23_get_mut())
            .SliderSetValueCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSliderValue = value;
    }
pub unsafe fn Get_Value(this: *mut Self) -> i32 {
        return (*this).Value;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct StaticButtonClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl StaticButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
    ) {
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*record_23_get_mut())
            .StaticButtonCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *const c_char) {
        (*record_23_get_mut())
            .SetTextCalls
            .postfix_inc();
    }
pub unsafe fn Draw_Me(this: *mut Self) {
        (*record_23_get_mut())
            .DrawMeCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TListClass_CCPtr_TriggerTypeClass__ {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Items: [CCPtr_TriggerTypeClass_; 16],
    pub Count_: i32,
    pub SelectedIndex: i32,
}
impl TListClass_CCPtr_TriggerTypeClass__ {
pub unsafe fn construct(this: *mut Self, mut _id: i32, mut _x: i32, mut _y: i32, mut _w: i32, mut _h: i32, mut _flags: i32, mut _up: *const c_void, mut _down: *const c_void) {
        (*record_23_get_mut()).TListCtorCalls.postfix_inc();
        (&raw mut (*this).Count_).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
    }
    pub unsafe fn Add_Item(this: *mut Self, mut item: CCPtr_TriggerTypeClass_) {
        (*record_23_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_23_get_mut()).LastAddItemHash =
            if !(item.Ptr).is_null() {
                (unsafe { hash_cstr(((*item.Ptr).IniName.as_mut_ptr()).cast_const()) })
            } else {
                0_i64
            };
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut CCPtr_TriggerTypeClass_ {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Set_Selected_Index_5(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*record_23_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSelectedIndex = index;
    }
    pub unsafe fn Set_Selected_Index_6(this: *mut Self, mut trigger: *mut TriggerTypeClass) {
        (*this).SelectedIndex = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize].Ptr) == (trigger)) {
                        (*this).SelectedIndex = i;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
        (*record_23_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSelectedIndex =
            (*this).SelectedIndex;
    }
    pub unsafe fn Current_Item(this: *mut Self) -> *mut CCPtr_TriggerTypeClass_ {
        if (((*this).SelectedIndex) < (0)) || (((*this).SelectedIndex) >= ((*this).Count_)) {
            (*this).SelectedIndex = 0;
        }
        return &mut (*this).Items[((*this).SelectedIndex) as usize];
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub TacticalCoord: i64,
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
pub struct MapEditClass {
    pub TacticalCoord: i64,
    pub Changed: i32,
    pub CurTrigger: *mut TriggerTypeClass,
    pub LastHouse: i32,
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapeddlgStubRecord {
    pub NewTriggerFails: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub EditTriggerCalls: i32,
    pub LastEditTriggerIdx: i32,
    pub EditTriggerResult: i32,
    pub AttachesResult: i32,
    pub DetachAllCalls: i32,
    pub LastDetachTarget: i64,
    pub MessageBoxCalls: i32,
    pub LastMessage: [c_char; 128],
    pub HouseCtorCalls: i32,
    pub LastHouseCtorIdx: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub ClearScenarioCalls: i32,
    pub FillInDataCalls: i32,
    pub ReadScenarioINICalls: i32,
    pub ReadScenarioResult: i32,
    pub LastReadScenarioHash: i64,
    pub WriteScenarioINICalls: i32,
    pub LastWriteScenarioHash: i64,
    pub ClearVectorCalls: i32,
    pub GamePaletteSetCalls: i32,
    pub SetScenarioNameCalls: i32,
    pub LastSetScenNum: i32,
    pub LastSetScenPlayer: i32,
    pub LastSetScenDir: i32,
    pub LastSetScenVar: i32,
    pub DisectCalls: i32,
    pub InitTheaterCalls: i32,
    pub LastInitTheater: i32,
    pub ResetTheaterShapesCalls: i32,
    pub TypeInitCalls: i32,
    pub TerrainDeleteCalls: i32,
    pub LastDeletedTerrainIdx: i32,
    pub TemplateAsRefCalls: i32,
    pub LockCalls: i32,
    pub LogicLockResult: i32,
    pub UnlockCalls: i32,
    pub DrawRectCalls: i32,
    pub LastRectX1: i32,
    pub LastRectY1: i32,
    pub LastRectX2: i32,
    pub LastRectY2: i32,
    pub LastRectColor: i32,
    pub FillRectCalls: i32,
    pub LastFillX1: i32,
    pub LastFillY1: i32,
    pub LastFillX2: i32,
    pub LastFillY2: i32,
    pub LastFillColor: i32,
    pub PutPixelCalls: i32,
    pub LastPutPixelX: i32,
    pub LastPutPixelY: i32,
    pub LastPutPixelColor: i32,
    pub DrawLineCalls: i32,
    pub DialogBoxCalls: i32,
    pub LastBoxX: i32,
    pub LastBoxY: i32,
    pub LastBoxW: i32,
    pub LastBoxH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaptionHash: i64,
    pub FancyCalls: i32,
    pub LastFancyTextHash: i64,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub LastFancyQuant: i32,
    pub PlainTextCalls: i32,
    pub LastPlainTextHash: i64,
    pub LastPlainX: i32,
    pub LastPlainY: i32,
    pub LastPlainFore: i32,
    pub SetLogicPageCalls: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub FlagCellCalls: i32,
    pub LastFlagCell: i32,
    pub RenderCalls: i32,
    pub CallBackCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub InputSeq: [i32; 32],
    pub InputSeqLen: i32,
    pub InputPos: i32,
    pub InputCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub EditCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub DropListCtorCalls: i32,
    pub CheckBoxCtorCalls: i32,
    pub CheckListCtorCalls: i32,
    pub SliderCtorCalls: i32,
    pub StaticButtonCtorCalls: i32,
    pub TListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastAddItemHash: i64,
    pub CheckItemCalls: i32,
    pub IsCheckedCalls: i32,
    pub SliderSetValueCalls: i32,
    pub LastSliderValue: i32,
    pub SliderSetMaximumCalls: i32,
    pub LastSliderMaximum: i32,
    pub CollapseCalls: i32,
    pub MFCDCalls: i32,
    pub LastMFCDHash: i64,
    pub SetTextCalls: i32,
    pub GetTextCalls: i32,
    pub DrawMeCalls: i32,
    pub DrawAllCalls: i32,
    pub FlagListRedrawCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub SetSelectedIndexCalls: i32,
    pub LastSelectedIndex: i32,
    pub ListIndexOverride: i32,
    pub SortCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
}
impl Default for MapeddlgStubRecord {
    fn default() -> Self {
        unsafe {
            MapeddlgStubRecord {
                NewTriggerFails: 0_i32,
                NewCalls: 0_i32,
                DeleteCalls: 0_i32,
                EditTriggerCalls: 0_i32,
                LastEditTriggerIdx: 0_i32,
                EditTriggerResult: 0_i32,
                AttachesResult: 0_i32,
                DetachAllCalls: 0_i32,
                LastDetachTarget: 0_i64,
                MessageBoxCalls: 0_i32,
                LastMessage: [(0 as c_char); 128],
                HouseCtorCalls: 0_i32,
                LastHouseCtorIdx: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                ClearScenarioCalls: 0_i32,
                FillInDataCalls: 0_i32,
                ReadScenarioINICalls: 0_i32,
                ReadScenarioResult: 0_i32,
                LastReadScenarioHash: 0_i64,
                WriteScenarioINICalls: 0_i32,
                LastWriteScenarioHash: 0_i64,
                ClearVectorCalls: 0_i32,
                GamePaletteSetCalls: 0_i32,
                SetScenarioNameCalls: 0_i32,
                LastSetScenNum: 0_i32,
                LastSetScenPlayer: 0_i32,
                LastSetScenDir: 0_i32,
                LastSetScenVar: 0_i32,
                DisectCalls: 0_i32,
                InitTheaterCalls: 0_i32,
                LastInitTheater: 0_i32,
                ResetTheaterShapesCalls: 0_i32,
                TypeInitCalls: 0_i32,
                TerrainDeleteCalls: 0_i32,
                LastDeletedTerrainIdx: 0_i32,
                TemplateAsRefCalls: 0_i32,
                LockCalls: 0_i32,
                LogicLockResult: 0_i32,
                UnlockCalls: 0_i32,
                DrawRectCalls: 0_i32,
                LastRectX1: 0_i32,
                LastRectY1: 0_i32,
                LastRectX2: 0_i32,
                LastRectY2: 0_i32,
                LastRectColor: 0_i32,
                FillRectCalls: 0_i32,
                LastFillX1: 0_i32,
                LastFillY1: 0_i32,
                LastFillX2: 0_i32,
                LastFillY2: 0_i32,
                LastFillColor: 0_i32,
                PutPixelCalls: 0_i32,
                LastPutPixelX: 0_i32,
                LastPutPixelY: 0_i32,
                LastPutPixelColor: 0_i32,
                DrawLineCalls: 0_i32,
                DialogBoxCalls: 0_i32,
                LastBoxX: 0_i32,
                LastBoxY: 0_i32,
                LastBoxW: 0_i32,
                LastBoxH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaptionHash: 0_i64,
                FancyCalls: 0_i32,
                LastFancyTextHash: 0_i64,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                LastFancyQuant: 0_i32,
                PlainTextCalls: 0_i32,
                LastPlainTextHash: 0_i64,
                LastPlainX: 0_i32,
                LastPlainY: 0_i32,
                LastPlainFore: 0_i32,
                SetLogicPageCalls: 0_i32,
                HidClearCalls: 0_i32,
                FlagRedrawCalls: 0_i32,
                FlagCellCalls: 0_i32,
                LastFlagCell: 0_i32,
                RenderCalls: 0_i32,
                CallBackCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                InputSeq: [0_i32; 32],
                InputSeqLen: 0_i32,
                InputPos: 0_i32,
                InputCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                EditCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                DropListCtorCalls: 0_i32,
                CheckBoxCtorCalls: 0_i32,
                CheckListCtorCalls: 0_i32,
                SliderCtorCalls: 0_i32,
                StaticButtonCtorCalls: 0_i32,
                TListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastAddItemHash: 0_i64,
                CheckItemCalls: 0_i32,
                IsCheckedCalls: 0_i32,
                SliderSetValueCalls: 0_i32,
                LastSliderValue: 0_i32,
                SliderSetMaximumCalls: 0_i32,
                LastSliderMaximum: 0_i32,
                CollapseCalls: 0_i32,
                MFCDCalls: 0_i32,
                LastMFCDHash: 0_i64,
                SetTextCalls: 0_i32,
                GetTextCalls: 0_i32,
                DrawMeCalls: 0_i32,
                DrawAllCalls: 0_i32,
                FlagListRedrawCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                SetSelectedIndexCalls: 0_i32,
                LastSelectedIndex: 0_i32,
                ListIndexOverride: 0_i32,
                SortCalls: 0_i32,
                SetTacticalCalls: 0_i32,
                LastTacticalCoord: 0_i64,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_23_SyncCell<T>(T);
impl<T> std::ops::Deref for record_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_23_SyncCell<T> {}
unsafe impl<T> Send for record_23_SyncCell<T> {}

unsafe fn __static_init_record_23() -> record_23_SyncCell<MapeddlgStubRecord> {
    record_23_SyncCell(unsafe {  <MapeddlgStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_23: std::sync::OnceLock<record_23_SyncCell<MapeddlgStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_23_get() -> &'static MapeddlgStubRecord {
    &record_23.get_or_init(|| unsafe { __static_init_record_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_23_get_mut() -> &'static mut MapeddlgStubRecord {
    let cell = record_23.get_or_init(|| unsafe { __static_init_record_23() });
    &mut (*(cell as *const record_23_SyncCell<MapeddlgStubRecord> as *mut record_23_SyncCell<MapeddlgStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_22_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_22_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_22_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_22() -> HouseTypeTable_22_SyncCell<[HouseTypeClass; 16]> {
    HouseTypeTable_22_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_22: std::sync::OnceLock<HouseTypeTable_22_SyncCell<[HouseTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_22_get() -> &'static [HouseTypeClass; 16] {
    &HouseTypeTable_22.get_or_init(|| unsafe { __static_init_HouseTypeTable_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_22_get_mut() -> &'static mut [HouseTypeClass; 16] {
    let cell = HouseTypeTable_22.get_or_init(|| unsafe { __static_init_HouseTypeTable_22() });
    &mut (*(cell as *const HouseTypeTable_22_SyncCell<[HouseTypeClass; 16]> as *mut HouseTypeTable_22_SyncCell<[HouseTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HousePtrs_24_SyncCell<T>(T);
impl<T> std::ops::Deref for HousePtrs_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HousePtrs_24_SyncCell<T> {}
unsafe impl<T> Send for HousePtrs_24_SyncCell<T> {}

unsafe fn __static_init_HousePtrs_24() -> HousePtrs_24_SyncCell<[*mut HouseClass; 16]> {
    HousePtrs_24_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static HousePtrs_24: std::sync::OnceLock<HousePtrs_24_SyncCell<[*mut HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HousePtrs_24_get() -> &'static [*mut HouseClass; 16] {
    &HousePtrs_24.get_or_init(|| unsafe { __static_init_HousePtrs_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HousePtrs_24_get_mut() -> &'static mut [*mut HouseClass; 16] {
    let cell = HousePtrs_24.get_or_init(|| unsafe { __static_init_HousePtrs_24() });
    &mut (*(cell as *const HousePtrs_24_SyncCell<[*mut HouseClass; 16]> as *mut HousePtrs_24_SyncCell<[*mut HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_45_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_45_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_45_SyncCell<T> {}

unsafe fn __static_init_HouseTable_45() -> HouseTable_45_SyncCell<[HouseClass; 16]> {
    HouseTable_45_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_45: std::sync::OnceLock<HouseTable_45_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_45_get() -> &'static [HouseClass; 16] {
    &HouseTable_45.get_or_init(|| unsafe { __static_init_HouseTable_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_45_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = HouseTable_45.get_or_init(|| unsafe { __static_init_HouseTable_45() });
    &mut (*(cell as *const HouseTable_45_SyncCell<[HouseClass; 16]> as *mut HouseTable_45_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTable_46_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTable_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTable_46_SyncCell<T> {}
unsafe impl<T> Send for TriggerTable_46_SyncCell<T> {}

unsafe fn __static_init_TriggerTable_46() -> TriggerTable_46_SyncCell<[TriggerTypeClass; 16]> {
    TriggerTable_46_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TriggerTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTable_46: std::sync::OnceLock<TriggerTable_46_SyncCell<[TriggerTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_46_get() -> &'static [TriggerTypeClass; 16] {
    &TriggerTable_46.get_or_init(|| unsafe { __static_init_TriggerTable_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_46_get_mut() -> &'static mut [TriggerTypeClass; 16] {
    let cell = TriggerTable_46.get_or_init(|| unsafe { __static_init_TriggerTable_46() });
    &mut (*(cell as *const TriggerTable_46_SyncCell<[TriggerTypeClass; 16]> as *mut TriggerTable_46_SyncCell<[TriggerTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectTable_47_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectTable_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectTable_47_SyncCell<T> {}
unsafe impl<T> Send for ObjectTable_47_SyncCell<T> {}

unsafe fn __static_init_ObjectTable_47() -> ObjectTable_47_SyncCell<[ObjectClass; 8]> {
    ObjectTable_47_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: ObjectClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ObjectTable_47: std::sync::OnceLock<ObjectTable_47_SyncCell<[ObjectClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_47_get() -> &'static [ObjectClass; 8] {
    &ObjectTable_47.get_or_init(|| unsafe { __static_init_ObjectTable_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_47_get_mut() -> &'static mut [ObjectClass; 8] {
    let cell = ObjectTable_47.get_or_init(|| unsafe { __static_init_ObjectTable_47() });
    &mut (*(cell as *const ObjectTable_47_SyncCell<[ObjectClass; 8]> as *mut ObjectTable_47_SyncCell<[ObjectClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTable_48_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTable_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTable_48_SyncCell<T> {}
unsafe impl<T> Send for TerrainTable_48_SyncCell<T> {}

unsafe fn __static_init_TerrainTable_48() -> TerrainTable_48_SyncCell<[TerrainClass; 8]> {
    TerrainTable_48_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTable_48: std::sync::OnceLock<TerrainTable_48_SyncCell<[TerrainClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTable_48_get() -> &'static [TerrainClass; 8] {
    &TerrainTable_48.get_or_init(|| unsafe { __static_init_TerrainTable_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTable_48_get_mut() -> &'static mut [TerrainClass; 8] {
    let cell = TerrainTable_48.get_or_init(|| unsafe { __static_init_TerrainTable_48() });
    &mut (*(cell as *const TerrainTable_48_SyncCell<[TerrainClass; 8]> as *mut TerrainTable_48_SyncCell<[TerrainClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTable_49_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTable_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTable_49_SyncCell<T> {}
unsafe impl<T> Send for TemplateTable_49_SyncCell<T> {}

unsafe fn __static_init_TemplateTable_49() -> TemplateTable_49_SyncCell<[TemplateTypeClass; 16]> {
    TemplateTable_49_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTable_49: std::sync::OnceLock<TemplateTable_49_SyncCell<[TemplateTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTable_49_get() -> &'static [TemplateTypeClass; 16] {
    &TemplateTable_49.get_or_init(|| unsafe { __static_init_TemplateTable_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTable_49_get_mut() -> &'static mut [TemplateTypeClass; 16] {
    let cell = TemplateTable_49.get_or_init(|| unsafe { __static_init_TemplateTable_49() });
    &mut (*(cell as *const TemplateTable_49_SyncCell<[TemplateTypeClass; 16]> as *mut TemplateTable_49_SyncCell<[TemplateTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypeTable_50_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypeTable_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypeTable_50_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypeTable_50_SyncCell<T> {}

unsafe fn __static_init_TerrainTypeTable_50() -> TerrainTypeTable_50_SyncCell<[TerrainTypeClass; 8]> {
    TerrainTypeTable_50_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypeTable_50: std::sync::OnceLock<TerrainTypeTable_50_SyncCell<[TerrainTypeClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypeTable_50_get() -> &'static [TerrainTypeClass; 8] {
    &TerrainTypeTable_50.get_or_init(|| unsafe { __static_init_TerrainTypeTable_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypeTable_50_get_mut() -> &'static mut [TerrainTypeClass; 8] {
    let cell = TerrainTypeTable_50.get_or_init(|| unsafe { __static_init_TerrainTypeTable_50() });
    &mut (*(cell as *const TerrainTypeTable_50_SyncCell<[TerrainTypeClass; 8]> as *mut TerrainTypeTable_50_SyncCell<[TerrainTypeClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_51_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_51_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_51_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_51() -> KeyboardInstance_51_SyncCell<KeyboardClass> {
    KeyboardInstance_51_SyncCell(unsafe { 
        {
            let mut __v: KeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_51: std::sync::OnceLock<KeyboardInstance_51_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_51_get() -> &'static KeyboardClass {
    &KeyboardInstance_51.get_or_init(|| unsafe { __static_init_KeyboardInstance_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_51_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_51.get_or_init(|| unsafe { __static_init_KeyboardInstance_51() });
    &mut (*(cell as *const KeyboardInstance_51_SyncCell<KeyboardClass> as *mut KeyboardInstance_51_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_52_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_52_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_52_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_52() -> LogicPageInstance_52_SyncCell<GraphicViewPortClass> {
    LogicPageInstance_52_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_52: std::sync::OnceLock<LogicPageInstance_52_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_52_get() -> &'static GraphicViewPortClass {
    &LogicPageInstance_52.get_or_init(|| unsafe { __static_init_LogicPageInstance_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_52_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = LogicPageInstance_52.get_or_init(|| unsafe { __static_init_LogicPageInstance_52() });
    &mut (*(cell as *const LogicPageInstance_52_SyncCell<GraphicViewPortClass> as *mut LogicPageInstance_52_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_53_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_53_SyncCell<T> {}
unsafe impl<T> Send for messageBox_53_SyncCell<T> {}

unsafe fn __static_init_messageBox_53() -> messageBox_53_SyncCell<WWMessageBoxClass> {
    messageBox_53_SyncCell(unsafe {  <WWMessageBoxClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static messageBox_53: std::sync::OnceLock<messageBox_53_SyncCell<WWMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_53_get() -> &'static WWMessageBoxClass {
    &messageBox_53.get_or_init(|| unsafe { __static_init_messageBox_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_53_get_mut() -> &'static mut WWMessageBoxClass {
    let cell = messageBox_53.get_or_init(|| unsafe { __static_init_messageBox_53() });
    &mut (*(cell as *const messageBox_53_SyncCell<WWMessageBoxClass> as *mut messageBox_53_SyncCell<WWMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_54_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_54_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_54_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_54() -> SchemeInstance_54_SyncCell<RemapControlType> {
    SchemeInstance_54_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_54: std::sync::OnceLock<SchemeInstance_54_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_54_get() -> &'static RemapControlType {
    &SchemeInstance_54.get_or_init(|| unsafe { __static_init_SchemeInstance_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_54_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_54.get_or_init(|| unsafe { __static_init_SchemeInstance_54() });
    &mut (*(cell as *const SchemeInstance_54_SyncCell<RemapControlType> as *mut SchemeInstance_54_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffStorage_55_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffStorage_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffStorage_55_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffStorage_55_SyncCell<T> {}

unsafe fn __static_init_SeenBuffStorage_55() -> SeenBuffStorage_55_SyncCell<[c_char; 8]> {
    SeenBuffStorage_55_SyncCell(unsafe {  [(0 as c_char); 8] 
    })
}

/// The static, initialised exactly once.
pub static SeenBuffStorage_55: std::sync::OnceLock<SeenBuffStorage_55_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_55_get() -> &'static [c_char; 8] {
    &SeenBuffStorage_55.get_or_init(|| unsafe { __static_init_SeenBuffStorage_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_55_get_mut() -> &'static mut [c_char; 8] {
    let cell = SeenBuffStorage_55.get_or_init(|| unsafe { __static_init_SeenBuffStorage_55() });
    &mut (*(cell as *const SeenBuffStorage_55_SyncCell<[c_char; 8]> as *mut SeenBuffStorage_55_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ThemeNameBuf_56_SyncCell<T>(T);
impl<T> std::ops::Deref for ThemeNameBuf_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ThemeNameBuf_56_SyncCell<T> {}
unsafe impl<T> Send for ThemeNameBuf_56_SyncCell<T> {}

unsafe fn __static_init_ThemeNameBuf_56() -> ThemeNameBuf_56_SyncCell<[c_char; 32]> {
    ThemeNameBuf_56_SyncCell(unsafe {  [(0 as c_char); 32] 
    })
}

/// The static, initialised exactly once.
pub static ThemeNameBuf_56: std::sync::OnceLock<ThemeNameBuf_56_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ThemeNameBuf_56_get() -> &'static [c_char; 32] {
    &ThemeNameBuf_56.get_or_init(|| unsafe { __static_init_ThemeNameBuf_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ThemeNameBuf_56_get_mut() -> &'static mut [c_char; 32] {
    let cell = ThemeNameBuf_56.get_or_init(|| unsafe { __static_init_ThemeNameBuf_56() });
    &mut (*(cell as *const ThemeNameBuf_56_SyncCell<[c_char; 32]> as *mut ThemeNameBuf_56_SyncCell<[c_char; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_25_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_25_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_25_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_25() -> PlayerPtr_25_SyncCell<*mut HouseClass> {
    PlayerPtr_25_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_25: std::sync::OnceLock<PlayerPtr_25_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_25_get() -> &'static *mut HouseClass {
    &PlayerPtr_25.get_or_init(|| unsafe { __static_init_PlayerPtr_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_25_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_25.get_or_init(|| unsafe { __static_init_PlayerPtr_25() });
    &mut (*(cell as *const PlayerPtr_25_SyncCell<*mut HouseClass> as *mut PlayerPtr_25_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTypes_26_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTypes_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTypes_26_SyncCell<T> {}
unsafe impl<T> Send for TriggerTypes_26_SyncCell<T> {}

unsafe fn __static_init_TriggerTypes_26() -> TriggerTypes_26_SyncCell<TriggerTypesClass> {
    TriggerTypes_26_SyncCell(unsafe { 
        {
            let mut __v: TriggerTypesClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTypes_26: std::sync::OnceLock<TriggerTypes_26_SyncCell<TriggerTypesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_26_get() -> &'static TriggerTypesClass {
    &TriggerTypes_26.get_or_init(|| unsafe { __static_init_TriggerTypes_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTypes_26_get_mut() -> &'static mut TriggerTypesClass {
    let cell = TriggerTypes_26.get_or_init(|| unsafe { __static_init_TriggerTypes_26() });
    &mut (*(cell as *const TriggerTypes_26_SyncCell<TriggerTypesClass> as *mut TriggerTypes_26_SyncCell<TriggerTypesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTable_28_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTable_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTable_28_SyncCell<T> {}
unsafe impl<T> Send for CellTable_28_SyncCell<T> {}

unsafe fn __static_init_CellTable_28() -> CellTable_28_SyncCell<[CellClass; 256]> {
    CellTable_28_SyncCell(unsafe { 
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static CellTable_28: std::sync::OnceLock<CellTable_28_SyncCell<[CellClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTable_28_get() -> &'static [CellClass; 256] {
    &CellTable_28.get_or_init(|| unsafe { __static_init_CellTable_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTable_28_get_mut() -> &'static mut [CellClass; 256] {
    let cell = CellTable_28.get_or_init(|| unsafe { __static_init_CellTable_28() });
    &mut (*(cell as *const CellTable_28_SyncCell<[CellClass; 256]> as *mut CellTable_28_SyncCell<[CellClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_29_SyncCell<T> {}
unsafe impl<T> Send for Scen_29_SyncCell<T> {}

unsafe fn __static_init_Scen_29() -> Scen_29_SyncCell<ScenarioClass> {
    Scen_29_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_29: std::sync::OnceLock<Scen_29_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_29_get() -> &'static ScenarioClass {
    &Scen_29.get_or_init(|| unsafe { __static_init_Scen_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_29_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_29.get_or_init(|| unsafe { __static_init_Scen_29() });
    &mut (*(cell as *const Scen_29_SyncCell<ScenarioClass> as *mut Scen_29_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_30_SyncCell<T> {}
unsafe impl<T> Send for Session_30_SyncCell<T> {}

unsafe fn __static_init_Session_30() -> Session_30_SyncCell<SessionClass> {
    Session_30_SyncCell(unsafe { 
        {
            let mut __v: SessionClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Session_30: std::sync::OnceLock<Session_30_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_30_get() -> &'static SessionClass {
    &Session_30.get_or_init(|| unsafe { __static_init_Session_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_30_get_mut() -> &'static mut SessionClass {
    let cell = Session_30.get_or_init(|| unsafe { __static_init_Session_30() });
    &mut (*(cell as *const Session_30_SyncCell<SessionClass> as *mut Session_30_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_31_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_31_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_31_SyncCell<T> {}

unsafe fn __static_init_GamePalette_31() -> GamePalette_31_SyncCell<PaletteClass> {
    GamePalette_31_SyncCell(unsafe {  <PaletteClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static GamePalette_31: std::sync::OnceLock<GamePalette_31_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_31_get() -> &'static PaletteClass {
    &GamePalette_31.get_or_init(|| unsafe { __static_init_GamePalette_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_31_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_31.get_or_init(|| unsafe { __static_init_GamePalette_31() });
    &mut (*(cell as *const GamePalette_31_SyncCell<PaletteClass> as *mut GamePalette_31_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_32_SyncCell<T> {}
unsafe impl<T> Send for Base_32_SyncCell<T> {}

unsafe fn __static_init_Base_32() -> Base_32_SyncCell<BaseClass> {
    Base_32_SyncCell(unsafe { 
    {
        let mut __v: BaseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_32: std::sync::OnceLock<Base_32_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_32_get() -> &'static BaseClass {
    &Base_32.get_or_init(|| unsafe { __static_init_Base_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_32_get_mut() -> &'static mut BaseClass {
    let cell = Base_32.get_or_init(|| unsafe { __static_init_Base_32() });
    &mut (*(cell as *const Base_32_SyncCell<BaseClass> as *mut Base_32_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_34_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_34_SyncCell<T> {}
unsafe impl<T> Send for HidPage_34_SyncCell<T> {}

unsafe fn __static_init_HidPage_34() -> HidPage_34_SyncCell<GraphicBufferClass> {
    HidPage_34_SyncCell(unsafe {  <GraphicBufferClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static HidPage_34: std::sync::OnceLock<HidPage_34_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_34_get() -> &'static GraphicBufferClass {
    &HidPage_34.get_or_init(|| unsafe { __static_init_HidPage_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_34_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_34.get_or_init(|| unsafe { __static_init_HidPage_34() });
    &mut (*(cell as *const HidPage_34_SyncCell<GraphicBufferClass> as *mut HidPage_34_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_35_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_35_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_35_SyncCell<T> {}

unsafe fn __static_init_LogicPage_35() -> LogicPage_35_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_35_SyncCell(unsafe { 
        (&raw mut (*LogicPageInstance_52_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_35: std::sync::OnceLock<LogicPage_35_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_35_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_35.get_or_init(|| unsafe { __static_init_LogicPage_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_35_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_35.get_or_init(|| unsafe { __static_init_LogicPage_35() });
    &mut (*(cell as *const LogicPage_35_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_35_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_36_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_36_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_36_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_36() -> SeenBuff_36_SyncCell<*mut c_void> {
    SeenBuff_36_SyncCell(unsafe { 
        ((*SeenBuffStorage_55_get_mut()).as_mut_ptr()
            as *mut c_void)
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_36: std::sync::OnceLock<SeenBuff_36_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_36_get() -> &'static *mut c_void {
    &SeenBuff_36.get_or_init(|| unsafe { __static_init_SeenBuff_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_36_get_mut() -> &'static mut *mut c_void {
    let cell = SeenBuff_36.get_or_init(|| unsafe { __static_init_SeenBuff_36() });
    &mut (*(cell as *const SeenBuff_36_SyncCell<*mut c_void> as *mut SeenBuff_36_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_37_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_37_SyncCell<T> {}

unsafe fn __static_init_Keyboard_37() -> Keyboard_37_SyncCell<*mut KeyboardClass> {
    Keyboard_37_SyncCell(unsafe { 
        (&raw mut (*KeyboardInstance_51_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static Keyboard_37: std::sync::OnceLock<Keyboard_37_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_37_get() -> &'static *mut KeyboardClass {
    &Keyboard_37.get_or_init(|| unsafe { __static_init_Keyboard_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_37_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_37.get_or_init(|| unsafe { __static_init_Keyboard_37() });
    &mut (*(cell as *const Keyboard_37_SyncCell<*mut KeyboardClass> as *mut Keyboard_37_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_27_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_27_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_27_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_27() -> ColorRemaps_27_SyncCell<[RemapControlType; 16]> {
    ColorRemaps_27_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_27: std::sync::OnceLock<ColorRemaps_27_SyncCell<[RemapControlType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_27_get() -> &'static [RemapControlType; 16] {
    &ColorRemaps_27.get_or_init(|| unsafe { __static_init_ColorRemaps_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_27_get_mut() -> &'static mut [RemapControlType; 16] {
    let cell = ColorRemaps_27.get_or_init(|| unsafe { __static_init_ColorRemaps_27() });
    &mut (*(cell as *const ColorRemaps_27_SyncCell<[RemapControlType; 16]> as *mut ColorRemaps_27_SyncCell<[RemapControlType; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_12_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_12_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_12_SyncCell<T> {}

unsafe fn __static_init_LastTheater_12() -> LastTheater_12_SyncCell<i32> {
    LastTheater_12_SyncCell(unsafe {  (anon_11_THEATER_NONE as i32) 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_12: std::sync::OnceLock<LastTheater_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_12_get() -> &'static i32 {
    &LastTheater_12.get_or_init(|| unsafe { __static_init_LastTheater_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_12_get_mut() -> &'static mut i32 {
    let cell = LastTheater_12.get_or_init(|| unsafe { __static_init_LastTheater_12() });
    &mut (*(cell as *const LastTheater_12_SyncCell<i32> as *mut LastTheater_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_19_SyncCell<T> {}
unsafe impl<T> Send for Theaters_19_SyncCell<T> {}

unsafe fn __static_init_Theaters_19() -> Theaters_19_SyncCell<[TheaterInfo; 3]> {
    Theaters_19_SyncCell(unsafe { 
        std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: TheaterInfo = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_19: std::sync::OnceLock<Theaters_19_SyncCell<[TheaterInfo; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_19_get() -> &'static [TheaterInfo; 3] {
    &Theaters_19.get_or_init(|| unsafe { __static_init_Theaters_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_19_get_mut() -> &'static mut [TheaterInfo; 3] {
    let cell = Theaters_19.get_or_init(|| unsafe { __static_init_Theaters_19() });
    &mut (*(cell as *const Theaters_19_SyncCell<[TheaterInfo; 3]> as *mut Theaters_19_SyncCell<[TheaterInfo; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_20_SyncCell<T> {}
unsafe impl<T> Send for Theme_20_SyncCell<T> {}

unsafe fn __static_init_Theme_20() -> Theme_20_SyncCell<ThemeClass> {
    Theme_20_SyncCell(unsafe {  <ThemeClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Theme_20: std::sync::OnceLock<Theme_20_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_20_get() -> &'static ThemeClass {
    &Theme_20.get_or_init(|| unsafe { __static_init_Theme_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_20_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_20.get_or_init(|| unsafe { __static_init_Theme_20() });
    &mut (*(cell as *const Theme_20_SyncCell<ThemeClass> as *mut Theme_20_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_21_SyncCell<T> {}
unsafe impl<T> Send for Rule_21_SyncCell<T> {}

unsafe fn __static_init_Rule_21() -> Rule_21_SyncCell<RulesInfo> {
    Rule_21_SyncCell(unsafe {  <RulesInfo>::default() 
    })
}

/// The static, initialised exactly once.
pub static Rule_21: std::sync::OnceLock<Rule_21_SyncCell<RulesInfo>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_21_get() -> &'static RulesInfo {
    &Rule_21.get_or_init(|| unsafe { __static_init_Rule_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_21_get_mut() -> &'static mut RulesInfo {
    let cell = Rule_21.get_or_init(|| unsafe { __static_init_Rule_21() });
    &mut (*(cell as *const Rule_21_SyncCell<RulesInfo> as *mut Rule_21_SyncCell<RulesInfo>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GroundColor_18_SyncCell<T>(T);
impl<T> std::ops::Deref for GroundColor_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GroundColor_18_SyncCell<T> {}
unsafe impl<T> Send for GroundColor_18_SyncCell<T> {}

unsafe fn __static_init_GroundColor_18() -> GroundColor_18_SyncCell<[i32; 8]> {
    GroundColor_18_SyncCell(unsafe {  [10, 11, 12, 13, 14, 15, 16, 17] 
    })
}

/// The static, initialised exactly once.
pub static GroundColor_18: std::sync::OnceLock<GroundColor_18_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GroundColor_18_get() -> &'static [i32; 8] {
    &GroundColor_18.get_or_init(|| unsafe { __static_init_GroundColor_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GroundColor_18_get_mut() -> &'static mut [i32; 8] {
    let cell = GroundColor_18.get_or_init(|| unsafe { __static_init_GroundColor_18() });
    &mut (*(cell as *const GroundColor_18_SyncCell<[i32; 8]> as *mut GroundColor_18_SyncCell<[i32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VQName_14_SyncCell<T>(T);
impl<T> std::ops::Deref for VQName_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VQName_14_SyncCell<T> {}
unsafe impl<T> Send for VQName_14_SyncCell<T> {}

unsafe fn __static_init_VQName_14() -> VQName_14_SyncCell<[*const c_char; 3]> {
    VQName_14_SyncCell(unsafe {  [c"vqa0".as_ptr(), c"vqa1".as_ptr(), c"vqa2".as_ptr()] 
    })
}

/// The static, initialised exactly once.
pub static VQName_14: std::sync::OnceLock<VQName_14_SyncCell<[*const c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VQName_14_get() -> &'static [*const c_char; 3] {
    &VQName_14.get_or_init(|| unsafe { __static_init_VQName_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VQName_14_get_mut() -> &'static mut [*const c_char; 3] {
    let cell = VQName_14.get_or_init(|| unsafe { __static_init_VQName_14() });
    &mut (*(cell as *const VQName_14_SyncCell<[*const c_char; 3]> as *mut VQName_14_SyncCell<[*const c_char; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SourceName_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SourceName_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SourceName_17_SyncCell<T> {}
unsafe impl<T> Send for SourceName_17_SyncCell<T> {}

unsafe fn __static_init_SourceName_17() -> SourceName_17_SyncCell<[*const c_char; 4]> {
    SourceName_17_SyncCell(unsafe { 
        [
            c"North".as_ptr(),
            c"East".as_ptr(),
            c"South".as_ptr(),
            c"West".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static SourceName_17: std::sync::OnceLock<SourceName_17_SyncCell<[*const c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SourceName_17_get() -> &'static [*const c_char; 4] {
    &SourceName_17.get_or_init(|| unsafe { __static_init_SourceName_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SourceName_17_get_mut() -> &'static mut [*const c_char; 4] {
    let cell = SourceName_17.get_or_init(|| unsafe { __static_init_SourceName_17() });
    &mut (*(cell as *const SourceName_17_SyncCell<[*const c_char; 4]> as *mut SourceName_17_SyncCell<[*const c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct v_38_SyncCell<T>(T);
impl<T> std::ops::Deref for v_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for v_38_SyncCell<T> {}
unsafe impl<T> Send for v_38_SyncCell<T> {}

unsafe fn __static_init_v_38() -> v_38_SyncCell<i32> {
    v_38_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static v_38: std::sync::OnceLock<v_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn v_38_get() -> &'static i32 {
    &v_38.get_or_init(|| unsafe { __static_init_v_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn v_38_get_mut() -> &'static mut i32 {
    let cell = v_38.get_or_init(|| unsafe { __static_init_v_38() });
    &mut (*(cell as *const v_38_SyncCell<i32> as *mut v_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct h_39_SyncCell<T>(T);
impl<T> std::ops::Deref for h_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for h_39_SyncCell<T> {}
unsafe impl<T> Send for h_39_SyncCell<T> {}

unsafe fn __static_init_h_39() -> h_39_SyncCell<i32> {
    h_39_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static h_39: std::sync::OnceLock<h_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn h_39_get() -> &'static i32 {
    &h_39.get_or_init(|| unsafe { __static_init_h_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn h_39_get_mut() -> &'static mut i32 {
    let cell = h_39.get_or_init(|| unsafe { __static_init_h_39() });
    &mut (*(cell as *const h_39_SyncCell<i32> as *mut h_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_40_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_40_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_40_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_40() -> ScenarioInit_40_SyncCell<i32> {
    ScenarioInit_40_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_40: std::sync::OnceLock<ScenarioInit_40_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_40_get() -> &'static i32 {
    &ScenarioInit_40.get_or_init(|| unsafe { __static_init_ScenarioInit_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_40_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_40.get_or_init(|| unsafe { __static_init_ScenarioInit_40() });
    &mut (*(cell as *const ScenarioInit_40_SyncCell<i32> as *mut ScenarioInit_40_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellX_41_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellX_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellX_41_SyncCell<T> {}
unsafe impl<T> Send for MapCellX_41_SyncCell<T> {}

unsafe fn __static_init_MapCellX_41() -> MapCellX_41_SyncCell<i32> {
    MapCellX_41_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MapCellX_41: std::sync::OnceLock<MapCellX_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_41_get() -> &'static i32 {
    &MapCellX_41.get_or_init(|| unsafe { __static_init_MapCellX_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_41_get_mut() -> &'static mut i32 {
    let cell = MapCellX_41.get_or_init(|| unsafe { __static_init_MapCellX_41() });
    &mut (*(cell as *const MapCellX_41_SyncCell<i32> as *mut MapCellX_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellY_42_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellY_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellY_42_SyncCell<T> {}
unsafe impl<T> Send for MapCellY_42_SyncCell<T> {}

unsafe fn __static_init_MapCellY_42() -> MapCellY_42_SyncCell<i32> {
    MapCellY_42_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MapCellY_42: std::sync::OnceLock<MapCellY_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_42_get() -> &'static i32 {
    &MapCellY_42.get_or_init(|| unsafe { __static_init_MapCellY_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_42_get_mut() -> &'static mut i32 {
    let cell = MapCellY_42.get_or_init(|| unsafe { __static_init_MapCellY_42() });
    &mut (*(cell as *const MapCellY_42_SyncCell<i32> as *mut MapCellY_42_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellWidth_43_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellWidth_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellWidth_43_SyncCell<T> {}
unsafe impl<T> Send for MapCellWidth_43_SyncCell<T> {}

unsafe fn __static_init_MapCellWidth_43() -> MapCellWidth_43_SyncCell<i32> {
    MapCellWidth_43_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static MapCellWidth_43: std::sync::OnceLock<MapCellWidth_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_43_get() -> &'static i32 {
    &MapCellWidth_43.get_or_init(|| unsafe { __static_init_MapCellWidth_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_43_get_mut() -> &'static mut i32 {
    let cell = MapCellWidth_43.get_or_init(|| unsafe { __static_init_MapCellWidth_43() });
    &mut (*(cell as *const MapCellWidth_43_SyncCell<i32> as *mut MapCellWidth_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellHeight_44_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellHeight_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellHeight_44_SyncCell<T> {}
unsafe impl<T> Send for MapCellHeight_44_SyncCell<T> {}

unsafe fn __static_init_MapCellHeight_44() -> MapCellHeight_44_SyncCell<i32> {
    MapCellHeight_44_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static MapCellHeight_44: std::sync::OnceLock<MapCellHeight_44_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_44_get() -> &'static i32 {
    &MapCellHeight_44.get_or_init(|| unsafe { __static_init_MapCellHeight_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_44_get_mut() -> &'static mut i32 {
    let cell = MapCellHeight_44.get_or_init(|| unsafe { __static_init_MapCellHeight_44() });
    &mut (*(cell as *const MapCellHeight_44_SyncCell<i32> as *mut MapCellHeight_44_SyncCell<i32>)).0
}
pub unsafe fn hash_cstr(mut s: *const c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}

impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: i32) -> *const HouseTypeClass {
        return &(*HouseTypeTable_22_get_mut())
            [((house) + (1)) as usize];
    }
}
impl TriggerTypeClass {
pub unsafe fn operator_new(mut size: usize) -> *mut c_void {
        (*record_23_get_mut())
            .NewCalls
            .postfix_inc();
        if ((*record_23_get_mut()).NewTriggerFails != 0) {
            return std::ptr::null_mut();
        }
        let mut ptr: *mut c_void = cnc_malloc(size);
        if !(ptr).is_null() {
            {
                let mut byte_0 = ptr as *mut u8;
                for offset in 0..size {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ptr
            };
        }
        return ptr;
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*record_23_get_mut())
            .DeleteCalls
            .postfix_inc();
        if !(!(ptr).is_null()) {
            return;
        }
        let mut off: i64 = ((((ptr as *const c_char) as usize
            - ((*TriggerTable_46_get_mut()).as_mut_ptr()
                as *const c_char) as usize)
            / ::std::mem::size_of::<c_char>()) as i64);
        let mut sz: i64 = (::std::mem::size_of::<TriggerTypeClass>() as i64);
        if (((off) >= (0_i64)) && ((off) < ((16_i64) * (sz)))) && (((off) % (sz)) == (0_i64)) {
            return;
        }
        cnc_free(ptr);
    }
pub unsafe fn Edit(this: *mut Self) -> bool {
        (*record_23_get_mut())
            .EditTriggerCalls
            .postfix_inc();
        (*record_23_get_mut()).LastEditTriggerIdx =
            (*this).Idx;
        return (((*record_23_get_mut()).EditTriggerResult)
            != (0));
    }
pub unsafe fn As_Target(this: *mut Self) -> i64 {
        return (((2000) + ((*this).Idx)) as i64);
    }
pub unsafe fn Attaches_To(this: *mut Self) -> i32 {
        return (*record_23_get_mut()).AttachesResult;
    }
}

impl TerrainClass {
    pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*record_23_get_mut())
            .TerrainDeleteCalls
            .postfix_inc();
        if !(ptr).is_null() {
            let mut off: i64 = ((((ptr as *const c_char) as usize
                - ((*TerrainTable_48_get_mut()).as_mut_ptr()
                    as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64);
            let mut sz: i64 = (::std::mem::size_of::<TerrainClass>() as i64);
            (*record_23_get_mut()).LastDeletedTerrainIdx =
                if ((((off) >= (0_i64)) && ((off) < ((8_i64) * (sz))))
                    && (((off) % (sz)) == (0_i64)))
                {
                    (((off) / (sz)) as i32)
                } else {
                    -2_i32
                };
        } else {
            (*record_23_get_mut()).LastDeletedTerrainIdx =
                -1_i32;
        }
    }
}
impl TemplateTypeClass {
pub unsafe fn As_Reference(mut id: i32) -> *const TemplateTypeClass {
        (*record_23_get_mut())
            .TemplateAsRefCalls
            .postfix_inc();
        if ((id) < (0)) || ((id) >= (16)) {
            id = 0;
        }
        return &(*TemplateTable_49_get_mut())[(id) as usize];
    }
pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Full_Name(this: *mut Self, mut theme: i32) -> *const c_char {
        (unsafe {
            cnc_sprintf((*ThemeNameBuf_56_get_mut()).as_mut_ptr()
                    as *mut c_char, c"Theme%d".as_ptr(), Box::new([CrtArg::Signed(((theme as i32)) as i64)]))
        });
        return ((*ThemeNameBuf_56_get_mut()).as_mut_ptr())
            .cast_const();
    }
}
pub unsafe fn Init_Theater(mut theater: i32) {
    (*record_23_get_mut())
        .InitTheaterCalls
        .postfix_inc();
    (*record_23_get_mut()).LastInitTheater = (theater as i32);
}
pub unsafe fn Reset_Theater_Shapes() {
    (*record_23_get_mut())
        .ResetTheaterShapesCalls
        .postfix_inc();
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}

impl OverlayTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BulletTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AircraftTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl VesselTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_23_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        if ((cell) < (0)) || ((cell) >= (256)) {
            cell = 0;
        }
        return &mut (*CellTable_28_get_mut())
            [(cell) as usize];
    }
}
pub unsafe fn player_letter(mut player: ScenarioPlayerType) -> c_char {
    'switch: {
        match { (player as i32) } {
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_SPAIN as i32) => {
                return ('G' as c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GREECE as i32) => {
                return ('G' as c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_USSR as i32) => {
                return ('U' as c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32) => {
                return ('M' as c_char);
            }
            _ => {
                return ('U' as c_char);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(
        this: *mut Self,
        mut scen_num: i32,
        mut player: ScenarioPlayerType,
        mut dir: ScenarioDirType,
        mut var: ScenarioVarType,
    ) {
        (*record_23_get_mut())
            .SetScenarioNameCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSetScenNum = scen_num;
        (*record_23_get_mut()).LastSetScenPlayer =
            (player as i32);
        (*record_23_get_mut()).LastSetScenDir = (dir as i32);
        (*record_23_get_mut()).LastSetScenVar = (var as i32);
        (*this).Scenario = scen_num;
        (unsafe {
            cnc_sprintf(
                (*this).ScenarioName.as_mut_ptr(),
                c"SC%c%02d%c%c.INI".as_ptr(),
                Box::new([
                    CrtArg::Signed(((unsafe { player_letter(player) }) as i32) as i64),
                    CrtArg::Signed((scen_num) as i64),
                    CrtArg::Signed(((if ((var as i32) >= (0)) && ((var as i32) < (26)) {
                        ((('A' as c_char) as i32) + ((var as c_char) as i32))
                    } else {
                        (('A' as c_char) as i32)
                    })) as i64),
                    CrtArg::Signed((((if ((dir as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
                        ('E' as c_char)
                    } else {
                        ('W' as c_char)
                    }) as i32)) as i64),
                ]),
            )
        });
    }
}
pub unsafe fn Disect_Scenario_Name(
    mut name: *const c_char,
    scen_num: *mut i32,
    mut player: *mut ScenarioPlayerType,
    dir: *mut ScenarioDirType,
    var: *mut ScenarioVarType,
) {
    (*record_23_get_mut())
        .DisectCalls
        .postfix_inc();
    (*scen_num) = 0;
    (*player) = ScenarioPlayerType_SCEN_PLAYER_USSR;
    (*dir) = ScenarioDirType_SCEN_DIR_WEST;
    (*var) = ScenarioVarType_SCEN_VAR_A;
    if !(!(name).is_null()) {
        return;
    }
    if (((*name.offset((2) as isize)) as i32) == (('G' as c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_GREECE;
    } else if (((*name.offset((2) as isize)) as i32) == (('S' as c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_SPAIN;
    } else if (((*name.offset((2) as isize)) as i32) == (('M' as c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
    } else if (((*name.offset((2) as isize)) as i32) == (('U' as c_char) as i32)) {
        (*player) = ScenarioPlayerType_SCEN_PLAYER_USSR;
    }
    (*scen_num) = (unsafe { cnc_atoi(name.offset((3) as isize)) });
    if (((*name.offset((5) as isize)) as i32) >= (('A' as c_char) as i32))
        && (((*name.offset((5) as isize)) as i32) <= (('D' as c_char) as i32))
    {
        (*var) = ((((*name.offset((5) as isize)) as i32) - (('A' as c_char) as i32))
            as ScenarioVarType);
    }
    if (((*name.offset((6) as isize)) as i32) == (('E' as c_char) as i32)) {
        (*dir) = ScenarioDirType_SCEN_DIR_EAST;
    }
}
pub unsafe fn Clear_Vector(mut list: *mut PlayerListClass) {
    (*record_23_get_mut())
        .ClearVectorCalls
        .postfix_inc();
    if !(list).is_null() {
        (*list).Count_ = 0;
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*record_23_get_mut())
            .GamePaletteSetCalls
            .postfix_inc();
    }
}
pub unsafe fn Clear_Scenario() {
    (*record_23_get_mut())
        .ClearScenarioCalls
        .postfix_inc();
}
pub unsafe fn Fill_In_Data() {
    (*record_23_get_mut())
        .FillInDataCalls
        .postfix_inc();
}
pub unsafe fn Read_Scenario_INI(mut name: *const c_char) -> i32 {
    (*record_23_get_mut())
        .ReadScenarioINICalls
        .postfix_inc();
    (*record_23_get_mut()).LastReadScenarioHash =
        (unsafe { hash_cstr(name) });
    return (*record_23_get_mut()).ReadScenarioResult;
}
pub unsafe fn Write_Scenario_INI(mut name: *const c_char) {
    (*record_23_get_mut())
        .WriteScenarioINICalls
        .postfix_inc();
    (*record_23_get_mut()).LastWriteScenarioHash =
        (unsafe { hash_cstr(name) });
}

pub unsafe fn PNBubble_Sort(mut arr: *mut CCPtr_TriggerTypeClass_, mut count: i32) {
    (*record_23_get_mut())
        .SortCalls
        .postfix_inc();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop__2: while (((j) + (1)) < ((count) - (i))) {
                        'for_body_2: {
                            let mut a: *const c_char =
                                if !((*arr.offset((j) as isize)).Ptr).is_null() {
                                    ((*(*arr.offset((j) as isize)).Ptr).IniName.as_mut_ptr())
                                        .cast_const()
                                } else {
                                    c"".as_ptr()
                                };
                            let mut b: *const c_char =
                                if !((*arr.offset(((j) + (1)) as isize)).Ptr).is_null() {
                                    ((*(*arr.offset(((j) + (1)) as isize)).Ptr)
                                        .IniName
                                        .as_mut_ptr())
                                    .cast_const()
                                } else {
                                    c"".as_ptr()
                                };
                            if ((cnc_strcmp(a, b)) > (0)) {
                                let mut tmp: CCPtr_TriggerTypeClass_ = (*arr.offset((j) as isize));
                                (*arr.offset((j) as isize)) = (*arr.offset(((j) + (1)) as isize));
                                (*arr.offset(((j) + (1)) as isize)) = tmp;
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_23_get_mut())
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
pub unsafe fn Render(this: *mut Self) {
        (*record_23_get_mut())
            .RenderCalls
            .postfix_inc();
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i64) {
        (*record_23_get_mut())
            .SetTacticalCalls
            .postfix_inc();
        (*record_23_get_mut()).LastTacticalCoord = coord;
        (*this).TacticalCoord = coord;
    }
}

impl GraphicViewPortClass {
pub unsafe fn Lock(this: *mut Self) -> bool {
        (*record_23_get_mut())
            .LockCalls
            .postfix_inc();
        return (((*record_23_get_mut()).LogicLockResult)
            != (0));
    }
pub unsafe fn Unlock(this: *mut Self) {
        (*record_23_get_mut())
            .UnlockCalls
            .postfix_inc();
    }
pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_23_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_23_get_mut()).LastFillX1 = x1;
        (*record_23_get_mut()).LastFillY1 = y1;
        (*record_23_get_mut()).LastFillX2 = x2;
        (*record_23_get_mut()).LastFillY2 = y2;
        (*record_23_get_mut()).LastFillColor = color;
    }
pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_23_get_mut())
            .DrawRectCalls
            .postfix_inc();
        (*record_23_get_mut()).LastRectX1 = x1;
        (*record_23_get_mut()).LastRectY1 = y1;
        (*record_23_get_mut()).LastRectX2 = x2;
        (*record_23_get_mut()).LastRectY2 = y2;
        (*record_23_get_mut()).LastRectColor = color;
    }
pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (*record_23_get_mut())
            .PutPixelCalls
            .postfix_inc();
        (*record_23_get_mut()).LastPutPixelX = x;
        (*record_23_get_mut()).LastPutPixelY = y;
        (*record_23_get_mut()).LastPutPixelColor = color;
    }
pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_23_get_mut())
            .DrawLineCalls
            .postfix_inc();
    }
}

pub unsafe fn Get_Mouse_X() -> i32 {
    return (*(*Keyboard_37_get_mut())).MouseQX;
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    return (*(*Keyboard_37_get_mut())).MouseQY;
}
pub unsafe fn Set_Logic_Page(mut page: *mut c_void) -> *mut c_void {
    (*record_23_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
    return (*SeenBuff_36_get_mut());
}
pub unsafe fn fancy_record(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (*record_23_get_mut())
        .FancyCalls
        .postfix_inc();
    (*record_23_get_mut()).LastFancyTextHash = text_hash;
    (*record_23_get_mut()).LastFancyX = x;
    (*record_23_get_mut()).LastFancyY = y;
    (*record_23_get_mut()).LastFancyBack = back;
    (*record_23_get_mut()).LastFancyFlags = flags;
    (*record_23_get_mut()).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_72(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record((unsafe { hash_cstr(text) }), x, y, back, flags, 0) });
}
pub unsafe fn Fancy_Text_Print_73(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe { fancy_record((unsafe { hash_cstr(text) }), x, y, back, flags, quant) });
}
pub unsafe fn Plain_Text_Print(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*record_23_get_mut())
        .PlainTextCalls
        .postfix_inc();
    (*record_23_get_mut()).LastPlainTextHash =
        (unsafe { hash_cstr(text) });
    (*record_23_get_mut()).LastPlainX = x;
    (*record_23_get_mut()).LastPlainY = y;
    (*record_23_get_mut()).LastPlainFore = fore;
}
pub unsafe fn Dialog_Box(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_23_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_23_get_mut()).LastBoxX = x;
    (*record_23_get_mut()).LastBoxY = y;
    (*record_23_get_mut()).LastBoxW = w;
    (*record_23_get_mut()).LastBoxH = h;
}
pub unsafe fn Draw_Caption_76(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_23_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_23_get_mut()).LastCaptionHash = (text as i64);
}
pub unsafe fn Draw_Caption_77(mut text: *const c_char, mut x: i32, mut y: i32, mut w: i32) {
    (*record_23_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_23_get_mut()).LastCaptionHash =
        (unsafe { hash_cstr(text) });
}
pub unsafe fn Hide_Mouse() {
    (*record_23_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse() {
    (*record_23_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back() {
    (*record_23_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw(mut redraw: bool) {
    (*record_23_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Flag_Cell(mut cell: i32) {
    (*record_23_get_mut())
        .FlagCellCalls
        .postfix_inc();
    (*record_23_get_mut()).LastFlagCell = cell;
}
pub unsafe fn Detach_This_From_All(mut target: i64, mut all: bool) {
    (*record_23_get_mut())
        .DetachAllCalls
        .postfix_inc();
    (*record_23_get_mut()).LastDetachTarget = target;
}
impl WWMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: *const c_char) {
        (*record_23_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_23_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
}
pub unsafe fn WWMessageBox() -> *mut WWMessageBoxClass {
    return &mut (*messageBox_53_get_mut());
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*record_23_get_mut())
            .MFCDCalls
            .postfix_inc();
        (*record_23_get_mut()).LastMFCDHash =
            (unsafe { hash_cstr(filename) });
        return ((*SeenBuffStorage_55_get_mut()).as_mut_ptr()
            as *const c_void);
    }
}
pub unsafe fn CNC_MAPEDDLG_Record_Get() -> *mut MapeddlgStubRecord {
    return (&raw mut (*record_23_get_mut())
        as *mut MapeddlgStubRecord);
}
pub unsafe fn CNC_MAPEDDLG_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_23_get_mut())
            as *mut MapeddlgStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeddlgStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_23_get_mut())
            as *mut MapeddlgStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTypeTable_22_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTypeTable_22_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HousePtrs_24_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HousePtrs_24_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_45_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_45_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TriggerTable_46_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TriggerTable_46_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*ObjectTable_47_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ObjectTable_47_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TerrainTable_48_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TerrainClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TerrainTable_48_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TemplateTable_49_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TemplateTable_49_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*CellTable_28_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTable_28_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_51_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_51_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Scen_29_get_mut())
            as *mut ScenarioClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<ScenarioClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Scen_29_get_mut()) as *mut ScenarioClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Session_30_get_mut())
            as *mut SessionClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Session_30_get_mut())
            as *mut SessionClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*Theaters_19_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TheaterInfo; 3]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*Theaters_19_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*HouseTable_45_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*HouseTypeTable_22_get_mut())[(i) as usize]
                    .House = (((i) - (1)) as i32);
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TriggerTable_46_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*ObjectTable_47_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*TerrainTable_48_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*CellTable_28_get_mut())[(i) as usize]
                    .TType = -1_i32;
                (*CellTable_28_get_mut())[(i) as usize]
                    .TIcon = 0;
                (*CellTable_28_get_mut())[(i) as usize]
                    .IsWaypoint = 0;
                (*CellTable_28_get_mut())[(i) as usize]
                    .LandTypeVal = 0;
                (*CellTable_28_get_mut())[(i) as usize]
                    .Occupier = std::ptr::null_mut();
                (*CellTable_28_get_mut())[(i) as usize]
                    .Terrain = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*PlayerPtr_25_get_mut()) = std::ptr::null_mut();
    (*TriggerTypes_26_get_mut()).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TriggerTypes_26_get_mut()).Items
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*Scen_29_get_mut()).Theater =
        (anon_11_THEATER_TEMPERATE as i32);
    (*Scen_29_get_mut()).TransitTheme =
        (anon_15_THEME_NONE as i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*Scen_29_get_mut()).Waypoint[(i) as usize] =
                    -1_i32;
            }
            i.postfix_inc();
        }
    }
    (*Base_32_get_mut()).House = (anon_10_HOUSE_NONE as i32);
    (*LastTheater_12_get_mut()) =
        (anon_11_THEATER_NONE as i32);
    (*ScenarioInit_40_get_mut()) = 0;
    (*MapCellX_41_get_mut()) = 0;
    (*MapCellY_42_get_mut()) = 0;
    (*MapCellWidth_43_get_mut()) = 32;
    (*MapCellHeight_44_get_mut()) = 32;
    (*Rule_21_get_mut()).MaxIQ = 4;
    (*record_23_get_mut()).LogicLockResult = 1;
    (*record_23_get_mut()).ReadScenarioResult = 1;
    (*record_23_get_mut()).AttachesResult = 3;
    (*record_23_get_mut()).ListIndexOverride = -1_i32;
    (*record_23_get_mut()).EditTriggerResult = 1;
}
pub unsafe fn CNC_MAPEDDLG_NewTriggerFails_Set(mut value: i32) {
    (*record_23_get_mut()).NewTriggerFails = value;
}
pub unsafe fn CNC_MAPEDDLG_EditTrigger_Set(mut result: i32) {
    (*record_23_get_mut()).EditTriggerResult = result;
}
pub unsafe fn CNC_MAPEDDLG_Attaches_Set(mut result: i32) {
    (*record_23_get_mut()).AttachesResult = result;
}
pub unsafe fn CNC_MAPEDDLG_Input_Set(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (32)) {
        (*record_23_get_mut()).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*record_23_get_mut()).InputSeqLen))
        {
            (*record_23_get_mut()).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDDLG_Input_Clear() {
    (*record_23_get_mut()).InputSeqLen = 0;
    (*record_23_get_mut()).InputPos = 0;
}
pub unsafe fn CNC_MAPEDDLG_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_51_get_mut()).MouseQX = x;
    (*KeyboardInstance_51_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDDLG_LogicLock_Set(mut result: i32) {
    (*record_23_get_mut()).LogicLockResult = result;
}
pub unsafe fn CNC_MAPEDDLG_ReadScenario_Set(mut result: i32) {
    (*record_23_get_mut()).ReadScenarioResult = result;
}
pub unsafe fn CNC_MAPEDDLG_ListIndex_Set(mut value: i32) {
    (*record_23_get_mut()).ListIndexOverride = value;
}
pub unsafe fn CNC_MAPEDDLG_Scen_Set(mut field: i32, mut value: i64) {
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*Scen_29_get_mut()).Scenario = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*Scen_29_get_mut()).Theater = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*Scen_29_get_mut()).IntroMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*Scen_29_get_mut()).BriefMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*Scen_29_get_mut()).ActionMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*Scen_29_get_mut()).WinMovie = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*Scen_29_get_mut()).LoseMovie =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 7 => {
                (*Scen_29_get_mut()).TransitTheme =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 8 => {
                (*Scen_29_get_mut()).Waypoint[(98) as usize] =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 9 => {
                (*Scen_29_get_mut()).Waypoint[(99) as usize] =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 10 => {
                (*Scen_29_get_mut()).IsToInherit =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 11 => {
                (*Scen_29_get_mut()).IsToCarryOver =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 12 => {
                (*Scen_29_get_mut()).IsTanyaEvac =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 13 => {
                (*Scen_29_get_mut()).IsEndOfGame =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 14 => {
                (*Scen_29_get_mut()).IsInheritTimer =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 15 => {
                (*Scen_29_get_mut()).IsNoSpyPlane =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 16 => {
                (*Scen_29_get_mut()).IsSkipScore =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 17 => {
                (*Scen_29_get_mut()).IsNoMapSel =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 18 => {
                (*Scen_29_get_mut()).IsOneTimeOnly =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 19 => {
                (*Scen_29_get_mut()).IsTruckCrate =
                    ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 20 => {
                (*Scen_29_get_mut()).IsMoneyTiberium =
                    ((value) != (0_i64));
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_ScenName_Set(mut name: *const c_char) {
    (unsafe {
        cnc_sprintf((*Scen_29_get_mut())
                .ScenarioName
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn CNC_MAPEDDLG_ScenDescription_Set(mut text: *const c_char) {
    (unsafe {
        cnc_sprintf((*Scen_29_get_mut())
                .Description
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn CNC_MAPEDDLG_House_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut h: *mut HouseClass =
        (&mut (*HouseTable_45_get_mut())[(idx) as usize]
            as *mut HouseClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*h).Class =
                    (&mut (*HouseTypeTable_22_get_mut())
                        [((value) + (1_i64)) as usize] as *mut HouseTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 1 => {
                (*h).IsHuman = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 2 => {
                (*h).IsPlayerControl = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 3 => {
                (*h).Allies = value;
                break 'switch;
            }
            __v if __v == 4 => {
                (*h).RemapColor = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (*HousePtrs_24_get_mut())[(idx) as usize] = h;
}
pub unsafe fn CNC_MAPEDDLG_HouseControl_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut c: *mut HouseStaticClass =
        (&mut (*HouseTable_45_get_mut())[(idx) as usize]
            .Control as *mut HouseStaticClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).InitialCredits = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).TechLevel = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).Edge = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).MaxUnit = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).MaxInfantry = (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).IQ = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*c).Allies = value;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_HouseName_Set(mut idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            cnc_sprintf((*HouseTypeTable_22_get_mut())[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
}
pub unsafe fn CNC_MAPEDDLG_Trigger_Set(mut idx: i32, mut field: i32, mut value: i64) {
    (*TriggerTable_46_get_mut())[(idx) as usize].Idx = idx;
    if (((idx) + (1)) > ((*TriggerTypes_26_get_mut()).Count_))
    {
        (*TriggerTypes_26_get_mut()).Count_ = ((idx) + (1));
        (*TriggerTypes_26_get_mut()).Items[(idx) as usize] =
            (&mut (*TriggerTable_46_get_mut())[(idx) as usize]
                as *mut TriggerTypeClass);
    }
}
pub unsafe fn CNC_MAPEDDLG_TriggerName_Set(mut idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            cnc_sprintf((*TriggerTable_46_get_mut())[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
    if (((idx) + (1)) > ((*TriggerTypes_26_get_mut()).Count_))
    {
        (*TriggerTypes_26_get_mut()).Count_ = ((idx) + (1));
        (*TriggerTypes_26_get_mut()).Items[(idx) as usize] =
            (&mut (*TriggerTable_46_get_mut())[(idx) as usize]
                as *mut TriggerTypeClass);
    }
}
pub unsafe fn CNC_MAPEDDLG_TheaterName_Set(mut idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (anon_11_THEATER_COUNT as i32)) {
        (unsafe {
            cnc_sprintf((*Theaters_19_get_mut())[(idx) as usize]
                    .Name
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
}
pub unsafe fn CNC_MAPEDDLG_Cell_Set(mut cell: i32, mut field: i32, mut value: i64) {
    let mut c: *mut CellClass = (&mut (*CellTable_28_get_mut())
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).TType = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).TIcon = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).IsWaypoint = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).LandTypeVal = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).Occupier = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*ObjectTable_47_get_mut())
                        [(value) as usize] as *mut ObjectClass)
                };
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).Terrain = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*TerrainTable_48_get_mut())
                        [(value) as usize] as *mut TerrainClass)
                };
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_Object_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*ObjectTable_47_get_mut())[(idx) as usize]
            .OwnerHouse = (value as i32);
    }
}
pub unsafe fn CNC_MAPEDDLG_Template_Set(mut idx: i32, mut theater_mask: i32) {
    if ((idx) >= (0)) && ((idx) < (16)) {
        (*TemplateTable_49_get_mut())[(idx) as usize]
            .Theater = (theater_mask as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_Terrain_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*TerrainTable_48_get_mut())[(idx) as usize].Class =
            if ((value) < (0_i64)) {
                std::ptr::null_mut()
            } else {
                (&mut (*TerrainTypeTable_50_get_mut())
                    [(value) as usize] as *mut TerrainTypeClass)
            };
    } else if ((field) == (1)) {
        (*TerrainTypeTable_50_get_mut())[(idx) as usize]
            .Theater = (value as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_Session_Set(mut field: i32, mut value: i64) {
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*Session_30_get_mut()).NumPlayers =
                    (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*Session_30_get_mut()).House = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*Session_30_get_mut()).ColorIdx =
                    (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDDLG_SessionHandle_Set(mut name: *const c_char) {
    (unsafe {
        cnc_sprintf((*Session_30_get_mut())
                .Handle
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn CNC_MAPEDDLG_Rule_Set(mut value: i32) {
    (*Rule_21_get_mut()).MaxIQ = value;
}
pub unsafe fn CNC_MAPEDDLG_LastTheater_Set(mut value: i32) {
    (*LastTheater_12_get_mut()) = (value as i32);
}
pub unsafe fn CNC_MAPEDDLG_Trigger_Ptr(mut idx: i32) -> *mut TriggerTypeClass {
    return (&mut (*TriggerTable_46_get_mut())[(idx) as usize]
        as *mut TriggerTypeClass);
}
pub unsafe fn CNC_MAPEDDLG_Object_Ptr(mut idx: i32) -> *mut ObjectClass {
    return (&mut (*ObjectTable_47_get_mut())[(idx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn CNC_MAPEDDLG_House_Ptr(mut idx: i32) -> *mut HouseClass {
    return (&mut (*HouseTable_45_get_mut())[(idx) as usize]
        as *mut HouseClass);
}

impl MapEditClass {
pub unsafe fn New_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = 0_i32;
        let mut player: ScenarioPlayerType = (0 as c_char);
        let mut dir: ScenarioDirType = (0 as c_char);
        let mut var: ScenarioVarType = (0 as c_char);
        (unsafe {
            Disect_Scenario_Name(
                ((*Scen_29_get_mut())
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        let mut rc: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        if !(*PlayerPtr_25_get_mut()).is_null() {
            'switch: {
                match {
                    (*(*(*PlayerPtr_25_get_mut())).Class).House
                } {
                    __v if __v == (anon_10_HOUSE_SPAIN as i32) => {
                        player = ScenarioPlayerType_SCEN_PLAYER_SPAIN;
                        break 'switch;
                    }
                    __v if __v == (anon_10_HOUSE_GREECE as i32) => {
                        player = ScenarioPlayerType_SCEN_PLAYER_GREECE;
                        break 'switch;
                    }
                    _ => {
                        player = ScenarioPlayerType_SCEN_PLAYER_USSR;
                        break 'switch;
                    }
                }
            };
        }
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"New Scenario".as_ptr(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (*ScenarioInit_40_get_mut()).postfix_inc();
        (unsafe { Clear_Scenario() });
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*Scen_29_get_mut()),
                scen_num,
                player,
                dir,
                var,
            )
        });
        house = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((house) < (anon_10_HOUSE_COUNT as i32)) {
            'for_body: {
                {
                    let mut __p: *mut HouseClass = Box::leak(Box::new(std::mem::zeroed()));
                    HouseClass::construct_1(__p, house);
                    __p
                };
            }
            house.postfix_inc();
        }
        'switch: {
            match { (player as i32) } {
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI1 as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_USSR as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_USSR as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*Base_32_get_mut()).House =
                        (anon_10_HOUSE_SPAIN as i32);
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_SPAIN as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_SPAIN as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*Base_32_get_mut()).House =
                        (anon_10_HOUSE_USSR as i32);
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GREECE as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GREECE as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*Base_32_get_mut()).House =
                        (anon_10_HOUSE_USSR as i32);
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Fill_In_Data() });
        (unsafe { MapEditClass::Size_Map(this, -1_i32, -1_i32, 30, 30) });
        (*Scen_29_get_mut()).Waypoint[(99) as usize] = (unsafe {
            XY_Cell(
                ((*MapCellX_41_get_mut())
                    + ((*MapCellWidth_43_get_mut()) / (2))),
                ((*MapCellY_42_get_mut())
                    + ((*MapCellHeight_44_get_mut()) / (2))),
            )
        });
        (*Scen_29_get_mut()).Waypoint[(98) as usize] = (unsafe {
            XY_Cell(
                ((*MapCellX_41_get_mut())
                    + ((*MapCellWidth_43_get_mut()) / (2))),
                ((*MapCellY_42_get_mut())
                    + ((*MapCellHeight_44_get_mut()) / (2))),
            )
        });
        (*(unsafe {
            let _cell: i32 = ((*this).TacticalCoord as i32);
            MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
        }))
        .IsWaypoint = 1;
        (unsafe { Flag_Cell((unsafe { Coord_Cell((*this).TacticalCoord) })) });
        (unsafe {
            MouseClass::Set_Tactical_Position(this as *mut MouseClass,
                (unsafe {
                    Cell_Coord(
                        ((((*Scen_29_get_mut()).Waypoint
                            [(98) as usize])
                            - (((128) * (4)) * (1)))
                            - ((5) * (1))),
                    )
                }),
            )
        });
        (*ScenarioInit_40_get_mut()).postfix_dec();
        return (0);
    }
pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = 0_i32;
        let mut player: ScenarioPlayerType = (0 as c_char);
        let mut dir: ScenarioDirType = (0 as c_char);
        let mut var: ScenarioVarType = (0 as c_char);
        (unsafe {
            Disect_Scenario_Name(
                ((*Scen_29_get_mut())
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        let mut rc: i32 = 0_i32;
        let mut who: *mut NodeNameType = std::ptr::null_mut();
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Load Scenario".as_ptr(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*Scen_29_get_mut()),
                scen_num,
                player,
                dir,
                var,
            )
        });
        if ((player as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (unsafe {
                Clear_Vector(
                    (&mut (*Session_30_get_mut()).Players
                        as *mut PlayerListClass),
                )
            });
            who = {
                let mut __p: *mut NodeNameType = Box::leak(Box::new(std::mem::zeroed()));
                
                __p
            };
            (unsafe {
                cnc_strcpy(
                    (*who).Name.as_mut_ptr(),
                    ((*Session_30_get_mut())
                        .Handle
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Player.House =
                (*Session_30_get_mut()).House;
            (*who).Player.Color =
                (*Session_30_get_mut()).ColorIdx;
            (unsafe {
                PlayerListClass::Add(
                    &raw mut (*Session_30_get_mut()).Players,
                    who,
                )
            });
            (*Session_30_get_mut()).NumPlayers = 1;
            (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
        } else {
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Clear_Scenario() });
        if ((unsafe {
            Read_Scenario_INI(
                ((*Scen_29_get_mut())
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        }) == (0))
        {
            if (((*Scen_29_get_mut()).Scenario) < (20))
                && (((*Scen_29_get_mut()).ScenarioName
                    [(2) as usize] as i32)
                    == (('G' as c_char) as i32))
            {
                (unsafe {
                    WWMessageBoxClass::Process(
                        &raw mut (*(unsafe { WWMessageBox() })),
                        c"Please insert Red Alert CD1".as_ptr(),
                    )
                });
            } else if (((*Scen_29_get_mut()).Scenario) < (20))
                && (((*Scen_29_get_mut()).ScenarioName
                    [(2) as usize] as i32)
                    == (('U' as c_char) as i32))
            {
                (unsafe {
                    WWMessageBoxClass::Process(
                        &raw mut (*(unsafe { WWMessageBox() })),
                        c"Please insert Red Alert CD2".as_ptr(),
                    )
                });
            } else {
                (unsafe {
                    WWMessageBoxClass::Process(
                        &raw mut (*(unsafe { WWMessageBox() })),
                        c"Unable to read scenario!".as_ptr(),
                    )
                });
            }
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HidPage_34_get_mut()),
                )
            });
            (unsafe { Flag_To_Redraw(true) });
            (unsafe { MouseClass::Render(this as *mut MouseClass) });
        } else {
            (unsafe { Fill_In_Data() });
            (unsafe {
                PaletteClass::Set(
                    &raw mut (*GamePalette_31_get_mut()),
                )
            });
        }
        return (0);
    }
pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = 0_i32;
        let mut player: ScenarioPlayerType = (0 as c_char);
        let mut dir: ScenarioDirType = (0 as c_char);
        let mut var: ScenarioVarType = (0 as c_char);
        (unsafe {
            Disect_Scenario_Name(
                ((*Scen_29_get_mut())
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        let mut rc: i32 = 0_i32;
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Save Scenario".as_ptr(),
                &mut scen_num,
                &mut player,
                &mut dir,
                &mut var,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe {
            ScenarioClass::Set_Scenario_Name(
                &raw mut (*Scen_29_get_mut()),
                scen_num,
                player,
                dir,
                var,
            )
        });
        'switch: {
            match { (player as i32) } {
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_USSR as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_USSR as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_SPAIN as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_SPAIN as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GREECE as i32) => {
                    (*PlayerPtr_25_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GREECE as i32)) });
                    (*(*PlayerPtr_25_get_mut())).IsHuman =
                        true;
                    (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe {
            Write_Scenario_INI(
                ((*Scen_29_get_mut())
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        return (0);
    }
pub unsafe fn Pick_Scenario(
        this: *mut Self,
        mut caption: *const c_char,
        scen_nump: *mut i32,
        playerp: *mut ScenarioPlayerType,
        dirp: *mut ScenarioDirType,
        varp: *mut ScenarioVarType,
    ) -> i32 {
        let mut cancel: bool = false;
        let mut scen_buf: [c_char; 10] = [(0 as c_char); 10];
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut editbtn: EditClass = std::mem::zeroed();
    EditClass::construct_1(&raw mut editbtn, 
                (anon_118_BUTTON_SCENARIO as i32),
                scen_buf.as_mut_ptr(),
                5,
                ((16) | (64)),
                (anon_117_D_SCEN_X as i32),
                (anon_117_D_SCEN_Y as i32),
                (anon_117_D_SCEN_W as i32),
                (anon_117_D_SCEN_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut varabtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varabtn, 
                (anon_118_BUTTON_VAR_A as i32),
                c"A".as_ptr(),
                32,
                (anon_117_D_VARA_X as i32),
                (anon_117_D_VARA_Y as i32),
                (anon_117_D_VARA_W as i32),
                (anon_117_D_VARA_H as i32)
            );
        let mut varbbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varbbtn, 
                (anon_118_BUTTON_VAR_B as i32),
                c"B".as_ptr(),
                32,
                (anon_117_D_VARB_X as i32),
                (anon_117_D_VARB_Y as i32),
                (anon_117_D_VARB_W as i32),
                (anon_117_D_VARB_H as i32)
            );
        let mut varcbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varcbtn, 
                (anon_118_BUTTON_VAR_C as i32),
                c"C".as_ptr(),
                32,
                (anon_117_D_VARC_X as i32),
                (anon_117_D_VARC_Y as i32),
                (anon_117_D_VARC_W as i32),
                (anon_117_D_VARC_H as i32)
            );
        let mut vardbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut vardbtn, 
                (anon_118_BUTTON_VAR_D as i32),
                c"D".as_ptr(),
                32,
                (anon_117_D_VARD_X as i32),
                (anon_117_D_VARD_Y as i32),
                (anon_117_D_VARD_W as i32),
                (anon_117_D_VARD_H as i32)
            );
        let mut gdibtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut gdibtn, 
                (anon_118_BUTTON_GDI as i32),
                c"North (Spain)".as_ptr(),
                32,
                (anon_117_D_GDI_X as i32),
                (anon_117_D_GDI_Y as i32),
                (anon_117_D_GDI_W as i32),
                (anon_117_D_GDI_H as i32)
            );
        let mut nodbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut nodbtn, 
                (anon_118_BUTTON_NOD as i32),
                c"South (Greece)".as_ptr(),
                32,
                (anon_117_D_NOD_X as i32),
                (anon_117_D_NOD_Y as i32),
                (anon_117_D_NOD_W as i32),
                (anon_117_D_NOD_H as i32)
            );
        let mut neubtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut neubtn, 
                (anon_118_BUTTON_NEUTRAL as i32),
                (*(unsafe { HouseTypeClass::As_Reference((anon_10_HOUSE_USSR as i32),) }))
                    .IniName
                    .as_ptr(),
                32,
                (anon_117_D_NEU_X as i32),
                (anon_117_D_NEU_Y as i32),
                (anon_117_D_NEU_W as i32),
                (anon_117_D_NEU_H as i32)
            );
        let mut playermbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut playermbtn, 
                (anon_118_BUTTON_MPLAYER as i32),
                c"Multiplayer".as_ptr(),
                32,
                (anon_117_D_MPLAYER_X as i32),
                (anon_117_D_MPLAYER_Y as i32),
                (anon_117_D_MPLAYER_W as i32),
                (anon_117_D_MPLAYER_H as i32)
            );
        let mut eastbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut eastbtn, 
                (anon_118_BUTTON_EAST as i32),
                c"East".as_ptr(),
                32,
                (anon_117_D_EAST_X as i32),
                (anon_117_D_EAST_Y as i32),
                (anon_117_D_EAST_W as i32),
                (anon_117_D_EAST_H as i32)
            );
        let mut westbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut westbtn, 
                (anon_118_BUTTON_WEST as i32),
                c"West".as_ptr(),
                32,
                (anon_117_D_WEST_X as i32),
                (anon_117_D_WEST_Y as i32),
                (anon_117_D_WEST_W as i32),
                (anon_117_D_WEST_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_118_BUTTON_OK as i32),
                100,
                32,
                (anon_117_D_OK_X as i32),
                (anon_117_D_OK_Y as i32),
                (anon_117_D_OK_W as i32),
                (anon_117_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_118_BUTTON_CANCEL as i32),
                101,
                32,
                (anon_117_D_CANCEL_X as i32),
                (anon_117_D_CANCEL_Y as i32),
                (anon_117_D_CANCEL_W as i32),
                (anon_117_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_36_get_mut()))
        });
        (unsafe {
            cnc_sprintf(
                scen_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(*scen_nump).into()]),
            )
        });
        (unsafe { EditClass::Set_Text(&raw mut editbtn, (scen_buf.as_mut_ptr()).cast_const(), 5) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn as *mut GadgetClass) });
        'switch: {
            match { ((*varp) as i32) } {
                __v if __v == (ScenarioVarType_SCEN_VAR_A as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varabtn as *mut GadgetClass) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_B as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varbbtn as *mut GadgetClass) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_C as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varcbtn as *mut GadgetClass) });
                    break 'switch;
                }
                __v if __v == (ScenarioVarType_SCEN_VAR_D as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut vardbtn as *mut GadgetClass) });
                    break 'switch;
                }
                _ => {}
            }
        };
        commands = (&raw mut editbtn as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut varabtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varbbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut varcbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut vardbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut neubtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut playermbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut eastbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut westbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut neubtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn as *mut GadgetClass) });
        if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut playermbtn as *mut GadgetClass) });
        } else {
            if !(*PlayerPtr_25_get_mut()).is_null() {
                'switch: {
                    match {
                        (*(*(*PlayerPtr_25_get_mut())).Class)
                            .House
                    } {
                        __v if __v == (anon_10_HOUSE_SPAIN as i32) => {
                            (unsafe { GadgetClass::Turn_On(&raw mut gdibtn as *mut GadgetClass) });
                            break 'switch;
                        }
                        __v if __v == (anon_10_HOUSE_GREECE as i32) => {
                            (unsafe { GadgetClass::Turn_On(&raw mut nodbtn as *mut GadgetClass) });
                            break 'switch;
                        }
                        __v if __v == (anon_10_HOUSE_USSR as i32) => {
                            (unsafe { GadgetClass::Turn_On(&raw mut neubtn as *mut GadgetClass) });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
        }
        (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut westbtn as *mut GadgetClass) });
        if (((*dirp) as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut eastbtn as *mut GadgetClass) });
        } else {
            (unsafe { GadgetClass::Turn_On(&raw mut westbtn as *mut GadgetClass) });
        }
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            if display {
                (unsafe { Hide_Mouse() });
                (unsafe {
                    Dialog_Box(
                        (anon_117_D_DIALOG_X as i32),
                        (anon_117_D_DIALOG_Y as i32),
                        (anon_117_D_DIALOG_W as i32),
                        (anon_117_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_77(
                        caption,
                        (anon_117_D_DIALOG_X as i32),
                        (anon_117_D_DIALOG_Y as i32),
                        (anon_117_D_DIALOG_W as i32),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_72(
                        c"Scenario".as_ptr(),
                        ((anon_117_D_DIALOG_CX as i32) - (5)),
                        (anon_117_D_SCEN_Y as i32),
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        (((2) | (16)) | (64)),
                    )
                });
                (unsafe { GadgetClass::Draw_All_7(&raw mut (*(commands as *mut GadgetClass))) });
                (unsafe { Show_Mouse() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_118_BUTTON_VAR_A as i32) | (32768))
                        || __v == ((anon_118_BUTTON_VAR_B as i32) | (32768))
                        || __v == ((anon_118_BUTTON_VAR_C as i32) | (32768))
                        || __v == ((anon_118_BUTTON_VAR_D as i32) | (32768)) =>
                    {
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn as *mut GadgetClass) });
                        'switch_2: {
                            match { input } {
                                __v if __v == ((anon_118_BUTTON_VAR_A as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_A;
                                    (unsafe { GadgetClass::Turn_On(&raw mut varabtn as *mut GadgetClass) });
                                    break 'switch_2;
                                }
                                __v if __v == ((anon_118_BUTTON_VAR_B as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_B;
                                    (unsafe { GadgetClass::Turn_On(&raw mut varbbtn as *mut GadgetClass) });
                                    break 'switch_2;
                                }
                                __v if __v == ((anon_118_BUTTON_VAR_C as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_C;
                                    (unsafe { GadgetClass::Turn_On(&raw mut varcbtn as *mut GadgetClass) });
                                    break 'switch_2;
                                }
                                __v if __v == ((anon_118_BUTTON_VAR_D as i32) | (32768)) => {
                                    (*varp) = ScenarioVarType_SCEN_VAR_D;
                                    (unsafe { GadgetClass::Turn_On(&raw mut vardbtn as *mut GadgetClass) });
                                    break 'switch_2;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == ((anon_118_BUTTON_EAST as i32) | (32768))
                        || __v == ((anon_118_BUTTON_WEST as i32) | (32768)) =>
                    {
                        (unsafe { GadgetClass::Turn_Off(&raw mut westbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn as *mut GadgetClass) });
                        'switch_3: {
                            match { input } {
                                __v if __v == ((anon_118_BUTTON_EAST as i32) | (32768)) => {
                                    (*dirp) = ScenarioDirType_SCEN_DIR_EAST;
                                    (unsafe { GadgetClass::Turn_On(&raw mut eastbtn as *mut GadgetClass) });
                                    break 'switch_3;
                                }
                                __v if __v == ((anon_118_BUTTON_WEST as i32) | (32768)) => {
                                    (*dirp) = ScenarioDirType_SCEN_DIR_WEST;
                                    (unsafe { GadgetClass::Turn_On(&raw mut westbtn as *mut GadgetClass) });
                                    break 'switch_3;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == ((anon_118_BUTTON_GDI as i32) | (32768))
                        || __v == ((anon_118_BUTTON_NOD as i32) | (32768))
                        || __v == ((anon_118_BUTTON_NEUTRAL as i32) | (32768))
                        || __v == ((anon_118_BUTTON_MPLAYER as i32) | (32768)) =>
                    {
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut neubtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn as *mut GadgetClass) });
                        'switch_4: {
                            match { input } {
                                __v if __v == ((anon_118_BUTTON_GDI as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_SPAIN;
                                    (unsafe { GadgetClass::Turn_On(&raw mut gdibtn as *mut GadgetClass) });
                                    break 'switch_4;
                                }
                                __v if __v == ((anon_118_BUTTON_NOD as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_GREECE;
                                    (unsafe { GadgetClass::Turn_On(&raw mut nodbtn as *mut GadgetClass) });
                                    break 'switch_4;
                                }
                                __v if __v == ((anon_118_BUTTON_NEUTRAL as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_USSR;
                                    (unsafe { GadgetClass::Turn_On(&raw mut neubtn as *mut GadgetClass) });
                                    break 'switch_4;
                                }
                                __v if __v == ((anon_118_BUTTON_MPLAYER as i32) | (32768)) => {
                                    (*playerp) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
                                    (unsafe { GadgetClass::Turn_On(&raw mut playermbtn as *mut GadgetClass) });
                                    break 'switch_4;
                                }
                                _ => {}
                            }
                        };
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_118_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_118_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_118_BUTTON_SCENARIO as i32) | (32768)) => {
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_34_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        }
        (*scen_nump) = (unsafe { cnc_atoi((scen_buf.as_mut_ptr()).cast_const()) });
        return (0);
    }
pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut cancel: bool = false;
        let mut input: i32 = 0_i32;
        let mut grabbed: i32 = 0;
        let mut map_x1: i32 = 0_i32;
        let mut map_x2: i32 = 0_i32;
        let mut map_y1: i32 = 0_i32;
        let mut map_y2: i32 = 0_i32;
        let mut delta1: i32 = 0_i32;
        let mut delta2: i32 = 0_i32;
        let mut mx: i32 = 0_i32;
        let mut my: i32 = 0_i32;
        let mut txt_x: i32 = 0_i32;
        let mut txt_y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut color: i32 = 0_i32;
        let mut occupier: *mut ObjectClass = std::ptr::null_mut();
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_121_BUTTON_OK as i32),
                100,
                32,
                (anon_120_D_OK_X as i32),
                (anon_120_D_OK_Y as i32),
                (anon_120_D_OK_W as i32),
                (anon_120_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_121_BUTTON_CANCEL as i32),
                101,
                32,
                (anon_120_D_CANCEL_X as i32),
                (anon_120_D_CANCEL_Y as i32),
                (anon_120_D_CANCEL_W as i32),
                (anon_120_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_36_get_mut()))
        });
        if ((x) == (-1_i32)) {
            map_x1 = (((anon_120_D_BORD_X1 as i32) + (((128) - (w)) / (2))) + (1));
        } else {
            map_x1 = (((anon_120_D_BORD_X1 as i32) + (x)) + (1));
        }
        if ((y) == (-1_i32)) {
            map_y1 = (((anon_120_D_BORD_Y1 as i32) + (((128) - (h)) / (2))) + (1));
        } else {
            map_y1 = (((anon_120_D_BORD_Y1 as i32) + (y)) + (1));
        }
        map_x2 = (((map_x1) + (w)) - (1));
        map_y2 = (((map_y1) + (h)) - (1));
        commands = (&raw mut okbtn as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        display = RedrawType_REDRAW_ALL;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_120_D_DIALOG_X as i32),
                            (anon_120_D_DIALOG_Y as i32),
                            (anon_120_D_DIALOG_W as i32),
                            (anon_120_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_76(
                            102,
                            (anon_120_D_DIALOG_X as i32),
                            (anon_120_D_DIALOG_Y as i32),
                            (anon_120_D_DIALOG_W as i32),
                        )
                    });
                    if (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*LogicPage_35_get_mut())),
                        )
                    }) {
                        (unsafe {
                            GraphicViewPortClass::Draw_Rect(
                                &raw mut (*(*LogicPage_35_get_mut())),
                                (anon_120_D_BORD_X1 as i32),
                                (anon_120_D_BORD_Y1 as i32),
                                (anon_120_D_BORD_X2 as i32),
                                (anon_120_D_BORD_Y2 as i32),
                                (*scheme).Shadow,
                            )
                        });
                        txt_x = ((anon_120_D_BORD_X2 as i32) + (15));
                        txt_y = (anon_120_D_BORD_Y1 as i32);
                        (unsafe {
                            Plain_Text_Print(
                                c"Clear Terrain".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_CLEAR) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Water".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_WATER) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Tiberium".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_TIBERIUM) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Rock".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_ROCK) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Wall".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_WALL) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Beach".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_BEACH) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Rough".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_ROUGH) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"River".as_ptr(),
                                txt_x,
                                txt_y,
                                (*GroundColor_18_get_mut())
                                    [(LandTypeEnum_LAND_RIVER) as usize],
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Terrain Object".as_ptr(),
                                txt_x,
                                txt_y,
                                9,
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_y += 8;
                        (unsafe {
                            Plain_Text_Print(
                                c"Starting Cell".as_ptr(),
                                txt_x,
                                txt_y,
                                15,
                                0,
                                ((128) | (16)),
                            )
                        });
                        txt_x =
                            ((anon_120_D_DIALOG_X as i32) + ((anon_120_D_DIALOG_W as i32) / (8)));
                        txt_y = ((((anon_120_D_DIALOG_Y as i32) + (anon_120_D_DIALOG_H as i32))
                            - (anon_120_D_OK_H as i32))
                            - (43));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c"  X".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c"  Y".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c" Width".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_72(
                                c" Height".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                            )
                        });
                        (unsafe {
                            GraphicViewPortClass::Unlock(
                                &raw mut (*(*LogicPage_35_get_mut())),
                            )
                        });
                    }
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*(commands as *mut GadgetClass))) });
                }
                if ((display as i32) >= (RedrawType_REDRAW_MAP as i32)) {
                    if (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*LogicPage_35_get_mut())),
                        )
                    }) {
                        (unsafe {
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*LogicPage_35_get_mut())),
                                ((anon_120_D_BORD_X1 as i32) + (1)),
                                ((anon_120_D_BORD_Y1 as i32) + (1)),
                                ((anon_120_D_BORD_X2 as i32) - (1)),
                                ((anon_120_D_BORD_Y2 as i32) - (1)),
                                0,
                            )
                        });
                        cell = 0;
                        'loop__3: while ((cell) < (256)) {
                            'for_body: {
                                occupier = (unsafe {
                                    CellClass::Cell_Occupier(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell)
                                        })),
                                    )
                                });
                                if (occupier).is_null() {
                                    color = (*GroundColor_18_get_mut())[(unsafe {
                                        CellClass::Land_Type(
                                            &raw mut (*(unsafe {
                                                MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell)
                                            })),
                                        )
                                    }) as usize];
                                    (unsafe {
                                        let _x: i32 = (((anon_120_D_BORD_X1 as i32)
                                            + (unsafe { Cell_X(cell) }))
                                            + (1));
                                        let _y: i32 = (((anon_120_D_BORD_Y1 as i32)
                                            + (unsafe { Cell_Y(cell) }))
                                            + (1));
                                        GraphicViewPortClass::Put_Pixel(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x,
                                            _y,
                                            color,
                                        )
                                    });
                                }
                            }
                            cell.postfix_inc();
                        }
                        (unsafe {
                            GraphicViewPortClass::Draw_Rect(
                                &raw mut (*(*LogicPage_35_get_mut())),
                                map_x1,
                                map_y1,
                                map_x2,
                                map_y2,
                                15,
                            )
                        });
                        'switch: {
                            match { grabbed } {
                                __v if __v == 1 => {
                                    (unsafe {
                                        let _x1: i32 = map_x1;
                                        let _y1: i32 = map_y1;
                                        let _x2: i32 = ((map_x1) + (5));
                                        let _y2: i32 = map_y1;
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    (unsafe {
                                        let _x1: i32 = map_x1;
                                        let _y1: i32 = map_y1;
                                        let _x2: i32 = map_x1;
                                        let _y2: i32 = ((map_y1) + (5));
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    break 'switch;
                                }
                                __v if __v == 2 => {
                                    (unsafe {
                                        let _x1: i32 = map_x2;
                                        let _y1: i32 = map_y1;
                                        let _x2: i32 = ((map_x2) - (5));
                                        let _y2: i32 = map_y1;
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    (unsafe {
                                        let _x1: i32 = map_x2;
                                        let _y1: i32 = map_y1;
                                        let _x2: i32 = map_x2;
                                        let _y2: i32 = ((map_y1) + (5));
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    break 'switch;
                                }
                                __v if __v == 3 => {
                                    (unsafe {
                                        let _x1: i32 = map_x2;
                                        let _y1: i32 = map_y2;
                                        let _x2: i32 = ((map_x2) - (5));
                                        let _y2: i32 = map_y2;
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    (unsafe {
                                        let _x1: i32 = map_x2;
                                        let _y1: i32 = map_y2;
                                        let _x2: i32 = map_x2;
                                        let _y2: i32 = ((map_y2) - (5));
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    break 'switch;
                                }
                                __v if __v == 4 => {
                                    (unsafe {
                                        let _x1: i32 = map_x1;
                                        let _y1: i32 = map_y2;
                                        let _x2: i32 = ((map_x1) + (5));
                                        let _y2: i32 = map_y2;
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    (unsafe {
                                        let _x1: i32 = map_x1;
                                        let _y1: i32 = map_y2;
                                        let _x2: i32 = map_x1;
                                        let _y2: i32 = ((map_y2) - (5));
                                        GraphicViewPortClass::Draw_Line(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x1,
                                            _y1,
                                            _x2,
                                            _y2,
                                            12,
                                        )
                                    });
                                    break 'switch;
                                }
                                __v if __v == 5 => {
                                    (unsafe {
                                        GraphicViewPortClass::Draw_Rect(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            map_x1,
                                            map_y1,
                                            map_x2,
                                            map_y2,
                                            12,
                                        )
                                    });
                                    break 'switch;
                                }
                                _ => {
                                    break 'switch;
                                }
                            }
                        };
                        cell = 0;
                        'loop__4: while ((cell) < (256)) {
                            'for_body: {
                                occupier = (unsafe {
                                    CellClass::Cell_Occupier(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell)
                                        })),
                                    )
                                });
                                if !(occupier).is_null() {
                                    color = 9;
                                    if (!(occupier).is_null())
                                        && ((unsafe {
                                            ObjectClass::Owner(
                                                &raw const (*(occupier).cast_const()),
                                            )
                                        }) != (anon_10_HOUSE_NONE as i32))
                                    {
                                        color = (*ColorRemaps_27_get_mut())[((*(unsafe {
                                            HouseClass::As_Pointer(
                                                (unsafe {
                                                    ObjectClass::Owner(
                                                        &raw const (*(occupier).cast_const()),
                                                    )
                                                }),
                                            )
                                        }))
                                        .RemapColor)
                                            as usize]
                                            .Color;
                                    }
                                    (unsafe {
                                        let _x: i32 = (((anon_120_D_BORD_X1 as i32)
                                            + (unsafe { Cell_X(cell) }))
                                            + (1));
                                        let _y: i32 = (((anon_120_D_BORD_Y1 as i32)
                                            + (unsafe { Cell_Y(cell) }))
                                            + (1));
                                        GraphicViewPortClass::Put_Pixel(
                                            &raw mut (*(*LogicPage_35_get_mut())),
                                            _x,
                                            _y,
                                            color,
                                        )
                                    });
                                }
                            }
                            cell.postfix_inc();
                        }
                        (unsafe {
                            let _x: i32 = (((anon_120_D_BORD_X1 as i32)
                                + (unsafe {
                                    Cell_X(
                                        (*Scen_29_get_mut())
                                            .Waypoint[(98) as usize],
                                    )
                                }))
                                + (1));
                            let _y: i32 = (((anon_120_D_BORD_Y1 as i32)
                                + (unsafe {
                                    Cell_Y(
                                        (*Scen_29_get_mut())
                                            .Waypoint[(98) as usize],
                                    )
                                }))
                                + (1));
                            GraphicViewPortClass::Put_Pixel(
                                &raw mut (*(*LogicPage_35_get_mut())),
                                _x,
                                _y,
                                15,
                            )
                        });
                        txt_x =
                            ((anon_120_D_DIALOG_X as i32) + ((anon_120_D_DIALOG_W as i32) / (8)));
                        txt_y = ((((anon_120_D_DIALOG_Y as i32) + (anon_120_D_DIALOG_H as i32))
                            - (anon_120_D_OK_H as i32))
                            - (32));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_x1) - (anon_120_D_BORD_X1 as i32)) - (1)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_y1) - (anon_120_D_BORD_Y1 as i32)) - (1)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_x2) - (map_x1)) + (1)),
                            )
                        });
                        txt_x += (((anon_120_D_DIALOG_W as i32) - (20)) / (4));
                        (unsafe {
                            Fancy_Text_Print_73(
                                c"%5d".as_ptr(),
                                txt_x,
                                txt_y,
                                (unsafe { GadgetClass::Get_Color_Scheme() }),
                                0,
                                (((1) | (16)) | (64)),
                                (((map_y2) - (map_y1)) + (1)),
                            )
                        });
                        (unsafe {
                            GraphicViewPortClass::Unlock(
                                &raw mut (*(*LogicPage_35_get_mut())),
                            )
                        });
                    }
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            if ((grabbed) == (0)) {
                'switch: {
                    match { input } {
                        __v if __v == (13) || __v == ((anon_121_BUTTON_OK as i32) | (32768)) => {
                            cancel = false;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == (27)
                            || __v == ((anon_121_BUTTON_CANCEL as i32) | (32768)) =>
                        {
                            cancel = true;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == 513 => {
                            delta1 = (((*(*Keyboard_37_get_mut()))
                            .MouseQX)
                                - (map_x1))
                                .abs();
                            delta2 = (((*(*Keyboard_37_get_mut()))
                            .MouseQY)
                                - (map_y1))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 1;
                                mx = (*(*Keyboard_37_get_mut()))
                                .MouseQX;
                                my = (*(*Keyboard_37_get_mut()))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*Keyboard_37_get_mut()))
                            .MouseQX)
                                - (map_x2))
                                .abs();
                            delta2 = (((*(*Keyboard_37_get_mut()))
                            .MouseQY)
                                - (map_y1))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 2;
                                mx = (*(*Keyboard_37_get_mut()))
                                .MouseQX;
                                my = (*(*Keyboard_37_get_mut()))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*Keyboard_37_get_mut()))
                            .MouseQX)
                                - (map_x2))
                                .abs();
                            delta2 = (((*(*Keyboard_37_get_mut()))
                            .MouseQY)
                                - (map_y2))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 3;
                                mx = (*(*Keyboard_37_get_mut()))
                                .MouseQX;
                                my = (*(*Keyboard_37_get_mut()))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*Keyboard_37_get_mut()))
                            .MouseQX)
                                - (map_x1))
                                .abs();
                            delta2 = (((*(*Keyboard_37_get_mut()))
                            .MouseQY)
                                - (map_y2))
                                .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 4;
                                mx = (*(*Keyboard_37_get_mut()))
                                .MouseQX;
                                my = (*(*Keyboard_37_get_mut()))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 = (((*(*Keyboard_37_get_mut()))
                            .MouseQX)
                                - (((map_x1) + (map_x2)) / (2)))
                                .abs();
                            delta2 = (((*(*Keyboard_37_get_mut()))
                            .MouseQY)
                                - (((map_y1) + (map_y2)) / (2)))
                                .abs();
                            if ((delta1) < (((map_x2) - (map_x1)) / (4)))
                                && ((delta2) < (((map_y2) - (map_y1)) / (4)))
                            {
                                grabbed = 5;
                                mx = (*(*Keyboard_37_get_mut()))
                                .MouseQX;
                                my = (*(*Keyboard_37_get_mut()))
                                .MouseQY;
                                display = RedrawType_REDRAW_MAP;
                            }
                            break 'switch;
                        }
                        _ => {
                            break 'switch;
                        }
                    }
                };
            } else {
                'switch: {
                    match { input } {
                        __v if __v == ((513) | (16384)) => {
                            grabbed = 0;
                            display = RedrawType_REDRAW_MAP;
                            break 'switch;
                        }
                        _ => {
                            delta1 = ((unsafe { Get_Mouse_X() }) - (mx));
                            delta2 = ((unsafe { Get_Mouse_Y() }) - (my));
                            if ((delta1) == (0)) && ((delta2) == (0)) {
                                break 'switch;
                            }
                            if ((grabbed) == (1)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_120_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_120_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_120_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_120_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (2)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_120_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_120_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_120_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_120_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (3)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_120_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_120_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_120_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_120_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (4)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_120_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_120_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_120_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_120_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (5)) {
                                if (((map_x1) + (delta1)) > ((anon_120_D_BORD_X1 as i32) + (1)))
                                    && (((map_x2) + (delta1)) < ((anon_120_D_BORD_X2 as i32) - (1)))
                                {
                                    map_x1 += delta1;
                                    map_x2 += delta1;
                                }
                                if (((map_y1) + (delta2)) > ((anon_120_D_BORD_Y1 as i32) + (1)))
                                    && (((map_y2) + (delta2)) < ((anon_120_D_BORD_Y2 as i32) - (1)))
                                {
                                    map_y1 += delta2;
                                    map_y2 += delta2;
                                }
                                display = RedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            break 'switch;
                        }
                    }
                };
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_34_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        }
        (*MapCellX_41_get_mut()) =
            (((map_x1) - (anon_120_D_BORD_X1 as i32)) - (1));
        (*MapCellY_42_get_mut()) =
            (((map_y1) - (anon_120_D_BORD_Y1 as i32)) - (1));
        (*MapCellWidth_43_get_mut()) =
            (((map_x2) - (map_x1)) + (1));
        (*MapCellHeight_44_get_mut()) =
            (((map_y2) - (map_y1)) + (1));
        if ((unsafe {
            Cell_X(
                (*Scen_29_get_mut()).Waypoint[(98) as usize],
            )
        }) < (*MapCellX_41_get_mut()))
        {
            (*Scen_29_get_mut()).Waypoint[(98) as usize] = (unsafe {
                XY_Cell(
                    (*MapCellX_41_get_mut()),
                    (unsafe {
                        Cell_Y(
                            (*Scen_29_get_mut()).Waypoint
                                [(98) as usize],
                        )
                    }),
                )
            });
        }
        if ((unsafe {
            Cell_X(
                (*Scen_29_get_mut()).Waypoint[(98) as usize],
            )
        }) > (((*MapCellX_41_get_mut())
            + (*MapCellWidth_43_get_mut()))
            - (1)))
        {
            (*Scen_29_get_mut()).Waypoint[(98) as usize] = (unsafe {
                XY_Cell(
                    (((*MapCellX_41_get_mut())
                        + (*MapCellWidth_43_get_mut()))
                        - (1)),
                    (unsafe {
                        Cell_Y(
                            (*Scen_29_get_mut()).Waypoint
                                [(98) as usize],
                        )
                    }),
                )
            });
        }
        if ((unsafe {
            Cell_Y(
                (*Scen_29_get_mut()).Waypoint[(98) as usize],
            )
        }) < (*MapCellY_42_get_mut()))
        {
            (*Scen_29_get_mut()).Waypoint[(98) as usize] = (unsafe {
                XY_Cell(
                    (unsafe {
                        Cell_X(
                            (*Scen_29_get_mut()).Waypoint
                                [(98) as usize],
                        )
                    }),
                    (*MapCellY_42_get_mut()),
                )
            });
        }
        if ((unsafe {
            Cell_Y(
                (*Scen_29_get_mut()).Waypoint[(98) as usize],
            )
        }) > (((*MapCellY_42_get_mut())
            + (*MapCellHeight_44_get_mut()))
            - (1)))
        {
            (*Scen_29_get_mut()).Waypoint[(98) as usize] = (unsafe {
                XY_Cell(
                    (unsafe {
                        Cell_X(
                            (*Scen_29_get_mut()).Waypoint
                                [(98) as usize],
                        )
                    }),
                    (((*MapCellY_42_get_mut())
                        + (*MapCellHeight_44_get_mut()))
                        - (1)),
                )
            });
        }
        return (0);
    }
pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        let mut orig_theater: i32 =
            (*Scen_29_get_mut()).Theater;
        let mut house: i32 =
            (*(*(*PlayerPtr_25_get_mut())).Class).House;
        let mut newhouse: i32 = house;
        let mut hdata: [HouseStaticClass; 14] = std::array::from_fn::<_, 14, _>(|_| {
            let mut __v: HouseStaticClass = std::mem::zeroed();
            
            __v
        });
        {
            let mut h: i32 = (anon_10_HOUSE_FIRST as i32);
            'loop_: while ((h) < (anon_10_HOUSE_COUNT as i32)) {
                'for_body: {
                    let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(h) });
                    if !(hptr).is_null() {
                        hdata[(h) as usize] = (*hptr).Control;
                    }
                }
                h.postfix_inc();
            }
        };
        (unsafe {
            Set_Logic_Page((*SeenBuff_36_get_mut()))
        });
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut theatertext: [c_char; 45] = [0 as c_char; 45];
        let mut theaterbtn: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut theaterbtn, 
                (anon_123_LIST_THEATER as i32),
                theatertext.as_mut_ptr(),
                (((::std::mem::size_of::<[c_char; 45]>() as usize).wrapping_sub(1_usize))
                    as i32),
                ((16) | (64)),
                ((anon_122_D_DIALOG_X as i32) + ((15) * (1))),
                ((anon_122_D_DIALOG_Y as i32) + (30)),
                65,
                ((8) * (5)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        {
            let mut t: i32 = (anon_11_THEATER_FIRST as i32);
            'loop_: while ((t) < (anon_11_THEATER_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DropListClass::Add_Item(
                            &raw mut theaterbtn,
                            ((*Theaters_19_get_mut())
                                [(t) as usize]
                                .Name
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                }
                t.postfix_inc();
            }
        }
        (unsafe { DropListClass::Set_Selected_Index(&raw mut theaterbtn, orig_theater) });
        let mut description: [c_char; 44] = [0 as c_char; 44];
        (unsafe {
            cnc_strcpy(
                description.as_mut_ptr(),
                ((*Scen_29_get_mut())
                    .Description
                    .as_mut_ptr())
                .cast_const(),
            )
        });
        let mut desc: EditClass = std::mem::zeroed();
    EditClass::construct_2(&raw mut desc, 
                (anon_123_BUTTON_DESCRIPTION as i32),
                description.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 44]>() as i32),
                ((16) | (64)),
                (((theaterbtn.X) + (theaterbtn.Width)) + (15)),
                theaterbtn.Y,
                160
            );
        let mut inherit: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut inherit, 
                (anon_123_BUTTON_INHERIT as i32),
                ((((theaterbtn.X) + (theaterbtn.Width)) + (15)) + (250)),
                theaterbtn.Y
            );
        if (*Scen_29_get_mut()).IsToInherit {
            (unsafe { CheckBoxClass::Turn_On(&raw mut inherit) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut inherit) });
        }
        let mut record: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut record, 
                (anon_123_BUTTON_RECORD as i32),
                inherit.X,
                ((inherit.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsToCarryOver {
            (unsafe { CheckBoxClass::Turn_On(&raw mut record) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut record) });
        }
        let mut tanya: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut tanya, (anon_123_BUTTON_EVAC as i32), record.X, ((record.Y) + (8)));
        if (*Scen_29_get_mut()).IsTanyaEvac {
            (unsafe { CheckBoxClass::Turn_On(&raw mut tanya) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut tanya) });
        }
        let mut endofgame: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut endofgame, 
                (anon_123_BUTTON_ENDOFGAME as i32),
                tanya.X,
                ((tanya.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsEndOfGame {
            (unsafe { CheckBoxClass::Turn_On(&raw mut endofgame) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut endofgame) });
        }
        let mut timercarry: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut timercarry, 
                (anon_123_BUTTON_TIMER as i32),
                endofgame.X,
                ((endofgame.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsInheritTimer {
            (unsafe { CheckBoxClass::Turn_On(&raw mut timercarry) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut timercarry) });
        }
        let mut nospyplane: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut nospyplane, 
                (anon_123_BUTTON_NOSPYPLANE as i32),
                timercarry.X,
                ((timercarry.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsNoSpyPlane {
            (unsafe { CheckBoxClass::Turn_On(&raw mut nospyplane) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut nospyplane) });
        }
        let mut skipscore: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut skipscore, 
                (anon_123_BUTTON_SKIPSCORE as i32),
                nospyplane.X,
                ((nospyplane.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsSkipScore {
            (unsafe { CheckBoxClass::Turn_On(&raw mut skipscore) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut skipscore) });
        }
        let mut nomapsel: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut nomapsel, 
                (anon_123_BUTTON_NOMAPSEL as i32),
                skipscore.X,
                ((skipscore.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsNoMapSel {
            (unsafe { CheckBoxClass::Turn_On(&raw mut nomapsel) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut nomapsel) });
        }
        let mut onetime: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut onetime, 
                (anon_123_BUTTON_ONETIME as i32),
                nomapsel.X,
                ((nomapsel.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsOneTimeOnly {
            (unsafe { CheckBoxClass::Turn_On(&raw mut onetime) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut onetime) });
        }
        let mut truckcrate: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut truckcrate, 
                (anon_123_BUTTON_TRUCKCRATE as i32),
                onetime.X,
                ((onetime.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsTruckCrate {
            (unsafe { CheckBoxClass::Turn_On(&raw mut truckcrate) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut truckcrate) });
        }
        let mut moneytib: CheckBoxClass = std::mem::zeroed();
    CheckBoxClass::construct(&raw mut moneytib, 
                (anon_123_BUTTON_MONEYTIB as i32),
                truckcrate.X,
                ((truckcrate.Y) + (8))
            );
        if (*Scen_29_get_mut()).IsMoneyTiberium {
            (unsafe { CheckBoxClass::Turn_On(&raw mut moneytib) });
        } else {
            (unsafe { CheckBoxClass::Turn_Off(&raw mut moneytib) });
        }
        let mut introtext: [c_char; 17] = [(0 as c_char); 17];
        let mut intro: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut intro, 
                (anon_123_BUTTON_INTRO as i32),
                introtext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 17]>() as i32),
                ((16) | (64)),
                theaterbtn.X,
                (((theaterbtn.Y) + (theaterbtn.Height)) + (24)),
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (unsafe { DropListClass::Add_Item(&raw mut intro, c"<none>".as_ptr()) });
        {
            let mut v: i32 = (anon_13_VQ_FIRST as i32);
            'loop_: while ((v) < (anon_13_VQ_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DropListClass::Add_Item(
                            &raw mut intro,
                            (*VQName_14_get_mut())
                                [(v) as usize],
                        )
                    });
                }
                v.postfix_inc();
            }
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut intro,
                (((*Scen_29_get_mut()).IntroMovie as i32)
                    + (1)),
            )
        });
        let mut brieftext: [c_char; 17] = [(0 as c_char); 17];
        let mut briefing: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut briefing, 
                (anon_123_BUTTON_BRIEFING as i32),
                brieftext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 17]>() as i32),
                ((16) | (64)),
                (((intro.X) + (intro.Width)) + (10)),
                intro.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (unsafe { DropListClass::Add_Item(&raw mut briefing, c"<none>".as_ptr()) });
        (*v_38_get_mut()) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*v_38_get_mut())
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut briefing,
                        (*VQName_14_get_mut())
                            [(*v_38_get_mut()) as usize],
                    )
                });
            }
            (*v_38_get_mut()).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut briefing,
                (((*Scen_29_get_mut()).BriefMovie as i32)
                    + (1)),
            )
        });
        let mut actiontext: [c_char; 17] = [(0 as c_char); 17];
        let mut action: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut action, 
                (anon_123_BUTTON_ACTION as i32),
                actiontext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 17]>() as i32),
                ((16) | (64)),
                (((briefing.X) + (briefing.Width)) + (10)),
                briefing.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (unsafe { DropListClass::Add_Item(&raw mut action, c"<none>".as_ptr()) });
        (*v_38_get_mut()) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*v_38_get_mut())
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut action,
                        (*VQName_14_get_mut())
                            [(*v_38_get_mut()) as usize],
                    )
                });
            }
            (*v_38_get_mut()).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut action,
                (((*Scen_29_get_mut()).ActionMovie as i32)
                    + (1)),
            )
        });
        let mut wintext: [c_char; 17] = [(0 as c_char); 17];
        let mut win: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut win, 
                (anon_123_BUTTON_WIN as i32),
                wintext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 17]>() as i32),
                ((16) | (64)),
                (((action.X) + (action.Width)) + (10)),
                action.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (unsafe { DropListClass::Add_Item(&raw mut win, c"<none>".as_ptr()) });
        (*v_38_get_mut()) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*v_38_get_mut())
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut win,
                        (*VQName_14_get_mut())
                            [(*v_38_get_mut()) as usize],
                    )
                });
            }
            (*v_38_get_mut()).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut win,
                (((*Scen_29_get_mut()).WinMovie as i32) + (1)),
            )
        });
        let mut losetext: [c_char; 17] = [(0 as c_char); 17];
        let mut lose: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut lose, 
                (anon_123_BUTTON_LOSE as i32),
                losetext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 17]>() as i32),
                ((16) | (64)),
                (((win.X) + (win.Width)) + (10)),
                win.Y,
                50,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (unsafe { DropListClass::Add_Item(&raw mut lose, c"<none>".as_ptr()) });
        (*v_38_get_mut()) = (anon_13_VQ_FIRST as i32);
        'loop_: while ((*v_38_get_mut())
            < (anon_13_VQ_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut lose,
                        (*VQName_14_get_mut())
                            [(*v_38_get_mut()) as usize],
                    )
                });
            }
            (*v_38_get_mut()).postfix_inc();
        }
        (unsafe {
            DropListClass::Set_Selected_Index(
                &raw mut lose,
                (((*Scen_29_get_mut()).LoseMovie as i32)
                    + (1)),
            )
        });
        let mut housebtn: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut housebtn, 
                (anon_123_BUTTON_HOUSE as i32),
                ((anon_122_D_DIALOG_X as i32) + ((15) * (1))),
                ((anon_122_D_DIALOG_Y as i32) + (105)),
                55,
                ((7) * (10)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (*h_39_get_mut()) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*h_39_get_mut())
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    ListClass::Add_Item(
                        &raw mut housebtn,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*h_39_get_mut()),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
            }
            (*h_39_get_mut()).postfix_inc();
        }
        (unsafe {
            ListClass::Set_Selected_Index(
                &raw mut housebtn,
                (*(*(*PlayerPtr_25_get_mut())).Class).House,
            )
        });
        let mut basetext: [c_char; 35] = [(0 as c_char); 35];
        let mut basebtn: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut basebtn, 
                (anon_123_BUTTON_BASE as i32),
                basetext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 35]>() as i32),
                ((16) | (64)),
                ((anon_122_D_DIALOG_X as i32) + ((15) * (1))),
                ((anon_122_D_DIALOG_Y as i32) + (80)),
                65,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (*h_39_get_mut()) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*h_39_get_mut())
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    DropListClass::Add_Item(
                        &raw mut basebtn,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*h_39_get_mut()),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
            }
            (*h_39_get_mut()).postfix_inc();
        }
        if (((*Base_32_get_mut()).House)
            != (anon_10_HOUSE_NONE as i32))
        {
            (unsafe {
                DropListClass::Set_Selected_Index(
                    &raw mut basebtn,
                    (*Base_32_get_mut()).House,
                )
            });
        }
        let mut themetext: [c_char; 65] = [(0 as c_char); 65];
        let mut themebtn: DropListClass = std::mem::zeroed();
    DropListClass::construct(&raw mut themebtn, 
                (anon_123_BUTTON_THEME as i32),
                themetext.as_mut_ptr(),
                (::std::mem::size_of::<[c_char; 65]>() as i32),
                ((16) | (64)),
                (((basebtn.X) + (basebtn.Width)) + ((15) * (1))),
                basebtn.Y,
                85,
                ((7) * (10)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (unsafe { DropListClass::Add_Item(&raw mut themebtn, c"<none>".as_ptr()) });
        {
            let mut th: i32 = (anon_15_THEME_FIRST as i32);
            'loop_: while ((th) < (anon_15_THEME_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        DropListClass::Add_Item(
                            &raw mut themebtn,
                            (unsafe {
                                ThemeClass::Full_Name(
                                    &raw mut (*Theme_20_get_mut()),
                                    th,
                                )
                            }),
                        )
                    });
                }
                th.postfix_inc();
            }
        }
        if (((*Scen_29_get_mut()).TransitTheme)
            != (anon_15_THEME_NONE as i32))
        {
            (unsafe {
                DropListClass::Set_Selected_Index(
                    &raw mut themebtn,
                    (((*Scen_29_get_mut()).TransitTheme)
                        + (1)),
                )
            });
        } else {
            (unsafe { DropListClass::Set_Selected_Index(&raw mut themebtn, 0) });
        }
        let mut techlevel: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut techlevel, 
                (anon_123_BUTTON_TECH as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                housebtn.Y,
                100,
                8
            );
        (unsafe { SliderClass::Set_Maximum(&raw mut techlevel, 16) });
        let mut statictechbuff: [c_char; 15] = [(0 as c_char); 15];
        let mut techstatic: StaticButtonClass = std::mem::zeroed();
    StaticButtonClass::construct(&raw mut techstatic, 
                0,
                c"999".as_ptr(),
                ((16) | (64)),
                (((techlevel.X) + (techlevel.Width)) - (20)),
                ((techlevel.Y) - (7))
            );
        let mut creditbtn: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut creditbtn, 
                (anon_123_BUTTON_CREDITS as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                ((techlevel.Y) + (20)),
                100,
                8
            );
        (unsafe { SliderClass::Set_Maximum(&raw mut creditbtn, 201) });
        let mut staticcreditbuff: [c_char; 15] = [(0 as c_char); 15];
        let mut creditstatic: StaticButtonClass = std::mem::zeroed();
    StaticButtonClass::construct(&raw mut creditstatic, 
                0,
                c"999999999".as_ptr(),
                ((16) | (64)),
                (((creditbtn.X) + (creditbtn.Width)) - (50)),
                ((creditbtn.Y) - (7))
            );
        let mut maxunit: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut maxunit, 
                (anon_123_BUTTON_MAXUNIT as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                ((creditbtn.Y) + (20)),
                100,
                8
            );
        (unsafe { SliderClass::Set_Maximum(&raw mut maxunit, 501) });
        let mut staticmaxunitbuff: [c_char; 15] = [(0 as c_char); 15];
        let mut maxunitstatic: StaticButtonClass = std::mem::zeroed();
    StaticButtonClass::construct(&raw mut maxunitstatic, 
                0,
                c"999999".as_ptr(),
                ((16) | (64)),
                (((maxunit.X) + (maxunit.Width)) - (30)),
                ((maxunit.Y) - (7))
            );
        let mut sourcetext: [c_char; 25] = [0 as c_char; 25];
        let mut sourcebtn: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut sourcebtn, 
                (anon_123_BUTTON_SOURCE as i32),
                (((housebtn.X) + (housebtn.Width)) + (15)),
                ((maxunit.Y) + (20)),
                100,
                ((7) * (4)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        {
            let mut source: i32 = (anon_16_SOURCE_FIRST as i32);
            'loop_: while ((source) <= (anon_16_SOURCE_WEST as i32)) {
                'for_body: {
                    (unsafe {
                        ListClass::Add_Item(
                            &raw mut sourcebtn,
                            (*SourceName_17_get_mut())
                                [(source) as usize],
                        )
                    });
                }
                source.postfix_inc();
            }
        }
        let mut smarties: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut smarties, 
                (anon_123_BUTTON_SMARTIES as i32),
                sourcebtn.X,
                (((sourcebtn.Y) + (sourcebtn.Height)) + (15)),
                35,
                8
            );
        (unsafe {
            SliderClass::Set_Maximum(
                &raw mut smarties,
                (((*Rule_21_get_mut()).MaxIQ) + (1)),
            )
        });
        let mut staticsmartiesbuff: [c_char; 15] = [(0 as c_char); 15];
        let mut smartiesstatic: StaticButtonClass = std::mem::zeroed();
    StaticButtonClass::construct(&raw mut smartiesstatic, 
                0,
                c"9999".as_ptr(),
                ((16) | (64)),
                (((smarties.X) + (smarties.Width)) - (20)),
                ((smarties.Y) - (7))
            );
        let mut allies: CheckListClass = std::mem::zeroed();
    CheckListClass::construct(&raw mut allies, 
                (anon_123_BUTTON_ALLIES as i32),
                (((techlevel.X) + (techlevel.Width)) + (5)),
                housebtn.Y,
                65,
                ((7) * (10)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (*h_39_get_mut()) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*h_39_get_mut())
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    CheckListClass::Add_Item(
                        &raw mut allies,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*h_39_get_mut()),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
                if (((hdata[(house) as usize].Allies)
                    & ((1_i64) << (*h_39_get_mut())))
                    != 0)
                {
                    (unsafe {
                        CheckListClass::Check_Item(
                            &raw mut allies,
                            (*h_39_get_mut()),
                            true,
                        )
                    });
                }
            }
            (*h_39_get_mut()).postfix_inc();
        }
        (unsafe { CheckListClass::Set_Selected_Index(&raw mut allies, 0) });
        let mut control: CheckListClass = std::mem::zeroed();
    CheckListClass::construct(&raw mut control, 
                (anon_123_BUTTON_CONTROL as i32),
                (((allies.X) + (allies.Width)) + (10)),
                housebtn.Y,
                65,
                ((7) * (10)),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        (*h_39_get_mut()) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*h_39_get_mut())
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                (unsafe {
                    CheckListClass::Add_Item(
                        &raw mut control,
                        (*(unsafe {
                            HouseTypeClass::As_Reference(
                                (*h_39_get_mut()),
                            )
                        }))
                        .IniName
                        .as_ptr(),
                    )
                });
                if (*(unsafe {
                    HouseClass::As_Pointer((*h_39_get_mut()))
                }))
                .IsPlayerControl
                {
                    (unsafe {
                        CheckListClass::Check_Item(
                            &raw mut control,
                            (*h_39_get_mut()),
                            true,
                        )
                    });
                }
            }
            (*h_39_get_mut()).postfix_inc();
        }
        (unsafe { CheckListClass::Set_Selected_Index(&raw mut control, 0) });
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_123_BUTTON_OK as i32),
                100,
                32,
                (anon_122_D_OK_X as i32),
                (anon_122_D_OK_Y as i32),
                (anon_122_D_OK_W as i32),
                (anon_122_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_123_BUTTON_CANCEL as i32),
                101,
                32,
                (anon_122_D_CANCEL_X as i32),
                (anon_122_D_CANCEL_Y as i32),
                (anon_122_D_CANCEL_W as i32),
                (anon_122_D_CANCEL_H as i32)
            );
        commands = (&raw mut okbtn as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut theaterbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut themebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut housebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut techlevel as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut techstatic as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut sourcebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut creditbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut creditstatic as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut maxunitstatic as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut moneytib as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut smartiesstatic as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut allies as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut control as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut maxunit as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nospyplane as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut skipscore as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nomapsel as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut onetime as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut inherit as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut timercarry as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut tanya as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut record as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut truckcrate as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut endofgame as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut briefing as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut intro as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut action as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut win as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut lose as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut basebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut smarties as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut desc as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        let mut housechange: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        let mut cancel: bool = false;
        let mut dotext: bool = true;
        let mut fetch: bool = false;
        'loop_: while process {
            (unsafe { Call_Back() });
            if housechange {
                let mut hstatic: *mut HouseStaticClass =
                    (&mut hdata[(newhouse) as usize] as *mut HouseStaticClass);
                (unsafe {
                    SliderClass::Set_Value(
                        &raw mut creditbtn,
                        (((*hstatic).InitialCredits) / (100)),
                    )
                });
                (unsafe { SliderClass::Set_Value(&raw mut techlevel, (*hstatic).TechLevel) });
                (unsafe { ListClass::Set_Selected_Index(&raw mut sourcebtn, (*hstatic).Edge) });
                (unsafe {
                    SliderClass::Set_Value(
                        &raw mut maxunit,
                        (((*hstatic).MaxUnit) + ((*hstatic).MaxInfantry)),
                    )
                });
                (*h_39_get_mut()) =
                    (anon_10_HOUSE_FIRST as i32);
                'loop__5: while ((*h_39_get_mut())
                    < (anon_10_HOUSE_COUNT as i32))
                {
                    'for_body: {
                        (unsafe {
                            let _index: i32 =
                                (*h_39_get_mut());
                            let _check: bool = ((((*hstatic).Allies)
                                & ((1_i64)
                                    << (*h_39_get_mut())))
                                != 0);
                            CheckListClass::Check_Item(&raw mut allies, _index, _check)
                        });
                    }
                    (*h_39_get_mut()).postfix_inc();
                }
                (unsafe { SliderClass::Set_Value(&raw mut smarties, (*hstatic).IQ) });
                house = newhouse;
                housechange = false;
                display = true;
            }
            if display {
                (unsafe { Hide_Mouse() });
                (unsafe {
                    Dialog_Box(
                        (anon_122_D_DIALOG_X as i32),
                        (anon_122_D_DIALOG_Y as i32),
                        (anon_122_D_DIALOG_W as i32),
                        (anon_122_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_76(
                        103,
                        (anon_122_D_DIALOG_X as i32),
                        (anon_122_D_DIALOG_Y as i32),
                        (anon_122_D_DIALOG_W as i32),
                    )
                });
                (unsafe {
                    let _x: i32 = techlevel.X;
                    let _y: i32 = ((techlevel.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Tech Level =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = creditbtn.X;
                    let _y: i32 = ((creditbtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Credits =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = maxunit.X;
                    let _y: i32 = ((maxunit.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Unit Max =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = smarties.X;
                    let _y: i32 = ((smarties.Y) - (7));
                    Fancy_Text_Print_72(
                        c"IQ =".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = basebtn.X;
                    let _y: i32 = ((basebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Prebuild Base:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = theaterbtn.X;
                    let _y: i32 = ((theaterbtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Theater:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = desc.X;
                    let _y: i32 = ((desc.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Scenario Name:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = housebtn.X;
                    let _y: i32 = ((housebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Country:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = sourcebtn.X;
                    let _y: i32 = ((sourcebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Home Edge:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = allies.X;
                    let _y: i32 = ((allies.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Allies:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = control.X;
                    let _y: i32 = ((control.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Plyr Control:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = themebtn.X;
                    let _y: i32 = ((themebtn.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Theme:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = intro.X;
                    let _y: i32 = ((intro.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Intro:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = briefing.X;
                    let _y: i32 = ((briefing.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Briefing:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = action.X;
                    let _y: i32 = ((action.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Action:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = win.X;
                    let _y: i32 = ((win.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Win:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = lose.X;
                    let _y: i32 = ((lose.Y) - (7));
                    Fancy_Text_Print_72(
                        c"Lose:".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((record.X) + (10));
                    let _y: i32 = record.Y;
                    Fancy_Text_Print_72(
                        c"Store scenario?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((inherit.X) + (10));
                    let _y: i32 = inherit.Y;
                    Fancy_Text_Print_72(
                        c"Inherit stored scenario?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((tanya.X) + (10));
                    let _y: i32 = tanya.Y;
                    Fancy_Text_Print_72(
                        c"Auto evac. Tanya (civilian)?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((endofgame.X) + (10));
                    let _y: i32 = endofgame.Y;
                    Fancy_Text_Print_72(
                        c"Last mission of game?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((timercarry.X) + (10));
                    let _y: i32 = timercarry.Y;
                    Fancy_Text_Print_72(
                        c"Inherit mission timer from last scenario?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((nospyplane.X) + (10));
                    let _y: i32 = nospyplane.Y;
                    Fancy_Text_Print_72(
                        c"Disable spy plane?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((skipscore.X) + (10));
                    let _y: i32 = skipscore.Y;
                    Fancy_Text_Print_72(
                        c"Skip the score screen?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((nomapsel.X) + (10));
                    let _y: i32 = nomapsel.Y;
                    Fancy_Text_Print_72(
                        c"No map selection (force var \'B\')?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((onetime.X) + (10));
                    let _y: i32 = onetime.Y;
                    Fancy_Text_Print_72(
                        c"Return to main menu after scenario finishes?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((truckcrate.X) + (10));
                    let _y: i32 = truckcrate.Y;
                    Fancy_Text_Print_72(
                        c"Truck carries wood crate?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe {
                    let _x: i32 = ((moneytib.X) + (10));
                    let _y: i32 = moneytib.Y;
                    Fancy_Text_Print_72(
                        c"Initial money is transferred to silos?".as_ptr(),
                        _x,
                        _y,
                        (unsafe { GadgetClass::Get_Color_Scheme() }),
                        0,
                        ((16) | (64)),
                    )
                });
                (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                (unsafe { DropListClass::Collapse(&raw mut intro) });
                (unsafe { DropListClass::Collapse(&raw mut briefing) });
                (unsafe { DropListClass::Collapse(&raw mut action) });
                (unsafe { DropListClass::Collapse(&raw mut win) });
                (unsafe { DropListClass::Collapse(&raw mut lose) });
                (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                (unsafe { GadgetClass::Draw_All_8(&raw mut (*(commands as *mut GadgetClass)), true) });
                (unsafe { Show_Mouse() });
                display = false;
                dotext = true;
            }
            if dotext {
                dotext = false;
                (unsafe { Hide_Mouse() });
                (unsafe {
                    cnc_sprintf(
                        statictechbuff.as_mut_ptr(),
                        c"%2d".as_ptr(),
                        Box::new([(unsafe { SliderClass::Get_Value(&raw mut techlevel) }).into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut techstatic,
                        (statictechbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut techstatic) });
                (unsafe {
                    cnc_sprintf(
                        staticcreditbuff.as_mut_ptr(),
                        c"$%-7d".as_ptr(),
                        Box::new([((unsafe { SliderClass::Get_Value(&raw mut creditbtn) })
                            * (100))
                            .into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut creditstatic,
                        (staticcreditbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut creditstatic) });
                (unsafe {
                    cnc_sprintf(
                        staticmaxunitbuff.as_mut_ptr(),
                        c"%4d".as_ptr(),
                        Box::new([(unsafe { SliderClass::Get_Value(&raw mut maxunit) }).into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut maxunitstatic,
                        (staticmaxunitbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut maxunitstatic) });
                (unsafe {
                    cnc_sprintf(
                        staticsmartiesbuff.as_mut_ptr(),
                        c"%2d".as_ptr(),
                        Box::new([(unsafe { SliderClass::Get_Value(&raw mut smarties) }).into()]),
                    )
                });
                (unsafe {
                    StaticButtonClass::Set_Text(
                        &raw mut smartiesstatic,
                        (staticsmartiesbuff.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { StaticButtonClass::Draw_Me(&raw mut smartiesstatic) });
                (unsafe { Show_Mouse() });
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_123_BUTTON_ALLIES as i32) | (32768)) => {
                        (unsafe { CheckListClass::Check_Item(&raw mut allies, house, true) });
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_CONTROL as i32) | (32768)) => {
                        (unsafe { CheckListClass::Check_Item(&raw mut control, house, true) });
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_THEME as i32) | (32768))
                        || __v == ((anon_123_BUTTON_INTRO as i32) | (32768))
                        || __v == ((anon_123_BUTTON_BRIEFING as i32) | (32768))
                        || __v == ((anon_123_BUTTON_ACTION as i32) | (32768))
                        || __v == ((anon_123_BUTTON_WIN as i32) | (32768))
                        || __v == ((anon_123_BUTTON_LOSE as i32) | (32768))
                        || __v == ((anon_123_BUTTON_BASE as i32) | (32768))
                        || __v == ((anon_123_LIST_THEATER as i32) | (32768)) =>
                    {
                        (unsafe { DropListClass::Collapse(&raw mut briefing) });
                        (unsafe { DropListClass::Collapse(&raw mut action) });
                        (unsafe { DropListClass::Collapse(&raw mut win) });
                        (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut intro) });
                        (unsafe { DropListClass::Collapse(&raw mut lose) });
                        (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                        display = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_SMARTIES as i32) | (32768))
                        || __v == ((anon_123_BUTTON_MAXUNIT as i32) | (32768))
                        || __v == ((anon_123_BUTTON_CREDITS as i32) | (32768))
                        || __v == ((anon_123_BUTTON_TECH as i32) | (32768)) =>
                    {
                        (unsafe { DropListClass::Collapse(&raw mut briefing) });
                        (unsafe { DropListClass::Collapse(&raw mut action) });
                        (unsafe { DropListClass::Collapse(&raw mut win) });
                        (unsafe { DropListClass::Collapse(&raw mut lose) });
                        (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                        dotext = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_123_BUTTON_HOUSE as i32) | (32768)) => {
                        newhouse = (unsafe { ListClass::Current_Index(&raw mut housebtn) });
                        housechange = true;
                        (unsafe { DropListClass::Collapse(&raw mut briefing) });
                        (unsafe { DropListClass::Collapse(&raw mut action) });
                        (unsafe { DropListClass::Collapse(&raw mut themebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut win) });
                        (unsafe { DropListClass::Collapse(&raw mut intro) });
                        (unsafe { DropListClass::Collapse(&raw mut lose) });
                        (unsafe { DropListClass::Collapse(&raw mut basebtn) });
                        (unsafe { DropListClass::Collapse(&raw mut theaterbtn) });
                        fetch = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_123_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        fetch = true;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_123_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if fetch {
                fetch = false;
                let mut hstatic: *mut HouseStaticClass =
                    (&mut hdata[(house) as usize] as *mut HouseStaticClass);
                (*Base_32_get_mut()).House =
                    (unsafe { DropListClass::Current_Index(&raw mut basebtn) });
                (*hstatic).InitialCredits =
                    ((unsafe { SliderClass::Get_Value(&raw mut creditbtn) }) * (100));
                (*hstatic).Edge = (unsafe { ListClass::Current_Index(&raw mut sourcebtn) });
                (*hstatic).TechLevel = (unsafe { SliderClass::Get_Value(&raw mut techlevel) });
                (*hstatic).MaxUnit = ((unsafe { SliderClass::Get_Value(&raw mut maxunit) }) / (2));
                (*hstatic).MaxInfantry =
                    ((unsafe { SliderClass::Get_Value(&raw mut maxunit) }) / (2));
                (*hstatic).IQ = (unsafe { SliderClass::Get_Value(&raw mut smarties) });
                (*h_39_get_mut()) =
                    (anon_10_HOUSE_FIRST as i32);
                'loop__6: while ((*h_39_get_mut())
                    < (anon_10_HOUSE_COUNT as i32))
                {
                    'for_body: {
                        if (unsafe {
                            CheckListClass::Is_Checked(
                                &raw mut allies,
                                (*h_39_get_mut()),
                            )
                        }) {
                            (*hstatic).Allies |=
                                ((1_i64) << (*h_39_get_mut()));
                        } else {
                            (*hstatic).Allies &= !((1_i64)
                                << (*h_39_get_mut()));
                        }
                    }
                    (*h_39_get_mut()).postfix_inc();
                }
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_34_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        }
        (*h_39_get_mut()) = (anon_10_HOUSE_FIRST as i32);
        'loop_: while ((*h_39_get_mut())
            < (anon_10_HOUSE_COUNT as i32))
        {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe {
                    HouseClass::As_Pointer((*h_39_get_mut()))
                });
                if !((hptr).is_null()) {
                    (*hptr).Control =
                        hdata[(*h_39_get_mut()) as usize];
                    (*hptr).Allies = hdata
                        [(*h_39_get_mut()) as usize]
                        .Allies;
                    if (unsafe {
                        CheckListClass::Is_Checked(
                            &raw mut control,
                            (*h_39_get_mut()),
                        )
                    }) {
                        (*hptr).IsPlayerControl = true;
                    } else {
                        (*hptr).IsPlayerControl = false;
                    }
                }
            }
            (*h_39_get_mut()).postfix_inc();
        }
        (*(*PlayerPtr_25_get_mut())).IsPlayerControl = true;
        (unsafe {
            let ___dest: *mut c_char =
                (*Scen_29_get_mut())
                    .Description
                    .as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 44]>();
            cnc_strncpy(
                ___dest,
                (unsafe { EditClass::Get_Text(&raw mut desc) }),
                ___n,
            )
        });
        (*Scen_29_get_mut()).Description
            [((::std::mem::size_of::<[c_char; 44]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
        (*Scen_29_get_mut()).IntroMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut intro) }) - (1));
        (*Scen_29_get_mut()).BriefMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut briefing) }) - (1));
        (*Scen_29_get_mut()).ActionMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut action) }) - (1));
        (*Scen_29_get_mut()).WinMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut win) }) - (1));
        (*Scen_29_get_mut()).LoseMovie =
            ((unsafe { DropListClass::Current_Index(&raw mut lose) }) - (1));
        (*Scen_29_get_mut()).IsToInherit = inherit.IsOn;
        (*Scen_29_get_mut()).IsToCarryOver = record.IsOn;
        (*Scen_29_get_mut()).IsTanyaEvac = tanya.IsOn;
        (*Scen_29_get_mut()).IsEndOfGame = endofgame.IsOn;
        (*Scen_29_get_mut()).IsInheritTimer = timercarry.IsOn;
        (*Scen_29_get_mut()).IsNoSpyPlane = nospyplane.IsOn;
        (*Scen_29_get_mut()).IsSkipScore = skipscore.IsOn;
        (*Scen_29_get_mut()).IsNoMapSel = nomapsel.IsOn;
        (*Scen_29_get_mut()).IsOneTimeOnly = onetime.IsOn;
        (*Scen_29_get_mut()).IsTruckCrate = truckcrate.IsOn;
        (*Scen_29_get_mut()).IsMoneyTiberium = moneytib.IsOn;
        (*Scen_29_get_mut()).TransitTheme =
            ((unsafe { DropListClass::Current_Index(&raw mut themebtn) }) - (1));
        let mut theater: i32 = (unsafe { DropListClass::Current_Index(&raw mut theaterbtn) });
        if ((theater) != (orig_theater)) {
            let mut theater_mask: u8 = 0_u8;
            let mut terrain: *mut TerrainClass = std::ptr::null_mut();
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (256)) {
                    'for_body: {
                        if (((*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) })).TType)
                            != (-1_i32))
                        {
                            theater_mask = (*(unsafe {
                                TemplateTypeClass::As_Reference(
                                    (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) }))
                                        .TType,
                                )
                            }))
                            .Theater;
                            if (((theater_mask as i32) & ((1) << (theater))) == (0)) {
                                (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) }))
                                    .TType = -1_i32;
                                (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) }))
                                    .TIcon = 0;
                            }
                        }
                        terrain = (unsafe {
                            CellClass::Cell_Terrain(
                                &raw mut (*(unsafe {
                                    MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i)
                                })),
                            )
                        });
                        if !((terrain).is_null()) {
                            theater_mask = (*(*terrain).Class).Theater;
                            if (((theater_mask as i32) & ((1) << (theater))) == (0)) {
                                {
                                    let mut __p = terrain;
                                    if !__p.is_null() {
                                        TerrainClass::operator_delete(__p as *mut c_void)
                                    }
                                };
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe { Reset_Theater_Shapes() });
            (*LastTheater_12_get_mut()) =
                (anon_11_THEATER_NONE as i32);
            (unsafe { Init_Theater(theater) });
            (unsafe { TerrainTypeClass::Init(theater) });
            (unsafe { TemplateTypeClass::Init(theater) });
            (unsafe { OverlayTypeClass::Init(theater) });
            (unsafe { UnitTypeClass::Init(theater) });
            (unsafe { InfantryTypeClass::Init(theater) });
            (unsafe { BuildingTypeClass::Init(theater) });
            (unsafe { BulletTypeClass::Init(theater) });
            (unsafe { AnimTypeClass::Init(theater) });
            (unsafe { AircraftTypeClass::Init(theater) });
            (unsafe { VesselTypeClass::Init(theater) });
            (unsafe { SmudgeTypeClass::Init(theater) });
        }
        return (0);
    }
pub unsafe fn Handle_Triggers(this: *mut Self) {
        let mut rc: i32 = 0_i32;
        'loop_: while true {
            rc = (unsafe { MapEditClass::Select_Trigger(this) });
            if ((rc) == (0)) {
                break;
            }
            if ((rc) == (1)) && (!((*this).CurTrigger).is_null()) {
                if (unsafe { TriggerTypeClass::Edit(&raw mut (*(*this).CurTrigger)) }) {
                    (*this).Changed = 1;
                }
                (unsafe {
                    GraphicBufferClass::Clear(
                        &raw mut (*HidPage_34_get_mut()),
                    )
                });
                (unsafe { Flag_To_Redraw(true) });
                (unsafe { MouseClass::Render(this as *mut MouseClass) });
            }
            if ((rc) == (2)) {
                (*this).CurTrigger = {
                    let mut __p: *mut TriggerTypeClass =
                        (TriggerTypeClass::operator_new(::std::mem::size_of::<TriggerTypeClass>())
                            as *mut TriggerTypeClass);
                    __p
                };
                if !((*this).CurTrigger).is_null() {
                    if !(unsafe { TriggerTypeClass::Edit(&raw mut (*(*this).CurTrigger)) }) {
                        {
                            let mut __p = (*this).CurTrigger;
                            if !__p.is_null() {
                                TriggerTypeClass::operator_delete(__p as *mut c_void)
                            }
                        };
                        (*this).CurTrigger = std::ptr::null_mut();
                    } else {
                        (*this).Changed = 1;
                    }
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HidPage_34_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (unsafe { MouseClass::Render(this as *mut MouseClass) });
                } else {
                    (unsafe {
                        WWMessageBoxClass::Process(
                            &raw mut (*(unsafe { WWMessageBox() })),
                            c"No more triggers available.".as_ptr(),
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HidPage_34_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (unsafe { MouseClass::Render(this as *mut MouseClass) });
                }
            }
            if ((rc) == (3)) {
                if !((*this).CurTrigger).is_null() {
                    (unsafe {
                        Detach_This_From_All(
                            (unsafe {
                                TriggerTypeClass::As_Target(&raw mut (*(*this).CurTrigger))
                            }),
                            true,
                        )
                    });
                    {
                        let mut __p = (*this).CurTrigger;
                        if !__p.is_null() {
                            TriggerTypeClass::operator_delete(__p as *mut c_void)
                        }
                    };
                    (*this).CurTrigger = std::ptr::null_mut();
                    (*this).Changed = 1;
                }
            }
        }
        if (!((*this).CurTrigger).is_null())
            && (!(((unsafe { TriggerTypeClass::Attaches_To(&raw mut (*(*this).CurTrigger)) })
                & ((1) | (2)))
                != 0))
        {
            (*this).CurTrigger = std::ptr::null_mut();
        }
    }
pub unsafe fn Select_Trigger(this: *mut Self) -> i32 {
        let mut edit_trig: bool = false;
        let mut new_trig: bool = false;
        let mut del_trig: bool = false;
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut triggerlist: TListClass_CCPtr_TriggerTypeClass__ = std::mem::zeroed();
    TListClass_CCPtr_TriggerTypeClass__::construct(&raw mut triggerlist, 
                (anon_126_TRIGGER_LIST as i32),
                (anon_125_D_LIST_X as i32),
                (anon_125_D_LIST_Y as i32),
                (anon_125_D_LIST_W as i32),
                (anon_125_D_LIST_H as i32),
                ((16) | (64)),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr(),) })
            );
        let mut editbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut editbtn, 
                (anon_126_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                32,
                (anon_125_D_EDIT_X as i32),
                (anon_125_D_EDIT_Y as i32),
                (anon_125_D_EDIT_W as i32),
                (anon_125_D_EDIT_H as i32)
            );
        let mut newbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut newbtn, 
                (anon_126_BUTTON_NEW as i32),
                c"New".as_ptr(),
                32,
                (anon_125_D_NEW_X as i32),
                (anon_125_D_NEW_Y as i32),
                (anon_125_D_NEW_W as i32),
                (anon_125_D_NEW_H as i32)
            );
        let mut deletebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut deletebtn, 
                (anon_126_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                32,
                (anon_125_D_DELETE_X as i32),
                (anon_125_D_DELETE_Y as i32),
                (anon_125_D_DELETE_W as i32),
                (anon_125_D_DELETE_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_126_BUTTON_OK as i32),
                100,
                32,
                (anon_125_D_OK_X as i32),
                (anon_125_D_OK_Y as i32),
                (anon_125_D_OK_W as i32),
                (anon_125_D_OK_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_36_get_mut()))
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggerTypesClass::Count(
                    &raw mut (*TriggerTypes_26_get_mut()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TListClass_CCPtr_TriggerTypeClass__::Add_Item(
                        &raw mut triggerlist,
                        (unsafe {
                            TriggerTypesClass::Ptr(
                                &raw mut (*TriggerTypes_26_get_mut()),
                                i,
                            )
                        }),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe {
            let _arr: *mut CCPtr_TriggerTypeClass_ = (&mut (*(unsafe {
                TListClass_CCPtr_TriggerTypeClass__::operator_index(&raw mut triggerlist, 0)
            }))
                as *mut CCPtr_TriggerTypeClass_);
            let _count: i32 =
                (unsafe { TListClass_CCPtr_TriggerTypeClass__::Count(&raw mut triggerlist) });
            PNBubble_Sort(_arr, _count)
        });
        if !((*this).CurTrigger).is_null() {
            (unsafe {
                TListClass_CCPtr_TriggerTypeClass__::Set_Selected_Index_6(
                    &raw mut triggerlist,
                    (*this).CurTrigger,
                )
            });
        } else {
            (unsafe {
                TListClass_CCPtr_TriggerTypeClass__::Set_Selected_Index_5(&raw mut triggerlist, 0)
            });
        }
        if ((unsafe {
            TriggerTypesClass::Count(
                &raw mut (*TriggerTypes_26_get_mut()),
            )
        }) == (0))
        {
            (*this).CurTrigger = std::ptr::null_mut();
        } else {
            (*this).CurTrigger = (unsafe {
                CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(
                    &raw const (*(unsafe {
                        TListClass_CCPtr_TriggerTypeClass__::Current_Item(&raw mut triggerlist)
                    })),
                )
            });
        }
        commands = (&raw mut triggerlist as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            if display {
                (unsafe { Hide_Mouse() });
                (unsafe {
                    Dialog_Box(
                        (anon_125_D_DIALOG_X as i32),
                        (anon_125_D_DIALOG_Y as i32),
                        (anon_125_D_DIALOG_W as i32),
                        (anon_125_D_DIALOG_H as i32),
                    )
                });
                (unsafe {
                    Draw_Caption_76(
                        104,
                        (anon_125_D_DIALOG_X as i32),
                        (anon_125_D_DIALOG_Y as i32),
                        (anon_125_D_DIALOG_W as i32),
                    )
                });
                (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Draw_All_7(&raw mut (*(commands as *mut GadgetClass))) });
                (unsafe { Show_Mouse() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_126_TRIGGER_LIST as i32) | (32768)) => {
                        (*this).CurTrigger = (&mut (*(unsafe {
                            CCPtr_TriggerTypeClass_::operator_deref(
                                &raw const (*(unsafe {
                                    TListClass_CCPtr_TriggerTypeClass__::Current_Item(
                                        &raw mut triggerlist,
                                    )
                                })),
                            )
                        })) as *mut TriggerTypeClass);
                        break 'switch;
                    }
                    __v if __v == ((anon_126_BUTTON_EDIT as i32) | (32768)) => {
                        if !((*this).CurTrigger).is_null() {
                            process = false;
                            edit_trig = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_126_BUTTON_NEW as i32) | (32768)) => {
                        process = false;
                        new_trig = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_126_BUTTON_DELETE as i32) | (32768)) => {
                        process = false;
                        del_trig = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_126_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_34_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if edit_trig {
            return (1);
        }
        if new_trig {
            return (2);
        }
        if del_trig {
            return (3);
        }
        return (0);
    }
}

pub type anon_117 = u32;
pub const anon_117_D_DIALOG_W: anon_117 = 200;
pub const anon_117_D_DIALOG_H: anon_117 = 164;
pub const anon_117_D_DIALOG_X: anon_117 = 60;
pub const anon_117_D_DIALOG_Y: anon_117 = 18;
pub const anon_117_D_DIALOG_CX: anon_117 = 160;
pub const anon_117_D_TXT8_H: anon_117 = 11;
pub const anon_117_D_MARGIN: anon_117 = 7;
pub const anon_117_D_SCEN_W: anon_117 = 45;
pub const anon_117_D_SCEN_H: anon_117 = 9;
pub const anon_117_D_SCEN_X: anon_117 = 165;
pub const anon_117_D_SCEN_Y: anon_117 = 43;
pub const anon_117_D_VARA_W: anon_117 = 13;
pub const anon_117_D_VARA_H: anon_117 = 9;
pub const anon_117_D_VARA_X: anon_117 = 128;
pub const anon_117_D_VARA_Y: anon_117 = 59;
pub const anon_117_D_VARB_W: anon_117 = 13;
pub const anon_117_D_VARB_H: anon_117 = 9;
pub const anon_117_D_VARB_X: anon_117 = 141;
pub const anon_117_D_VARB_Y: anon_117 = 59;
pub const anon_117_D_VARC_W: anon_117 = 13;
pub const anon_117_D_VARC_H: anon_117 = 9;
pub const anon_117_D_VARC_X: anon_117 = 154;
pub const anon_117_D_VARC_Y: anon_117 = 59;
pub const anon_117_D_VARD_W: anon_117 = 13;
pub const anon_117_D_VARD_H: anon_117 = 9;
pub const anon_117_D_VARD_X: anon_117 = 167;
pub const anon_117_D_VARD_Y: anon_117 = 59;
pub const anon_117_D_VARLOSE_W: anon_117 = 13;
pub const anon_117_D_VARLOSE_H: anon_117 = 9;
pub const anon_117_D_VARLOSE_X: anon_117 = 180;
pub const anon_117_D_VARLOSE_Y: anon_117 = 59;
pub const anon_117_D_EAST_W: anon_117 = 50;
pub const anon_117_D_EAST_H: anon_117 = 9;
pub const anon_117_D_EAST_X: anon_117 = 105;
pub const anon_117_D_EAST_Y: anon_117 = 75;
pub const anon_117_D_WEST_W: anon_117 = 50;
pub const anon_117_D_WEST_H: anon_117 = 9;
pub const anon_117_D_WEST_X: anon_117 = 165;
pub const anon_117_D_WEST_Y: anon_117 = 75;
pub const anon_117_D_GDI_W: anon_117 = 90;
pub const anon_117_D_GDI_H: anon_117 = 9;
pub const anon_117_D_GDI_X: anon_117 = 115;
pub const anon_117_D_GDI_Y: anon_117 = 91;
pub const anon_117_D_NOD_W: anon_117 = 90;
pub const anon_117_D_NOD_H: anon_117 = 9;
pub const anon_117_D_NOD_X: anon_117 = 115;
pub const anon_117_D_NOD_Y: anon_117 = 100;
pub const anon_117_D_NEU_W: anon_117 = 90;
pub const anon_117_D_NEU_H: anon_117 = 9;
pub const anon_117_D_NEU_X: anon_117 = 115;
pub const anon_117_D_NEU_Y: anon_117 = 109;
pub const anon_117_D_MPLAYER_W: anon_117 = 90;
pub const anon_117_D_MPLAYER_H: anon_117 = 9;
pub const anon_117_D_MPLAYER_X: anon_117 = 115;
pub const anon_117_D_MPLAYER_Y: anon_117 = 118;
pub const anon_117_D_OK_W: anon_117 = 45;
pub const anon_117_D_OK_H: anon_117 = 9;
pub const anon_117_D_OK_X: anon_117 = 110;
pub const anon_117_D_OK_Y: anon_117 = 151;
pub const anon_117_D_CANCEL_W: anon_117 = 45;
pub const anon_117_D_CANCEL_H: anon_117 = 9;
pub const anon_117_D_CANCEL_X: anon_117 = 165;
pub const anon_117_D_CANCEL_Y: anon_117 = 151;
pub type anon_118 = u32;
pub const anon_118_BUTTON_GDI: anon_118 = 100;
pub const anon_118_BUTTON_NOD: anon_118 = 101;
pub const anon_118_BUTTON_NEUTRAL: anon_118 = 102;
pub const anon_118_BUTTON_MPLAYER: anon_118 = 103;
pub const anon_118_BUTTON_EAST: anon_118 = 104;
pub const anon_118_BUTTON_WEST: anon_118 = 105;
pub const anon_118_BUTTON_OK: anon_118 = 106;
pub const anon_118_BUTTON_CANCEL: anon_118 = 107;
pub const anon_118_BUTTON_SCENARIO: anon_118 = 108;
pub const anon_118_BUTTON_VAR_A: anon_118 = 109;
pub const anon_118_BUTTON_VAR_B: anon_118 = 110;
pub const anon_118_BUTTON_VAR_C: anon_118 = 111;
pub const anon_118_BUTTON_VAR_D: anon_118 = 112;

pub type anon_120 = u32;
pub const anon_120_D_DIALOG_W: anon_120 = 350;
pub const anon_120_D_DIALOG_H: anon_120 = 225;
pub const anon_120_D_DIALOG_X: anon_120 = 0;
pub const anon_120_D_DIALOG_Y: anon_120 = 0;
pub const anon_120_D_TXT8_H: anon_120 = 11;
pub const anon_120_D_MARGIN: anon_120 = 7;
pub const anon_120_D_BORD_X1: anon_120 = 45;
pub const anon_120_D_BORD_Y1: anon_120 = 25;
pub const anon_120_D_BORD_X2: anon_120 = 174;
pub const anon_120_D_BORD_Y2: anon_120 = 154;
pub const anon_120_D_OK_W: anon_120 = 45;
pub const anon_120_D_OK_H: anon_120 = 9;
pub const anon_120_D_OK_X: anon_120 = 45;
pub const anon_120_D_OK_Y: anon_120 = 199;
pub const anon_120_D_CANCEL_W: anon_120 = 45;
pub const anon_120_D_CANCEL_H: anon_120 = 9;
pub const anon_120_D_CANCEL_X: anon_120 = 270;
pub const anon_120_D_CANCEL_Y: anon_120 = 199;
pub type anon_121 = u32;
pub const anon_121_BUTTON_OK: anon_121 = 100;
pub const anon_121_BUTTON_CANCEL: anon_121 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MAP: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;

pub type anon_122 = u32;
pub const anon_122_D_DIALOG_W: anon_122 = 320;
pub const anon_122_D_DIALOG_H: anon_122 = 200;
pub const anon_122_D_DIALOG_X: anon_122 = 0;
pub const anon_122_D_DIALOG_Y: anon_122 = 0;
pub const anon_122_D_OK_W: anon_122 = 45;
pub const anon_122_D_OK_H: anon_122 = 9;
pub const anon_122_D_OK_X: anon_122 = 15;
pub const anon_122_D_OK_Y: anon_122 = 185;
pub const anon_122_D_CANCEL_W: anon_122 = 45;
pub const anon_122_D_CANCEL_H: anon_122 = 9;
pub const anon_122_D_CANCEL_X: anon_122 = 260;
pub const anon_122_D_CANCEL_Y: anon_122 = 185;
pub type anon_123 = u32;
pub const anon_123_LIST_THEATER: anon_123 = 100;
pub const anon_123_BUTTON_DESCRIPTION: anon_123 = 101;
pub const anon_123_BUTTON_ALLIES: anon_123 = 102;
pub const anon_123_BUTTON_CONTROL: anon_123 = 103;
pub const anon_123_BUTTON_SMARTIES: anon_123 = 104;
pub const anon_123_BUTTON_BASE: anon_123 = 105;
pub const anon_123_BUTTON_NOSPYPLANE: anon_123 = 106;
pub const anon_123_BUTTON_INHERIT: anon_123 = 107;
pub const anon_123_BUTTON_TIMER: anon_123 = 108;
pub const anon_123_BUTTON_THEME: anon_123 = 109;
pub const anon_123_BUTTON_RECORD: anon_123 = 110;
pub const anon_123_BUTTON_EVAC: anon_123 = 111;
pub const anon_123_BUTTON_MONEYTIB: anon_123 = 112;
pub const anon_123_BUTTON_TECH: anon_123 = 113;
pub const anon_123_BUTTON_TRUCKCRATE: anon_123 = 114;
pub const anon_123_BUTTON_ENDOFGAME: anon_123 = 115;
pub const anon_123_BUTTON_SKIPSCORE: anon_123 = 116;
pub const anon_123_BUTTON_ONETIME: anon_123 = 117;
pub const anon_123_BUTTON_NOMAPSEL: anon_123 = 118;
pub const anon_123_BUTTON_HOUSE: anon_123 = 119;
pub const anon_123_BUTTON_CREDITS: anon_123 = 120;
pub const anon_123_BUTTON_SOURCE: anon_123 = 121;
pub const anon_123_BUTTON_MAXUNIT: anon_123 = 122;
pub const anon_123_BUTTON_INTRO: anon_123 = 123;
pub const anon_123_BUTTON_BRIEFING: anon_123 = 124;
pub const anon_123_BUTTON_ACTION: anon_123 = 125;
pub const anon_123_BUTTON_WIN: anon_123 = 126;
pub const anon_123_BUTTON_LOSE: anon_123 = 127;
pub const anon_123_BUTTON_OK: anon_123 = 128;
pub const anon_123_BUTTON_CANCEL: anon_123 = 129;

pub type anon_125 = u32;
pub const anon_125_D_DIALOG_W: anon_125 = 400;
pub const anon_125_D_DIALOG_H: anon_125 = 250;
pub const anon_125_D_DIALOG_X: anon_125 = 0;
pub const anon_125_D_DIALOG_Y: anon_125 = 0;
pub const anon_125_D_TXT8_H: anon_125 = 11;
pub const anon_125_D_MARGIN: anon_125 = 35;
pub const anon_125_D_LIST_W: anon_125 = 320;
pub const anon_125_D_LIST_H: anon_125 = 180;
pub const anon_125_D_LIST_X: anon_125 = 40;
pub const anon_125_D_LIST_Y: anon_125 = 25;
pub const anon_125_BUTTON_W: anon_125 = 45;
pub const anon_125_BUTTON_H: anon_125 = 9;
pub const anon_125_D_EDIT_W: anon_125 = 45;
pub const anon_125_D_EDIT_H: anon_125 = 9;
pub const anon_125_D_EDIT_X: anon_125 = 155;
pub const anon_125_D_EDIT_Y: anon_125 = 221;
pub const anon_125_D_NEW_W: anon_125 = 45;
pub const anon_125_D_NEW_H: anon_125 = 9;
pub const anon_125_D_NEW_X: anon_125 = 210;
pub const anon_125_D_NEW_Y: anon_125 = 221;
pub const anon_125_D_DELETE_W: anon_125 = 45;
pub const anon_125_D_DELETE_H: anon_125 = 9;
pub const anon_125_D_DELETE_X: anon_125 = 265;
pub const anon_125_D_DELETE_Y: anon_125 = 221;
pub const anon_125_D_OK_W: anon_125 = 45;
pub const anon_125_D_OK_H: anon_125 = 9;
pub const anon_125_D_OK_X: anon_125 = 320;
pub const anon_125_D_OK_Y: anon_125 = 221;
pub type anon_126 = u32;
pub const anon_126_TRIGGER_LIST: anon_126 = 100;
pub const anon_126_BUTTON_EDIT: anon_126 = 101;
pub const anon_126_BUTTON_NEW: anon_126 = 102;
pub const anon_126_BUTTON_DELETE: anon_126 = 103;
pub const anon_126_BUTTON_OK: anon_126 = 104;
pub unsafe fn __cpp2rust_init_globals() {
    *record_23_get();
    *HouseTypeTable_22_get();
    *HousePtrs_24_get();
    *HouseTable_45_get();
    *TriggerTable_46_get();
    *ObjectTable_47_get();
    *TerrainTable_48_get();
    *TemplateTable_49_get();
    *TerrainTypeTable_50_get();
    *KeyboardInstance_51_get();
    *LogicPageInstance_52_get();
    *messageBox_53_get();
    *SchemeInstance_54_get();
    *SeenBuffStorage_55_get();
    *ThemeNameBuf_56_get();
    *PlayerPtr_25_get();
    *TriggerTypes_26_get();
    *CellTable_28_get();
    *Scen_29_get();
    *Session_30_get();
    *GamePalette_31_get();
    *Base_32_get();
    *HidPage_34_get();
    *LogicPage_35_get();
    *SeenBuff_36_get();
    *Keyboard_37_get();
    *ColorRemaps_27_get();
    *LastTheater_12_get();
    *Theaters_19_get();
    *Theme_20_get();
    *Rule_21_get();
    *GroundColor_18_get();
    *VQName_14_get();
    *SourceName_17_get();
    *v_38_get();
    *h_39_get();
    *ScenarioInit_40_get();
    *MapCellX_41_get();
    *MapCellY_42_get();
    *MapCellWidth_43_get();
    *MapCellHeight_44_get();
}
