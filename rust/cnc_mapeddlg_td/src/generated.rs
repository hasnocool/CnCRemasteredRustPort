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
pub const anon_10_HOUSE_GOOD: anon_10 = 0;
pub const anon_10_HOUSE_BAD: anon_10 = 1;
pub const anon_10_HOUSE_NEUTRAL: anon_10 = 2;
pub const anon_10_HOUSE_JP: anon_10 = 3;
pub const anon_10_HOUSE_MULTI1: anon_10 = 4;
pub const anon_10_HOUSE_MULTI2: anon_10 = 5;
pub const anon_10_HOUSE_MULTI3: anon_10 = 6;
pub const anon_10_HOUSE_MULTI4: anon_10 = 7;
pub const anon_10_HOUSE_MULTI5: anon_10 = 8;
pub const anon_10_HOUSE_MULTI6: anon_10 = 9;
pub const anon_10_HOUSE_COUNT: anon_10 = 10;
pub const anon_10_HOUSE_FIRST: anon_10 = 0;
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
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
pub const anon_11_THEATER_WINTER: anon_11 = 1;
pub const anon_11_THEATER_DESERT: anon_11 = 2;
pub const anon_11_THEATER_JUNGLE: anon_11 = 3;
pub const anon_11_THEATER_COUNT: anon_11 = 4;
pub const anon_11_THEATER_FIRST: anon_11 = 0;
pub type anon_13 = i32;
pub const anon_13_SOURCE_NONE: anon_13 = -1;
pub const anon_13_SOURCE_NORTH: anon_13 = 0;
pub const anon_13_SOURCE_EAST: anon_13 = 1;
pub const anon_13_SOURCE_SOUTH: anon_13 = 2;
pub const anon_13_SOURCE_WEST: anon_13 = 3;
pub const anon_13_SOURCE_AIR: anon_13 = 4;
pub const anon_13_SOURCE_COUNT: anon_13 = 5;
pub const anon_13_SOURCE_FIRST: anon_13 = 0;
pub type anon_14 = i32;
pub const anon_14_EVENT_NONE: anon_14 = -1;
pub const anon_14_EVENT_FIRST: anon_14 = 0;
pub const anon_14_EVENT_CREDITS: anon_14 = 1;
pub const anon_14_EVENT_TIME: anon_14 = 2;
pub const anon_14_EVENT_UNUSED: anon_14 = 3;
pub const anon_14_EVENT_COUNT: anon_14 = 4;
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
pub struct GroundInfo {
    pub Color: i32,
}
impl Default for GroundInfo {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GroundInfo = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub IniName: [c_char; 32],
    pub Suffix: [c_char; 16],
    pub Color: i32,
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
pub struct HouseClass {
    pub Idx: i32,
    pub Class: *const HouseTypeClass,
    pub IsHuman: bool,
    pub Credits: i64,
    pub Edge: i32,
}
impl HouseClass {
pub unsafe fn construct_1(this: *mut Self, mut house: i32) {
        (&raw mut (*this).Idx).write((house as i32));
        (&raw mut (*this).Class).write(
            (&mut (*HouseTypeTable_19_get_mut())
                [((house) + (1)) as usize] as *mut HouseTypeClass)
                .cast_const(),
        );
        (&raw mut (*this).IsHuman).write(false);
        (&raw mut (*this).Credits).write(0_i64);
        (&raw mut (*this).Edge).write((anon_13_SOURCE_NONE as i32));
        (*record_20_get_mut())
            .HouseCtorCalls
            .postfix_inc();
        (*record_20_get_mut()).LastHouseCtorIdx =
            (house as i32);
        (*HousePtrs_21_get_mut())[((house) + (1)) as usize] =
            this;
    }
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_20_get_mut())
            .HouseAsPointerCalls
            .postfix_inc();
        (*record_20_get_mut()).LastHouseArg = (house as i32);
        if ((house) < (anon_10_HOUSE_FIRST as i32)) || ((house) >= (anon_10_HOUSE_COUNT as i32)) {
            return std::ptr::null_mut();
        }
        return (*HousePtrs_21_get_mut())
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
pub struct TeamTypeClass {
    pub Idx: i32,
    pub IniName: [c_char; 9],
}
impl TeamTypeClass {
pub unsafe fn INI_Name() -> *const c_char {
        return c"TeamTypes".as_ptr();
    }
pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut c_char,
        mut entry: *mut c_char,
    ) {
        (*record_20_get_mut())
            .FillInCalls
            .postfix_inc();
        (*record_20_get_mut()).LastFillInNameHash =
            (unsafe { hash_cstr((name).cast_const()) });
        if !(name).is_null() {
            (unsafe {
                cnc_sprintf((*this).IniName.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
            });
        }
    }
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
pub type TriggerClass_ActionType = c_char;
pub const TriggerClass_ActionType_ACTION_NONE: TriggerClass_ActionType = -1;
pub const TriggerClass_ActionType_ACTION_FIRST: TriggerClass_ActionType = 0;
pub const TriggerClass_ActionType_ACTION_1: TriggerClass_ActionType = 1;
pub const TriggerClass_ActionType_ACTION_2: TriggerClass_ActionType = 2;
pub const TriggerClass_ActionType_ACTION_3: TriggerClass_ActionType = 3;
pub const TriggerClass_ActionType_ACTION_4: TriggerClass_ActionType = 4;
pub const TriggerClass_ActionType_ACTION_COUNT: TriggerClass_ActionType = 5;
pub type TriggerClass_PersistantType = c_char;
pub const TriggerClass_PersistantType_VOLATILE: TriggerClass_PersistantType = 0;
pub const TriggerClass_PersistantType_SEMIPERSISTANT: TriggerClass_PersistantType = 1;
pub const TriggerClass_PersistantType_PERSISTANT: TriggerClass_PersistantType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Idx: i32,
    pub IniName: [c_char; 32],
    pub Event: i32,
    pub Action: TriggerClass_ActionType,
    pub Data: i64,
    pub House: i32,
    pub Team: *mut TeamTypeClass,
    pub IsPersistant: TriggerClass_PersistantType,
}
impl TriggerClass {
pub unsafe fn Get_Name(this: *const Self) -> *const c_char {
        return (*this).IniName.as_ptr();
    }
pub unsafe fn INI_Name() -> *const c_char {
        return c"Triggers".as_ptr();
    }
pub unsafe fn operator_new(mut size: usize) -> *mut c_void {
        (*record_20_get_mut())
            .NewCalls
            .postfix_inc();
        if ((*record_20_get_mut()).NewTriggerFails != 0) {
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
        (*record_20_get_mut())
            .DeleteCalls
            .postfix_inc();
        if !(!(ptr).is_null()) {
            return;
        }
        let mut off: i64 = ((((ptr as *const c_char) as usize
            - ((*TriggerTable_40_get_mut()).as_mut_ptr()
                as *const c_char) as usize)
            / ::std::mem::size_of::<c_char>()) as i64);
        let mut sz: i64 = (::std::mem::size_of::<TriggerClass>() as i64);
        if (((off) >= (0_i64)) && ((off) < ((16_i64) * (sz)))) && (((off) % (sz)) == (0_i64)) {
            return;
        }
        cnc_free(ptr);
    }
pub unsafe fn Set_Name(this: *mut Self, mut name: *const c_char) {
        (unsafe {
            cnc_sprintf((*this).IniName.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
pub unsafe fn Remove(this: *mut Self) {
        (*record_20_get_mut())
            .RemoveTriggerCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*Triggers_23_get_mut()).Count_))
            {
                'for_body: {
                    if (((*Triggers_23_get_mut()).Items
                        [(i) as usize])
                        == (this))
                    {
                        {
                            let mut j: i32 = i;
                            'loop__2: while (((j) + (1))
                                < ((*Triggers_23_get_mut())
                                    .Count_))
                            {
                                'for_body_2: {
                                    (*Triggers_23_get_mut())
                                        .Items[(j) as usize] = (*Triggers_23_get_mut())
                                    .Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*Triggers_23_get_mut())
                            .Count_
                            .postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut c_char,
        mut entry: *mut c_char,
    ) {
        (*record_20_get_mut())
            .FillInCalls
            .postfix_inc();
        (*record_20_get_mut()).LastFillInNameHash =
            (unsafe { hash_cstr((name).cast_const()) });
        if !(name).is_null() {
            (unsafe {
                cnc_sprintf((*this).IniName.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
            });
        }
        (*this).House =
            ((*record_20_get_mut()).FillInHouse as i32);
        (*this).Event =
            ((*record_20_get_mut()).FillInEvent as i32);
        (*this).Action = (((*record_20_get_mut()).FillInAction)
            as TriggerClass_ActionType);
    }
pub unsafe fn Name_From_Event(mut event: i32) -> *const c_char {
        (*record_20_get_mut())
            .NameFromEventCalls
            .postfix_inc();
        if ((event) < (0)) || ((event) >= (anon_14_EVENT_COUNT as i32)) {
            return c"".as_ptr();
        }
        return (*EventNames_54_get_mut())[(event) as usize];
    }
pub unsafe fn Name_From_Action(mut action: TriggerClass_ActionType) -> *const c_char {
        (*record_20_get_mut())
            .NameFromActionCalls
            .postfix_inc();
        if ((action as i32) < (0))
            || ((action as i32) >= (TriggerClass_ActionType_ACTION_COUNT as i32))
        {
            return c"".as_ptr();
        }
        return (*ActionNames_55_get_mut())[(action) as usize];
    }
pub unsafe fn Event_From_Name(mut name: *const c_char) -> i32 {
        (*record_20_get_mut())
            .EventFromNameCalls
            .postfix_inc();
        if !(!(name).is_null()) {
            return (anon_14_EVENT_NONE as i32);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_14_EVENT_COUNT as i32)) {
                'for_body: {
                    if ((cnc_strcmp(
                        (*EventNames_54_get_mut())
                            [(i) as usize],
                        name,
                    )) == (0))
                    {
                        return (i as i32);
                    }
                }
                i.postfix_inc();
            }
        }
        return (anon_14_EVENT_NONE as i32);
    }
pub unsafe fn Event_Need_Data(mut event: i32) -> bool {
        if ((event) < (0)) || ((event) >= (31)) {
            return false;
        }
        return ((((*record_20_get_mut()).EventNeedDataMask)
            & ((1) << (event)))
            != (0));
    }
pub unsafe fn Event_Need_House(mut event: i32) -> bool {
        if ((event) < (0)) || ((event) >= (31)) {
            return false;
        }
        return ((((*record_20_get_mut())
            .EventNeedHouseMask)
            & ((1) << (event)))
            != (0));
    }
pub unsafe fn Event_Need_Object(mut event: i32) -> bool {
        if ((event) < (0)) || ((event) >= (31)) {
            return false;
        }
        return ((((*record_20_get_mut())
            .EventNeedObjectMask)
            & ((1) << (event)))
            != (0));
    }
pub unsafe fn Action_Need_Team(mut action: TriggerClass_ActionType) -> bool {
        if ((action as i32) < (0)) || ((action as i32) >= (31)) {
            return false;
        }
        return ((((*record_20_get_mut())
            .ActionNeedTeamMask)
            & ((1) << (action as i32)))
            != (0));
    }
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
pub struct TriggersClass {
    pub Count_: i32,
    pub Items: [*mut TriggerClass; 16],
}
impl TriggersClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TriggerClass {
        return (*this).Items[(index) as usize];
    }
}
impl Default for TriggersClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggersClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 16],
    pub Count_: i32,
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Add(this: *mut Self, mut item: *mut TriggerClass) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*record_20_get_mut())
            .DynVecClearCalls
            .postfix_inc();
        (*this).Count_ = 0;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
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
    pub Items: [*mut c_char; 16],
    pub Count_: i32,
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, mut item: *mut c_char) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*record_20_get_mut())
            .DynVecClearCalls
            .postfix_inc();
        (*this).Count_ = 0;
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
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
pub struct CCFileClass {
    pub NameBuf: [c_char; 64],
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
#[derive(Copy, Clone, Default)]
pub struct SurfacesType {
    pub SurfacesRestored: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TDFileTag {
    pub Dummy: i32,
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
        (*record_20_get_mut())
            .TurnOnCalls
            .postfix_inc();
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
        (*record_20_get_mut())
            .TurnOffCalls
            .postfix_inc();
    }
pub unsafe fn Zap(this: *mut Self) {
        (*record_20_get_mut())
            .ZapCalls
            .postfix_inc();
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*record_20_get_mut())
            .FlagListRedrawCalls
            .postfix_inc();
    }
pub unsafe fn Draw_All(this: *mut Self) {
        (*record_20_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_20_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_20_get_mut()).InputPos)
            < ((*record_20_get_mut()).InputSeqLen))
        {
            return (*record_20_get_mut()).InputSeq
                [((*record_20_get_mut())
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*record_20_get_mut())
            .AddTailCalls
            .postfix_inc();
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
        (*record_20_get_mut())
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
        (*record_20_get_mut())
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
pub unsafe fn construct(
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
        (*record_20_get_mut())
            .EditCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *const c_char, mut maxlen: i32) {
        (*record_20_get_mut())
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
        (*record_20_get_mut())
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
#[derive(Copy, Clone)]
pub struct ListClass {
    pub Id: i32,
    pub OnOff: i32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Items: [*const c_char; 64],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub Tabs: [i32; 4],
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
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write([0_i32; 4]);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Tabs[(0) as usize] = {
            (*this).Tabs[(1) as usize] = {
                (*this).Tabs[(2) as usize] = {
                    (*this).Tabs[(3) as usize] = 0;
                    (*this).Tabs[(3) as usize]
                };
                (*this).Tabs[(2) as usize]
            };
            (*this).Tabs[(1) as usize]
        };
        (*record_20_get_mut())
            .ListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_20_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_20_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (64)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Remove_Item(this: *mut Self, mut item: *const c_char) {
        (*record_20_get_mut())
            .RemoveItemCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        {
                            let mut j: i32 = i;
                            'loop__3: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body_3: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).Count_.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *const c_char {
        (*record_20_get_mut())
            .GetItemCalls
            .postfix_inc();
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return c"".as_ptr();
        }
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*record_20_get_mut()).ListIndexOverride) >= (0))
        {
            return (*record_20_get_mut()).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*record_20_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_20_get_mut()).LastSelectedIndex = index;
    }
pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*record_20_get_mut())
            .SetTabsCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).Tabs[(i) as usize] = (*tabs.offset((i) as isize));
                    (*record_20_get_mut()).LastTabs
                        [(i) as usize] = (*tabs.offset((i) as isize));
                }
                i.postfix_inc();
            }
        }
        (*record_20_get_mut()).LastTabs[(2) as usize] = 0;
        (*record_20_get_mut()).LastTabs[(3) as usize] = 0;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
    pub Items: [*const c_char; 32],
    pub Count_: i32,
    pub SelectedIndex: i32,
    pub CheckedMask: i32,
    pub CheckedMaskOverride: i32,
    pub Tabs: [i32; 4],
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
        (&raw mut (*this).Items).write([std::ptr::null(); 32]);
        (&raw mut (*this).Count_).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).CheckedMask).write(0);
        (&raw mut (*this).CheckedMaskOverride).write(0_i32);
        (&raw mut (*this).Tabs).write([0_i32; 4]);
        (*this).Id = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Tabs[(0) as usize] = {
            (*this).Tabs[(1) as usize] = {
                (*this).Tabs[(2) as usize] = {
                    (*this).Tabs[(3) as usize] = 0;
                    (*this).Tabs[(3) as usize]
                };
                (*this).Tabs[(2) as usize]
            };
            (*this).Tabs[(1) as usize]
        };
        (*record_20_get_mut())
            .CheckListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_20_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_20_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (32)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Remove_Item(this: *mut Self, mut item: *const c_char) {
        (*record_20_get_mut())
            .RemoveItemCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item)) {
                        {
                            let mut j: i32 = i;
                            'loop__4: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body_4: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).Count_.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Get_Item(this: *mut Self, mut index: i32) -> *const c_char {
        (*record_20_get_mut())
            .GetItemCalls
            .postfix_inc();
        if ((index) < (0)) || ((index) >= ((*this).Count_)) {
            return c"".as_ptr();
        }
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Check_Item(this: *mut Self, mut index: i32, mut check: bool) {
        (*record_20_get_mut())
            .CheckItemCalls
            .postfix_inc();
        if check {
            (*this).CheckedMask |= ((1) << (index));
        } else {
            (*this).CheckedMask &= !((1) << (index));
        }
    }
pub unsafe fn Is_Checked(this: *mut Self, mut index: i32) -> bool {
        (*record_20_get_mut())
            .IsCheckedCalls
            .postfix_inc();
        if (((*record_20_get_mut()).CheckedMaskOverride)
            >= (0))
        {
            return ((((*record_20_get_mut())
                .CheckedMaskOverride)
                & ((1) << (index)))
                != (0));
        }
        return ((((*this).CheckedMask) & ((1) << (index))) != (0));
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
        (*record_20_get_mut())
            .SetSelectedIndexCalls
            .postfix_inc();
        (*record_20_get_mut()).LastSelectedIndex = index;
    }
pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *mut i32) {
        (*record_20_get_mut())
            .SetTabsCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (2)) {
                'for_body: {
                    (*this).Tabs[(i) as usize] = (*tabs.offset((i) as isize));
                    (*record_20_get_mut()).LastTabs
                        [(i) as usize] = (*tabs.offset((i) as isize));
                }
                i.postfix_inc();
            }
        }
        (*record_20_get_mut()).LastTabs[(2) as usize] = 0;
        (*record_20_get_mut()).LastTabs[(3) as usize] = 0;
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
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub TacticalCoord: i64,
    pub Scenario: i32,
    pub ScenPlayer: ScenarioPlayerType,
    pub ScenDir: ScenarioDirType,
    pub ScenVar: ScenarioVarType,
    pub ScenarioName: [c_char; 64],
    pub Waypoint: [i32; 28],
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
    pub Scenario: i32,
    pub ScenPlayer: ScenarioPlayerType,
    pub ScenDir: ScenarioDirType,
    pub ScenVar: ScenarioVarType,
    pub ScenarioName: [c_char; 64],
    pub Waypoint: [i32; 28],
    pub Changed: i32,
    pub CurTrigger: *mut TriggerClass,
    pub CurTeam: *mut TeamTypeClass,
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
pub struct PaletteClass {
    pub Dummy: i32,
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapeddlgTdStubRecord {
    pub NewTriggerFails: i32,
    pub NewCalls: i32,
    pub DeleteCalls: i32,
    pub RemoveTriggerCalls: i32,
    pub EditTriggerResultUnused: i32,
    pub FillInCalls: i32,
    pub LastFillInNameHash: i64,
    pub FillInHouse: i32,
    pub FillInEvent: i32,
    pub FillInAction: i32,
    pub NameFromEventCalls: i32,
    pub NameFromActionCalls: i32,
    pub EventFromNameCalls: i32,
    pub EventNeedDataMask: i32,
    pub EventNeedHouseMask: i32,
    pub EventNeedObjectMask: i32,
    pub ActionNeedTeamMask: i32,
    pub HouseTriggersAddCalls: i32,
    pub DynVecAddCalls: i32,
    pub DynVecClearCalls: i32,
    pub MessageBoxCalls: i32,
    pub MessageBoxResult: i32,
    pub LastMessage: [c_char; 128],
    pub HouseCtorCalls: i32,
    pub LastHouseCtorIdx: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub ClearScenarioCalls: i32,
    pub InitClearCalls: i32,
    pub FillInDataCalls: i32,
    pub ReadIniCalls: i32,
    pub ReadIniResult: i32,
    pub LastReadIniHash: i64,
    pub WriteIniCalls: i32,
    pub LastWriteIniHash: i64,
    pub SetScenarioNameCalls: i32,
    pub LastSetScenNum: i32,
    pub LastSetScenPlayer: i32,
    pub LastSetScenDir: i32,
    pub LastSetScenVar: i32,
    pub InitTheaterCalls: i32,
    pub LastInitTheater: i32,
    pub TypeInitCalls: i32,
    pub TerrainDeleteCalls: i32,
    pub LastDeletedTerrainIdx: i32,
    pub TemplateAsRefCalls: i32,
    pub LockCalls: i32,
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
    pub LastCaptionText: i32,
    pub FancyCalls: i32,
    pub LastFancyTextHash: i64,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyFore: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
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
    pub CheckListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastAddItemHash: i64,
    pub RemoveItemCalls: i32,
    pub GetItemCalls: i32,
    pub CheckItemCalls: i32,
    pub IsCheckedCalls: i32,
    pub CheckedMask: i32,
    pub CheckedMaskOverride: i32,
    pub SetTabsCalls: i32,
    pub LastTabs: [i32; 4],
    pub ZapCalls: i32,
    pub DrawAllCalls: i32,
    pub FlagListRedrawCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub SetSelectedIndexCalls: i32,
    pub LastSelectedIndex: i32,
    pub ListIndexOverride: i32,
    pub SetTextCalls: i32,
    pub GetTextCalls: i32,
    pub SetHouseButtonsCalls: i32,
    pub LastHouseButtonsHouse: i32,
    pub LastHouseButtonsBase: i32,
    pub HandleTeamsCalls: i32,
    pub FileAvailableResult: i32,
    pub FileReadCalls: i32,
    pub FileCloseCalls: i32,
    pub LastFileNameHash: i64,
    pub IniGetStringCalls: i32,
    pub FopenCalls: i32,
    pub FopenResult: i32,
    pub FcloseCalls: i32,
    pub BuildMPlayerIDCalls: i32,
    pub LastBuildMPlayerArg: i32,
    pub BuildMPlayerIDResult: i32,
    pub SetPaletteCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
    pub SurfacesSet: i32,
}
impl Default for MapeddlgTdStubRecord {
    fn default() -> Self {
        unsafe {
            MapeddlgTdStubRecord {
                NewTriggerFails: 0_i32,
                NewCalls: 0_i32,
                DeleteCalls: 0_i32,
                RemoveTriggerCalls: 0_i32,
                EditTriggerResultUnused: 0_i32,
                FillInCalls: 0_i32,
                LastFillInNameHash: 0_i64,
                FillInHouse: 0_i32,
                FillInEvent: 0_i32,
                FillInAction: 0_i32,
                NameFromEventCalls: 0_i32,
                NameFromActionCalls: 0_i32,
                EventFromNameCalls: 0_i32,
                EventNeedDataMask: 0_i32,
                EventNeedHouseMask: 0_i32,
                EventNeedObjectMask: 0_i32,
                ActionNeedTeamMask: 0_i32,
                HouseTriggersAddCalls: 0_i32,
                DynVecAddCalls: 0_i32,
                DynVecClearCalls: 0_i32,
                MessageBoxCalls: 0_i32,
                MessageBoxResult: 0_i32,
                LastMessage: [(0 as c_char); 128],
                HouseCtorCalls: 0_i32,
                LastHouseCtorIdx: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                ClearScenarioCalls: 0_i32,
                InitClearCalls: 0_i32,
                FillInDataCalls: 0_i32,
                ReadIniCalls: 0_i32,
                ReadIniResult: 0_i32,
                LastReadIniHash: 0_i64,
                WriteIniCalls: 0_i32,
                LastWriteIniHash: 0_i64,
                SetScenarioNameCalls: 0_i32,
                LastSetScenNum: 0_i32,
                LastSetScenPlayer: 0_i32,
                LastSetScenDir: 0_i32,
                LastSetScenVar: 0_i32,
                InitTheaterCalls: 0_i32,
                LastInitTheater: 0_i32,
                TypeInitCalls: 0_i32,
                TerrainDeleteCalls: 0_i32,
                LastDeletedTerrainIdx: 0_i32,
                TemplateAsRefCalls: 0_i32,
                LockCalls: 0_i32,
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
                LastCaptionText: 0_i32,
                FancyCalls: 0_i32,
                LastFancyTextHash: 0_i64,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyFore: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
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
                CheckListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastAddItemHash: 0_i64,
                RemoveItemCalls: 0_i32,
                GetItemCalls: 0_i32,
                CheckItemCalls: 0_i32,
                IsCheckedCalls: 0_i32,
                CheckedMask: 0_i32,
                CheckedMaskOverride: 0_i32,
                SetTabsCalls: 0_i32,
                LastTabs: [0_i32; 4],
                ZapCalls: 0_i32,
                DrawAllCalls: 0_i32,
                FlagListRedrawCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                SetSelectedIndexCalls: 0_i32,
                LastSelectedIndex: 0_i32,
                ListIndexOverride: 0_i32,
                SetTextCalls: 0_i32,
                GetTextCalls: 0_i32,
                SetHouseButtonsCalls: 0_i32,
                LastHouseButtonsHouse: 0_i32,
                LastHouseButtonsBase: 0_i32,
                HandleTeamsCalls: 0_i32,
                FileAvailableResult: 0_i32,
                FileReadCalls: 0_i32,
                FileCloseCalls: 0_i32,
                LastFileNameHash: 0_i64,
                IniGetStringCalls: 0_i32,
                FopenCalls: 0_i32,
                FopenResult: 0_i32,
                FcloseCalls: 0_i32,
                BuildMPlayerIDCalls: 0_i32,
                LastBuildMPlayerArg: 0_i32,
                BuildMPlayerIDResult: 0_i32,
                SetPaletteCalls: 0_i32,
                SetTacticalCalls: 0_i32,
                LastTacticalCoord: 0_i64,
                SurfacesSet: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_20_SyncCell<T>(T);
impl<T> std::ops::Deref for record_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_20_SyncCell<T> {}
unsafe impl<T> Send for record_20_SyncCell<T> {}

unsafe fn __static_init_record_20() -> record_20_SyncCell<MapeddlgTdStubRecord> {
    record_20_SyncCell(unsafe {  <MapeddlgTdStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_20: std::sync::OnceLock<record_20_SyncCell<MapeddlgTdStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_20_get() -> &'static MapeddlgTdStubRecord {
    &record_20.get_or_init(|| unsafe { __static_init_record_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_20_get_mut() -> &'static mut MapeddlgTdStubRecord {
    let cell = record_20.get_or_init(|| unsafe { __static_init_record_20() });
    &mut (*(cell as *const record_20_SyncCell<MapeddlgTdStubRecord> as *mut record_20_SyncCell<MapeddlgTdStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_19_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_19_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_19_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_19() -> HouseTypeTable_19_SyncCell<[HouseTypeClass; 16]> {
    HouseTypeTable_19_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_19: std::sync::OnceLock<HouseTypeTable_19_SyncCell<[HouseTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_19_get() -> &'static [HouseTypeClass; 16] {
    &HouseTypeTable_19.get_or_init(|| unsafe { __static_init_HouseTypeTable_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_19_get_mut() -> &'static mut [HouseTypeClass; 16] {
    let cell = HouseTypeTable_19.get_or_init(|| unsafe { __static_init_HouseTypeTable_19() });
    &mut (*(cell as *const HouseTypeTable_19_SyncCell<[HouseTypeClass; 16]> as *mut HouseTypeTable_19_SyncCell<[HouseTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HousePtrs_21_SyncCell<T>(T);
impl<T> std::ops::Deref for HousePtrs_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HousePtrs_21_SyncCell<T> {}
unsafe impl<T> Send for HousePtrs_21_SyncCell<T> {}

unsafe fn __static_init_HousePtrs_21() -> HousePtrs_21_SyncCell<[*mut HouseClass; 16]> {
    HousePtrs_21_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static HousePtrs_21: std::sync::OnceLock<HousePtrs_21_SyncCell<[*mut HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HousePtrs_21_get() -> &'static [*mut HouseClass; 16] {
    &HousePtrs_21.get_or_init(|| unsafe { __static_init_HousePtrs_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HousePtrs_21_get_mut() -> &'static mut [*mut HouseClass; 16] {
    let cell = HousePtrs_21.get_or_init(|| unsafe { __static_init_HousePtrs_21() });
    &mut (*(cell as *const HousePtrs_21_SyncCell<[*mut HouseClass; 16]> as *mut HousePtrs_21_SyncCell<[*mut HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_39_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_39_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_39_SyncCell<T> {}

unsafe fn __static_init_HouseTable_39() -> HouseTable_39_SyncCell<[HouseClass; 16]> {
    HouseTable_39_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_39: std::sync::OnceLock<HouseTable_39_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_39_get() -> &'static [HouseClass; 16] {
    &HouseTable_39.get_or_init(|| unsafe { __static_init_HouseTable_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_39_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = HouseTable_39.get_or_init(|| unsafe { __static_init_HouseTable_39() });
    &mut (*(cell as *const HouseTable_39_SyncCell<[HouseClass; 16]> as *mut HouseTable_39_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTable_40_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTable_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTable_40_SyncCell<T> {}
unsafe impl<T> Send for TriggerTable_40_SyncCell<T> {}

unsafe fn __static_init_TriggerTable_40() -> TriggerTable_40_SyncCell<[TriggerClass; 16]> {
    TriggerTable_40_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTable_40: std::sync::OnceLock<TriggerTable_40_SyncCell<[TriggerClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_40_get() -> &'static [TriggerClass; 16] {
    &TriggerTable_40.get_or_init(|| unsafe { __static_init_TriggerTable_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_40_get_mut() -> &'static mut [TriggerClass; 16] {
    let cell = TriggerTable_40.get_or_init(|| unsafe { __static_init_TriggerTable_40() });
    &mut (*(cell as *const TriggerTable_40_SyncCell<[TriggerClass; 16]> as *mut TriggerTable_40_SyncCell<[TriggerClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamTable_41_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamTable_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamTable_41_SyncCell<T> {}
unsafe impl<T> Send for TeamTable_41_SyncCell<T> {}

unsafe fn __static_init_TeamTable_41() -> TeamTable_41_SyncCell<[TeamTypeClass; 16]> {
    TeamTable_41_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TeamTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TeamTable_41: std::sync::OnceLock<TeamTable_41_SyncCell<[TeamTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamTable_41_get() -> &'static [TeamTypeClass; 16] {
    &TeamTable_41.get_or_init(|| unsafe { __static_init_TeamTable_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamTable_41_get_mut() -> &'static mut [TeamTypeClass; 16] {
    let cell = TeamTable_41.get_or_init(|| unsafe { __static_init_TeamTable_41() });
    &mut (*(cell as *const TeamTable_41_SyncCell<[TeamTypeClass; 16]> as *mut TeamTable_41_SyncCell<[TeamTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectTable_42_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectTable_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectTable_42_SyncCell<T> {}
unsafe impl<T> Send for ObjectTable_42_SyncCell<T> {}

unsafe fn __static_init_ObjectTable_42() -> ObjectTable_42_SyncCell<[ObjectClass; 8]> {
    ObjectTable_42_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: ObjectClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ObjectTable_42: std::sync::OnceLock<ObjectTable_42_SyncCell<[ObjectClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_42_get() -> &'static [ObjectClass; 8] {
    &ObjectTable_42.get_or_init(|| unsafe { __static_init_ObjectTable_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_42_get_mut() -> &'static mut [ObjectClass; 8] {
    let cell = ObjectTable_42.get_or_init(|| unsafe { __static_init_ObjectTable_42() });
    &mut (*(cell as *const ObjectTable_42_SyncCell<[ObjectClass; 8]> as *mut ObjectTable_42_SyncCell<[ObjectClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTable_43_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTable_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTable_43_SyncCell<T> {}
unsafe impl<T> Send for TerrainTable_43_SyncCell<T> {}

unsafe fn __static_init_TerrainTable_43() -> TerrainTable_43_SyncCell<[TerrainClass; 8]> {
    TerrainTable_43_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTable_43: std::sync::OnceLock<TerrainTable_43_SyncCell<[TerrainClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTable_43_get() -> &'static [TerrainClass; 8] {
    &TerrainTable_43.get_or_init(|| unsafe { __static_init_TerrainTable_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTable_43_get_mut() -> &'static mut [TerrainClass; 8] {
    let cell = TerrainTable_43.get_or_init(|| unsafe { __static_init_TerrainTable_43() });
    &mut (*(cell as *const TerrainTable_43_SyncCell<[TerrainClass; 8]> as *mut TerrainTable_43_SyncCell<[TerrainClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypeTable_44_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypeTable_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypeTable_44_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypeTable_44_SyncCell<T> {}

unsafe fn __static_init_TerrainTypeTable_44() -> TerrainTypeTable_44_SyncCell<[TerrainTypeClass; 8]> {
    TerrainTypeTable_44_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypeTable_44: std::sync::OnceLock<TerrainTypeTable_44_SyncCell<[TerrainTypeClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypeTable_44_get() -> &'static [TerrainTypeClass; 8] {
    &TerrainTypeTable_44.get_or_init(|| unsafe { __static_init_TerrainTypeTable_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypeTable_44_get_mut() -> &'static mut [TerrainTypeClass; 8] {
    let cell = TerrainTypeTable_44.get_or_init(|| unsafe { __static_init_TerrainTypeTable_44() });
    &mut (*(cell as *const TerrainTypeTable_44_SyncCell<[TerrainTypeClass; 8]> as *mut TerrainTypeTable_44_SyncCell<[TerrainTypeClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTable_45_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTable_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTable_45_SyncCell<T> {}
unsafe impl<T> Send for TemplateTable_45_SyncCell<T> {}

unsafe fn __static_init_TemplateTable_45() -> TemplateTable_45_SyncCell<[TemplateTypeClass; 16]> {
    TemplateTable_45_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTable_45: std::sync::OnceLock<TemplateTable_45_SyncCell<[TemplateTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTable_45_get() -> &'static [TemplateTypeClass; 16] {
    &TemplateTable_45.get_or_init(|| unsafe { __static_init_TemplateTable_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTable_45_get_mut() -> &'static mut [TemplateTypeClass; 16] {
    let cell = TemplateTable_45.get_or_init(|| unsafe { __static_init_TemplateTable_45() });
    &mut (*(cell as *const TemplateTable_45_SyncCell<[TemplateTypeClass; 16]> as *mut TemplateTable_45_SyncCell<[TemplateTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_46_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_46_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_46_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_46() -> KeyboardInstance_46_SyncCell<KeyboardClass> {
    KeyboardInstance_46_SyncCell(unsafe { 
        {
            let mut __v: KeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_46: std::sync::OnceLock<KeyboardInstance_46_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_46_get() -> &'static KeyboardClass {
    &KeyboardInstance_46.get_or_init(|| unsafe { __static_init_KeyboardInstance_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_46_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_46.get_or_init(|| unsafe { __static_init_KeyboardInstance_46() });
    &mut (*(cell as *const KeyboardInstance_46_SyncCell<KeyboardClass> as *mut KeyboardInstance_46_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_47_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_47_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_47_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_47() -> LogicPageInstance_47_SyncCell<GraphicViewPortClass> {
    LogicPageInstance_47_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_47: std::sync::OnceLock<LogicPageInstance_47_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_47_get() -> &'static GraphicViewPortClass {
    &LogicPageInstance_47.get_or_init(|| unsafe { __static_init_LogicPageInstance_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_47_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = LogicPageInstance_47.get_or_init(|| unsafe { __static_init_LogicPageInstance_47() });
    &mut (*(cell as *const LogicPageInstance_47_SyncCell<GraphicViewPortClass> as *mut LogicPageInstance_47_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_48_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_48_SyncCell<T> {}
unsafe impl<T> Send for messageBox_48_SyncCell<T> {}

unsafe fn __static_init_messageBox_48() -> messageBox_48_SyncCell<CCMessageBoxClass> {
    messageBox_48_SyncCell(unsafe {  <CCMessageBoxClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static messageBox_48: std::sync::OnceLock<messageBox_48_SyncCell<CCMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_48_get() -> &'static CCMessageBoxClass {
    &messageBox_48.get_or_init(|| unsafe { __static_init_messageBox_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_48_get_mut() -> &'static mut CCMessageBoxClass {
    let cell = messageBox_48.get_or_init(|| unsafe { __static_init_messageBox_48() });
    &mut (*(cell as *const messageBox_48_SyncCell<CCMessageBoxClass> as *mut messageBox_48_SyncCell<CCMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffStorage_49_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffStorage_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffStorage_49_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffStorage_49_SyncCell<T> {}

unsafe fn __static_init_SeenBuffStorage_49() -> SeenBuffStorage_49_SyncCell<[c_char; 8]> {
    SeenBuffStorage_49_SyncCell(unsafe {  [(0 as c_char); 8] 
    })
}

/// The static, initialised exactly once.
pub static SeenBuffStorage_49: std::sync::OnceLock<SeenBuffStorage_49_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_49_get() -> &'static [c_char; 8] {
    &SeenBuffStorage_49.get_or_init(|| unsafe { __static_init_SeenBuffStorage_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_49_get_mut() -> &'static mut [c_char; 8] {
    let cell = SeenBuffStorage_49.get_or_init(|| unsafe { __static_init_SeenBuffStorage_49() });
    &mut (*(cell as *const SeenBuffStorage_49_SyncCell<[c_char; 8]> as *mut SeenBuffStorage_49_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IniText_50_SyncCell<T>(T);
impl<T> std::ops::Deref for IniText_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IniText_50_SyncCell<T> {}
unsafe impl<T> Send for IniText_50_SyncCell<T> {}

unsafe fn __static_init_IniText_50() -> IniText_50_SyncCell<[c_char; 8192]> {
    IniText_50_SyncCell(unsafe {  [(0 as c_char); 8192] 
    })
}

/// The static, initialised exactly once.
pub static IniText_50: std::sync::OnceLock<IniText_50_SyncCell<[c_char; 8192]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IniText_50_get() -> &'static [c_char; 8192] {
    &IniText_50.get_or_init(|| unsafe { __static_init_IniText_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IniText_50_get_mut() -> &'static mut [c_char; 8192] {
    let cell = IniText_50.get_or_init(|| unsafe { __static_init_IniText_50() });
    &mut (*(cell as *const IniText_50_SyncCell<[c_char; 8192]> as *mut IniText_50_SyncCell<[c_char; 8192]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileInstance_51_SyncCell<T>(T);
impl<T> std::ops::Deref for FileInstance_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileInstance_51_SyncCell<T> {}
unsafe impl<T> Send for FileInstance_51_SyncCell<T> {}

unsafe fn __static_init_FileInstance_51() -> FileInstance_51_SyncCell<TDFileTag> {
    FileInstance_51_SyncCell(unsafe {  <TDFileTag>::default() 
    })
}

/// The static, initialised exactly once.
pub static FileInstance_51: std::sync::OnceLock<FileInstance_51_SyncCell<TDFileTag>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileInstance_51_get() -> &'static TDFileTag {
    &FileInstance_51.get_or_init(|| unsafe { __static_init_FileInstance_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileInstance_51_get_mut() -> &'static mut TDFileTag {
    let cell = FileInstance_51.get_or_init(|| unsafe { __static_init_FileInstance_51() });
    &mut (*(cell as *const FileInstance_51_SyncCell<TDFileTag> as *mut FileInstance_51_SyncCell<TDFileTag>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FancyTextBuf_52_SyncCell<T>(T);
impl<T> std::ops::Deref for FancyTextBuf_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FancyTextBuf_52_SyncCell<T> {}
unsafe impl<T> Send for FancyTextBuf_52_SyncCell<T> {}

unsafe fn __static_init_FancyTextBuf_52() -> FancyTextBuf_52_SyncCell<[c_char; 64]> {
    FancyTextBuf_52_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static FancyTextBuf_52: std::sync::OnceLock<FancyTextBuf_52_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FancyTextBuf_52_get() -> &'static [c_char; 64] {
    &FancyTextBuf_52.get_or_init(|| unsafe { __static_init_FancyTextBuf_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FancyTextBuf_52_get_mut() -> &'static mut [c_char; 64] {
    let cell = FancyTextBuf_52.get_or_init(|| unsafe { __static_init_FancyTextBuf_52() });
    &mut (*(cell as *const FancyTextBuf_52_SyncCell<[c_char; 64]> as *mut FancyTextBuf_52_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_22_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_22_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_22_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_22() -> PlayerPtr_22_SyncCell<*mut HouseClass> {
    PlayerPtr_22_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_22: std::sync::OnceLock<PlayerPtr_22_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_22_get() -> &'static *mut HouseClass {
    &PlayerPtr_22.get_or_init(|| unsafe { __static_init_PlayerPtr_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_22_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_22.get_or_init(|| unsafe { __static_init_PlayerPtr_22() });
    &mut (*(cell as *const PlayerPtr_22_SyncCell<*mut HouseClass> as *mut PlayerPtr_22_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Triggers_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Triggers_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Triggers_23_SyncCell<T> {}
unsafe impl<T> Send for Triggers_23_SyncCell<T> {}

unsafe fn __static_init_Triggers_23() -> Triggers_23_SyncCell<TriggersClass> {
    Triggers_23_SyncCell(unsafe { 
        {
            let mut __v: TriggersClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Triggers_23: std::sync::OnceLock<Triggers_23_SyncCell<TriggersClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Triggers_23_get() -> &'static TriggersClass {
    &Triggers_23.get_or_init(|| unsafe { __static_init_Triggers_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Triggers_23_get_mut() -> &'static mut TriggersClass {
    let cell = Triggers_23.get_or_init(|| unsafe { __static_init_Triggers_23() });
    &mut (*(cell as *const Triggers_23_SyncCell<TriggersClass> as *mut Triggers_23_SyncCell<TriggersClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTable_25_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTable_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTable_25_SyncCell<T> {}
unsafe impl<T> Send for CellTable_25_SyncCell<T> {}

unsafe fn __static_init_CellTable_25() -> CellTable_25_SyncCell<[CellClass; 256]> {
    CellTable_25_SyncCell(unsafe { 
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static CellTable_25: std::sync::OnceLock<CellTable_25_SyncCell<[CellClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTable_25_get() -> &'static [CellClass; 256] {
    &CellTable_25.get_or_init(|| unsafe { __static_init_CellTable_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTable_25_get_mut() -> &'static mut [CellClass; 256] {
    let cell = CellTable_25.get_or_init(|| unsafe { __static_init_CellTable_25() });
    &mut (*(cell as *const CellTable_25_SyncCell<[CellClass; 256]> as *mut CellTable_25_SyncCell<[CellClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTriggers_24_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTriggers_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTriggers_24_SyncCell<T> {}
unsafe impl<T> Send for HouseTriggers_24_SyncCell<T> {}

unsafe fn __static_init_HouseTriggers_24() -> HouseTriggers_24_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 16]> {
    HouseTriggers_24_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: DynamicVectorClass_TriggerClass_ptr_ =
                std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTriggers_24: std::sync::OnceLock<HouseTriggers_24_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_24_get() -> &'static [DynamicVectorClass_TriggerClass_ptr_; 16] {
    &HouseTriggers_24.get_or_init(|| unsafe { __static_init_HouseTriggers_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTriggers_24_get_mut() -> &'static mut [DynamicVectorClass_TriggerClass_ptr_; 16] {
    let cell = HouseTriggers_24.get_or_init(|| unsafe { __static_init_HouseTriggers_24() });
    &mut (*(cell as *const HouseTriggers_24_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 16]> as *mut HouseTriggers_24_SyncCell<[DynamicVectorClass_TriggerClass_ptr_; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_28_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_28_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_28_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_28() -> HiddenPage_28_SyncCell<GraphicBufferClass> {
    HiddenPage_28_SyncCell(unsafe {  <GraphicBufferClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_28: std::sync::OnceLock<HiddenPage_28_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_28_get() -> &'static GraphicBufferClass {
    &HiddenPage_28.get_or_init(|| unsafe { __static_init_HiddenPage_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_28_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_28.get_or_init(|| unsafe { __static_init_HiddenPage_28() });
    &mut (*(cell as *const HiddenPage_28_SyncCell<GraphicBufferClass> as *mut HiddenPage_28_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_29_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_29_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_29_SyncCell<T> {}

unsafe fn __static_init_LogicPage_29() -> LogicPage_29_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_29_SyncCell(unsafe { 
        (&raw mut (*LogicPageInstance_47_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_29: std::sync::OnceLock<LogicPage_29_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_29_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_29.get_or_init(|| unsafe { __static_init_LogicPage_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_29_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_29.get_or_init(|| unsafe { __static_init_LogicPage_29() });
    &mut (*(cell as *const LogicPage_29_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_29_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_30_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_30_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_30_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_30() -> SeenBuff_30_SyncCell<*mut c_void> {
    SeenBuff_30_SyncCell(unsafe { 
        ((*SeenBuffStorage_49_get_mut()).as_mut_ptr()
            as *mut c_void)
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_30: std::sync::OnceLock<SeenBuff_30_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_30_get() -> &'static *mut c_void {
    &SeenBuff_30.get_or_init(|| unsafe { __static_init_SeenBuff_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_30_get_mut() -> &'static mut *mut c_void {
    let cell = SeenBuff_30.get_or_init(|| unsafe { __static_init_SeenBuff_30() });
    &mut (*(cell as *const SeenBuff_30_SyncCell<*mut c_void> as *mut SeenBuff_30_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_31_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_31_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_31_SyncCell<T> {}

unsafe fn __static_init__Kbd_31() -> _Kbd_31_SyncCell<*mut KeyboardClass> {
    _Kbd_31_SyncCell(unsafe { 
        (&raw mut (*KeyboardInstance_46_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static _Kbd_31: std::sync::OnceLock<_Kbd_31_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_31_get() -> &'static *mut KeyboardClass {
    &_Kbd_31.get_or_init(|| unsafe { __static_init__Kbd_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_31_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = _Kbd_31.get_or_init(|| unsafe { __static_init__Kbd_31() });
    &mut (*(cell as *const _Kbd_31_SyncCell<*mut KeyboardClass> as *mut _Kbd_31_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_53_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_53_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_53_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_53() -> ColorRemaps_53_SyncCell<[RemapControlType; 16]> {
    ColorRemaps_53_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_53: std::sync::OnceLock<ColorRemaps_53_SyncCell<[RemapControlType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_53_get() -> &'static [RemapControlType; 16] {
    &ColorRemaps_53.get_or_init(|| unsafe { __static_init_ColorRemaps_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_53_get_mut() -> &'static mut [RemapControlType; 16] {
    let cell = ColorRemaps_53.get_or_init(|| unsafe { __static_init_ColorRemaps_53() });
    &mut (*(cell as *const ColorRemaps_53_SyncCell<[RemapControlType; 16]> as *mut ColorRemaps_53_SyncCell<[RemapControlType; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ground_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Ground_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ground_15_SyncCell<T> {}
unsafe impl<T> Send for Ground_15_SyncCell<T> {}

unsafe fn __static_init_Ground_15() -> Ground_15_SyncCell<[GroundInfo; 8]> {
    Ground_15_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: GroundInfo = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Ground_15: std::sync::OnceLock<Ground_15_SyncCell<[GroundInfo; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ground_15_get() -> &'static [GroundInfo; 8] {
    &Ground_15.get_or_init(|| unsafe { __static_init_Ground_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ground_15_get_mut() -> &'static mut [GroundInfo; 8] {
    let cell = Ground_15.get_or_init(|| unsafe { __static_init_Ground_15() });
    &mut (*(cell as *const Ground_15_SyncCell<[GroundInfo; 8]> as *mut Ground_15_SyncCell<[GroundInfo; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_38_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_38_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_38_SyncCell<T> {}

unsafe fn __static_init_GamePalette_38() -> GamePalette_38_SyncCell<PaletteClass> {
    GamePalette_38_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GamePalette_38: std::sync::OnceLock<GamePalette_38_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_38_get() -> &'static PaletteClass {
    &GamePalette_38.get_or_init(|| unsafe { __static_init_GamePalette_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_38_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_38.get_or_init(|| unsafe { __static_init_GamePalette_38() });
    &mut (*(cell as *const GamePalette_38_SyncCell<PaletteClass> as *mut GamePalette_38_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_37_SyncCell<T> {}
unsafe impl<T> Send for Base_37_SyncCell<T> {}

unsafe fn __static_init_Base_37() -> Base_37_SyncCell<BaseClass> {
    Base_37_SyncCell(unsafe { 
    {
        let mut __v: BaseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_37: std::sync::OnceLock<Base_37_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_37_get() -> &'static BaseClass {
    &Base_37.get_or_init(|| unsafe { __static_init_Base_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_37_get_mut() -> &'static mut BaseClass {
    let cell = Base_37.get_or_init(|| unsafe { __static_init_Base_37() });
    &mut (*(cell as *const Base_37_SyncCell<BaseClass> as *mut Base_37_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theater_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Theater_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theater_12_SyncCell<T> {}
unsafe impl<T> Send for Theater_12_SyncCell<T> {}

unsafe fn __static_init_Theater_12() -> Theater_12_SyncCell<i32> {
    Theater_12_SyncCell(unsafe {  (anon_11_THEATER_TEMPERATE as i32) 
    })
}

/// The static, initialised exactly once.
pub static Theater_12: std::sync::OnceLock<Theater_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theater_12_get() -> &'static i32 {
    &Theater_12.get_or_init(|| unsafe { __static_init_Theater_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theater_12_get_mut() -> &'static mut i32 {
    let cell = Theater_12.get_or_init(|| unsafe { __static_init_Theater_12() });
    &mut (*(cell as *const Theater_12_SyncCell<i32> as *mut Theater_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_16_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_16_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_16_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_16() -> BuildLevel_16_SyncCell<i32> {
    BuildLevel_16_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_16: std::sync::OnceLock<BuildLevel_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_16_get() -> &'static i32 {
    &BuildLevel_16.get_or_init(|| unsafe { __static_init_BuildLevel_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_16_get_mut() -> &'static mut i32 {
    let cell = BuildLevel_16.get_or_init(|| unsafe { __static_init_BuildLevel_16() });
    &mut (*(cell as *const BuildLevel_16_SyncCell<i32> as *mut BuildLevel_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerLocalID_17_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerLocalID_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerLocalID_17_SyncCell<T> {}
unsafe impl<T> Send for MPlayerLocalID_17_SyncCell<T> {}

unsafe fn __static_init_MPlayerLocalID_17() -> MPlayerLocalID_17_SyncCell<i32> {
    MPlayerLocalID_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerLocalID_17: std::sync::OnceLock<MPlayerLocalID_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_17_get() -> &'static i32 {
    &MPlayerLocalID_17.get_or_init(|| unsafe { __static_init_MPlayerLocalID_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_17_get_mut() -> &'static mut i32 {
    let cell = MPlayerLocalID_17.get_or_init(|| unsafe { __static_init_MPlayerLocalID_17() });
    &mut (*(cell as *const MPlayerLocalID_17_SyncCell<i32> as *mut MPlayerLocalID_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCount_18_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCount_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCount_18_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCount_18_SyncCell<T> {}

unsafe fn __static_init_MPlayerCount_18() -> MPlayerCount_18_SyncCell<i32> {
    MPlayerCount_18_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCount_18: std::sync::OnceLock<MPlayerCount_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_18_get() -> &'static i32 {
    &MPlayerCount_18.get_or_init(|| unsafe { __static_init_MPlayerCount_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_18_get_mut() -> &'static mut i32 {
    let cell = MPlayerCount_18.get_or_init(|| unsafe { __static_init_MPlayerCount_18() });
    &mut (*(cell as *const MPlayerCount_18_SyncCell<i32> as *mut MPlayerCount_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_26_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_26_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_26_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_26() -> AllSurfaces_26_SyncCell<SurfacesType> {
    AllSurfaces_26_SyncCell(unsafe {  <SurfacesType>::default() 
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_26: std::sync::OnceLock<AllSurfaces_26_SyncCell<SurfacesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_26_get() -> &'static SurfacesType {
    &AllSurfaces_26.get_or_init(|| unsafe { __static_init_AllSurfaces_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_26_get_mut() -> &'static mut SurfacesType {
    let cell = AllSurfaces_26.get_or_init(|| unsafe { __static_init_AllSurfaces_26() });
    &mut (*(cell as *const AllSurfaces_26_SyncCell<SurfacesType> as *mut AllSurfaces_26_SyncCell<SurfacesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_32_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_32_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_32_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_32() -> ScenarioInit_32_SyncCell<i32> {
    ScenarioInit_32_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_32: std::sync::OnceLock<ScenarioInit_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_32_get() -> &'static i32 {
    &ScenarioInit_32.get_or_init(|| unsafe { __static_init_ScenarioInit_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_32_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_32.get_or_init(|| unsafe { __static_init_ScenarioInit_32() });
    &mut (*(cell as *const ScenarioInit_32_SyncCell<i32> as *mut ScenarioInit_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellX_33_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellX_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellX_33_SyncCell<T> {}
unsafe impl<T> Send for MapCellX_33_SyncCell<T> {}

unsafe fn __static_init_MapCellX_33() -> MapCellX_33_SyncCell<i32> {
    MapCellX_33_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MapCellX_33: std::sync::OnceLock<MapCellX_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_33_get() -> &'static i32 {
    &MapCellX_33.get_or_init(|| unsafe { __static_init_MapCellX_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_33_get_mut() -> &'static mut i32 {
    let cell = MapCellX_33.get_or_init(|| unsafe { __static_init_MapCellX_33() });
    &mut (*(cell as *const MapCellX_33_SyncCell<i32> as *mut MapCellX_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellY_34_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellY_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellY_34_SyncCell<T> {}
unsafe impl<T> Send for MapCellY_34_SyncCell<T> {}

unsafe fn __static_init_MapCellY_34() -> MapCellY_34_SyncCell<i32> {
    MapCellY_34_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MapCellY_34: std::sync::OnceLock<MapCellY_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_34_get() -> &'static i32 {
    &MapCellY_34.get_or_init(|| unsafe { __static_init_MapCellY_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_34_get_mut() -> &'static mut i32 {
    let cell = MapCellY_34.get_or_init(|| unsafe { __static_init_MapCellY_34() });
    &mut (*(cell as *const MapCellY_34_SyncCell<i32> as *mut MapCellY_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellWidth_35_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellWidth_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellWidth_35_SyncCell<T> {}
unsafe impl<T> Send for MapCellWidth_35_SyncCell<T> {}

unsafe fn __static_init_MapCellWidth_35() -> MapCellWidth_35_SyncCell<i32> {
    MapCellWidth_35_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static MapCellWidth_35: std::sync::OnceLock<MapCellWidth_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_35_get() -> &'static i32 {
    &MapCellWidth_35.get_or_init(|| unsafe { __static_init_MapCellWidth_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_35_get_mut() -> &'static mut i32 {
    let cell = MapCellWidth_35.get_or_init(|| unsafe { __static_init_MapCellWidth_35() });
    &mut (*(cell as *const MapCellWidth_35_SyncCell<i32> as *mut MapCellWidth_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellHeight_36_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellHeight_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellHeight_36_SyncCell<T> {}
unsafe impl<T> Send for MapCellHeight_36_SyncCell<T> {}

unsafe fn __static_init_MapCellHeight_36() -> MapCellHeight_36_SyncCell<i32> {
    MapCellHeight_36_SyncCell(unsafe {  32 
    })
}

/// The static, initialised exactly once.
pub static MapCellHeight_36: std::sync::OnceLock<MapCellHeight_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_36_get() -> &'static i32 {
    &MapCellHeight_36.get_or_init(|| unsafe { __static_init_MapCellHeight_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_36_get_mut() -> &'static mut i32 {
    let cell = MapCellHeight_36.get_or_init(|| unsafe { __static_init_MapCellHeight_36() });
    &mut (*(cell as *const MapCellHeight_36_SyncCell<i32> as *mut MapCellHeight_36_SyncCell<i32>)).0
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
        return &(*HouseTypeTable_19_get_mut())
            [((house) + (1)) as usize];
    }
pub unsafe fn From_Name(mut name: *const c_char) -> i32 {
        if !(!(name).is_null()) {
            return (anon_10_HOUSE_NONE as i32);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    if ((*HouseTypeTable_19_get_mut())
                        [(i) as usize]
                        .Suffix[(0) as usize]
                        != 0)
                        && ((cnc_strcmp(
                            ((*HouseTypeTable_19_get_mut())
                                [(i) as usize]
                                .Suffix
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )) == (0))
                    {
                        return (((i) - (1)) as i32);
                    }
                    if ((*HouseTypeTable_19_get_mut())
                        [(i) as usize]
                        .IniName[(0) as usize]
                        != 0)
                        && ((cnc_strcmp(
                            ((*HouseTypeTable_19_get_mut())
                                [(i) as usize]
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                            name,
                        )) == (0))
                    {
                        return (((i) - (1)) as i32);
                    }
                }
                i.postfix_inc();
            }
        }
        return (anon_10_HOUSE_NONE as i32);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EventNames_54_SyncCell<T>(T);
impl<T> std::ops::Deref for EventNames_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EventNames_54_SyncCell<T> {}
unsafe impl<T> Send for EventNames_54_SyncCell<T> {}

unsafe fn __static_init_EventNames_54() -> EventNames_54_SyncCell<[*const c_char; 4]> {
    EventNames_54_SyncCell(unsafe { 
        [
            c"Event0".as_ptr(),
            c"Credits".as_ptr(),
            c"Time".as_ptr(),
            c"Unused".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static EventNames_54: std::sync::OnceLock<EventNames_54_SyncCell<[*const c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EventNames_54_get() -> &'static [*const c_char; 4] {
    &EventNames_54.get_or_init(|| unsafe { __static_init_EventNames_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EventNames_54_get_mut() -> &'static mut [*const c_char; 4] {
    let cell = EventNames_54.get_or_init(|| unsafe { __static_init_EventNames_54() });
    &mut (*(cell as *const EventNames_54_SyncCell<[*const c_char; 4]> as *mut EventNames_54_SyncCell<[*const c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActionNames_55_SyncCell<T>(T);
impl<T> std::ops::Deref for ActionNames_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActionNames_55_SyncCell<T> {}
unsafe impl<T> Send for ActionNames_55_SyncCell<T> {}

unsafe fn __static_init_ActionNames_55() -> ActionNames_55_SyncCell<[*const c_char; 5]> {
    ActionNames_55_SyncCell(unsafe { 
        [
            c"Action0".as_ptr(),
            c"Action1".as_ptr(),
            c"Action2".as_ptr(),
            c"Action3".as_ptr(),
            c"Action4".as_ptr(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ActionNames_55: std::sync::OnceLock<ActionNames_55_SyncCell<[*const c_char; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActionNames_55_get() -> &'static [*const c_char; 5] {
    &ActionNames_55.get_or_init(|| unsafe { __static_init_ActionNames_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActionNames_55_get_mut() -> &'static mut [*const c_char; 5] {
    let cell = ActionNames_55.get_or_init(|| unsafe { __static_init_ActionNames_55() });
    &mut (*(cell as *const ActionNames_55_SyncCell<[*const c_char; 5]> as *mut ActionNames_55_SyncCell<[*const c_char; 5]>)).0
}

impl TerrainClass {
    pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*record_20_get_mut())
            .TerrainDeleteCalls
            .postfix_inc();
        if !(ptr).is_null() {
            let mut off: i64 = ((((ptr as *const c_char) as usize
                - ((*TerrainTable_43_get_mut()).as_mut_ptr()
                    as *const c_char) as usize)
                / ::std::mem::size_of::<c_char>()) as i64);
            let mut sz: i64 = (::std::mem::size_of::<TerrainClass>() as i64);
            (*record_20_get_mut()).LastDeletedTerrainIdx =
                if ((((off) >= (0_i64)) && ((off) < ((8_i64) * (sz))))
                    && (((off) % (sz)) == (0_i64)))
                {
                    (((off) / (sz)) as i32)
                } else {
                    -2_i32
                };
        } else {
            (*record_20_get_mut()).LastDeletedTerrainIdx =
                -1_i32;
        }
    }
}
impl TemplateTypeClass {
pub unsafe fn As_Reference(mut id: i32) -> *const TemplateTypeClass {
        (*record_20_get_mut())
            .TemplateAsRefCalls
            .postfix_inc();
        if ((id) < (0)) || ((id) >= (16)) {
            id = 0;
        }
        return &(*TemplateTable_45_get_mut())[(id) as usize];
    }
pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
pub unsafe fn Init_Theater(mut theater: i32) {
    (*record_20_get_mut())
        .InitTheaterCalls
        .postfix_inc();
    (*record_20_get_mut()).LastInitTheater = (theater as i32);
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}

impl OverlayTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl UnitTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl InfantryTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BuildingTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl BulletTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AnimTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl AircraftTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Init(mut theater: i32) {
        (*record_20_get_mut())
            .TypeInitCalls
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        if ((cell) < (0)) || ((cell) >= (256)) {
            cell = 0;
        }
        return &mut (*CellTable_25_get_mut())
            [(cell) as usize];
    }
}

impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_20_get_mut())
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
pub unsafe fn Render(this: *mut Self) {
        (*record_20_get_mut())
            .RenderCalls
            .postfix_inc();
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i64) {
        (*record_20_get_mut())
            .SetTacticalCalls
            .postfix_inc();
        (*record_20_get_mut()).LastTacticalCoord = coord;
        (*this).TacticalCoord = coord;
    }
}

impl GraphicViewPortClass {
pub unsafe fn Lock(this: *mut Self) -> bool {
        (*record_20_get_mut())
            .LockCalls
            .postfix_inc();
        return true;
    }
pub unsafe fn Unlock(this: *mut Self) {
        (*record_20_get_mut())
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
        (*record_20_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_20_get_mut()).LastFillX1 = x1;
        (*record_20_get_mut()).LastFillY1 = y1;
        (*record_20_get_mut()).LastFillX2 = x2;
        (*record_20_get_mut()).LastFillY2 = y2;
        (*record_20_get_mut()).LastFillColor = color;
    }
pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_20_get_mut())
            .DrawRectCalls
            .postfix_inc();
        (*record_20_get_mut()).LastRectX1 = x1;
        (*record_20_get_mut()).LastRectY1 = y1;
        (*record_20_get_mut()).LastRectX2 = x2;
        (*record_20_get_mut()).LastRectY2 = y2;
        (*record_20_get_mut()).LastRectColor = color;
    }
pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: i32) {
        (*record_20_get_mut())
            .PutPixelCalls
            .postfix_inc();
        (*record_20_get_mut()).LastPutPixelX = x;
        (*record_20_get_mut()).LastPutPixelY = y;
        (*record_20_get_mut()).LastPutPixelColor = color;
    }
pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_20_get_mut())
            .DrawLineCalls
            .postfix_inc();
    }
}

pub unsafe fn Get_Mouse_X() -> i32 {
    return (*(*_Kbd_31_get_mut())).MouseQX;
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    return (*(*_Kbd_31_get_mut())).MouseQY;
}
pub unsafe fn Set_Logic_Page(mut page: *mut c_void) -> *mut c_void {
    (*record_20_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
    return (*SeenBuff_30_get_mut());
}
pub unsafe fn Fancy_Text_Print(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*record_20_get_mut())
        .FancyCalls
        .postfix_inc();
    (*record_20_get_mut()).LastFancyTextHash =
        (unsafe { hash_cstr(text) });
    (*record_20_get_mut()).LastFancyX = x;
    (*record_20_get_mut()).LastFancyY = y;
    (*record_20_get_mut()).LastFancyFore = fore;
    (*record_20_get_mut()).LastFancyBack = back;
    (*record_20_get_mut()).LastFancyFlags = flags;
}
pub unsafe fn Dialog_Box(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_20_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_20_get_mut()).LastBoxX = x;
    (*record_20_get_mut()).LastBoxY = y;
    (*record_20_get_mut()).LastBoxW = w;
    (*record_20_get_mut()).LastBoxH = h;
}
pub unsafe fn Draw_Caption(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_20_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_20_get_mut()).LastCaptionText = text;
}
pub unsafe fn Hide_Mouse() {
    (*record_20_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse() {
    (*record_20_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back() {
    (*record_20_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Flag_To_Redraw(mut redraw: bool) {
    (*record_20_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Flag_Cell(mut cell: i32) {
    (*record_20_get_mut())
        .FlagCellCalls
        .postfix_inc();
    (*record_20_get_mut()).LastFlagCell = cell;
}
pub unsafe fn Clear_Scenario() {
    (*record_20_get_mut())
        .ClearScenarioCalls
        .postfix_inc();
}
pub unsafe fn Init_Clear() {
    (*record_20_get_mut())
        .InitClearCalls
        .postfix_inc();
}
pub unsafe fn Fill_In_Data() {
    (*record_20_get_mut())
        .FillInDataCalls
        .postfix_inc();
}
pub unsafe fn Set_Palette(palette: *mut PaletteClass) {
    (*record_20_get_mut())
        .SetPaletteCalls
        .postfix_inc();
}
pub unsafe fn Read_Scenario_Ini(mut name: *const c_char) -> i32 {
    (*record_20_get_mut())
        .ReadIniCalls
        .postfix_inc();
    (*record_20_get_mut()).LastReadIniHash =
        (unsafe { hash_cstr(name) });
    return (*record_20_get_mut()).ReadIniResult;
}
pub unsafe fn Write_Scenario_Ini(mut name: *const c_char) {
    (*record_20_get_mut())
        .WriteIniCalls
        .postfix_inc();
    (*record_20_get_mut()).LastWriteIniHash =
        (unsafe { hash_cstr(name) });
}
pub unsafe fn player_letter(mut player: ScenarioPlayerType) -> c_char {
    'switch: {
        match { (player as i32) } {
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32) => {
                return ('G' as c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32) => {
                return ('N' as c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_JP as i32) => {
                return ('J' as c_char);
            }
            __v if __v == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32) => {
                return ('M' as c_char);
            }
            _ => {
                return ('G' as c_char);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Set_Scenario_Name(
    mut buffer: *mut c_char,
    mut scen_num: i32,
    mut player: ScenarioPlayerType,
    mut dir: ScenarioDirType,
    mut var: ScenarioVarType,
) {
    (*record_20_get_mut())
        .SetScenarioNameCalls
        .postfix_inc();
    (*record_20_get_mut()).LastSetScenNum = scen_num;
    (*record_20_get_mut()).LastSetScenPlayer = (player as i32);
    (*record_20_get_mut()).LastSetScenDir = (dir as i32);
    (*record_20_get_mut()).LastSetScenVar = (var as i32);
    if !(buffer).is_null() {
        (unsafe {
            cnc_sprintf(
                buffer as *mut c_char,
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
pub unsafe fn Hires_Retrieve(mut filename: *const c_char) -> *const c_void {
    return ((*SeenBuffStorage_49_get_mut()).as_mut_ptr()
        as *const c_void);
}
impl CCMessageBoxClass {
pub unsafe fn Process_1(this: *mut Self, mut message: *const c_char) {
        (*record_20_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_20_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
pub unsafe fn Process_2(
        this: *mut Self,
        mut message: *const c_char,
        mut yes: i32,
        mut no: i32,
    ) -> i32 {
        (*record_20_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_20_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }))]))
        });
        return (*record_20_get_mut()).MessageBoxResult;
    }
}

pub unsafe fn CCMessageBox() -> *mut CCMessageBoxClass {
    return &mut (*messageBox_48_get_mut());
}
pub unsafe fn Build_MPlayerID(mut count: i32, mut house: i32) -> i32 {
    (*record_20_get_mut())
        .BuildMPlayerIDCalls
        .postfix_inc();
    (*record_20_get_mut()).LastBuildMPlayerArg = count;
    return (*record_20_get_mut()).BuildMPlayerIDResult;
}
impl MapEditClass {
pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const c_char) {
        (*record_20_get_mut())
            .HandleTeamsCalls
            .postfix_inc();
    }
pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: i32,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*record_20_get_mut())
            .SetHouseButtonsCalls
            .postfix_inc();
        (*record_20_get_mut()).LastHouseButtonsHouse =
            (house as i32);
        (*record_20_get_mut()).LastHouseButtonsBase = base_id;
    }
pub unsafe fn New_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = (*this).Scenario;
        let mut player: ScenarioPlayerType = (*this).ScenPlayer;
        let mut dir: ScenarioDirType = (*this).ScenDir;
        let mut var: ScenarioVarType = (*this).ScenVar;
        let mut rc: i32 = 0_i32;
        let mut house: i32 = 0_i32;
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"New Scenario".as_ptr(),
                (&mut scen_num as *mut i32),
                (&mut player as *mut ScenarioPlayerType),
                (&mut dir as *mut ScenarioDirType),
                (&mut var as *mut ScenarioVarType),
                1,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe { Clear_Scenario() });
        (*this).Scenario = scen_num;
        (*this).ScenPlayer = player;
        (*this).ScenDir = dir;
        (*this).ScenVar = var;
        (unsafe {
            Set_Scenario_Name(
                (*this).ScenarioName.as_mut_ptr(),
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
        if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (*PlayerPtr_22_get_mut()) =
                (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI1 as i32)) });
            (*(*PlayerPtr_22_get_mut())).IsHuman = true;
            (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
        } else {
            if ((player as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32)) {
                (*PlayerPtr_22_get_mut()) =
                    (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) });
                (*(*PlayerPtr_22_get_mut())).IsHuman = true;
                (*Base_37_get_mut()).House =
                    (anon_10_HOUSE_BAD as i32);
            } else {
                if ((player as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32)) {
                    (*PlayerPtr_22_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) });
                    (*(*PlayerPtr_22_get_mut())).IsHuman =
                        true;
                    (*Base_37_get_mut()).House =
                        (anon_10_HOUSE_GOOD as i32);
                } else {
                    (*PlayerPtr_22_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI4 as i32)) });
                    (*(*PlayerPtr_22_get_mut())).IsHuman =
                        true;
                    (*Base_37_get_mut()).House =
                        (anon_10_HOUSE_MULTI4 as i32);
                }
            }
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Init_Clear() });
        (unsafe { Fill_In_Data() });
        (unsafe { MapEditClass::Size_Map(this, -1_i32, -1_i32, 20, 20) });
        (*this).Waypoint[(27) as usize] = (unsafe {
            XY_Cell(
                ((*MapCellX_33_get_mut())
                    + ((*MapCellWidth_35_get_mut()) / (2))),
                ((*MapCellY_34_get_mut())
                    + ((*MapCellHeight_36_get_mut()) / (2))),
            )
        });
        (*this).Waypoint[(26) as usize] = (unsafe {
            XY_Cell(
                ((*MapCellX_33_get_mut())
                    + ((*MapCellWidth_35_get_mut()) / (2))),
                ((*MapCellY_34_get_mut())
                    + ((*MapCellHeight_36_get_mut()) / (2))),
            )
        });
        (*(unsafe {
            let _cell: i32 = (unsafe { Coord_Cell((*this).TacticalCoord) });
            MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
        }))
        .IsWaypoint = 1;
        (unsafe { Flag_Cell((unsafe { Coord_Cell((*this).TacticalCoord) })) });
        (*ScenarioInit_32_get_mut()).postfix_inc();
        (unsafe {
            let _coord: i64 = (unsafe { Cell_Coord((*this).Waypoint[(26) as usize]) });
            MouseClass::Set_Tactical_Position(this as *mut MouseClass, _coord)
        });
        (*ScenarioInit_32_get_mut()).postfix_dec();
        return (0);
    }
pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = (*this).Scenario;
        let mut player: ScenarioPlayerType = (*this).ScenPlayer;
        let mut dir: ScenarioDirType = (*this).ScenDir;
        let mut var: ScenarioVarType = (*this).ScenVar;
        let mut rc: i32 = 0_i32;
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Load Scenario".as_ptr(),
                (&mut scen_num as *mut i32),
                (&mut player as *mut ScenarioPlayerType),
                (&mut dir as *mut ScenarioDirType),
                (&mut var as *mut ScenarioVarType),
                1,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (*this).Scenario = scen_num;
        (*this).ScenPlayer = player;
        (*this).ScenDir = dir;
        (*this).ScenVar = var;
        (unsafe {
            Set_Scenario_Name(
                (*this).ScenarioName.as_mut_ptr(),
                scen_num,
                player,
                dir,
                var,
            )
        });
        if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            (*MPlayerLocalID_17_get_mut()) =
                (unsafe { Build_MPlayerID(2, (anon_10_HOUSE_GOOD as i32)) });
            (*MPlayerCount_18_get_mut()) = 1;
            (*this).LastHouse = (anon_10_HOUSE_MULTI1 as i32);
        } else if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_JP as i32)) {
            (*PlayerPtr_22_get_mut()) =
                (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI4 as i32)) });
            (*(*PlayerPtr_22_get_mut())).IsHuman = true;
            (*Base_37_get_mut()).House =
                (anon_10_HOUSE_MULTI4 as i32);
        } else {
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Clear_Scenario() });
        if ((unsafe { Read_Scenario_Ini(((*this).ScenarioName.as_mut_ptr()).cast_const()) })
            == (0))
        {
            (unsafe {
                CCMessageBoxClass::Process_1(
                    &raw mut (*(unsafe { CCMessageBox() })),
                    c"Unable to read scenario!".as_ptr(),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_28_get_mut()),
                )
            });
            (unsafe { Flag_To_Redraw(true) });
            (unsafe { MouseClass::Render(this as *mut MouseClass) });
        } else {
            (unsafe { Fill_In_Data() });
            (unsafe {
                Set_Palette(
                    &mut (*GamePalette_38_get_mut()),
                )
            });
        }
        return (0);
    }
pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        let mut scen_num: i32 = (*this).Scenario;
        let mut player: ScenarioPlayerType = (*this).ScenPlayer;
        let mut dir: ScenarioDirType = (*this).ScenDir;
        let mut var: ScenarioVarType = (*this).ScenVar;
        let mut rc: i32 = 0_i32;
        let mut fp: *mut TDFileTag = std::ptr::null_mut();
        let mut fname: [c_char; 13] = [(0 as c_char); 13];
        rc = (unsafe {
            MapEditClass::Pick_Scenario(
                this,
                c"Save Scenario".as_ptr(),
                (&mut scen_num as *mut i32),
                (&mut player as *mut ScenarioPlayerType),
                (&mut dir as *mut ScenarioDirType),
                (&mut var as *mut ScenarioVarType),
                0,
            )
        });
        if ((rc) != (0)) {
            return (-1_i32);
        }
        (unsafe { Set_Scenario_Name(fname.as_mut_ptr(), scen_num, player, dir, var) });
        fp = (unsafe { td_fopen((fname.as_mut_ptr()).cast_const(), c"rb".as_ptr()) });
        if !(fp).is_null() {
            (unsafe { td_fclose(fp) });
            rc = (unsafe {
                CCMessageBoxClass::Process_2(
                    &raw mut (*(unsafe { CCMessageBox() })),
                    c"File exists. Replace?".as_ptr(),
                    106,
                    107,
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_28_get_mut()),
                )
            });
            (unsafe { Flag_To_Redraw(true) });
            (unsafe { MouseClass::Render(this as *mut MouseClass) });
            if ((rc) == (1)) {
                return (-1_i32);
            }
        }
        (*this).Scenario = scen_num;
        (*this).ScenPlayer = player;
        (*this).ScenDir = dir;
        (*this).ScenVar = var;
        (unsafe {
            Set_Scenario_Name(
                (*this).ScenarioName.as_mut_ptr(),
                scen_num,
                player,
                dir,
                var,
            )
        });
        if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32))
            || (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32))
        {
            if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32)) {
                (*PlayerPtr_22_get_mut()) =
                    (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) });
                (*(*PlayerPtr_22_get_mut())).IsHuman = true;
                (*Base_37_get_mut()).House =
                    (anon_10_HOUSE_BAD as i32);
            } else {
                if (((*this).ScenPlayer as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32)) {
                    (*PlayerPtr_22_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) });
                    (*(*PlayerPtr_22_get_mut())).IsHuman =
                        true;
                    (*Base_37_get_mut()).House =
                        (anon_10_HOUSE_GOOD as i32);
                } else {
                    (*PlayerPtr_22_get_mut()) =
                        (unsafe { HouseClass::As_Pointer((anon_10_HOUSE_MULTI4 as i32)) });
                    (*(*PlayerPtr_22_get_mut())).IsHuman =
                        true;
                    (*Base_37_get_mut()).House =
                        (anon_10_HOUSE_MULTI4 as i32);
                }
            }
            (*this).LastHouse = (anon_10_HOUSE_GOOD as i32);
        }
        (unsafe { Write_Scenario_Ini(((*this).ScenarioName.as_mut_ptr()).cast_const()) });
        return (0);
    }
pub unsafe fn Pick_Scenario(
        this: *mut Self,
        mut caption: *const c_char,
        mut scen_nump: *mut i32,
        mut playerp: *mut ScenarioPlayerType,
        mut dirp: *mut ScenarioDirType,
        mut varp: *mut ScenarioVarType,
        mut multi: i32,
    ) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut scen_buf: [c_char; 10] = [(0 as c_char); 10];
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut editbtn: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut editbtn, 
                (anon_116_BUTTON_SCENARIO as i32),
                scen_buf.as_mut_ptr(),
                5,
                (((8) | (16)) | (32)),
                (anon_115_D_SCEN_X as i32),
                (anon_115_D_SCEN_Y as i32),
                (anon_115_D_SCEN_W as i32),
                (anon_115_D_SCEN_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut varabtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varabtn, 
                (anon_116_BUTTON_VAR_A as i32),
                c"A".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARA_X as i32),
                (anon_115_D_VARA_Y as i32),
                (anon_115_D_VARA_W as i32),
                (anon_115_D_VARA_H as i32)
            );
        let mut varbbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varbbtn, 
                (anon_116_BUTTON_VAR_B as i32),
                c"B".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARB_X as i32),
                (anon_115_D_VARB_Y as i32),
                (anon_115_D_VARB_W as i32),
                (anon_115_D_VARB_H as i32)
            );
        let mut varcbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varcbtn, 
                (anon_116_BUTTON_VAR_C as i32),
                c"C".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARC_X as i32),
                (anon_115_D_VARC_Y as i32),
                (anon_115_D_VARC_W as i32),
                (anon_115_D_VARC_H as i32)
            );
        let mut vardbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut vardbtn, 
                (anon_116_BUTTON_VAR_D as i32),
                c"D".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARD_X as i32),
                (anon_115_D_VARD_Y as i32),
                (anon_115_D_VARD_W as i32),
                (anon_115_D_VARD_H as i32)
            );
        let mut varlbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut varlbtn, 
                (anon_116_BUTTON_VAR_L as i32),
                c"L".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_VARLOSE_X as i32),
                (anon_115_D_VARLOSE_Y as i32),
                (anon_115_D_VARLOSE_W as i32),
                (anon_115_D_VARLOSE_H as i32)
            );
        let mut gdibtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut gdibtn, 
                (anon_116_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_GDI_X as i32),
                (anon_115_D_GDI_Y as i32),
                (anon_115_D_GDI_W as i32),
                (anon_115_D_GDI_H as i32)
            );
        let mut nodbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut nodbtn, 
                (anon_116_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_NOD_X as i32),
                (anon_115_D_NOD_Y as i32),
                (anon_115_D_NOD_W as i32),
                (anon_115_D_NOD_H as i32)
            );
        let mut playermbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut playermbtn, 
                (anon_116_BUTTON_MPLAYER as i32),
                c"Multi Player".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_MPLAYER_X as i32),
                (anon_115_D_MPLAYER_Y as i32),
                (anon_115_D_MPLAYER_W as i32),
                (anon_115_D_MPLAYER_H as i32)
            );
        let mut eastbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut eastbtn, 
                (anon_116_BUTTON_EAST as i32),
                c"East".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_EAST_X as i32),
                (anon_115_D_EAST_Y as i32),
                (anon_115_D_EAST_W as i32),
                (anon_115_D_EAST_H as i32)
            );
        let mut westbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut westbtn, 
                (anon_116_BUTTON_WEST as i32),
                c"West".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_WEST_X as i32),
                (anon_115_D_WEST_Y as i32),
                (anon_115_D_WEST_W as i32),
                (anon_115_D_WEST_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_116_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_OK_X as i32),
                (anon_115_D_OK_Y as i32),
                (anon_115_D_OK_W as i32),
                (anon_115_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_116_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_115_D_CANCEL_X as i32),
                (anon_115_D_CANCEL_Y as i32),
                (anon_115_D_CANCEL_W as i32),
                (anon_115_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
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
        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn as *mut GadgetClass) });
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
                __v if __v == (ScenarioVarType_SCEN_VAR_LOSE as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut varlbtn as *mut GadgetClass) });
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
        (unsafe { GadgetClass::Add_Tail(&raw mut varlbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        if (multi != 0) {
            (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
            (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
            (unsafe { GadgetClass::Add_Tail(&raw mut playermbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        } else {
            if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
                (unsafe { GadgetClass::Add_Tail(&raw mut playermbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
            } else {
                (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
            }
        }
        (unsafe { GadgetClass::Add_Tail(&raw mut eastbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut westbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_GDI as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdibtn as *mut GadgetClass) });
            (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn as *mut GadgetClass) });
            (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn as *mut GadgetClass) });
        } else {
            if (((*playerp) as i32) == (ScenarioPlayerType_SCEN_PLAYER_NOD as i32)) {
                (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Turn_On(&raw mut nodbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn as *mut GadgetClass) });
            } else {
                (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Turn_On(&raw mut playermbtn as *mut GadgetClass) });
            }
        }
        if (((*dirp) as i32) == (ScenarioDirType_SCEN_DIR_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut eastbtn as *mut GadgetClass) });
            (unsafe { GadgetClass::Turn_Off(&raw mut westbtn as *mut GadgetClass) });
        } else {
            (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn as *mut GadgetClass) });
            (unsafe { GadgetClass::Turn_On(&raw mut westbtn as *mut GadgetClass) });
        }
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_115_D_DIALOG_X as i32),
                            (anon_115_D_DIALOG_Y as i32),
                            (anon_115_D_DIALOG_W as i32),
                            (anon_115_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_115_D_DIALOG_X as i32),
                            (anon_115_D_DIALOG_Y as i32),
                            (anon_115_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            caption,
                            (anon_115_D_DIALOG_CX as i32),
                            ((anon_115_D_DIALOG_Y as i32) + (anon_115_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Scenario".as_ptr(),
                            ((anon_115_D_DIALOG_CX as i32) - (5)),
                            (anon_115_D_SCEN_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*(commands as *mut GadgetClass))) });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_116_BUTTON_VAR_A as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_A;
                        (unsafe { GadgetClass::Turn_On(&raw mut varabtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_B as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_B;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut varbbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_C as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_C;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut varcbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_D as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_D;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut vardbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varlbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_VAR_L as i32) | (32768)) => {
                        (*varp) = ScenarioVarType_SCEN_VAR_LOSE;
                        (unsafe { GadgetClass::Turn_Off(&raw mut varabtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varbbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut varcbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut vardbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut varlbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_EAST as i32) | (32768)) => {
                        (*dirp) = ScenarioDirType_SCEN_DIR_EAST;
                        (unsafe { GadgetClass::Turn_On(&raw mut eastbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut westbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_WEST as i32) | (32768)) => {
                        (*dirp) = ScenarioDirType_SCEN_DIR_WEST;
                        (unsafe { GadgetClass::Turn_Off(&raw mut eastbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut westbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_GDI as i32) | (32768)) => {
                        (*playerp) = ScenarioPlayerType_SCEN_PLAYER_GDI;
                        (unsafe { GadgetClass::Turn_On(&raw mut gdibtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_NOD as i32) | (32768)) => {
                        (*playerp) = ScenarioPlayerType_SCEN_PLAYER_NOD;
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut playermbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_MPLAYER as i32) | (32768)) => {
                        (*playerp) = ScenarioPlayerType_SCEN_PLAYER_MPLAYER;
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdibtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut playermbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_116_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_116_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == ((anon_116_BUTTON_SCENARIO as i32) | (32768)) => {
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
                &raw mut (*HiddenPage_28_get_mut()),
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
        let mut process: bool = false;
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
        let mut txt: [c_char; 40] = [(0 as c_char); 40];
        let mut txt_x: i32 = 0_i32;
        let mut txt_y: i32 = 0_i32;
        let mut index: u32 = 0_u32;
        let mut cell: i32 = 0_i32;
        let mut color: i32 = 0_i32;
        let mut occupier: *mut ObjectClass = std::ptr::null_mut();
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_120_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_119_D_OK_X as i32),
                (anon_119_D_OK_Y as i32),
                (anon_119_D_OK_W as i32),
                (anon_119_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_120_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_119_D_CANCEL_X as i32),
                (anon_119_D_CANCEL_Y as i32),
                (anon_119_D_CANCEL_W as i32),
                (anon_119_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
        });
        if ((x) == (-1_i32)) {
            map_x1 = (((anon_119_D_BORD_X1 as i32) + (((96) - (w)) / (2))) + (1));
        } else {
            map_x1 = (((anon_119_D_BORD_X1 as i32) + (x)) + (1));
        }
        if ((y) == (-1_i32)) {
            map_y1 = (((anon_119_D_BORD_Y1 as i32) + (((96) - (h)) / (2))) + (1));
        } else {
            map_y1 = (((anon_119_D_BORD_Y1 as i32) + (y)) + (1));
        }
        map_x2 = (((map_x1) + (w)) - (1));
        map_y2 = (((map_y1) + (h)) - (1));
        commands = (&raw mut okbtn as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_119_D_DIALOG_X as i32),
                            (anon_119_D_DIALOG_Y as i32),
                            (anon_119_D_DIALOG_W as i32),
                            (anon_119_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_119_D_DIALOG_X as i32),
                            (anon_119_D_DIALOG_Y as i32),
                            (anon_119_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*LogicPage_29_get_mut())),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*LogicPage_29_get_mut())),
                            (anon_119_D_BORD_X1 as i32),
                            (anon_119_D_BORD_Y1 as i32),
                            (anon_119_D_BORD_X2 as i32),
                            (anon_119_D_BORD_Y2 as i32),
                            5,
                        )
                    });
                    index = (anon_119_D_BORD_X1 as u32);
                    'loop__5: while ((index) < (anon_119_D_BORD_X2 as u32)) {
                        'for_body: {
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*LogicPage_29_get_mut())),
                                    (index as i32),
                                    ((anon_119_D_BORD_Y1 as i32) - (1)),
                                    5,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*LogicPage_29_get_mut())),
                                    (index as i32),
                                    ((anon_119_D_BORD_Y2 as i32) + (1)),
                                    5,
                                )
                            });
                        }
                        index = (index).wrapping_add((((320) / (24)) as u32));
                    }
                    index = (anon_119_D_BORD_Y1 as u32);
                    'loop__6: while ((index) < (((anon_119_D_BORD_Y2 as i32) - (8)) as u32)) {
                        'for_body: {
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*LogicPage_29_get_mut())),
                                    ((anon_119_D_BORD_X1 as i32) - (1)),
                                    (index as i32),
                                    5,
                                )
                            });
                            (unsafe {
                                GraphicViewPortClass::Put_Pixel(
                                    &raw mut (*(*LogicPage_29_get_mut())),
                                    ((anon_119_D_BORD_X2 as i32) + (1)),
                                    (index as i32),
                                    5,
                                )
                            });
                        }
                        index = (index).wrapping_add((((200) / (24)) as u32));
                    }
                    txt_x = (anon_119_D_DIALOG_CX as i32);
                    txt_y = ((anon_119_D_DIALOG_Y as i32) + (8));
                    (unsafe {
                        Fancy_Text_Print(
                            c"Clear Terrain".as_ptr(),
                            txt_x,
                            txt_y,
                            7,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(c"Water".as_ptr(), txt_x, txt_y, 12, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(c"Tiberium".as_ptr(), txt_x, txt_y, 8, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(
                            c"Rock/Wall/Road".as_ptr(),
                            txt_x,
                            txt_y,
                            6,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(c"GDI Unit".as_ptr(), txt_x, txt_y, 13, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(c"Nod Unit".as_ptr(), txt_x, txt_y, 11, 0, ((64) | (4)))
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(
                            c"Neutral Unit".as_ptr(),
                            txt_x,
                            txt_y,
                            14,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(
                            c"Terrain Object".as_ptr(),
                            txt_x,
                            txt_y,
                            9,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_y += 16;
                    (unsafe {
                        Fancy_Text_Print(
                            c"Starting Cell".as_ptr(),
                            txt_x,
                            txt_y,
                            15,
                            0,
                            ((64) | (4)),
                        )
                    });
                    txt_x = ((anon_119_D_DIALOG_X as i32) + ((anon_119_D_DIALOG_W as i32) / (8)));
                    txt_y = (((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                        - (anon_119_D_OK_H as i32))
                        - (10))
                        - (33));
                    (unsafe {
                        Fancy_Text_Print(
                            c"X".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        Fancy_Text_Print(
                            c"Y".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        Fancy_Text_Print(
                            c"Width".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        Fancy_Text_Print(
                            c"Height".as_ptr(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Unlock(
                            &raw mut (*(*LogicPage_29_get_mut())),
                        )
                    });
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*(commands as *mut GadgetClass))) });
                }
                if ((display as i32) >= (SizeRedrawType_REDRAW_MAP as i32)) {
                    (unsafe {
                        GraphicViewPortClass::Lock(
                            &raw mut (*(*LogicPage_29_get_mut())),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_29_get_mut())),
                            ((anon_119_D_BORD_X1 as i32) + (1)),
                            ((anon_119_D_BORD_Y1 as i32) + (1)),
                            ((anon_119_D_BORD_X2 as i32) - (1)),
                            ((anon_119_D_BORD_Y2 as i32) - (1)),
                            0,
                        )
                    });
                    cell = 0;
                    'loop__7: while ((cell) < (256)) {
                        'for_body: {
                            occupier = (unsafe {
                                CellClass::Cell_Occupier(
                                    &raw mut (*(unsafe {
                                        MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell)
                                    })),
                                )
                            });
                            if (occupier).is_null() {
                                color = (*Ground_15_get_mut())
                                    [(unsafe {
                                        CellClass::Land_Type(
                                            &raw mut (*(unsafe {
                                                MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell)
                                            })),
                                        )
                                    }) as usize]
                                    .Color;
                                (unsafe {
                                    let _x: i32 = (((anon_119_D_BORD_X1 as i32)
                                        + (unsafe { Cell_X(cell) }))
                                        + (1));
                                    let _y: i32 = (((anon_119_D_BORD_Y1 as i32)
                                        + (unsafe { Cell_Y(cell) }))
                                        + (1));
                                    GraphicViewPortClass::Put_Pixel(
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                        GraphicViewPortClass::Unlock(
                            &raw mut (*(*LogicPage_29_get_mut())),
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                    'loop__8: while ((cell) < (256)) {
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
                                        ObjectClass::Owner(&raw const (*(occupier).cast_const()))
                                    }) != (anon_10_HOUSE_NONE as i32))
                                {
                                    color = (*(*(unsafe {
                                        HouseClass::As_Pointer(
                                            (unsafe {
                                                ObjectClass::Owner(
                                                    &raw const (*(occupier).cast_const()),
                                                )
                                            }),
                                        )
                                    }))
                                    .Class)
                                        .Color;
                                }
                                (unsafe {
                                    let _x: i32 = (((anon_119_D_BORD_X1 as i32)
                                        + (unsafe { Cell_X(cell) }))
                                        + (1));
                                    let _y: i32 = (((anon_119_D_BORD_Y1 as i32)
                                        + (unsafe { Cell_Y(cell) }))
                                        + (1));
                                    GraphicViewPortClass::Put_Pixel(
                                        &raw mut (*(*LogicPage_29_get_mut())),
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
                        let _x: i32 = (((anon_119_D_BORD_X1 as i32)
                            + (unsafe { Cell_X((*this).Waypoint[(26) as usize]) }))
                            + (1));
                        let _y: i32 = (((anon_119_D_BORD_Y1 as i32)
                            + (unsafe { Cell_Y((*this).Waypoint[(26) as usize]) }))
                            + (1));
                        GraphicViewPortClass::Put_Pixel(
                            &raw mut (*(*LogicPage_29_get_mut())),
                            _x,
                            _y,
                            15,
                        )
                    });
                    (unsafe {
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_29_get_mut())),
                            ((anon_119_D_DIALOG_X as i32) + (7)),
                            (((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                                - (anon_119_D_OK_H as i32))
                                - (10))
                                - (22)),
                            (((anon_119_D_DIALOG_X as i32) + (anon_119_D_DIALOG_W as i32)) - (7)),
                            ((((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                                - (anon_119_D_OK_H as i32))
                                - (10))
                                - (22))
                                + (10)),
                            0,
                        )
                    });
                    txt_x = ((anon_119_D_DIALOG_X as i32) + ((anon_119_D_DIALOG_W as i32) / (8)));
                    txt_y = (((((anon_119_D_DIALOG_Y as i32) + (anon_119_D_DIALOG_H as i32))
                        - (anon_119_D_OK_H as i32))
                        - (10))
                        - (22));
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_x1) - (anon_119_D_BORD_X1 as i32)) - (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_y1) - (anon_119_D_BORD_Y1 as i32)) - (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_x2) - (map_x1)) + (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    txt_x += (((anon_119_D_DIALOG_W as i32) - (20)) / (4));
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(((map_y2) - (map_y1)) + (1)).into()]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            (txt.as_mut_ptr()).cast_const(),
                            txt_x,
                            txt_y,
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            if ((grabbed) == (0)) {
                'switch: {
                    match { input } {
                        __v if __v == (13) || __v == ((anon_120_BUTTON_OK as i32) | (32768)) => {
                            cancel = false;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == (27)
                            || __v == ((anon_120_BUTTON_CANCEL as i32) | (32768)) =>
                        {
                            cancel = true;
                            process = false;
                            break 'switch;
                        }
                        __v if __v == 513 => {
                            delta1 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQX)
                                    - (map_x1))
                                    .abs();
                            delta2 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQY)
                                    - (map_y1))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 1;
                                mx = (*(*_Kbd_31_get_mut()))
                                    .MouseQX;
                                my = (*(*_Kbd_31_get_mut()))
                                    .MouseQY;
                                display = SizeRedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQX)
                                    - (map_x2))
                                    .abs();
                            delta2 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQY)
                                    - (map_y1))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 2;
                                mx = (*(*_Kbd_31_get_mut()))
                                    .MouseQX;
                                my = (*(*_Kbd_31_get_mut()))
                                    .MouseQY;
                                display = SizeRedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQX)
                                    - (map_x2))
                                    .abs();
                            delta2 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQY)
                                    - (map_y2))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 3;
                                mx = (*(*_Kbd_31_get_mut()))
                                    .MouseQX;
                                my = (*(*_Kbd_31_get_mut()))
                                    .MouseQY;
                                display = SizeRedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQX)
                                    - (map_x1))
                                    .abs();
                            delta2 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQY)
                                    - (map_y2))
                                    .abs();
                            if ((delta1) < (3)) && ((delta2) < (3)) {
                                grabbed = 4;
                                mx = (*(*_Kbd_31_get_mut()))
                                    .MouseQX;
                                my = (*(*_Kbd_31_get_mut()))
                                    .MouseQY;
                                display = SizeRedrawType_REDRAW_MAP;
                                break 'switch;
                            }
                            delta1 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQX)
                                    - (((map_x1) + (map_x2)) / (2)))
                                    .abs();
                            delta2 =
                                (((*(*_Kbd_31_get_mut()))
                                    .MouseQY)
                                    - (((map_y1) + (map_y2)) / (2)))
                                    .abs();
                            if ((delta1) < (((map_x2) - (map_x1)) / (4)))
                                && ((delta2) < (((map_y2) - (map_y1)) / (4)))
                            {
                                grabbed = 5;
                                mx = (*(*_Kbd_31_get_mut()))
                                    .MouseQX;
                                my = (*(*_Kbd_31_get_mut()))
                                    .MouseQY;
                                display = SizeRedrawType_REDRAW_MAP;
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
                            display = SizeRedrawType_REDRAW_MAP;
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
                                    if ((map_x1) < ((anon_119_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_119_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_119_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_119_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = SizeRedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (2)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_119_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_119_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y1 += delta2;
                                if ((map_y1) > ((map_y2) - (2))) {
                                    map_y1 = ((map_y2) - (2));
                                } else {
                                    if ((map_y1) < ((anon_119_D_BORD_Y1 as i32) + (2))) {
                                        map_y1 = ((anon_119_D_BORD_Y1 as i32) + (2));
                                    }
                                }
                                display = SizeRedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (3)) {
                                map_x2 += delta1;
                                if ((map_x2) < ((map_x1) + (2))) {
                                    map_x2 = ((map_x1) + (2));
                                } else {
                                    if ((map_x2) > ((anon_119_D_BORD_X2 as i32) - (2))) {
                                        map_x2 = ((anon_119_D_BORD_X2 as i32) - (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_119_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_119_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = SizeRedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (4)) {
                                map_x1 += delta1;
                                if ((map_x1) > ((map_x2) - (2))) {
                                    map_x1 = ((map_x2) - (2));
                                } else {
                                    if ((map_x1) < ((anon_119_D_BORD_X1 as i32) + (2))) {
                                        map_x1 = ((anon_119_D_BORD_X1 as i32) + (2));
                                    }
                                }
                                map_y2 += delta2;
                                if ((map_y2) < ((map_y1) + (2))) {
                                    map_y2 = ((map_y1) + (2));
                                } else {
                                    if ((map_y2) > ((anon_119_D_BORD_Y2 as i32) - (2))) {
                                        map_y2 = ((anon_119_D_BORD_Y2 as i32) - (2));
                                    }
                                }
                                display = SizeRedrawType_REDRAW_MAP;
                                mx = (unsafe { Get_Mouse_X() });
                                my = (unsafe { Get_Mouse_Y() });
                            }
                            if ((grabbed) == (5)) {
                                if (((map_x1) + (delta1)) > ((anon_119_D_BORD_X1 as i32) + (1)))
                                    && (((map_x2) + (delta1)) < ((anon_119_D_BORD_X2 as i32) - (1)))
                                {
                                    map_x1 += delta1;
                                    map_x2 += delta1;
                                }
                                if (((map_y1) + (delta2)) > ((anon_119_D_BORD_Y1 as i32) + (1)))
                                    && (((map_y2) + (delta2)) < ((anon_119_D_BORD_Y2 as i32) - (1)))
                                {
                                    map_y1 += delta2;
                                    map_y2 += delta2;
                                }
                                display = SizeRedrawType_REDRAW_MAP;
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
                &raw mut (*HiddenPage_28_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        }
        (*MapCellX_33_get_mut()) =
            (((map_x1) - (anon_119_D_BORD_X1 as i32)) - (1));
        (*MapCellY_34_get_mut()) =
            (((map_y1) - (anon_119_D_BORD_Y1 as i32)) - (1));
        (*MapCellWidth_35_get_mut()) =
            (((map_x2) - (map_x1)) + (1));
        (*MapCellHeight_36_get_mut()) =
            (((map_y2) - (map_y1)) + (1));
        if ((unsafe { Cell_X((*this).Waypoint[(26) as usize]) })
            < (*MapCellX_33_get_mut()))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell(
                    (*MapCellX_33_get_mut()),
                    (unsafe { Cell_Y((*this).Waypoint[(26) as usize]) }),
                )
            });
        }
        if ((unsafe { Cell_X((*this).Waypoint[(26) as usize]) })
            > (((*MapCellX_33_get_mut())
                + (*MapCellWidth_35_get_mut()))
                - (1)))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell(
                    (((*MapCellX_33_get_mut())
                        + (*MapCellWidth_35_get_mut()))
                        - (1)),
                    (unsafe { Cell_Y((*this).Waypoint[(26) as usize]) }),
                )
            });
        }
        if ((unsafe { Cell_Y((*this).Waypoint[(26) as usize]) })
            < (*MapCellY_34_get_mut()))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell(
                    (unsafe { Cell_X((*this).Waypoint[(26) as usize]) }),
                    (*MapCellY_34_get_mut()),
                )
            });
        }
        if ((unsafe { Cell_Y((*this).Waypoint[(26) as usize]) })
            > (((*MapCellY_34_get_mut())
                + (*MapCellHeight_36_get_mut()))
                - (1)))
        {
            (*this).Waypoint[(26) as usize] = (unsafe {
                XY_Cell(
                    (unsafe { Cell_X((*this).Waypoint[(26) as usize]) }),
                    (((*MapCellY_34_get_mut())
                        + (*MapCellHeight_36_get_mut()))
                        - (1)),
                )
            });
        }
        return (0);
    }
pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        let mut input: i32 = 0_i32;
        let mut process: bool = false;
        let mut display: RedrawType = 0_u32;
        let mut cancel: bool = false;
        let mut theater: i32 = 0_i32;
        let mut orig_theater: i32 = 0_i32;
        let mut gdi_credits: i64 = 0_i64;
        let mut nod_credits: i64 = 0_i64;
        let mut neut_credits: i64 = 0_i64;
        let mut gdi_edge: i32 = 0_i32;
        let mut nod_edge: i32 = 0_i32;
        let mut level_buf: [c_char; 10] = [(0 as c_char); 10];
        let mut gdicred_buf: [c_char; 10] = [(0 as c_char); 10];
        let mut nodcred_buf: [c_char; 10] = [(0 as c_char); 10];
        let mut neutcred_buf: [c_char; 10] = [(0 as c_char); 10];
        let mut theater_mask: u8 = 0_u8;
        let mut terrain: *mut TerrainClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut theaterbtn: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut theaterbtn, 
                (anon_122_LIST_THEATER as i32),
                (anon_121_D_THEATER_X as i32),
                (anon_121_D_THEATER_Y as i32),
                (anon_121_D_THEATER_W as i32),
                (anon_121_D_THEATER_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut leveledt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut leveledt, 
                (anon_122_TEDIT_GDICRED as i32),
                level_buf.as_mut_ptr(),
                4,
                (((8) | (16)) | (32)),
                (anon_121_D_LEVEL_X as i32),
                (anon_121_D_LEVEL_Y as i32),
                (anon_121_D_LEVEL_W as i32),
                (anon_121_D_LEVEL_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut gdicred: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut gdicred, 
                (anon_122_TEDIT_GDICRED as i32),
                gdicred_buf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_121_D_GDICRED_X as i32),
                (anon_121_D_GDICRED_Y as i32),
                (anon_121_D_GDICRED_W as i32),
                (anon_121_D_GDICRED_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut nodcred: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut nodcred, 
                (anon_122_TEDIT_NODCRED as i32),
                nodcred_buf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_121_D_NODCRED_X as i32),
                (anon_121_D_NODCRED_Y as i32),
                (anon_121_D_NODCRED_W as i32),
                (anon_121_D_NODCRED_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut neutcred: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut neutcred, 
                (anon_122_TEDIT_NEUTCRED as i32),
                neutcred_buf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_121_D_NEUTCRED_X as i32),
                (anon_121_D_NEUTCRED_Y as i32),
                (anon_121_D_NEUTCRED_W as i32),
                (anon_121_D_NEUTCRED_H as i32),
                (EditClass_EditType_NUMERIC as i32)
            );
        let mut gdinbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut gdinbtn, 
                (anon_122_BUTTON_GDI_N as i32),
                102,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIN_X as i32),
                (anon_121_D_GDIN_Y as i32),
                (anon_121_D_GDIN_W as i32),
                (anon_121_D_GDIN_H as i32)
            );
        let mut gdiebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut gdiebtn, 
                (anon_122_BUTTON_GDI_E as i32),
                105,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIE_X as i32),
                (anon_121_D_GDIE_Y as i32),
                (anon_121_D_GDIE_W as i32),
                (anon_121_D_GDIE_H as i32)
            );
        let mut gdisbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut gdisbtn, 
                (anon_122_BUTTON_GDI_S as i32),
                103,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIS_X as i32),
                (anon_121_D_GDIS_Y as i32),
                (anon_121_D_GDIS_W as i32),
                (anon_121_D_GDIS_H as i32)
            );
        let mut gdiwbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut gdiwbtn, 
                (anon_122_BUTTON_GDI_W as i32),
                104,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_GDIW_X as i32),
                (anon_121_D_GDIW_Y as i32),
                (anon_121_D_GDIW_W as i32),
                (anon_121_D_GDIW_H as i32)
            );
        let mut nodnbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut nodnbtn, 
                (anon_122_BUTTON_NOD_N as i32),
                102,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODN_X as i32),
                (anon_121_D_NODN_Y as i32),
                (anon_121_D_NODN_W as i32),
                (anon_121_D_NODN_H as i32)
            );
        let mut nodebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut nodebtn, 
                (anon_122_BUTTON_NOD_E as i32),
                105,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODE_X as i32),
                (anon_121_D_NODE_Y as i32),
                (anon_121_D_NODE_W as i32),
                (anon_121_D_NODE_H as i32)
            );
        let mut nodsbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut nodsbtn, 
                (anon_122_BUTTON_NOD_S as i32),
                103,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODS_X as i32),
                (anon_121_D_NODS_Y as i32),
                (anon_121_D_NODS_W as i32),
                (anon_121_D_NODS_H as i32)
            );
        let mut nodwbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut nodwbtn, 
                (anon_122_BUTTON_NOD_W as i32),
                104,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_NODW_X as i32),
                (anon_121_D_NODW_Y as i32),
                (anon_121_D_NODW_W as i32),
                (anon_121_D_NODW_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_122_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_OK_X as i32),
                (anon_121_D_OK_Y as i32),
                (anon_121_D_OK_W as i32),
                (anon_121_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_122_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_121_D_CANCEL_X as i32),
                (anon_121_D_CANCEL_Y as i32),
                (anon_121_D_CANCEL_W as i32),
                (anon_121_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
        });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Desert".as_ptr()) });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Jungle".as_ptr()) });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Temperate".as_ptr()) });
        (unsafe { ListClass::Add_Item(&raw mut theaterbtn, c"Winter".as_ptr()) });
        orig_theater = {
            theater = (*Theater_12_get_mut());
            theater
        };
        if (((*this).ScenPlayer as i32) != (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            gdi_credits = (((*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) }))
                .Credits)
                / (1000_i64));
            nod_credits = (((*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) }))
                .Credits)
                / (1000_i64));
            neut_credits =
                (((*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_NEUTRAL as i32)) })).Credits)
                    / (1000_i64));
            gdi_edge = (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) })).Edge;
            nod_edge = (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) })).Edge;
        } else {
            gdi_credits = 0_i64;
            nod_credits = 0_i64;
            neut_credits = 0_i64;
            gdi_edge = (anon_13_SOURCE_NONE as i32);
            nod_edge = (anon_13_SOURCE_NONE as i32);
        }
        commands = (&raw mut theaterbtn as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut leveledt as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdicred as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodcred as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut neutcred as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdinbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdiebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdisbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut gdiwbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodnbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodsbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut nodwbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        if ((gdi_edge) == (anon_13_SOURCE_NORTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdinbtn as *mut GadgetClass) });
        }
        if ((gdi_edge) == (anon_13_SOURCE_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdiebtn as *mut GadgetClass) });
        }
        if ((gdi_edge) == (anon_13_SOURCE_SOUTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdisbtn as *mut GadgetClass) });
        }
        if ((gdi_edge) == (anon_13_SOURCE_WEST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut gdiwbtn as *mut GadgetClass) });
        }
        if ((nod_edge) == (anon_13_SOURCE_NORTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodnbtn as *mut GadgetClass) });
        }
        if ((nod_edge) == (anon_13_SOURCE_EAST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodebtn as *mut GadgetClass) });
        }
        if ((nod_edge) == (anon_13_SOURCE_SOUTH as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodsbtn as *mut GadgetClass) });
        }
        if ((nod_edge) == (anon_13_SOURCE_WEST as i32)) {
            (unsafe { GadgetClass::Turn_On(&raw mut nodwbtn as *mut GadgetClass) });
        }
        (unsafe {
            cnc_sprintf(
                level_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(*BuildLevel_16_get_mut()).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut leveledt, (level_buf.as_mut_ptr()).cast_const(), 4)
        });
        (unsafe {
            cnc_sprintf(
                gdicred_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(gdi_credits).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut gdicred, (gdicred_buf.as_mut_ptr()).cast_const(), 8)
        });
        (unsafe {
            cnc_sprintf(
                nodcred_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(nod_credits).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(&raw mut nodcred, (nodcred_buf.as_mut_ptr()).cast_const(), 8)
        });
        (unsafe {
            cnc_sprintf(
                neutcred_buf.as_mut_ptr(),
                c"%d".as_ptr(),
                Box::new([(neut_credits).into()]),
            )
        });
        (unsafe {
            EditClass::Set_Text(
                &raw mut neutcred,
                (neutcred_buf.as_mut_ptr()).cast_const(),
                8,
            )
        });
        (unsafe {
            ListClass::Set_Selected_Index(
                &raw mut theaterbtn,
                (((orig_theater) - (anon_11_THEATER_NONE as i32)) - (1)),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_121_D_DIALOG_X as i32),
                            (anon_121_D_DIALOG_Y as i32),
                            (anon_121_D_DIALOG_W as i32),
                            (anon_121_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_121_D_DIALOG_X as i32),
                            (anon_121_D_DIALOG_Y as i32),
                            (anon_121_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Theater".as_ptr(),
                            ((anon_121_D_THEATER_X as i32) + ((anon_121_D_THEATER_W as i32) / (2))),
                            ((anon_121_D_THEATER_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Build Level".as_ptr(),
                            (anon_121_D_LEVEL_X as i32),
                            (anon_121_D_LEVEL_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Credits/1000".as_ptr(),
                            ((anon_121_D_GDICRED_X as i32) + ((anon_121_D_GDICRED_W as i32) / (2))),
                            ((anon_121_D_GDICRED_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"GDI".as_ptr(),
                            ((anon_121_D_GDICRED_X as i32) - (5)),
                            (anon_121_D_GDICRED_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"NOD".as_ptr(),
                            ((anon_121_D_NODCRED_X as i32) - (5)),
                            (anon_121_D_NODCRED_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Neutral".as_ptr(),
                            ((anon_121_D_NEUTCRED_X as i32) - (5)),
                            (anon_121_D_NEUTCRED_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Reinforcements".as_ptr(),
                            (anon_121_D_DIALOG_CX as i32),
                            (((anon_121_D_LEVEL_Y as i32) + (anon_121_D_LEVEL_H as i32))
                                + (anon_121_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"GDI".as_ptr(),
                            ((anon_121_D_GDIN_X as i32) + ((anon_121_D_GDIN_W as i32) / (2))),
                            ((anon_121_D_GDIN_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"NOD".as_ptr(),
                            ((anon_121_D_NODN_X as i32) + ((anon_121_D_NODN_W as i32) / (2))),
                            ((anon_121_D_NODN_Y as i32) - (anon_121_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_122_TEDIT_GDICRED as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_122_TEDIT_NODCRED as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_122_TEDIT_NEUTCRED as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_N as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_NORTH as i32);
                        (unsafe { GadgetClass::Turn_On(&raw mut gdinbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdisbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_E as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_EAST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdinbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut gdiebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdisbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_S as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_SOUTH as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdinbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut gdisbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_GDI_W as i32) | (32768)) => {
                        gdi_edge = (anon_13_SOURCE_WEST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdinbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdiebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut gdisbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut gdiwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_N as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_NORTH as i32);
                        (unsafe { GadgetClass::Turn_On(&raw mut nodnbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodsbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_E as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_EAST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodnbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodsbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_S as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_SOUTH as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodnbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodsbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_122_BUTTON_NOD_W as i32) | (32768)) => {
                        nod_edge = (anon_13_SOURCE_WEST as i32);
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodnbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut nodsbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut nodwbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_122_BUTTON_OK as i32) | (32768)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_122_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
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
                &raw mut (*HiddenPage_28_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        }
        if (((*this).ScenPlayer as i32) != (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32)) {
            gdi_credits = (unsafe { atol_122((gdicred_buf.as_mut_ptr()).cast_const()) });
            nod_credits = (unsafe { atol_122((nodcred_buf.as_mut_ptr()).cast_const()) });
            neut_credits = (unsafe { atol_122((neutcred_buf.as_mut_ptr()).cast_const()) });
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) })).Credits =
                ((gdi_credits) * (1000_i64));
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) })).Credits =
                ((nod_credits) * (1000_i64));
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_NEUTRAL as i32)) })).Credits =
                ((neut_credits) * (1000_i64));
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_GOOD as i32)) })).Edge = gdi_edge;
            (*(unsafe { HouseClass::As_Pointer((anon_10_HOUSE_BAD as i32)) })).Edge = nod_edge;
        }
        (*BuildLevel_16_get_mut()) =
            (unsafe { cnc_atoi((level_buf.as_mut_ptr()).cast_const()) });
        theater = ((((anon_11_THEATER_NONE as i32) + (1))
            + (unsafe { ListClass::Current_Index(&raw mut theaterbtn) }))
            as i32);
        if ((theater) != (orig_theater)) {
            i = 0;
            'loop_: while ((i) < (256)) {
                'for_body: {
                    if (((*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) })).TType)
                        != (-1_i32))
                    {
                        theater_mask = (*(unsafe {
                            TemplateTypeClass::As_Reference(
                                (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) })).TType,
                            )
                        }))
                        .Theater;
                        if (((theater_mask as i32) & ((1) << (theater))) == (0)) {
                            (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) })).TType =
                                -1_i32;
                            (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) })).TIcon = 0;
                        }
                    }
                    terrain = (unsafe {
                        CellClass::Cell_Terrain(
                            &raw mut (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), i) })),
                        )
                    });
                    if !(terrain).is_null() {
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
                if ((unsafe { MapEditClass::Edit_Trigger(this) }) == (0)) {
                    (*this).Changed = 1;
                }
            }
            if ((rc) == (2)) {
                (*this).CurTrigger = {
                    let mut __p: *mut TriggerClass =
                        (TriggerClass::operator_new(::std::mem::size_of::<TriggerClass>())
                            as *mut TriggerClass);
                    __p
                };
                if !((*this).CurTrigger).is_null() {
                    if ((unsafe { MapEditClass::Edit_Trigger(this) }) == (-1_i32)) {
                        {
                            let mut __p = (*this).CurTrigger;
                            if !__p.is_null() {
                                TriggerClass::operator_delete(__p as *mut c_void)
                            }
                        };
                        (*this).CurTrigger = std::ptr::null_mut();
                    } else {
                        (*this).Changed = 1;
                    }
                } else {
                    (unsafe {
                        CCMessageBoxClass::Process_1(
                            &raw mut (*(unsafe { CCMessageBox() })),
                            c"No more triggers available.".as_ptr(),
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HiddenPage_28_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (unsafe { MouseClass::Render(this as *mut MouseClass) });
                }
            }
            if ((rc) == (3)) {
                if !((*this).CurTrigger).is_null() {
                    (unsafe { TriggerClass::Remove(&raw mut (*(*this).CurTrigger)) });
                    (*this).CurTrigger = std::ptr::null_mut();
                    (*this).Changed = 1;
                }
            }
        }
        if !((*this).CurTrigger).is_null() {
            if !(unsafe { TriggerClass::Event_Need_Object((*(*this).CurTrigger).Event) }) {
                (*this).CurTrigger = std::ptr::null_mut();
            }
        }
    }
pub unsafe fn Select_Trigger(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut trigtext: [*mut c_char; 61] = [std::ptr::null_mut(); 61];
        let mut input: i32 = 0_i32;
        let mut edit_trig: bool = false;
        let mut new_trig: bool = false;
        let mut del_trig: bool = false;
        let mut i: i32 = 0_i32;
        let mut def_idx: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut triggerlist: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut triggerlist, 
                (anon_125_TRIGGER_LIST as i32),
                (anon_124_D_LIST_X as i32),
                (anon_124_D_LIST_Y as i32),
                (anon_124_D_LIST_W as i32),
                (anon_124_D_LIST_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut editbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut editbtn, 
                (anon_125_BUTTON_EDIT as i32),
                c"Edit".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_EDIT_X as i32),
                (anon_124_D_EDIT_Y as i32),
                (anon_124_D_EDIT_W as i32),
                (anon_124_D_EDIT_H as i32)
            );
        let mut newbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut newbtn, 
                (anon_125_BUTTON_NEW as i32),
                c"New".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_NEW_X as i32),
                (anon_124_D_NEW_Y as i32),
                (anon_124_D_NEW_W as i32),
                (anon_124_D_NEW_H as i32)
            );
        let mut deletebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut deletebtn, 
                (anon_125_BUTTON_DELETE as i32),
                c"Delete".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_DELETE_X as i32),
                (anon_124_D_DELETE_Y as i32),
                (anon_124_D_DELETE_W as i32),
                (anon_124_D_DELETE_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_125_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_124_D_OK_X as i32),
                (anon_124_D_OK_Y as i32),
                (anon_124_D_OK_W as i32),
                (anon_124_D_OK_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
        });
        def_idx = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggersClass::Count(
                    &raw mut (*Triggers_23_get_mut()),
                )
            }))
        {
            'for_body: {
                trigtext[(i) as usize] = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..255_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                (unsafe {
                    cnc_sprintf(
                        trigtext[(i) as usize],
                        c"%s\t%s\t%s\t".as_ptr(),
                        Box::new([
                            CrtArg::Str((unsafe { TriggerClass::Get_Name(
                                    &raw const (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*Triggers_23_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                ) })),
                            CrtArg::Str((unsafe { TriggerClass::Name_From_Event(
                                    (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*Triggers_23_get_mut()),
                                            i,
                                        )
                                    }))
                                    .Event,
                                ) })),
                            CrtArg::Str((unsafe { TriggerClass::Name_From_Action(
                                    (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*Triggers_23_get_mut()),
                                            i,
                                        )
                                    }))
                                    .Action,
                                ) })),
                        ]),
                    )
                });
                if (unsafe {
                    TriggerClass::Event_Need_House(
                        (*(unsafe {
                            TriggersClass::Ptr(
                                &raw mut (*Triggers_23_get_mut()),
                                i,
                            )
                        }))
                        .Event,
                    )
                }) {
                    if (((*(unsafe {
                        TriggersClass::Ptr(
                            &raw mut (*Triggers_23_get_mut()),
                            i,
                        )
                    }))
                    .House)
                        != (anon_10_HOUSE_NONE as i32))
                    {
                        (unsafe {
                            let ___dest: *mut c_char = trigtext[(i) as usize];
                            let ___src: *const c_char = (*(unsafe {
                                HouseTypeClass::As_Reference(
                                    (*(unsafe {
                                        TriggersClass::Ptr(
                                            &raw mut (*Triggers_23_get_mut()),
                                            i,
                                        )
                                    }))
                                    .House,
                                )
                            }))
                            .Suffix
                            .as_ptr();
                            cnc_strcat(___dest, ___src)
                        });
                    } else {
                        (unsafe { cnc_strcat(trigtext[(i) as usize], c"!!!".as_ptr()) });
                    }
                } else {
                    (unsafe { cnc_strcat(trigtext[(i) as usize], c"   ".as_ptr()) });
                }
                (unsafe { cnc_strcat(trigtext[(i) as usize], c"\t".as_ptr()) });
                if (unsafe {
                    TriggerClass::Action_Need_Team(
                        (*(unsafe {
                            TriggersClass::Ptr(
                                &raw mut (*Triggers_23_get_mut()),
                                i,
                            )
                        }))
                        .Action,
                    )
                }) {
                    if !((*(unsafe {
                        TriggersClass::Ptr(
                            &raw mut (*Triggers_23_get_mut()),
                            i,
                        )
                    }))
                    .Team)
                        .is_null()
                    {
                        (unsafe {
                            let ___dest: *mut c_char = trigtext[(i) as usize];
                            let ___src: *const c_char = ((*(*(unsafe {
                                TriggersClass::Ptr(
                                    &raw mut (*Triggers_23_get_mut()),
                                    i,
                                )
                            }))
                            .Team)
                                .IniName
                                .as_mut_ptr())
                            .cast_const();
                            cnc_strcat(___dest, ___src)
                        });
                    } else {
                        (unsafe { cnc_strcat(trigtext[(i) as usize], c"!!!".as_ptr()) });
                    }
                }
                if ((unsafe {
                    TriggersClass::Ptr(
                        &raw mut (*Triggers_23_get_mut()),
                        i,
                    )
                }) == ((*this).CurTrigger))
                {
                    def_idx = i;
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggersClass::Count(
                    &raw mut (*Triggers_23_get_mut()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    ListClass::Add_Item(&raw mut triggerlist, (trigtext[(i) as usize]).cast_const())
                });
            }
            i.postfix_inc();
        }
        (unsafe { ListClass::Set_Selected_Index(&raw mut triggerlist, def_idx) });
        if ((unsafe {
            TriggersClass::Count(
                &raw mut (*Triggers_23_get_mut()),
            )
        }) == (0))
        {
            (*this).CurTrigger = std::ptr::null_mut();
        } else {
            if !(!((*this).CurTrigger).is_null()) {
                (*this).CurTrigger = (unsafe {
                    TriggersClass::Ptr(
                        &raw mut (*Triggers_23_get_mut()),
                        def_idx,
                    )
                });
            }
        }
        commands = (&raw mut triggerlist as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut editbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut newbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut deletebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe {
            ListClass::Set_Tabs(
                &raw mut triggerlist,
                (*tabs_126_get_mut()).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_124_D_DIALOG_X as i32),
                            (anon_124_D_DIALOG_Y as i32),
                            (anon_124_D_DIALOG_W as i32),
                            (anon_124_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_124_D_DIALOG_X as i32),
                            (anon_124_D_DIALOG_Y as i32),
                            (anon_124_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Triggers".as_ptr(),
                            (anon_124_D_DIALOG_CX as i32),
                            ((anon_124_D_DIALOG_Y as i32) + (anon_124_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Draw_All(&raw mut (*(commands as *mut GadgetClass))) });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_125_TRIGGER_LIST as i32) | (32768)) => {
                        def_idx = (unsafe { ListClass::Current_Index(&raw mut triggerlist) });
                        if ((def_idx)
                            < (unsafe {
                                TriggersClass::Count(
                                    &raw mut (*Triggers_23_get_mut()),
                                )
                            }))
                        {
                            (*this).CurTrigger = (unsafe {
                                TriggersClass::Ptr(
                                    &raw mut (*Triggers_23_get_mut()),
                                    def_idx,
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_125_BUTTON_EDIT as i32) | (32768)) => {
                        if !((*this).CurTrigger).is_null() {
                            process = false;
                            edit_trig = true;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_125_BUTTON_NEW as i32) | (32768)) => {
                        process = false;
                        new_trig = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_125_BUTTON_DELETE as i32) | (32768)) => {
                        process = false;
                        del_trig = true;
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_125_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_28_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggersClass::Count(
                    &raw mut (*Triggers_23_get_mut()),
                )
            }))
        {
            'for_body: {
                {
                    let mut __p = trigtext[(i) as usize];
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            cnc_malloc_usable_size(__p as *mut c_void)
                                / ::std::mem::size_of::<c_char>(),
                        )))
                    }
                };
            }
            i.postfix_inc();
        }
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
pub unsafe fn Edit_Trigger(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut i: i32 = 0_i32;
        let mut event_idx: i32 = 0_i32;
        let mut action_idx: TriggerClass_ActionType = (0 as c_char);
        let mut namebuf: [c_char; 5] = [(0 as c_char); 5];
        let mut databuf: [c_char; 10] = [(0 as c_char); 10];
        let mut house: i32 = 0_i32;
        let mut eventnames: [*const c_char; 5] = [std::ptr::null(); 5];
        let mut actionnames: [*const c_char; 6] = [std::ptr::null(); 6];
        let mut persistant: TriggerClass_PersistantType = (0 as c_char);
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut eventlist: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut eventlist, 
                (anon_129_EVENT_LIST as i32),
                (anon_128_D_EVENT_X as i32),
                (anon_128_D_EVENT_Y as i32),
                (anon_128_D_EVENT_W as i32),
                (anon_128_D_EVENT_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut actionlist: ListClass = std::mem::zeroed();
    ListClass::construct(&raw mut actionlist, 
                (anon_129_ACTION_LIST as i32),
                (anon_128_D_ACTION_X as i32),
                (anon_128_D_ACTION_Y as i32),
                (anon_128_D_ACTION_W as i32),
                (anon_128_D_ACTION_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut name_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut name_edt, 
                (anon_129_NAME_EDIT as i32),
                namebuf.as_mut_ptr(),
                5,
                (((8) | (16)) | (32)),
                (anon_128_D_NAME_X as i32),
                (anon_128_D_NAME_Y as i32),
                (anon_128_D_NAME_W as i32),
                (anon_128_D_NAME_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            );
        let mut data_edt: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut data_edt, 
                (anon_129_DATA_EDIT as i32),
                databuf.as_mut_ptr(),
                8,
                (((8) | (16)) | (32)),
                (anon_128_D_DATA_X as i32),
                (anon_128_D_DATA_Y as i32),
                (anon_128_D_DATA_W as i32),
                (anon_128_D_DATA_H as i32),
                (EditClass_EditType_ALPHANUMERIC as i32)
            );
        let mut teambtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut teambtn, 
                (anon_129_BUTTON_TEAM as i32),
                c"Team".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_TEAM_X as i32),
                (anon_128_D_TEAM_Y as i32),
                (anon_128_D_TEAM_W as i32),
                (anon_128_D_TEAM_H as i32)
            );
        let mut gdibtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut gdibtn, 
                (anon_129_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_GDI_X as i32),
                (anon_128_D_GDI_Y as i32),
                (anon_128_D_GDI_W as i32),
                (anon_128_D_GDI_H as i32)
            );
        let mut nodbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut nodbtn, 
                (anon_129_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_NOD_X as i32),
                (anon_128_D_NOD_Y as i32),
                (anon_128_D_NOD_W as i32),
                (anon_128_D_NOD_H as i32)
            );
        let mut neutralbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut neutralbtn, 
                (anon_129_BUTTON_NEUTRAL as i32),
                c"Neutral".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_NEU_X as i32),
                (anon_128_D_NEU_Y as i32),
                (anon_128_D_NEU_W as i32),
                (anon_128_D_NEU_H as i32)
            );
        let mut multi1btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi1btn, 
                (anon_129_BUTTON_MULTI1 as i32),
                c"M1".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI1_X as i32),
                (anon_128_D_MULTI1_Y as i32),
                (anon_128_D_MULTI1_W as i32),
                (anon_128_D_MULTI1_H as i32)
            );
        let mut multi2btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi2btn, 
                (anon_129_BUTTON_MULTI2 as i32),
                c"M2".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI2_X as i32),
                (anon_128_D_MULTI2_Y as i32),
                (anon_128_D_MULTI2_W as i32),
                (anon_128_D_MULTI2_H as i32)
            );
        let mut multi3btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi3btn, 
                (anon_129_BUTTON_MULTI3 as i32),
                c"M3".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI3_X as i32),
                (anon_128_D_MULTI3_Y as i32),
                (anon_128_D_MULTI3_W as i32),
                (anon_128_D_MULTI3_H as i32)
            );
        let mut multi4btn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut multi4btn, 
                (anon_129_BUTTON_MULTI4 as i32),
                c"M4".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_MULTI4_X as i32),
                (anon_128_D_MULTI4_Y as i32),
                (anon_128_D_MULTI4_W as i32),
                (anon_128_D_MULTI4_H as i32)
            );
        let mut volatilebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut volatilebtn, 
                (anon_129_BUTTON_VOLATILE as i32),
                c"Volatile".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_VOLATILE_X as i32),
                (anon_128_D_VOLATILE_Y as i32),
                (anon_128_D_VOLATILE_W as i32),
                (anon_128_D_VOLATILE_H as i32)
            );
        let mut persistbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut persistbtn, 
                (anon_129_BUTTON_PERSIST as i32),
                c"Persistant".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_PERSIST_X as i32),
                (anon_128_D_PERSIST_Y as i32),
                (anon_128_D_PERSIST_W as i32),
                (anon_128_D_PERSIST_H as i32)
            );
        let mut semipersistbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut semipersistbtn, 
                (anon_129_BUTTON_SEMIPERSIST as i32),
                c"SemiPersistant".as_ptr(),
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_SEMIPERSIST_X as i32),
                (anon_128_D_SEMIPERSIST_Y as i32),
                (anon_128_D_SEMIPERSIST_W as i32),
                (anon_128_D_SEMIPERSIST_H as i32)
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_129_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_OK_X as i32),
                (anon_128_D_OK_Y as i32),
                (anon_128_D_OK_W as i32),
                (anon_128_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_129_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_128_D_CANCEL_X as i32),
                (anon_128_D_CANCEL_Y as i32),
                (anon_128_D_CANCEL_W as i32),
                (anon_128_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
        });
        event_idx = (*(*this).CurTrigger).Event;
        if ((event_idx) == (anon_14_EVENT_NONE as i32)) {
            event_idx = (anon_14_EVENT_FIRST as i32);
        }
        action_idx = (*(*this).CurTrigger).Action;
        if ((action_idx as i32) == (TriggerClass_ActionType_ACTION_NONE as i32)) {
            action_idx = TriggerClass_ActionType_ACTION_FIRST;
        }
        (unsafe {
            cnc_strcpy(
                namebuf.as_mut_ptr(),
                (unsafe {
                    TriggerClass::Get_Name(&raw const (*((*this).CurTrigger).cast_const()))
                }),
            )
        });
        (unsafe { EditClass::Set_Text(&raw mut name_edt, (namebuf.as_mut_ptr()).cast_const(), 5) });
        if (unsafe { TriggerClass::Event_Need_Data(event_idx) }) {
            (unsafe {
                cnc_sprintf(
                    databuf.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([((*(*this).CurTrigger).Data).into()]),
                )
            });
            (unsafe {
                EditClass::Set_Text(&raw mut data_edt, (databuf.as_mut_ptr()).cast_const(), 8)
            });
        }
        house = (*(*this).CurTrigger).House;
        persistant = (*(*this).CurTrigger).IsPersistant;
        (unsafe { GadgetClass::Turn_Off(&raw mut volatilebtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut persistbtn as *mut GadgetClass) });
        (unsafe { GadgetClass::Turn_Off(&raw mut semipersistbtn as *mut GadgetClass) });
        'switch: {
            match { ((*(*this).CurTrigger).IsPersistant as i32) } {
                __v if __v == (TriggerClass_PersistantType_VOLATILE as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut volatilebtn as *mut GadgetClass) });
                    break 'switch;
                }
                __v if __v == (TriggerClass_PersistantType_SEMIPERSISTANT as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut semipersistbtn as *mut GadgetClass) });
                    break 'switch;
                }
                __v if __v == (TriggerClass_PersistantType_PERSISTANT as i32) => {
                    (unsafe { GadgetClass::Turn_On(&raw mut persistbtn as *mut GadgetClass) });
                    break 'switch;
                }
                _ => {}
            }
        };
        i = 0;
        'loop_: while ((i) < (anon_14_EVENT_COUNT as i32)) {
            'for_body: {
                eventnames[(i) as usize] = (unsafe { TriggerClass::Name_From_Event((i as i32)) });
                (unsafe { ListClass::Add_Item(&raw mut eventlist, eventnames[(i) as usize]) });
            }
            i.postfix_inc();
        }
        (unsafe { ListClass::Set_Selected_Index(&raw mut eventlist, event_idx) });
        i = 0;
        'loop_: while ((i) < (TriggerClass_ActionType_ACTION_COUNT as i32)) {
            'for_body: {
                actionnames[(i) as usize] =
                    (unsafe { TriggerClass::Name_From_Action(((i) as TriggerClass_ActionType)) });
                (unsafe { ListClass::Add_Item(&raw mut actionlist, actionnames[(i) as usize]) });
            }
            i.postfix_inc();
        }
        (unsafe { ListClass::Set_Selected_Index(&raw mut actionlist, (action_idx as i32)) });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_128_D_DIALOG_X as i32),
                            (anon_128_D_DIALOG_Y as i32),
                            (anon_128_D_DIALOG_W as i32),
                            (anon_128_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_128_D_DIALOG_X as i32),
                            (anon_128_D_DIALOG_Y as i32),
                            (anon_128_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Trigger Editor".as_ptr(),
                            (anon_128_D_DIALOG_CX as i32),
                            ((anon_128_D_DIALOG_Y as i32) + (anon_128_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Events".as_ptr(),
                            ((anon_128_D_EVENT_X as i32) + ((anon_128_D_EVENT_W as i32) / (2))),
                            ((anon_128_D_EVENT_Y as i32) - (anon_128_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Actions".as_ptr(),
                            ((anon_128_D_ACTION_X as i32) + ((anon_128_D_ACTION_W as i32) / (2))),
                            ((anon_128_D_ACTION_Y as i32) - (anon_128_D_TXT8_H as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Name".as_ptr(),
                            ((anon_128_D_NAME_X as i32) - (5)),
                            (anon_128_D_NAME_Y as i32),
                            21,
                            0,
                            ((((2) | (8)) | (16)) | (32)),
                        )
                    });
                    if ((event_idx) == (anon_14_EVENT_CREDITS as i32)) {
                        (unsafe {
                            Fancy_Text_Print(
                                c"Credits".as_ptr(),
                                ((anon_128_D_DATA_X as i32) - (5)),
                                (anon_128_D_DATA_Y as i32),
                                21,
                                0,
                                ((((2) | (8)) | (16)) | (32)),
                            )
                        });
                    } else {
                        if ((event_idx) == (anon_14_EVENT_TIME as i32)) {
                            (unsafe {
                                Fancy_Text_Print(
                                    c"1/10 Min".as_ptr(),
                                    ((anon_128_D_DATA_X as i32) - (5)),
                                    (anon_128_D_DATA_Y as i32),
                                    21,
                                    0,
                                    ((((2) | (8)) | (16)) | (32)),
                                )
                            });
                        }
                    }
                    if (unsafe { TriggerClass::Action_Need_Team(action_idx) }) {
                        if !((*(*this).CurTrigger).Team).is_null() {
                            (unsafe {
                                Fancy_Text_Print(
                                    ((*(*(*this).CurTrigger).Team).IniName.as_mut_ptr())
                                        .cast_const(),
                                    (((anon_128_D_TEAM_X as i32) + (anon_128_D_TEAM_W as i32))
                                        + (5)),
                                    (anon_128_D_TEAM_Y as i32),
                                    21,
                                    0,
                                    (((8) | (16)) | (32)),
                                )
                            });
                        } else {
                            (unsafe {
                                Fancy_Text_Print(
                                    c"!!!".as_ptr(),
                                    (((anon_128_D_TEAM_X as i32) + (anon_128_D_TEAM_W as i32))
                                        + (5)),
                                    (anon_128_D_TEAM_Y as i32),
                                    21,
                                    0,
                                    (((8) | (16)) | (32)),
                                )
                            });
                        }
                    }
                }
                (unsafe { GadgetClass::Zap(&raw mut eventlist as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut actionlist as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut name_edt as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut data_edt as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut teambtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut gdibtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut nodbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut neutralbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut volatilebtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut persistbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut semipersistbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut okbtn as *mut GadgetClass) });
                (unsafe { GadgetClass::Zap(&raw mut cancelbtn as *mut GadgetClass) });
                commands = (&raw mut okbtn as *mut ControlClass);
                (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut eventlist as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut actionlist as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut name_edt as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut volatilebtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut persistbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                (unsafe { GadgetClass::Add_Tail(&raw mut semipersistbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                if (unsafe { TriggerClass::Event_Need_Data(event_idx) }) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut data_edt as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                    (unsafe {
                        cnc_sprintf(
                            databuf.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*this).CurTrigger).Data).into()]),
                        )
                    });
                    (unsafe {
                        EditClass::Set_Text(
                            &raw mut data_edt,
                            (databuf.as_mut_ptr()).cast_const(),
                            8,
                        )
                    });
                }
                if (unsafe { TriggerClass::Event_Need_House(event_idx) }) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut neutralbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                    (unsafe {
                        MapEditClass::Set_House_Buttons(
                            this,
                            house,
                            (commands as *mut GadgetClass),
                            (anon_129_BUTTON_GDI as i32),
                        )
                    });
                }
                if (unsafe { TriggerClass::Action_Need_Team(action_idx) }) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut teambtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*(commands as *mut GadgetClass))) });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_129_EVENT_LIST as i32) | (32768)) => {
                        if ((unsafe { ListClass::Current_Index(&raw mut eventlist) })
                            != (event_idx))
                        {
                            event_idx = (unsafe { ListClass::Current_Index(&raw mut eventlist) });
                            databuf[(0) as usize] = (0 as c_char);
                            (*(*this).CurTrigger).Data = 0_i64;
                            if !(unsafe { TriggerClass::Event_Need_House(event_idx) }) {
                                (*(*this).CurTrigger).House = (anon_10_HOUSE_NONE as i32);
                            }
                            display = RedrawType_REDRAW_ALL;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_129_ACTION_LIST as i32) | (32768)) => {
                        if ((unsafe { ListClass::Current_Index(&raw mut actionlist) })
                            != (action_idx as i32))
                        {
                            action_idx = ((unsafe { ListClass::Current_Index(&raw mut actionlist) })
                                as TriggerClass_ActionType);
                            display = RedrawType_REDRAW_ALL;
                        }
                        break 'switch;
                    }
                    __v if __v == ((anon_129_NAME_EDIT as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_129_DATA_EDIT as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_GDI as i32) | (32768))
                        || __v == ((anon_129_BUTTON_NOD as i32) | (32768))
                        || __v == ((anon_129_BUTTON_NEUTRAL as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI1 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI2 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI3 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI4 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI5 as i32) | (32768))
                        || __v == ((anon_129_BUTTON_MULTI6 as i32) | (32768)) =>
                    {
                        house = ((((input) & (!32768)) - (anon_129_BUTTON_GDI as i32)) as i32);
                        (unsafe {
                            MapEditClass::Set_House_Buttons(
                                this,
                                house,
                            (commands as *mut GadgetClass),
                                (anon_129_BUTTON_GDI as i32),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_TEAM as i32) | (32768)) => {
                        (unsafe { MapEditClass::Handle_Teams(this, c"Select a Team".as_ptr()) });
                        if !((*this).CurTeam).is_null() {
                            (*(*this).CurTrigger).Team = (*this).CurTeam;
                        }
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HiddenPage_28_get_mut()),
                            )
                        });
                        (unsafe { Flag_To_Redraw(true) });
                        (unsafe { MouseClass::Render(this as *mut MouseClass) });
                        display = RedrawType_REDRAW_ALL;
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_VOLATILE as i32) | (32768)) => {
                        persistant = TriggerClass_PersistantType_VOLATILE;
                        (unsafe { GadgetClass::Turn_On(&raw mut volatilebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut persistbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut semipersistbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_PERSIST as i32) | (32768)) => {
                        persistant = TriggerClass_PersistantType_PERSISTANT;
                        (unsafe { GadgetClass::Turn_Off(&raw mut volatilebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut persistbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut semipersistbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == ((anon_129_BUTTON_SEMIPERSIST as i32) | (32768)) => {
                        persistant = TriggerClass_PersistantType_SEMIPERSISTANT;
                        (unsafe { GadgetClass::Turn_Off(&raw mut volatilebtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_Off(&raw mut persistbtn as *mut GadgetClass) });
                        (unsafe { GadgetClass::Turn_On(&raw mut semipersistbtn as *mut GadgetClass) });
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_129_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_129_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        if !(cancel) {
            event_idx = (unsafe { ListClass::Current_Index(&raw mut eventlist) });
            action_idx = ((unsafe { ListClass::Current_Index(&raw mut actionlist) })
                as TriggerClass_ActionType);
            (*(*this).CurTrigger).Event = event_idx;
            (*(*this).CurTrigger).Action = action_idx;
            if ((cnc_strlen((namebuf.as_mut_ptr()).cast_const())) == (0_usize)) {
                (unsafe {
                    TriggerClass::Set_Name(&raw mut (*(*this).CurTrigger), c"____".as_ptr())
                });
            } else {
                (unsafe {
                    TriggerClass::Set_Name(
                        &raw mut (*(*this).CurTrigger),
                        (namebuf.as_mut_ptr()).cast_const(),
                    )
                });
            }
            if (unsafe { TriggerClass::Event_Need_Data(event_idx) }) {
                (*(*this).CurTrigger).Data =
                    (unsafe { atol_122((databuf.as_mut_ptr()).cast_const()) });
            }
            if (unsafe { TriggerClass::Event_Need_House(event_idx) }) {
                (*(*this).CurTrigger).House = house;
            } else {
                (*(*this).CurTrigger).House = (anon_10_HOUSE_NONE as i32);
            }
            (*(*this).CurTrigger).IsPersistant = persistant;
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_28_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Import_Triggers(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut trignames: DynamicVectorClass_char_ptr_ = std::mem::zeroed();
        let mut inibuf: *mut c_char = std::ptr::null_mut();
        let mut file: CCFileClass = std::mem::zeroed();
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut trigger: *mut TriggerClass = std::ptr::null_mut();
        let mut item: *mut c_char = std::ptr::null_mut();
        let mut eventptr: *mut c_char = std::ptr::null_mut();
        let mut actionptr: *mut c_char = std::ptr::null_mut();
        let mut houseptr: *mut c_char = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut triggerlist: CheckListClass = std::mem::zeroed();
    CheckListClass::construct(&raw mut triggerlist, 
                (anon_132_TRIGGER_LIST as i32),
                (anon_131_D_LIST_X as i32),
                (anon_131_D_LIST_Y as i32),
                (anon_131_D_LIST_W as i32),
                (anon_131_D_LIST_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_132_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_131_D_OK_X as i32),
                (anon_131_D_OK_Y as i32),
                (anon_131_D_OK_W as i32),
                (anon_131_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_132_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_131_D_CANCEL_X as i32),
                (anon_131_D_CANCEL_Y as i32),
                (anon_131_D_CANCEL_W as i32),
                (anon_131_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
        });
        inibuf = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..30000_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        {
            let mut __tmp_0 = { (inibuf as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..30000_usize {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_0
        };
        (unsafe { CCFileClass::Set_Name(&raw mut file, c"MASTER.INI".as_ptr()) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            (unsafe { CCFileClass::Close(&raw mut file) });
            {
                let mut __p = inibuf;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            return (-1_i32);
        } else {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (inibuf as *mut c_void),
                    ((30000) - (1)),
                )
            });
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        len = (((cnc_strlen((inibuf).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = inibuf.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString(
                (unsafe { TriggerClass::INI_Name() }),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((30000) - (len)),
                (inibuf).cast_const(),
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                let _out: *mut c_char = buf.as_mut_ptr();
                let _size: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString(
                    (unsafe { TriggerClass::INI_Name() }),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _out,
                    _size,
                    (inibuf).cast_const(),
                )
            });
            item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..60_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            eventptr = (unsafe { strtok_133(buf.as_mut_ptr(), c",".as_ptr()) });
            actionptr = (unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) });
            (unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) });
            houseptr = (unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) });
            (unsafe {
                cnc_sprintf(
                    item,
                    c" %s\t%s\t%s\t".as_ptr(),
                    Box::new([CrtArg::Str((tbuffer)), CrtArg::Str((eventptr)), CrtArg::Str((actionptr))]),
                )
            });
            if (unsafe {
                TriggerClass::Event_Need_House(
                    (unsafe { TriggerClass::Event_From_Name((eventptr).cast_const()) }),
                )
            }) {
                let mut house: i32 =
                    (unsafe { HouseTypeClass::From_Name((houseptr).cast_const()) });
                if ((house) != (anon_10_HOUSE_NONE as i32)) {
                    (unsafe {
                        cnc_strcat(
                            item,
                            (*(unsafe { HouseTypeClass::As_Reference(house) }))
                                .Suffix
                                .as_ptr(),
                        )
                    });
                } else {
                    (unsafe { cnc_strcat(item, c"!!!".as_ptr()) });
                }
            } else {
                (unsafe { cnc_strcat(item, c"   ".as_ptr()) });
            }
            (unsafe { CheckListClass::Add_Item(&raw mut triggerlist, (item).cast_const()) });
            (unsafe { DynamicVectorClass_char_ptr_::Add(&raw mut trignames, tbuffer) });
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        commands = (&raw mut triggerlist as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe {
            CheckListClass::Set_Tabs(
                &raw mut triggerlist,
                (*tabs_133_get_mut()).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_131_D_DIALOG_X as i32),
                            (anon_131_D_DIALOG_Y as i32),
                            (anon_131_D_DIALOG_W as i32),
                            (anon_131_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_131_D_DIALOG_X as i32),
                            (anon_131_D_DIALOG_Y as i32),
                            (anon_131_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Import Triggers".as_ptr(),
                            (anon_131_D_DIALOG_CX as i32),
                            ((anon_131_D_DIALOG_Y as i32) + (anon_131_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*(commands as *mut GadgetClass))) });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_132_TRIGGER_LIST as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_132_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_132_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_28_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if !(cancel) {
            tbuffer = inibuf.offset((len) as isize);
            i = 0;
            'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
                if (unsafe { CheckListClass::Is_Checked(&raw mut triggerlist, i) }) {
                    (unsafe {
                        let _out: *mut c_char = buf.as_mut_ptr();
                        let _size: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                            .wrapping_sub(1_usize))
                            as i32);
                        WWGetPrivateProfileString(
                            (unsafe { TriggerClass::INI_Name() }),
                            (tbuffer).cast_const(),
                            std::ptr::null(),
                            _out,
                            _size,
                            (inibuf).cast_const(),
                        )
                    });
                    trigger = {
                        let mut __p: *mut TriggerClass =
                            (TriggerClass::operator_new(::std::mem::size_of::<TriggerClass>())
                                as *mut TriggerClass);
                        __p
                    };
                    (unsafe {
                        TriggerClass::Fill_In(&raw mut (*trigger), tbuffer, buf.as_mut_ptr())
                    });
                    if (((*trigger).House) != (anon_10_HOUSE_NONE as i32)) {
                        (unsafe {
                            let _item: *mut TriggerClass = trigger;
                            DynamicVectorClass_TriggerClass_ptr_::Add(
                                &raw mut (*HouseTriggers_24_get_mut())[((*trigger).House) as usize],
                                _item,
                            )
                        });
                    }
                }
                tbuffer = (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
                i.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_char_ptr_::Clear(&raw mut trignames) });
        'loop_: while ((unsafe { CheckListClass::Count(&raw mut triggerlist) }) != 0) {
            item = ((unsafe { CheckListClass::Get_Item(&raw mut triggerlist, 0) })
                as *mut c_char);
            (unsafe { CheckListClass::Remove_Item(&raw mut triggerlist, (item).cast_const()) });
            {
                let mut __p = item;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
        }
        {
            let mut __p = inibuf;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };
        if cancel {
            return (-1_i32);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Import_Teams(this: *mut Self) -> i32 {
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut input: i32 = 0_i32;
        let mut cancel: bool = false;
        let mut teamnames: DynamicVectorClass_char_ptr_ = std::mem::zeroed();
        let mut inibuf: *mut c_char = std::ptr::null_mut();
        let mut file: CCFileClass = std::mem::zeroed();
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut item: *mut c_char = std::ptr::null_mut();
        let mut houseptr: *mut c_char = std::ptr::null_mut();
        let mut classptr: *mut c_char = std::ptr::null_mut();
        let mut numclasses: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut teamlist: CheckListClass = std::mem::zeroed();
    CheckListClass::construct(&raw mut teamlist, 
                (anon_136_TEAM_LIST as i32),
                (anon_135_D_LIST_X as i32),
                (anon_135_D_LIST_Y as i32),
                (anon_135_D_LIST_W as i32),
                (anon_135_D_LIST_H as i32),
                (((8) | (16)) | (32)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            );
        let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_136_BUTTON_OK as i32),
                100,
                ((((1) | (8)) | (16)) | (32)),
                (anon_135_D_OK_X as i32),
                (anon_135_D_OK_Y as i32),
                (anon_135_D_OK_W as i32),
                (anon_135_D_OK_H as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_136_BUTTON_CANCEL as i32),
                101,
                ((((1) | (8)) | (16)) | (32)),
                (anon_135_D_CANCEL_X as i32),
                (anon_135_D_CANCEL_Y as i32),
                (anon_135_D_CANCEL_W as i32),
                (anon_135_D_CANCEL_H as i32)
            );
        (unsafe {
            Set_Logic_Page((*SeenBuff_30_get_mut()))
        });
        inibuf = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..30000_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        {
            let mut __tmp_1 = { (inibuf as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..30000_usize {
                *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
            }
            __tmp_1
        };
        (unsafe { CCFileClass::Set_Name(&raw mut file, c"MASTER.INI".as_ptr()) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            (unsafe { CCFileClass::Close(&raw mut file) });
            {
                let mut __p = inibuf;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            return (-1_i32);
        } else {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file,
                    (inibuf as *mut c_void),
                    ((30000) - (1)),
                )
            });
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        len = (((cnc_strlen((inibuf).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = inibuf.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString(
                (unsafe { TeamTypeClass::INI_Name() }),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((30000) - (len)),
                (inibuf).cast_const(),
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            (unsafe {
                let _out: *mut c_char = buf.as_mut_ptr();
                let _size: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString(
                    (unsafe { TeamTypeClass::INI_Name() }),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _out,
                    _size,
                    (inibuf).cast_const(),
                )
            });
            item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..60_usize).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            houseptr = (unsafe { strtok_133(buf.as_mut_ptr(), c",".as_ptr()) });
            i = 0;
            'loop__9: while ((i) < (9)) {
                'for_body: {
                    (unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) });
                }
                i.postfix_inc();
            }
            numclasses = (unsafe {
                cnc_atoi((unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            });
            (unsafe { cnc_sprintf(item, c" %s\t".as_ptr(), Box::new([CrtArg::Str((tbuffer))])) });
            let mut house: i32 = (unsafe { HouseTypeClass::From_Name((houseptr).cast_const()) });
            if ((house) != (anon_10_HOUSE_NONE as i32)) {
                (unsafe {
                    cnc_strcat(
                        item,
                        (*(unsafe { HouseTypeClass::As_Reference(house) }))
                            .Suffix
                            .as_ptr(),
                    )
                });
            } else {
                (unsafe { cnc_strcat(item, c"!!!".as_ptr()) });
            }
            (unsafe { cnc_strcat(item, c"\t".as_ptr()) });
            classptr = (unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) });
            i = 0;
            'loop__10: while ((i) < (numclasses)) {
                'for_body: {
                    if (((cnc_strlen((item).cast_const()))
                        .wrapping_add(cnc_strlen((classptr).cast_const())))
                        < (60_usize))
                    {
                        (unsafe { cnc_strcat(item, (classptr).cast_const()) });
                        classptr = (unsafe { strtok_133(std::ptr::null_mut(), c",".as_ptr()) });
                    } else {
                        break 'loop__10;
                    }
                }
                i.postfix_inc();
            }
            (unsafe { CheckListClass::Add_Item(&raw mut teamlist, (item).cast_const()) });
            (unsafe { DynamicVectorClass_char_ptr_::Add(&raw mut teamnames, tbuffer) });
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        commands = (&raw mut teamlist as *mut ControlClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut okbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn as *mut GadgetClass, &mut (*(commands as *mut GadgetClass))) });
        (unsafe {
            CheckListClass::Set_Tabs(
                &raw mut teamlist,
                (*tabs_137_get_mut()).as_mut_ptr(),
            )
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_26_get_mut()).SurfacesRestored {
                (*AllSurfaces_26_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back() });
            if (display != 0) {
                (unsafe { Hide_Mouse() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box(
                            (anon_135_D_DIALOG_X as i32),
                            (anon_135_D_DIALOG_Y as i32),
                            (anon_135_D_DIALOG_W as i32),
                            (anon_135_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption(
                            0,
                            (anon_135_D_DIALOG_X as i32),
                            (anon_135_D_DIALOG_Y as i32),
                            (anon_135_D_DIALOG_W as i32),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print(
                            c"Import Teams".as_ptr(),
                            (anon_135_D_DIALOG_CX as i32),
                            ((anon_135_D_DIALOG_Y as i32) + (anon_135_D_MARGIN as i32)),
                            21,
                            0,
                            ((((1) | (8)) | (16)) | (32)),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*(commands as *mut GadgetClass))) });
                }
                (unsafe { Show_Mouse() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*(commands as *mut GadgetClass))) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_136_TEAM_LIST as i32) | (32768)) => {
                        break 'switch;
                    }
                    __v if __v == (13) || __v == ((anon_136_BUTTON_OK as i32) | (32768)) => {
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_136_BUTTON_CANCEL as i32) | (32768)) => {
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_28_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if !(cancel) {
            tbuffer = inibuf.offset((len) as isize);
            i = 0;
            'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
                if (unsafe { CheckListClass::Is_Checked(&raw mut teamlist, i) }) {
                    (unsafe {
                        let _out: *mut c_char = buf.as_mut_ptr();
                        let _size: i32 = (((::std::mem::size_of::<[c_char; 128]>() as usize)
                            .wrapping_sub(1_usize))
                            as i32);
                        WWGetPrivateProfileString(
                            (unsafe { TeamTypeClass::INI_Name() }),
                            (tbuffer).cast_const(),
                            std::ptr::null(),
                            _out,
                            _size,
                            (inibuf).cast_const(),
                        )
                    });
                    team = {
                        let mut __p: *mut TeamTypeClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        
                        __p
                    };
                    (unsafe {
                        TeamTypeClass::Fill_In(&raw mut (*team), tbuffer, buf.as_mut_ptr())
                    });
                }
                tbuffer = (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
                i.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_char_ptr_::Clear(&raw mut teamnames) });
        'loop_: while ((unsafe { CheckListClass::Count(&raw mut teamlist) }) != 0) {
            item =
                ((unsafe { CheckListClass::Get_Item(&raw mut teamlist, 0) }) as *mut c_char);
            (unsafe { CheckListClass::Remove_Item(&raw mut teamlist, (item).cast_const()) });
            {
                let mut __p = item;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
        }
        {
            let mut __p = inibuf;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };
        if cancel {
            return (-1_i32);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
}

impl CCFileClass {
pub unsafe fn Set_Name(this: *mut Self, mut name: *const c_char) -> *const c_char {
        (*record_20_get_mut()).LastFileNameHash =
            (unsafe { hash_cstr(name) });
        (unsafe {
            cnc_sprintf((*this).NameBuf.as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                }))]))
        });
        return ((*this).NameBuf.as_mut_ptr()).cast_const();
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (((*record_20_get_mut()).FileAvailableResult)
            != (0));
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        (*record_20_get_mut())
            .FileReadCalls
            .postfix_inc();
        if (!(!(buffer).is_null())) || ((size) <= (0)) {
            return 0;
        }
        (unsafe {
            cnc_sprintf((buffer as *mut c_char) as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str(((*IniText_50_get_mut()).as_mut_ptr()))]))
        });
        return ((cnc_strlen(
            ((*IniText_50_get_mut()).as_mut_ptr())
                .cast_const(),
        )) as i32);
    }
pub unsafe fn Close(this: *mut Self) {
        (*record_20_get_mut())
            .FileCloseCalls
            .postfix_inc();
    }
}

pub unsafe fn td_fopen(
    mut name: *const c_char,
    mut mode: *const c_char,
) -> *mut TDFileTag {
    (*record_20_get_mut())
        .FopenCalls
        .postfix_inc();
    (*record_20_get_mut()).LastFileNameHash =
        (unsafe { hash_cstr(name) });
    return if ((*record_20_get_mut()).FopenResult != 0) {
        ((&raw mut (*FileInstance_51_get_mut())
            as *mut TDFileTag) as *mut TDFileTag)
    } else {
        std::ptr::null_mut()
    };
}
pub unsafe fn td_fclose(mut fp: *mut TDFileTag) -> i32 {
    (*record_20_get_mut())
        .FcloseCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn WWGetPrivateProfileString(
    mut section: *const c_char,
    mut key: *const c_char,
    mut def: *const c_char,
    mut out: *mut c_char,
    mut size: i32,
    mut inibuf: *const c_char,
) -> i32 {
    (*record_20_get_mut())
        .IniGetStringCalls
        .postfix_inc();
    if ((!(!(out).is_null())) || ((size) <= (0))) || (!(!(inibuf).is_null())) {
        return 0;
    }
    (*out.offset((0) as isize)) = ('\0' as c_char);
    if !(!(section).is_null()) {
        section = c"".as_ptr();
    }
    let mut p: *const c_char = inibuf;
    let mut secbuf: [c_char; 128] = [(0 as c_char); 128];
    (unsafe {
        cnc_sprintf(secbuf.as_mut_ptr() as *mut c_char, c"[%s]".as_ptr(), Box::new([CrtArg::Str((section))]))
    });
    let mut sec: *const c_char =
        (cnc_strstr(p, (secbuf.as_mut_ptr()).cast_const()) as *const c_char);
    if !(!(sec).is_null()) {
        if !(def).is_null() {
            (unsafe {
                cnc_sprintf(out as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((def))]))
            });
        }
        return ((cnc_strlen((out).cast_const())) as i32);
    }
    p = sec.offset((cnc_strlen((secbuf.as_mut_ptr()).cast_const())) as isize);
    if !(!(key).is_null()) {
        let mut written: i32 = 0;
        'loop_: while ((*p) != 0) {
            let mut line_end: *const c_char =
                (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
            if !(!(line_end).is_null()) {
                line_end = p.offset((cnc_strlen(p)) as isize);
            }
            let mut eq: *const c_char = std::ptr::null();
            {
                let mut q: *const c_char = p;
                'loop__11: while ((q) < (line_end)) {
                    'for_body: {
                        if (((*q) as i32) == (('=' as c_char) as i32)) {
                            eq = q;
                            break 'loop__11;
                        }
                    }
                    q.postfix_inc();
                }
            }
            if !(eq).is_null() {
                let mut ks: *const c_char = p;
                'loop__12: while ((ks) < (eq))
                    && (((((*ks) as i32) == ((' ' as c_char) as i32))
                        || (((*ks) as i32) == (('\t' as c_char) as i32)))
                        || (((*ks) as i32) == (('\r' as c_char) as i32)))
                {
                    ks.postfix_inc();
                }
                let mut ke: *const c_char = eq;
                'loop__13: while ((ke) > (ks))
                    && (((((*ke.offset((-1_i32) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                        || (((*ke.offset((-1_i32) as isize)) as i32)
                            == (('\r' as c_char) as i32)))
                {
                    ke.postfix_dec();
                }
                let mut klen: i32 = ((((ke as usize - ks as usize)
                    / ::std::mem::size_of::<c_char>())
                    as i64) as i32);
                if ((((written) + (klen)) + (1)) < (size)) {
                    {
                        let mut __tmp_0 =
                            { (out.offset((written) as isize) as *mut c_void) };
                        let mut __tmp_1 = { (ks as *const c_void) };
                        let mut __tmp_2 = { (klen as usize) };
                        if __tmp_2 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                        }
                        __tmp_0
                    };
                    written += klen;
                    (*out.offset((written.postfix_inc()) as isize)) = ('\0' as c_char);
                }
            }
            if (((*line_end) as i32) == (('\n' as c_char) as i32)) {
                p = line_end.offset((1) as isize);
                if (((*p) as i32) == (('[' as c_char) as i32)) {
                    break;
                }
            } else {
                break;
            }
        }
        if ((written) < (size)) {
            (*out.offset((written) as isize)) = ('\0' as c_char);
        }
        return written;
    }
    'loop_: while ((*p) != 0) {
        let mut line_end: *const c_char =
            (cnc_strchr(p, (('\n' as c_char) as i32)) as *const c_char);
        if !(!(line_end).is_null()) {
            line_end = p.offset((cnc_strlen(p)) as isize);
        }
        if ((p) < (line_end)) && (((*p) as i32) == (('[' as c_char) as i32)) {
            break;
        }
        let mut eq: *const c_char = std::ptr::null();
        {
            let mut q: *const c_char = p;
            'loop__14: while ((q) < (line_end)) {
                'for_body: {
                    if (((*q) as i32) == (('=' as c_char) as i32)) {
                        eq = q;
                        break 'loop__14;
                    }
                }
                q.postfix_inc();
            }
        }
        if !(eq).is_null() {
            let mut ks: *const c_char = p;
            'loop__15: while ((ks) < (eq))
                && (((((*ks) as i32) == ((' ' as c_char) as i32))
                    || (((*ks) as i32) == (('\t' as c_char) as i32)))
                    || (((*ks) as i32) == (('\r' as c_char) as i32)))
            {
                ks.postfix_inc();
            }
            let mut ke: *const c_char = eq;
            'loop__16: while ((ke) > (ks))
                && (((((*ke.offset((-1_i32) as isize)) as i32) == ((' ' as c_char) as i32))
                    || (((*ke.offset((-1_i32) as isize)) as i32)
                        == (('\t' as c_char) as i32)))
                    || (((*ke.offset((-1_i32) as isize)) as i32)
                        == (('\r' as c_char) as i32)))
            {
                ke.postfix_dec();
            }
            let mut klen: i32 = ((((ke as usize - ks as usize)
                / ::std::mem::size_of::<c_char>()) as i64)
                as i32);
            if (((cnc_strlen(key)) as i32) == (klen))
                && ((cnc_strncmp(ks, key, (klen as usize))) == (0))
            {
                let mut vs: *const c_char = eq.offset((1) as isize);
                'loop__17: while ((vs) < (line_end))
                    && ((((*vs) as i32) == ((' ' as c_char) as i32))
                        || (((*vs) as i32) == (('\t' as c_char) as i32)))
                {
                    vs.postfix_inc();
                }
                let mut ve: *const c_char = line_end;
                'loop__18: while ((ve) > (vs))
                    && (((((*ve.offset((-1_i32) as isize)) as i32)
                        == ((' ' as c_char) as i32))
                        || (((*ve.offset((-1_i32) as isize)) as i32)
                            == (('\t' as c_char) as i32)))
                        || (((*ve.offset((-1_i32) as isize)) as i32)
                            == (('\r' as c_char) as i32)))
                {
                    ve.postfix_dec();
                }
                let mut vlen: i32 = ((((ve as usize - vs as usize)
                    / ::std::mem::size_of::<c_char>())
                    as i64) as i32);
                if ((vlen) >= (size)) {
                    vlen = ((size) - (1));
                }
                {
                    let mut __tmp_3 = { (out as *mut c_void) };
                    let mut __tmp_4 = { (vs as *const c_void) };
                    let mut __tmp_5 = { (vlen as usize) };
                    if __tmp_5 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                    }
                    __tmp_3
                };
                (*out.offset((vlen) as isize)) = ('\0' as c_char);
                return vlen;
            }
        }
        if (((*line_end) as i32) == (('\n' as c_char) as i32)) {
            p = line_end.offset((1) as isize);
        } else {
            break;
        }
    }
    if !(def).is_null() {
        (unsafe {
            cnc_sprintf(out as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((def))]))
        });
    }
    return ((cnc_strlen((out).cast_const())) as i32);
}
pub unsafe fn CNC_MAPEDDLG_TD_Record_Get() -> *mut MapeddlgTdStubRecord {
    return (&raw mut (*record_20_get_mut())
        as *mut MapeddlgTdStubRecord);
}
pub unsafe fn CNC_MAPEDDLG_TD_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_20_get_mut())
            as *mut MapeddlgTdStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeddlgTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_20_get_mut())
            as *mut MapeddlgTdStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTypeTable_19_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTypeTable_19_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HousePtrs_21_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HousePtrs_21_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_39_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_39_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TriggerTable_40_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TriggerTable_40_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TeamTable_41_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TeamTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TeamTable_41_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*ObjectTable_42_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ObjectTable_42_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TerrainTable_43_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TerrainClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TerrainTable_43_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TerrainTypeTable_44_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TerrainTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TerrainTypeTable_44_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TemplateTable_45_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TemplateTable_45_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*CellTable_25_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTable_25_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_46_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_46_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTriggers_24_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[DynamicVectorClass_TriggerClass_ptr_; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTriggers_24_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*IniText_50_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 8192]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*IniText_50_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*HouseTable_39_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*HouseTypeTable_19_get_mut())[(i) as usize]
                    .House = (((i) - (1)) as i32);
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TriggerTable_40_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*TeamTable_41_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*ObjectTable_42_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*TerrainTable_43_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*CellTable_25_get_mut())[(i) as usize]
                    .TType = -1_i32;
                (*CellTable_25_get_mut())[(i) as usize]
                    .TIcon = 0;
                (*CellTable_25_get_mut())[(i) as usize]
                    .IsWaypoint = 0;
                (*CellTable_25_get_mut())[(i) as usize]
                    .LandTypeVal = 0;
                (*CellTable_25_get_mut())[(i) as usize]
                    .Occupier = std::ptr::null_mut();
                (*CellTable_25_get_mut())[(i) as usize]
                    .Terrain = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (LandTypeEnum_LAND_COUNT as i32)) {
            'for_body: {
                (*Ground_15_get_mut())[(i) as usize].Color =
                    ((10) + (i));
            }
            i.postfix_inc();
        }
    }
    (*PlayerPtr_22_get_mut()) = std::ptr::null_mut();
    (*Triggers_23_get_mut()).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*Triggers_23_get_mut()).Items[(i) as usize] =
                    std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*Theater_12_get_mut()) =
        (anon_11_THEATER_TEMPERATE as i32);
    (*BuildLevel_16_get_mut()) = 0;
    (*MPlayerLocalID_17_get_mut()) = 0;
    (*MPlayerCount_18_get_mut()) = 0;
    (*ScenarioInit_32_get_mut()) = 0;
    (*MapCellX_33_get_mut()) = 0;
    (*MapCellY_34_get_mut()) = 0;
    (*MapCellWidth_35_get_mut()) = 32;
    (*MapCellHeight_36_get_mut()) = 32;
    (*AllSurfaces_26_get_mut()).SurfacesRestored = false;
    (*Base_37_get_mut()).House = (anon_10_HOUSE_NONE as i32);
    (*record_20_get_mut()).ReadIniResult = 1;
    (*record_20_get_mut()).FileAvailableResult = 1;
    (*record_20_get_mut()).ListIndexOverride = -1_i32;
    (*record_20_get_mut()).CheckedMaskOverride = -1_i32;
    (*record_20_get_mut()).EventNeedObjectMask = 2147483647;
}
pub unsafe fn CNC_MAPEDDLG_TD_NewTriggerFails_Set(mut value: i32) {
    (*record_20_get_mut()).NewTriggerFails = value;
}
pub unsafe fn CNC_MAPEDDLG_TD_FillIn_Set(mut house: i32, mut event: i32, mut action: i32) {
    (*record_20_get_mut()).FillInHouse = house;
    (*record_20_get_mut()).FillInEvent = event;
    (*record_20_get_mut()).FillInAction = action;
}
pub unsafe fn CNC_MAPEDDLG_TD_NeedMask_Set(mut which: i32, mut mask: i32) {
    if ((which) == (0)) {
        (*record_20_get_mut()).EventNeedDataMask = mask;
    } else if ((which) == (1)) {
        (*record_20_get_mut()).EventNeedHouseMask = mask;
    } else if ((which) == (2)) {
        (*record_20_get_mut()).EventNeedObjectMask = mask;
    } else if ((which) == (3)) {
        (*record_20_get_mut()).ActionNeedTeamMask = mask;
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Input_Set(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (32)) {
        (*record_20_get_mut()).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*record_20_get_mut()).InputSeqLen))
        {
            (*record_20_get_mut()).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Input_Clear() {
    (*record_20_get_mut()).InputSeqLen = 0;
    (*record_20_get_mut()).InputPos = 0;
}
pub unsafe fn CNC_MAPEDDLG_TD_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_46_get_mut()).MouseQX = x;
    (*KeyboardInstance_46_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDDLG_TD_MessageBox_Set(mut result: i32) {
    (*record_20_get_mut()).MessageBoxResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_ReadIni_Set(mut result: i32) {
    (*record_20_get_mut()).ReadIniResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_ListIndex_Set(mut value: i32) {
    (*record_20_get_mut()).ListIndexOverride = value;
}
pub unsafe fn CNC_MAPEDDLG_TD_Scen_Set(mut field: i32, mut value: i64) {}
pub unsafe fn CNC_MAPEDDLG_TD_ScenName_Set(mut name: *const c_char) {}
pub unsafe fn CNC_MAPEDDLG_TD_House_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut h: *mut HouseClass =
        (&mut (*HouseTable_39_get_mut())[(idx) as usize]
            as *mut HouseClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*h).Class =
                    (&mut (*HouseTypeTable_19_get_mut())
                        [((value) + (1_i64)) as usize] as *mut HouseTypeClass)
                        .cast_const();
                break 'switch;
            }
            __v if __v == 1 => {
                (*h).IsHuman = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 2 => {
                (*h).Credits = value;
                break 'switch;
            }
            __v if __v == 3 => {
                (*h).Edge = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    (*HousePtrs_21_get_mut())[(idx) as usize] = h;
}
pub unsafe fn CNC_MAPEDDLG_TD_HouseName_Set(mut idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            cnc_sprintf((*HouseTypeTable_19_get_mut())[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Trigger_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TriggerClass =
        (&mut (*TriggerTable_40_get_mut())[(idx) as usize]
            as *mut TriggerClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*t).Event = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*t).Action = ((value) as TriggerClass_ActionType);
                break 'switch;
            }
            __v if __v == 2 => {
                (*t).Data = value;
                break 'switch;
            }
            __v if __v == 3 => {
                (*t).House = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*t).Team = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*TeamTable_41_get_mut())
                        [(value) as usize] as *mut TeamTypeClass)
                };
                break 'switch;
            }
            __v if __v == 5 => {
                (*t).IsPersistant = ((value) as TriggerClass_PersistantType);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if (((idx) + (1)) > ((*Triggers_23_get_mut()).Count_)) {
        (*Triggers_23_get_mut()).Count_ = ((idx) + (1));
        (*Triggers_23_get_mut()).Items[(idx) as usize] = t;
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_TriggerName_Set(mut idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (16)) {
        (unsafe {
            cnc_sprintf((*TriggerTable_40_get_mut())[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
    if (((idx) + (1)) > ((*Triggers_23_get_mut()).Count_)) {
        (*Triggers_23_get_mut()).Count_ = ((idx) + (1));
        (*Triggers_23_get_mut()).Items[(idx) as usize] =
            (&mut (*TriggerTable_40_get_mut())[(idx) as usize]
                as *mut TriggerClass);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Cell_Set(mut cell: i32, mut field: i32, mut value: i64) {
    let mut c: *mut CellClass = (&mut (*CellTable_25_get_mut())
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
                    (&mut (*ObjectTable_42_get_mut())
                        [(value) as usize] as *mut ObjectClass)
                };
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).Terrain = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*TerrainTable_43_get_mut())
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
pub unsafe fn CNC_MAPEDDLG_TD_Object_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*ObjectTable_42_get_mut())[(idx) as usize]
            .OwnerHouse = (value as i32);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Terrain_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((field) == (0)) {
        (*TerrainTable_43_get_mut())[(idx) as usize].Class =
            if ((value) < (0_i64)) {
                std::ptr::null_mut()
            } else {
                (&mut (*TerrainTypeTable_44_get_mut())
                    [(value) as usize] as *mut TerrainTypeClass)
            };
    } else if ((field) == (1)) {
        (*TerrainTypeTable_44_get_mut())[(idx) as usize]
            .Theater = (value as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_Template_Set(mut idx: i32, mut theater_mask: i32) {
    if ((idx) >= (0)) && ((idx) < (16)) {
        (*TemplateTable_45_get_mut())[(idx) as usize]
            .Theater = (theater_mask as u8);
    }
}
pub unsafe fn CNC_MAPEDDLG_TD_FileAvailable_Set(mut result: i32) {
    (*record_20_get_mut()).FileAvailableResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_Fopen_Set(mut result: i32) {
    (*record_20_get_mut()).FopenResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_Ini_Set(mut text: *const c_char) {
    (unsafe {
        cnc_sprintf((*IniText_50_get_mut()).as_mut_ptr()
                as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn CNC_MAPEDDLG_TD_BuildMPlayerID_Set(mut result: i32) {
    (*record_20_get_mut()).BuildMPlayerIDResult = result;
}
pub unsafe fn CNC_MAPEDDLG_TD_CheckedMask_Set(mut mask: i32) {
    (*record_20_get_mut()).CheckedMaskOverride = mask;
}
pub unsafe fn CNC_MAPEDDLG_TD_Surfaces_Set(mut value: i32) {
    (*AllSurfaces_26_get_mut()).SurfacesRestored =
        ((value) != (0));
    (*record_20_get_mut()).SurfacesSet = value;
}
pub unsafe fn CNC_MAPEDDLG_TD_SetCurTeam(mut idx: i32) {}
pub unsafe fn CNC_MAPEDDLG_TD_SetPlayerPtr(mut idx: i32) {
    (*PlayerPtr_22_get_mut()) = if ((idx) < (0)) {
        std::ptr::null_mut()
    } else {
        (&mut (*HouseTable_39_get_mut())[(idx) as usize]
            as *mut HouseClass)
    };
}
pub unsafe fn CNC_MAPEDDLG_TD_Trigger_Ptr(mut idx: i32) -> *mut TriggerClass {
    return (&mut (*TriggerTable_40_get_mut())[(idx) as usize]
        as *mut TriggerClass);
}
pub unsafe fn CNC_MAPEDDLG_TD_Team_Ptr(mut idx: i32) -> *mut TeamTypeClass {
    return (&mut (*TeamTable_41_get_mut())[(idx) as usize]
        as *mut TeamTypeClass);
}
pub unsafe fn CNC_MAPEDDLG_TD_Object_Ptr(mut idx: i32) -> *mut ObjectClass {
    return (&mut (*ObjectTable_42_get_mut())[(idx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn CNC_MAPEDDLG_TD_House_Ptr(mut idx: i32) -> *mut HouseClass {
    return (&mut (*HouseTable_39_get_mut())[(idx) as usize]
        as *mut HouseClass);
}

pub type anon_115 = u32;
pub const anon_115_D_DIALOG_W: anon_115 = 400;
pub const anon_115_D_DIALOG_H: anon_115 = 328;
pub const anon_115_D_DIALOG_X: anon_115 = 120;
pub const anon_115_D_DIALOG_Y: anon_115 = 36;
pub const anon_115_D_DIALOG_CX: anon_115 = 320;
pub const anon_115_D_TXT8_H: anon_115 = 22;
pub const anon_115_D_MARGIN: anon_115 = 14;
pub const anon_115_D_SCEN_W: anon_115 = 90;
pub const anon_115_D_SCEN_H: anon_115 = 18;
pub const anon_115_D_SCEN_X: anon_115 = 325;
pub const anon_115_D_SCEN_Y: anon_115 = 86;
pub const anon_115_D_VARA_W: anon_115 = 26;
pub const anon_115_D_VARA_H: anon_115 = 18;
pub const anon_115_D_VARA_X: anon_115 = 255;
pub const anon_115_D_VARA_Y: anon_115 = 118;
pub const anon_115_D_VARB_W: anon_115 = 26;
pub const anon_115_D_VARB_H: anon_115 = 18;
pub const anon_115_D_VARB_X: anon_115 = 281;
pub const anon_115_D_VARB_Y: anon_115 = 118;
pub const anon_115_D_VARC_W: anon_115 = 26;
pub const anon_115_D_VARC_H: anon_115 = 18;
pub const anon_115_D_VARC_X: anon_115 = 307;
pub const anon_115_D_VARC_Y: anon_115 = 118;
pub const anon_115_D_VARD_W: anon_115 = 26;
pub const anon_115_D_VARD_H: anon_115 = 18;
pub const anon_115_D_VARD_X: anon_115 = 333;
pub const anon_115_D_VARD_Y: anon_115 = 118;
pub const anon_115_D_VARLOSE_W: anon_115 = 26;
pub const anon_115_D_VARLOSE_H: anon_115 = 18;
pub const anon_115_D_VARLOSE_X: anon_115 = 359;
pub const anon_115_D_VARLOSE_Y: anon_115 = 118;
pub const anon_115_D_EAST_W: anon_115 = 100;
pub const anon_115_D_EAST_H: anon_115 = 18;
pub const anon_115_D_EAST_X: anon_115 = 215;
pub const anon_115_D_EAST_Y: anon_115 = 150;
pub const anon_115_D_WEST_W: anon_115 = 100;
pub const anon_115_D_WEST_H: anon_115 = 18;
pub const anon_115_D_WEST_X: anon_115 = 325;
pub const anon_115_D_WEST_Y: anon_115 = 150;
pub const anon_115_D_GDI_W: anon_115 = 140;
pub const anon_115_D_GDI_H: anon_115 = 18;
pub const anon_115_D_GDI_X: anon_115 = 250;
pub const anon_115_D_GDI_Y: anon_115 = 182;
pub const anon_115_D_NOD_W: anon_115 = 140;
pub const anon_115_D_NOD_H: anon_115 = 18;
pub const anon_115_D_NOD_X: anon_115 = 250;
pub const anon_115_D_NOD_Y: anon_115 = 200;
pub const anon_115_D_NEU_W: anon_115 = 140;
pub const anon_115_D_NEU_H: anon_115 = 18;
pub const anon_115_D_NEU_X: anon_115 = 250;
pub const anon_115_D_NEU_Y: anon_115 = 218;
pub const anon_115_D_MPLAYER_W: anon_115 = 140;
pub const anon_115_D_MPLAYER_H: anon_115 = 18;
pub const anon_115_D_MPLAYER_X: anon_115 = 250;
pub const anon_115_D_MPLAYER_Y: anon_115 = 236;
pub const anon_115_D_OK_W: anon_115 = 90;
pub const anon_115_D_OK_H: anon_115 = 18;
pub const anon_115_D_OK_X: anon_115 = 225;
pub const anon_115_D_OK_Y: anon_115 = 332;
pub const anon_115_D_CANCEL_W: anon_115 = 90;
pub const anon_115_D_CANCEL_H: anon_115 = 18;
pub const anon_115_D_CANCEL_X: anon_115 = 325;
pub const anon_115_D_CANCEL_Y: anon_115 = 332;
pub type anon_116 = u32;
pub const anon_116_BUTTON_GDI: anon_116 = 100;
pub const anon_116_BUTTON_NOD: anon_116 = 101;
pub const anon_116_BUTTON_NEUTRAL: anon_116 = 102;
pub const anon_116_BUTTON_MPLAYER: anon_116 = 103;
pub const anon_116_BUTTON_EAST: anon_116 = 104;
pub const anon_116_BUTTON_WEST: anon_116 = 105;
pub const anon_116_BUTTON_OK: anon_116 = 106;
pub const anon_116_BUTTON_CANCEL: anon_116 = 107;
pub const anon_116_BUTTON_SCENARIO: anon_116 = 108;
pub const anon_116_BUTTON_VAR_A: anon_116 = 109;
pub const anon_116_BUTTON_VAR_B: anon_116 = 110;
pub const anon_116_BUTTON_VAR_C: anon_116 = 111;
pub const anon_116_BUTTON_VAR_D: anon_116 = 112;
pub const anon_116_BUTTON_VAR_L: anon_116 = 113;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;

pub type anon_119 = u32;
pub const anon_119_D_DIALOG_W: anon_119 = 480;
pub const anon_119_D_DIALOG_H: anon_119 = 280;
pub const anon_119_D_DIALOG_X: anon_119 = 80;
pub const anon_119_D_DIALOG_Y: anon_119 = 60;
pub const anon_119_D_DIALOG_CX: anon_119 = 320;
pub const anon_119_D_TXT8_H: anon_119 = 22;
pub const anon_119_D_MARGIN: anon_119 = 14;
pub const anon_119_D_BORD_X1: anon_119 = 152;
pub const anon_119_D_BORD_Y1: anon_119 = 70;
pub const anon_119_D_BORD_X2: anon_119 = 249;
pub const anon_119_D_BORD_Y2: anon_119 = 167;
pub const anon_119_D_OK_W: anon_119 = 90;
pub const anon_119_D_OK_H: anon_119 = 18;
pub const anon_119_D_OK_X: anon_119 = 225;
pub const anon_119_D_OK_Y: anon_119 = 308;
pub const anon_119_D_CANCEL_W: anon_119 = 90;
pub const anon_119_D_CANCEL_H: anon_119 = 18;
pub const anon_119_D_CANCEL_X: anon_119 = 325;
pub const anon_119_D_CANCEL_Y: anon_119 = 308;
pub type anon_120 = u32;
pub const anon_120_BUTTON_OK: anon_120 = 100;
pub const anon_120_BUTTON_CANCEL: anon_120 = 101;
pub const SizeRedrawType_REDRAW_MAP: RedrawType = 1;

pub type anon_121 = u32;
pub const anon_121_D_DIALOG_W: anon_121 = 544;
pub const anon_121_D_DIALOG_H: anon_121 = 320;
pub const anon_121_D_DIALOG_X: anon_121 = 48;
pub const anon_121_D_DIALOG_Y: anon_121 = 40;
pub const anon_121_D_DIALOG_CX: anon_121 = 320;
pub const anon_121_D_TXT8_H: anon_121 = 22;
pub const anon_121_D_MARGIN: anon_121 = 14;
pub const anon_121_D_THEATER_W: anon_121 = 200;
pub const anon_121_D_THEATER_H: anon_121 = 68;
pub const anon_121_D_THEATER_X: anon_121 = 62;
pub const anon_121_D_THEATER_Y: anon_121 = 76;
pub const anon_121_D_LEVEL_W: anon_121 = 80;
pub const anon_121_D_LEVEL_H: anon_121 = 18;
pub const anon_121_D_LEVEL_X: anon_121 = 182;
pub const anon_121_D_LEVEL_Y: anon_121 = 158;
pub const anon_121_D_GDICRED_W: anon_121 = 120;
pub const anon_121_D_GDICRED_H: anon_121 = 18;
pub const anon_121_D_GDICRED_X: anon_121 = 458;
pub const anon_121_D_GDICRED_Y: anon_121 = 76;
pub const anon_121_D_NODCRED_W: anon_121 = 120;
pub const anon_121_D_NODCRED_H: anon_121 = 18;
pub const anon_121_D_NODCRED_X: anon_121 = 458;
pub const anon_121_D_NODCRED_Y: anon_121 = 94;
pub const anon_121_D_NEUTCRED_W: anon_121 = 120;
pub const anon_121_D_NEUTCRED_H: anon_121 = 18;
pub const anon_121_D_NEUTCRED_X: anon_121 = 458;
pub const anon_121_D_NEUTCRED_Y: anon_121 = 112;
pub const anon_121_D_GDIN_W: anon_121 = 26;
pub const anon_121_D_GDIN_H: anon_121 = 18;
pub const anon_121_D_GDIN_X: anon_121 = 263;
pub const anon_121_D_GDIN_Y: anon_121 = 248;
pub const anon_121_D_GDIS_W: anon_121 = 26;
pub const anon_121_D_GDIS_H: anon_121 = 18;
pub const anon_121_D_GDIS_X: anon_121 = 263;
pub const anon_121_D_GDIS_Y: anon_121 = 284;
pub const anon_121_D_GDIW_W: anon_121 = 26;
pub const anon_121_D_GDIW_H: anon_121 = 18;
pub const anon_121_D_GDIW_X: anon_121 = 237;
pub const anon_121_D_GDIW_Y: anon_121 = 266;
pub const anon_121_D_GDIE_W: anon_121 = 26;
pub const anon_121_D_GDIE_H: anon_121 = 18;
pub const anon_121_D_GDIE_X: anon_121 = 289;
pub const anon_121_D_GDIE_Y: anon_121 = 266;
pub const anon_121_D_NODN_W: anon_121 = 26;
pub const anon_121_D_NODN_H: anon_121 = 18;
pub const anon_121_D_NODN_X: anon_121 = 351;
pub const anon_121_D_NODN_Y: anon_121 = 248;
pub const anon_121_D_NODS_W: anon_121 = 26;
pub const anon_121_D_NODS_H: anon_121 = 18;
pub const anon_121_D_NODS_X: anon_121 = 351;
pub const anon_121_D_NODS_Y: anon_121 = 284;
pub const anon_121_D_NODW_W: anon_121 = 26;
pub const anon_121_D_NODW_H: anon_121 = 18;
pub const anon_121_D_NODW_X: anon_121 = 325;
pub const anon_121_D_NODW_Y: anon_121 = 266;
pub const anon_121_D_NODE_W: anon_121 = 26;
pub const anon_121_D_NODE_H: anon_121 = 18;
pub const anon_121_D_NODE_X: anon_121 = 377;
pub const anon_121_D_NODE_Y: anon_121 = 266;
pub const anon_121_D_OK_W: anon_121 = 90;
pub const anon_121_D_OK_H: anon_121 = 18;
pub const anon_121_D_OK_X: anon_121 = 225;
pub const anon_121_D_OK_Y: anon_121 = 328;
pub const anon_121_D_CANCEL_W: anon_121 = 90;
pub const anon_121_D_CANCEL_H: anon_121 = 18;
pub const anon_121_D_CANCEL_X: anon_121 = 325;
pub const anon_121_D_CANCEL_Y: anon_121 = 328;
pub type anon_122 = u32;
pub const anon_122_LIST_THEATER: anon_122 = 100;
pub const anon_122_TEDIT_LEVEL: anon_122 = 101;
pub const anon_122_TEDIT_GDICRED: anon_122 = 102;
pub const anon_122_TEDIT_NODCRED: anon_122 = 103;
pub const anon_122_TEDIT_NEUTCRED: anon_122 = 104;
pub const anon_122_BUTTON_GDI_N: anon_122 = 105;
pub const anon_122_BUTTON_GDI_E: anon_122 = 106;
pub const anon_122_BUTTON_GDI_S: anon_122 = 107;
pub const anon_122_BUTTON_GDI_W: anon_122 = 108;
pub const anon_122_BUTTON_NOD_N: anon_122 = 109;
pub const anon_122_BUTTON_NOD_E: anon_122 = 110;
pub const anon_122_BUTTON_NOD_S: anon_122 = 111;
pub const anon_122_BUTTON_NOD_W: anon_122 = 112;
pub const anon_122_BUTTON_OK: anon_122 = 113;
pub const anon_122_BUTTON_CANCEL: anon_122 = 114;

pub type anon_124 = u32;
pub const anon_124_D_DIALOG_W: anon_124 = 640;
pub const anon_124_D_DIALOG_H: anon_124 = 290;
pub const anon_124_D_DIALOG_X: anon_124 = 0;
pub const anon_124_D_DIALOG_Y: anon_124 = 55;
pub const anon_124_D_DIALOG_CX: anon_124 = 320;
pub const anon_124_D_TXT8_H: anon_124 = 22;
pub const anon_124_D_MARGIN: anon_124 = 14;
pub const anon_124_D_LIST_W: anon_124 = 612;
pub const anon_124_D_LIST_H: anon_124 = 208;
pub const anon_124_D_LIST_X: anon_124 = 14;
pub const anon_124_D_LIST_Y: anon_124 = 91;
pub const anon_124_D_EDIT_W: anon_124 = 90;
pub const anon_124_D_EDIT_H: anon_124 = 18;
pub const anon_124_D_EDIT_X: anon_124 = 35;
pub const anon_124_D_EDIT_Y: anon_124 = 313;
pub const anon_124_D_NEW_W: anon_124 = 90;
pub const anon_124_D_NEW_H: anon_124 = 18;
pub const anon_124_D_NEW_X: anon_124 = 195;
pub const anon_124_D_NEW_Y: anon_124 = 313;
pub const anon_124_D_DELETE_W: anon_124 = 90;
pub const anon_124_D_DELETE_H: anon_124 = 18;
pub const anon_124_D_DELETE_X: anon_124 = 355;
pub const anon_124_D_DELETE_Y: anon_124 = 313;
pub const anon_124_D_OK_W: anon_124 = 90;
pub const anon_124_D_OK_H: anon_124 = 18;
pub const anon_124_D_OK_X: anon_124 = 515;
pub const anon_124_D_OK_Y: anon_124 = 313;
pub type anon_125 = u32;
pub const anon_125_TRIGGER_LIST: anon_125 = 100;
pub const anon_125_BUTTON_EDIT: anon_125 = 101;
pub const anon_125_BUTTON_NEW: anon_125 = 102;
pub const anon_125_BUTTON_DELETE: anon_125 = 103;
pub const anon_125_BUTTON_OK: anon_125 = 104;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tabs_126_SyncCell<T>(T);
impl<T> std::ops::Deref for tabs_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tabs_126_SyncCell<T> {}
unsafe impl<T> Send for tabs_126_SyncCell<T> {}

unsafe fn __static_init_tabs_126() -> tabs_126_SyncCell<[i32; 4]> {
    tabs_126_SyncCell(unsafe {  [70, 240, 390, 440] 
    })
}

/// The static, initialised exactly once.
pub static tabs_126: std::sync::OnceLock<tabs_126_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tabs_126_get() -> &'static [i32; 4] {
    &tabs_126.get_or_init(|| unsafe { __static_init_tabs_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tabs_126_get_mut() -> &'static mut [i32; 4] {
    let cell = tabs_126.get_or_init(|| unsafe { __static_init_tabs_126() });
    &mut (*(cell as *const tabs_126_SyncCell<[i32; 4]> as *mut tabs_126_SyncCell<[i32; 4]>)).0
}

pub type anon_128 = u32;
pub const anon_128_D_DIALOG_W: anon_128 = 528;
pub const anon_128_D_DIALOG_H: anon_128 = 376;
pub const anon_128_D_DIALOG_X: anon_128 = 56;
pub const anon_128_D_DIALOG_Y: anon_128 = 12;
pub const anon_128_D_DIALOG_CX: anon_128 = 320;
pub const anon_128_D_TXT8_H: anon_128 = 22;
pub const anon_128_D_MARGIN: anon_128 = 14;
pub const anon_128_D_EVENT_W: anon_128 = 240;
pub const anon_128_D_EVENT_H: anon_128 = 88;
pub const anon_128_D_EVENT_X: anon_128 = 70;
pub const anon_128_D_EVENT_Y: anon_128 = 84;
pub const anon_128_D_ACTION_W: anon_128 = 240;
pub const anon_128_D_ACTION_H: anon_128 = 88;
pub const anon_128_D_ACTION_X: anon_128 = 330;
pub const anon_128_D_ACTION_Y: anon_128 = 84;
pub const anon_128_D_NAME_W: anon_128 = 80;
pub const anon_128_D_NAME_H: anon_128 = 18;
pub const anon_128_D_NAME_X: anon_128 = 180;
pub const anon_128_D_NAME_Y: anon_128 = 186;
pub const anon_128_D_DATA_W: anon_128 = 80;
pub const anon_128_D_DATA_H: anon_128 = 18;
pub const anon_128_D_DATA_X: anon_128 = 180;
pub const anon_128_D_DATA_Y: anon_128 = 218;
pub const anon_128_D_TEAM_W: anon_128 = 80;
pub const anon_128_D_TEAM_H: anon_128 = 18;
pub const anon_128_D_TEAM_X: anon_128 = 95;
pub const anon_128_D_TEAM_Y: anon_128 = 250;
pub const anon_128_D_GDI_W: anon_128 = 90;
pub const anon_128_D_GDI_H: anon_128 = 18;
pub const anon_128_D_GDI_X: anon_128 = 275;
pub const anon_128_D_GDI_Y: anon_128 = 186;
pub const anon_128_D_NOD_W: anon_128 = 90;
pub const anon_128_D_NOD_H: anon_128 = 18;
pub const anon_128_D_NOD_X: anon_128 = 275;
pub const anon_128_D_NOD_Y: anon_128 = 204;
pub const anon_128_D_NEU_W: anon_128 = 90;
pub const anon_128_D_NEU_H: anon_128 = 18;
pub const anon_128_D_NEU_X: anon_128 = 275;
pub const anon_128_D_NEU_Y: anon_128 = 222;
pub const anon_128_D_MULTI1_W: anon_128 = 44;
pub const anon_128_D_MULTI1_H: anon_128 = 18;
pub const anon_128_D_MULTI1_X: anon_128 = 275;
pub const anon_128_D_MULTI1_Y: anon_128 = 186;
pub const anon_128_D_MULTI2_W: anon_128 = 44;
pub const anon_128_D_MULTI2_H: anon_128 = 18;
pub const anon_128_D_MULTI2_X: anon_128 = 319;
pub const anon_128_D_MULTI2_Y: anon_128 = 186;
pub const anon_128_D_MULTI3_W: anon_128 = 44;
pub const anon_128_D_MULTI3_H: anon_128 = 18;
pub const anon_128_D_MULTI3_X: anon_128 = 275;
pub const anon_128_D_MULTI3_Y: anon_128 = 204;
pub const anon_128_D_MULTI4_W: anon_128 = 44;
pub const anon_128_D_MULTI4_H: anon_128 = 18;
pub const anon_128_D_MULTI4_X: anon_128 = 319;
pub const anon_128_D_MULTI4_Y: anon_128 = 204;
pub const anon_128_D_VOLATILE_W: anon_128 = 100;
pub const anon_128_D_VOLATILE_H: anon_128 = 18;
pub const anon_128_D_VOLATILE_X: anon_128 = 410;
pub const anon_128_D_VOLATILE_Y: anon_128 = 186;
pub const anon_128_D_PERSIST_W: anon_128 = 100;
pub const anon_128_D_PERSIST_H: anon_128 = 18;
pub const anon_128_D_PERSIST_X: anon_128 = 410;
pub const anon_128_D_PERSIST_Y: anon_128 = 204;
pub const anon_128_D_SEMIPERSIST_W: anon_128 = 100;
pub const anon_128_D_SEMIPERSIST_H: anon_128 = 18;
pub const anon_128_D_SEMIPERSIST_X: anon_128 = 410;
pub const anon_128_D_SEMIPERSIST_Y: anon_128 = 222;
pub const anon_128_D_OK_W: anon_128 = 90;
pub const anon_128_D_OK_H: anon_128 = 18;
pub const anon_128_D_OK_X: anon_128 = 225;
pub const anon_128_D_OK_Y: anon_128 = 356;
pub const anon_128_D_CANCEL_W: anon_128 = 90;
pub const anon_128_D_CANCEL_H: anon_128 = 18;
pub const anon_128_D_CANCEL_X: anon_128 = 325;
pub const anon_128_D_CANCEL_Y: anon_128 = 356;
pub type anon_129 = u32;
pub const anon_129_EVENT_LIST: anon_129 = 100;
pub const anon_129_ACTION_LIST: anon_129 = 101;
pub const anon_129_NAME_EDIT: anon_129 = 102;
pub const anon_129_DATA_EDIT: anon_129 = 103;
pub const anon_129_BUTTON_TEAM: anon_129 = 104;
pub const anon_129_BUTTON_GDI: anon_129 = 105;
pub const anon_129_BUTTON_NOD: anon_129 = 106;
pub const anon_129_BUTTON_NEUTRAL: anon_129 = 107;
pub const anon_129_BUTTON_JP: anon_129 = 108;
pub const anon_129_BUTTON_MULTI1: anon_129 = 109;
pub const anon_129_BUTTON_MULTI2: anon_129 = 110;
pub const anon_129_BUTTON_MULTI3: anon_129 = 111;
pub const anon_129_BUTTON_MULTI4: anon_129 = 112;
pub const anon_129_BUTTON_MULTI5: anon_129 = 113;
pub const anon_129_BUTTON_MULTI6: anon_129 = 114;
pub const anon_129_BUTTON_VOLATILE: anon_129 = 115;
pub const anon_129_BUTTON_PERSIST: anon_129 = 116;
pub const anon_129_BUTTON_SEMIPERSIST: anon_129 = 117;
pub const anon_129_BUTTON_OK: anon_129 = 118;
pub const anon_129_BUTTON_CANCEL: anon_129 = 119;

pub type anon_131 = u32;
pub const anon_131_D_DIALOG_W: anon_131 = 480;
pub const anon_131_D_DIALOG_H: anon_131 = 290;
pub const anon_131_D_DIALOG_X: anon_131 = 80;
pub const anon_131_D_DIALOG_Y: anon_131 = 55;
pub const anon_131_D_DIALOG_CX: anon_131 = 320;
pub const anon_131_D_TXT8_H: anon_131 = 22;
pub const anon_131_D_MARGIN: anon_131 = 14;
pub const anon_131_D_LIST_W: anon_131 = 452;
pub const anon_131_D_LIST_H: anon_131 = 208;
pub const anon_131_D_LIST_X: anon_131 = 94;
pub const anon_131_D_LIST_Y: anon_131 = 91;
pub const anon_131_D_OK_W: anon_131 = 90;
pub const anon_131_D_OK_H: anon_131 = 18;
pub const anon_131_D_OK_X: anon_131 = 225;
pub const anon_131_D_OK_Y: anon_131 = 313;
pub const anon_131_D_CANCEL_W: anon_131 = 90;
pub const anon_131_D_CANCEL_H: anon_131 = 18;
pub const anon_131_D_CANCEL_X: anon_131 = 325;
pub const anon_131_D_CANCEL_Y: anon_131 = 313;
pub type anon_132 = u32;
pub const anon_132_TRIGGER_LIST: anon_132 = 100;
pub const anon_132_BUTTON_OK: anon_132 = 101;
pub const anon_132_BUTTON_CANCEL: anon_132 = 102;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tabs_133_SyncCell<T>(T);
impl<T> std::ops::Deref for tabs_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tabs_133_SyncCell<T> {}
unsafe impl<T> Send for tabs_133_SyncCell<T> {}

unsafe fn __static_init_tabs_133() -> tabs_133_SyncCell<[i32; 4]> {
    tabs_133_SyncCell(unsafe {  [70, 220, 370, 420] 
    })
}

/// The static, initialised exactly once.
pub static tabs_133: std::sync::OnceLock<tabs_133_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tabs_133_get() -> &'static [i32; 4] {
    &tabs_133.get_or_init(|| unsafe { __static_init_tabs_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tabs_133_get_mut() -> &'static mut [i32; 4] {
    let cell = tabs_133.get_or_init(|| unsafe { __static_init_tabs_133() });
    &mut (*(cell as *const tabs_133_SyncCell<[i32; 4]> as *mut tabs_133_SyncCell<[i32; 4]>)).0
}

pub type anon_135 = u32;
pub const anon_135_D_DIALOG_W: anon_135 = 528;
pub const anon_135_D_DIALOG_H: anon_135 = 290;
pub const anon_135_D_DIALOG_X: anon_135 = 56;
pub const anon_135_D_DIALOG_Y: anon_135 = 55;
pub const anon_135_D_DIALOG_CX: anon_135 = 320;
pub const anon_135_D_TXT8_H: anon_135 = 22;
pub const anon_135_D_MARGIN: anon_135 = 14;
pub const anon_135_D_LIST_W: anon_135 = 500;
pub const anon_135_D_LIST_H: anon_135 = 208;
pub const anon_135_D_LIST_X: anon_135 = 70;
pub const anon_135_D_LIST_Y: anon_135 = 91;
pub const anon_135_D_OK_W: anon_135 = 90;
pub const anon_135_D_OK_H: anon_135 = 18;
pub const anon_135_D_OK_X: anon_135 = 225;
pub const anon_135_D_OK_Y: anon_135 = 313;
pub const anon_135_D_CANCEL_W: anon_135 = 90;
pub const anon_135_D_CANCEL_H: anon_135 = 18;
pub const anon_135_D_CANCEL_X: anon_135 = 325;
pub const anon_135_D_CANCEL_Y: anon_135 = 313;
pub const anon_135_TEAMTXT_LEN: anon_135 = 43;
pub type anon_136 = u32;
pub const anon_136_TEAM_LIST: anon_136 = 100;
pub const anon_136_BUTTON_OK: anon_136 = 101;
pub const anon_136_BUTTON_CANCEL: anon_136 = 102;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct tabs_137_SyncCell<T>(T);
impl<T> std::ops::Deref for tabs_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for tabs_137_SyncCell<T> {}
unsafe impl<T> Send for tabs_137_SyncCell<T> {}

unsafe fn __static_init_tabs_137() -> tabs_137_SyncCell<[i32; 2]> {
    tabs_137_SyncCell(unsafe {  [120, 180] 
    })
}

/// The static, initialised exactly once.
pub static tabs_137: std::sync::OnceLock<tabs_137_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn tabs_137_get() -> &'static [i32; 2] {
    &tabs_137.get_or_init(|| unsafe { __static_init_tabs_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn tabs_137_get_mut() -> &'static mut [i32; 2] {
    let cell = tabs_137.get_or_init(|| unsafe { __static_init_tabs_137() });
    &mut (*(cell as *const tabs_137_SyncCell<[i32; 2]> as *mut tabs_137_SyncCell<[i32; 2]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *record_20_get();
    *HouseTypeTable_19_get();
    *HousePtrs_21_get();
    *HouseTable_39_get();
    *TriggerTable_40_get();
    *TeamTable_41_get();
    *ObjectTable_42_get();
    *TerrainTable_43_get();
    *TerrainTypeTable_44_get();
    *TemplateTable_45_get();
    *KeyboardInstance_46_get();
    *LogicPageInstance_47_get();
    *messageBox_48_get();
    *SeenBuffStorage_49_get();
    *IniText_50_get();
    *FileInstance_51_get();
    *FancyTextBuf_52_get();
    *PlayerPtr_22_get();
    *Triggers_23_get();
    *CellTable_25_get();
    *HouseTriggers_24_get();
    *HiddenPage_28_get();
    *LogicPage_29_get();
    *SeenBuff_30_get();
    *_Kbd_31_get();
    *ColorRemaps_53_get();
    *Ground_15_get();
    *GamePalette_38_get();
    *Base_37_get();
    *Theater_12_get();
    *BuildLevel_16_get();
    *MPlayerLocalID_17_get();
    *MPlayerCount_18_get();
    *AllSurfaces_26_get();
    *ScenarioInit_32_get();
    *MapCellX_33_get();
    *MapCellY_34_get();
    *MapCellWidth_35_get();
    *MapCellHeight_36_get();
    *EventNames_54_get();
    *ActionNames_55_get();
}
