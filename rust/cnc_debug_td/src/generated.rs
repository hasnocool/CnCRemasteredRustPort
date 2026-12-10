use std::ffi::{c_char};
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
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
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_GRENADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_FRAG2: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 5;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 6;
pub const AnimType_ANIM_ART_EXP1: AnimType = 7;
pub const AnimType_ANIM_COUNT: AnimType = 8;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_PUBLIC: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_CHIP: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_UNUSED: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_SYSTEM: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_RELAXED: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 16;
pub const MemoryFlagType_MEM_PARA: MemoryFlagType = 32;
pub const MemoryFlagType_MEM_EMS: MemoryFlagType = 64;
pub const MemoryFlagType_MEM_XMS: MemoryFlagType = 128;
pub const MemoryFlagType_MEM_X: MemoryFlagType = 32768;
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
pub type DebugTdColor = u32;
pub const DebugTdColor_DEBUGTD_RED: DebugTdColor = 8;
pub const DebugTdColor_DEBUGTD_WHITE: DebugTdColor = 15;
pub type KeyNumType = i32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_GRAVE: KeyNumType = 96;
pub const KeyNumType_KN_B: KeyNumType = 98;
pub const KeyNumType_KN_C: KeyNumType = 99;
pub const KeyNumType_KN_D: KeyNumType = 100;
pub const KeyNumType_KN_F: KeyNumType = 102;
pub const KeyNumType_KN_K: KeyNumType = 107;
pub const KeyNumType_KN_L: KeyNumType = 108;
pub const KeyNumType_KN_M: KeyNumType = 109;
pub const KeyNumType_KN_O: KeyNumType = 111;
pub const KeyNumType_KN_P: KeyNumType = 112;
pub const KeyNumType_KN_R: KeyNumType = 114;
pub const KeyNumType_KN_T: KeyNumType = 116;
pub const KeyNumType_KN_W: KeyNumType = 119;
pub const KeyNumType_KN_Z: KeyNumType = 122;
pub const KeyNumType_KN_INSERT: KeyNumType = 4141;
pub const KeyNumType_KN_DELETE: KeyNumType = 4142;
pub const KeyNumType_KN_F3: KeyNumType = 4210;
pub const KeyNumType_KN_F4: KeyNumType = 4211;
pub const KeyNumType_KN_F7: KeyNumType = 4214;
pub const KeyNumType_KN_SHIFT_BIT: KeyNumType = 256;
pub const KeyNumType_KN_CTRL_BIT: KeyNumType = 4608;
pub const KeyNumType_KN_ALT_BIT: KeyNumType = 5120;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub SightRange: i32,
    pub Primary: WeaponType,
    pub CreateResult: *mut ObjectClass,
    pub CreateCalls: i32,
    pub LastHouse: HousesType,
    pub OccupyValue: i32,
    pub OccupyCalls: i32,
}
impl TechnoTypeClass {
pub unsafe fn Occupy_List(this: *mut Self) -> i32 {
        (*this).OccupyCalls.postfix_inc();
        return (*this).OccupyValue;
    }
pub unsafe fn Create_One_Of(this: *mut Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        (*this).CreateCalls.postfix_inc();
        (*this).LastHouse = if !(house).is_null() {
            (*(*house).Class).House
        } else {
            HousesType_HOUSE_NONE
        };
        return (*this).CreateResult;
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub IsCloakable: bool,
    pub IsActive: bool,
    pub IsTechnoFlag: bool,
    pub DebugDumpCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDistance: i32,
    pub LastWarhead: WarheadType,
    pub Type: TechnoTypeClass,
    pub OwnerHouse: HousesType,
    pub Center: u32,
    pub Fire: u32,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *mut Self) -> bool {
        return (*this).IsTechnoFlag;
    }
    pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return &mut (*this).Type;
    }
    pub unsafe fn Center_Coord(this: *mut Self) -> u32 {
        return (*this).Center;
    }
    pub unsafe fn Fire_Coord(this: *mut Self, mut which: i32) -> u32 {
        return (*this).Fire;
    }
    pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut ObjectClass,
    ) -> ResultType {
        (*this).TakeDamageCalls.postfix_inc();
        (*this).LastDamage = (*damage);
        (*this).LastDistance = distance;
        (*this).LastWarhead = warhead;
        return ResultType_RESULT_NONE;
    }
    pub unsafe fn Debug_Dump(this: *mut Self, mut mono: *mut MonoClass) {
        (*this).DebugDumpCalls.postfix_inc();
    }
    pub unsafe fn Owner(this: *mut Self) -> HousesType {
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
pub struct HouseTypeClass {
    pub House: HousesType,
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
    pub Class: *mut HouseTypeClass,
    pub IsRecalcNeeded: bool,
    pub NukePieces: i32,
    pub WinCalls: i32,
    pub LoseCalls: i32,
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        (*AsPointerCalls_1_get_mut()).postfix_inc();
        (*LastAsPointerHouse_2_get_mut()) = house;
        return (*AsPointerResult_0_get_mut());
    }
    pub unsafe fn Add_Nuke_Piece(this: *mut Self, mut piece: i32) {
        (*this).NukePieces.postfix_inc();
    }
    pub unsafe fn Flag_To_Win(this: *mut Self) -> bool {
        (*this).WinCalls.postfix_inc();
        return true;
    }
    pub unsafe fn Flag_To_Lose(this: *mut Self) -> bool {
        (*this).LoseCalls.postfix_inc();
        return true;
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

pub type MonoClass_MonoClassPageEnums = u32;
pub const MonoClass_MonoClassPageEnums_MAX_MONO_PAGES: MonoClass_MonoClassPageEnums = 16;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MonoClass {
    pub X: c_char,
    pub Y: c_char,
    pub Attrib: c_char,
    pub Page: c_char,
    pub ClearCalls: i32,
    pub CursorCalls: i32,
    pub PrintfCalls: i32,
    pub LastAttrib: i32,
    pub LastCursorX: i32,
    pub LastCursorY: i32,
    pub LastPrintfA: i64,
    pub LastPrintfB: i64,
    pub LastPrintfC: i64,
    pub LastPrintfD: i64,
}
impl MonoClass {
    pub unsafe fn Enable() {
        (*Enabled_3_get_mut()) = 1;
        (*EnableCalls_5_get_mut()).postfix_inc();
    }
    pub unsafe fn Disable() {
        (*Enabled_3_get_mut()) = 0;
        (*DisableCalls_6_get_mut()).postfix_inc();
    }
    pub unsafe fn Is_Enabled() -> i32 {
        return (*Enabled_3_get_mut());
    }
    pub unsafe fn Get_Current() -> *mut MonoClass {
        return (*PageUsage_4_get_mut())[(0) as usize];
    }
    pub unsafe fn Set_Default_Attribute(this: *mut Self, mut attrib: c_char) {
        (*this).Attrib = attrib;
        (*this).LastAttrib = (attrib as i32);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
    pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        (*this).X = (x as c_char);
        (*this).Y = (y as c_char);
        (*this).LastCursorX = x;
        (*this).LastCursorY = y;
        (*this).CursorCalls.postfix_inc();
    }
    pub unsafe fn Printf(
        this: *mut Self,
        mut text: *const c_char,
        mut a: i64,
        mut b: i64,
        mut c: i64,
        mut d: i64,
    ) {
        (*this).PrintfCalls.postfix_inc();
        (*this).LastPrintfA = a;
        (*this).LastPrintfB = b;
        (*this).LastPrintfC = c;
        (*this).LastPrintfD = d;
    }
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
pub struct LogicClass {
    pub DebugDumpCalls: i32,
}
impl LogicClass {
    pub unsafe fn Debug_Dump(this: *mut Self, mut mono: *mut MonoClass) {
        (*this).DebugDumpCalls.postfix_inc();
    }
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
pub struct GraphicBufferClass {
    pub DrawLineCalls: i32,
    pub LastX: i32,
    pub LastY: i32,
    pub LastX1: i32,
    pub LastY1: i32,
    pub LastColor: i32,
}
impl GraphicBufferClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut x1: i32,
        mut y1: i32,
        mut color: i32,
    ) {
        (*this).DrawLineCalls.postfix_inc();
        (*this).LastX = x;
        (*this).LastY = y;
        (*this).LastX1 = x1;
        (*this).LastY1 = y1;
        (*this).LastColor = color;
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
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub Type: AircraftType,
    pub House: HousesType,
    pub Altitude: i32,
    pub UnlimboCalls: i32,
    pub LastUnlimboCoord: u32,
    pub LastUnlimboDir: DirType,
}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut classid: AircraftType, mut house: HousesType) {
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).House).write((0 as c_char));
        (&raw mut (*this).Altitude).write(0_i32);
        (&raw mut (*this).UnlimboCalls).write(0_i32);
        (&raw mut (*this).LastUnlimboCoord).write(0_u32);
        (&raw mut (*this).LastUnlimboDir).write(0_u8);
        (*StubAircraftConstructCalls_7_get_mut())
            .postfix_inc();
        (*StubLastAircraftType_8_get_mut()) = classid;
        (*StubLastAircraftHouse_9_get_mut()) = house;
        (*this).Type = classid;
        (*this).House = house;
        (*this).Altitude = 0;
        (*this).UnlimboCalls = 0;
        (*this).LastUnlimboCoord = 0_u32;
        (*this).LastUnlimboDir = DirType_DIR_N;
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut facing: DirType) -> bool {
        (*StubAircraftUnlimboCalls_10_get_mut()).postfix_inc();
        (*StubLastUnlimboCoord_11_get_mut()) = coord;
        (*StubLastUnlimboDir_12_get_mut()) = facing;
        (*this).UnlimboCalls.postfix_inc();
        (*this).LastUnlimboCoord = coord;
        (*this).LastUnlimboDir = facing;
        return true;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {
    pub Anim: AnimType,
    pub Coord: u32,
}
impl AnimClass {
    pub unsafe fn construct(this: *mut Self, mut animnum: AnimType, mut coord: u32) {
        (&raw mut (*this).Anim).write((0 as c_char));
        (&raw mut (*this).Coord).write(0_u32);
        (*StubAnimCalls_13_get_mut()).postfix_inc();
        (*StubLastAnim_14_get_mut()) = animnum;
        (*StubLastAnimCoord_15_get_mut()) = coord;
        (*this).Anim = animnum;
        (*this).Coord = coord;
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub UpdateBuildablesCalls: i32,
}
impl BuildingClass {
    pub unsafe fn Update_Buildables(this: *mut Self) {
        (*this).UpdateBuildablesCalls.postfix_inc();
    }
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
pub struct TeamClass {
    pub Dummy: i32,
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
pub struct BuildingHeapClass {
    pub Items: [*mut BuildingClass; 64],
    pub ItemCount: i32,
}
impl BuildingHeapClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        if ((index) >= (0)) && ((index) < ((*this).ItemCount)) {
            return (*this).Items[(index) as usize];
        }
        return std::ptr::null_mut();
    }
}
impl Default for BuildingHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamHeapClass {
    pub Items: [*mut TeamClass; 64],
    pub ItemCount: i32,
}
impl TeamHeapClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut TeamClass {
        if ((index) >= (0)) && ((index) < ((*this).ItemCount)) {
            return (*this).Items[(index) as usize];
        }
        return std::ptr::null_mut();
    }
}
impl Default for TeamHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelectedObjectsClass {
    pub Items: [*mut ObjectClass; 16],
    pub ItemCount: i32,
}
impl SelectedObjectsClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
}
impl Default for SelectedObjectsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub PendingObject: *mut TechnoTypeClass,
    pub PendingHouse: HousesType,
    pub PendingObjectPtr: *mut ObjectClass,
    pub RecalcCalls: i32,
    pub RedrawCalls: i32,
    pub LastRedrawArg: bool,
    pub CursorPosCalls: i32,
    pub CursorShapeCalls: i32,
    pub LastCursorShape: i32,
    pub PixelCoord: u32,
    pub CoordPixelResult: bool,
    pub PixelCalls: i32,
    pub CoordPixelCalls: i32,
}
impl MapClass {
    pub unsafe fn Pixel_To_Coord(this: *mut Self, mut x: i32, mut y: i32) -> u32 {
        (*this).PixelCalls.postfix_inc();
        return (*this).PixelCoord;
    }
    pub unsafe fn Coord_To_Pixel(
        this: *mut Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*this).CoordPixelCalls.postfix_inc();
        (*x) = (((coord) & (65535_u32)) as i32);
        (*y) = ((((coord) >> (16)) & (65535_u32)) as i32);
        return (*this).CoordPixelResult;
    }
    pub unsafe fn Recalc(this: *mut Self) {
        (*this).RecalcCalls.postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*this).RedrawCalls.postfix_inc();
        (*this).LastRedrawArg = redraw;
    }
    pub unsafe fn Set_Cursor_Pos(this: *mut Self) {
        (*this).CursorPosCalls.postfix_inc();
    }
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {
        (*this).CursorShapeCalls.postfix_inc();
        (*this).LastCursorShape = shape;
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Clear() {
        (*ClearCalls_16_get_mut()).postfix_inc();
    }
    pub unsafe fn Check() -> i32 {
        (*CheckCalls_17_get_mut()).postfix_inc();
        return (*CheckResult_19_get_mut());
    }
    pub unsafe fn Get() -> i32 {
        (*GetCalls_18_get_mut()).postfix_inc();
        return (*GetResult_20_get_mut());
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    pub Remaining: i64,
    pub SetCalls: i32,
    pub TimerKind: BaseTimerEnum,
}
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum) {
        (&raw mut (*this).Remaining).write(0_i64);
        (&raw mut (*this).SetCalls).write(0_i32);
        (&raw mut (*this).TimerKind).write(0_u32);
        (*this).Remaining = 0_i64;
        (*this).SetCalls = 0;
        (*this).TimerKind = timer;
    }
    pub unsafe fn Time(this: *mut Self) -> i64 {
        return (*this).Remaining;
    }
    pub unsafe fn Set(this: *mut Self, mut set: i64) {
        (*this).Remaining = set;
        (*this).SetCalls.postfix_inc();
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WeaponTypeClass {
    pub Range: i32,
}
impl Default for WeaponTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WeaponTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn Get_Mouse_X_33() -> i32 {
    return (*StubMouseX_21_get_mut());
}
pub unsafe fn Get_Mouse_Y_34() -> i32 {
    return (*StubMouseY_22_get_mut());
}
pub unsafe fn Sound_Callback_35() {
    (*StubSoundCalls_23_get_mut()).postfix_inc();
}
pub unsafe fn GDI_Ending_36() {
    (*StubGdiEndingCalls_28_get_mut()).postfix_inc();
}
pub unsafe fn Heap_Size_37(mut flag: MemoryFlagType) -> i64 {
    return (*StubHeapSize_29_get_mut());
}
pub unsafe fn Ram_Free_38(mut flag: MemoryFlagType) -> i64 {
    return (*StubRamFree_30_get_mut());
}
pub unsafe fn Total_Ram_Free_39(mut flag: MemoryFlagType) -> i64 {
    return (*StubTotalRamFree_31_get_mut());
}
pub unsafe fn Coord_Move_40(mut start: u32, mut facing: DirType, mut distance: u16) -> u32 {
    return ((start).wrapping_add(((facing as u32) << (16)))).wrapping_add((distance as u32));
}
pub unsafe fn Set_Logic_Page_63(page: *mut GraphicBufferClass) {
    (*LogicPage_60_get_mut()) = (page);
    (*StubSetLogicPageCalls_32_get_mut()).postfix_inc();
}
pub unsafe fn Explosion_Damage_64(
    mut coord: u32,
    mut strength: u32,
    mut source: *mut ObjectClass,
    mut warhead: WarheadType,
) {
    (*StubExplosionCalls_24_get_mut()).postfix_inc();
    (*StubExplosionCoord_26_get_mut()) = coord;
    (*StubExplosionStrength_25_get_mut()) = strength;
    (*StubExplosionWarhead_27_get_mut()) = warhead;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_41_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_41_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_41() -> Debug_Flag_41_SyncCell<bool> {
    Debug_Flag_41_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_41: std::sync::OnceLock<Debug_Flag_41_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_41_get() -> &'static bool {
    &Debug_Flag_41.get_or_init(|| unsafe { __static_init_Debug_Flag_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_41_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_41.get_or_init(|| unsafe { __static_init_Debug_Flag_41() });
    &mut (*(cell as *const Debug_Flag_41_SyncCell<bool> as *mut Debug_Flag_41_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Cheat_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Cheat_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Cheat_42_SyncCell<T> {}
unsafe impl<T> Send for Debug_Cheat_42_SyncCell<T> {}

unsafe fn __static_init_Debug_Cheat_42() -> Debug_Cheat_42_SyncCell<bool> {
    Debug_Cheat_42_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Cheat_42: std::sync::OnceLock<Debug_Cheat_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Cheat_42_get() -> &'static bool {
    &Debug_Cheat_42.get_or_init(|| unsafe { __static_init_Debug_Cheat_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Cheat_42_get_mut() -> &'static mut bool {
    let cell = Debug_Cheat_42.get_or_init(|| unsafe { __static_init_Debug_Cheat_42() });
    &mut (*(cell as *const Debug_Cheat_42_SyncCell<bool> as *mut Debug_Cheat_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Find_Path_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Find_Path_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Find_Path_43_SyncCell<T> {}
unsafe impl<T> Send for Debug_Find_Path_43_SyncCell<T> {}

unsafe fn __static_init_Debug_Find_Path_43() -> Debug_Find_Path_43_SyncCell<bool> {
    Debug_Find_Path_43_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Find_Path_43: std::sync::OnceLock<Debug_Find_Path_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Find_Path_43_get() -> &'static bool {
    &Debug_Find_Path_43.get_or_init(|| unsafe { __static_init_Debug_Find_Path_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Find_Path_43_get_mut() -> &'static mut bool {
    let cell = Debug_Find_Path_43.get_or_init(|| unsafe { __static_init_Debug_Find_Path_43() });
    &mut (*(cell as *const Debug_Find_Path_43_SyncCell<bool> as *mut Debug_Find_Path_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Icon_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Icon_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Icon_44_SyncCell<T> {}
unsafe impl<T> Send for Debug_Icon_44_SyncCell<T> {}

unsafe fn __static_init_Debug_Icon_44() -> Debug_Icon_44_SyncCell<bool> {
    Debug_Icon_44_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Icon_44: std::sync::OnceLock<Debug_Icon_44_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Icon_44_get() -> &'static bool {
    &Debug_Icon_44.get_or_init(|| unsafe { __static_init_Debug_Icon_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Icon_44_get_mut() -> &'static mut bool {
    let cell = Debug_Icon_44.get_or_init(|| unsafe { __static_init_Debug_Icon_44() });
    &mut (*(cell as *const Debug_Icon_44_SyncCell<bool> as *mut Debug_Icon_44_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_45_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_45_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_45() -> Debug_Unshroud_45_SyncCell<bool> {
    Debug_Unshroud_45_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_45: std::sync::OnceLock<Debug_Unshroud_45_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_45_get() -> &'static bool {
    &Debug_Unshroud_45.get_or_init(|| unsafe { __static_init_Debug_Unshroud_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_45_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_45.get_or_init(|| unsafe { __static_init_Debug_Unshroud_45() });
    &mut (*(cell as *const Debug_Unshroud_45_SyncCell<bool> as *mut Debug_Unshroud_45_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Instant_Build_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Instant_Build_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Instant_Build_46_SyncCell<T> {}
unsafe impl<T> Send for Debug_Instant_Build_46_SyncCell<T> {}

unsafe fn __static_init_Debug_Instant_Build_46() -> Debug_Instant_Build_46_SyncCell<bool> {
    Debug_Instant_Build_46_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Instant_Build_46: std::sync::OnceLock<Debug_Instant_Build_46_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Instant_Build_46_get() -> &'static bool {
    &Debug_Instant_Build_46.get_or_init(|| unsafe { __static_init_Debug_Instant_Build_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Instant_Build_46_get_mut() -> &'static mut bool {
    let cell = Debug_Instant_Build_46.get_or_init(|| unsafe { __static_init_Debug_Instant_Build_46() });
    &mut (*(cell as *const Debug_Instant_Build_46_SyncCell<bool> as *mut Debug_Instant_Build_46_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenRecording_47_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenRecording_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenRecording_47_SyncCell<T> {}
unsafe impl<T> Send for ScreenRecording_47_SyncCell<T> {}

unsafe fn __static_init_ScreenRecording_47() -> ScreenRecording_47_SyncCell<bool> {
    ScreenRecording_47_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static ScreenRecording_47: std::sync::OnceLock<ScreenRecording_47_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenRecording_47_get() -> &'static bool {
    &ScreenRecording_47.get_or_init(|| unsafe { __static_init_ScreenRecording_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenRecording_47_get_mut() -> &'static mut bool {
    let cell = ScreenRecording_47.get_or_init(|| unsafe { __static_init_ScreenRecording_47() });
    &mut (*(cell as *const ScreenRecording_47_SyncCell<bool> as *mut ScreenRecording_47_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetMonoMode_48_SyncCell<T>(T);
impl<T> std::ops::Deref for NetMonoMode_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetMonoMode_48_SyncCell<T> {}
unsafe impl<T> Send for NetMonoMode_48_SyncCell<T> {}

unsafe fn __static_init_NetMonoMode_48() -> NetMonoMode_48_SyncCell<i32> {
    NetMonoMode_48_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NetMonoMode_48: std::sync::OnceLock<NetMonoMode_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetMonoMode_48_get() -> &'static i32 {
    &NetMonoMode_48.get_or_init(|| unsafe { __static_init_NetMonoMode_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetMonoMode_48_get_mut() -> &'static mut i32 {
    let cell = NetMonoMode_48.get_or_init(|| unsafe { __static_init_NetMonoMode_48() });
    &mut (*(cell as *const NetMonoMode_48_SyncCell<i32> as *mut NetMonoMode_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NewMonoMode_49_SyncCell<T>(T);
impl<T> std::ops::Deref for NewMonoMode_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NewMonoMode_49_SyncCell<T> {}
unsafe impl<T> Send for NewMonoMode_49_SyncCell<T> {}

unsafe fn __static_init_NewMonoMode_49() -> NewMonoMode_49_SyncCell<i32> {
    NewMonoMode_49_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static NewMonoMode_49: std::sync::OnceLock<NewMonoMode_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NewMonoMode_49_get() -> &'static i32 {
    &NewMonoMode_49.get_or_init(|| unsafe { __static_init_NewMonoMode_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NewMonoMode_49_get_mut() -> &'static mut i32 {
    let cell = NewMonoMode_49.get_or_init(|| unsafe { __static_init_NewMonoMode_49() });
    &mut (*(cell as *const NewMonoMode_49_SyncCell<i32> as *mut NewMonoMode_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoPage_50_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoPage_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoPage_50_SyncCell<T> {}
unsafe impl<T> Send for MonoPage_50_SyncCell<T> {}

unsafe fn __static_init_MonoPage_50() -> MonoPage_50_SyncCell<i32> {
    MonoPage_50_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static MonoPage_50: std::sync::OnceLock<MonoPage_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoPage_50_get() -> &'static i32 {
    &MonoPage_50.get_or_init(|| unsafe { __static_init_MonoPage_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoPage_50_get_mut() -> &'static mut i32 {
    let cell = MonoPage_50.get_or_init(|| unsafe { __static_init_MonoPage_50() });
    &mut (*(cell as *const MonoPage_50_SyncCell<i32> as *mut MonoPage_50_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoArray_51_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoArray_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoArray_51_SyncCell<T> {}
unsafe impl<T> Send for MonoArray_51_SyncCell<T> {}

unsafe fn __static_init_MonoArray_51() -> MonoArray_51_SyncCell<[MonoClass; 16]> {
    MonoArray_51_SyncCell(unsafe { 
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: MonoClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static MonoArray_51: std::sync::OnceLock<MonoArray_51_SyncCell<[MonoClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoArray_51_get() -> &'static [MonoClass; 16] {
    &MonoArray_51.get_or_init(|| unsafe { __static_init_MonoArray_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoArray_51_get_mut() -> &'static mut [MonoClass; 16] {
    let cell = MonoArray_51.get_or_init(|| unsafe { __static_init_MonoArray_51() });
    &mut (*(cell as *const MonoArray_51_SyncCell<[MonoClass; 16]> as *mut MonoArray_51_SyncCell<[MonoClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_52_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_52_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_52_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_52() -> ScenarioInit_52_SyncCell<i32> {
    ScenarioInit_52_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_52: std::sync::OnceLock<ScenarioInit_52_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_52_get() -> &'static i32 {
    &ScenarioInit_52.get_or_init(|| unsafe { __static_init_ScenarioInit_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_52_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_52.get_or_init(|| unsafe { __static_init_ScenarioInit_52() });
    &mut (*(cell as *const ScenarioInit_52_SyncCell<i32> as *mut ScenarioInit_52_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_53_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_53_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_53_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_53() -> PlayerPtr_53_SyncCell<*mut HouseClass> {
    PlayerPtr_53_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_53: std::sync::OnceLock<PlayerPtr_53_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_53_get() -> &'static *mut HouseClass {
    &PlayerPtr_53.get_or_init(|| unsafe { __static_init_PlayerPtr_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_53_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_53.get_or_init(|| unsafe { __static_init_PlayerPtr_53() });
    &mut (*(cell as *const PlayerPtr_53_SyncCell<*mut HouseClass> as *mut PlayerPtr_53_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_54_SyncCell<T> {}
unsafe impl<T> Send for Map_54_SyncCell<T> {}

unsafe fn __static_init_Map_54() -> Map_54_SyncCell<MapClass> {
    Map_54_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_54: std::sync::OnceLock<Map_54_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_54_get() -> &'static MapClass {
    &Map_54.get_or_init(|| unsafe { __static_init_Map_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_54_get_mut() -> &'static mut MapClass {
    let cell = Map_54.get_or_init(|| unsafe { __static_init_Map_54() });
    &mut (*(cell as *const Map_54_SyncCell<MapClass> as *mut Map_54_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_55_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_55_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_55_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_55() -> CurrentObject_55_SyncCell<SelectedObjectsClass> {
    CurrentObject_55_SyncCell(unsafe { 
        {
            let mut __v: SelectedObjectsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static CurrentObject_55: std::sync::OnceLock<CurrentObject_55_SyncCell<SelectedObjectsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_55_get() -> &'static SelectedObjectsClass {
    &CurrentObject_55.get_or_init(|| unsafe { __static_init_CurrentObject_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_55_get_mut() -> &'static mut SelectedObjectsClass {
    let cell = CurrentObject_55.get_or_init(|| unsafe { __static_init_CurrentObject_55() });
    &mut (*(cell as *const CurrentObject_55_SyncCell<SelectedObjectsClass> as *mut CurrentObject_55_SyncCell<SelectedObjectsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_56_SyncCell<T> {}
unsafe impl<T> Send for Buildings_56_SyncCell<T> {}

unsafe fn __static_init_Buildings_56() -> Buildings_56_SyncCell<BuildingHeapClass> {
    Buildings_56_SyncCell(unsafe { 
        {
            let mut __v: BuildingHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Buildings_56: std::sync::OnceLock<Buildings_56_SyncCell<BuildingHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_56_get() -> &'static BuildingHeapClass {
    &Buildings_56.get_or_init(|| unsafe { __static_init_Buildings_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_56_get_mut() -> &'static mut BuildingHeapClass {
    let cell = Buildings_56.get_or_init(|| unsafe { __static_init_Buildings_56() });
    &mut (*(cell as *const Buildings_56_SyncCell<BuildingHeapClass> as *mut Buildings_56_SyncCell<BuildingHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_57_SyncCell<T> {}
unsafe impl<T> Send for Teams_57_SyncCell<T> {}

unsafe fn __static_init_Teams_57() -> Teams_57_SyncCell<TeamHeapClass> {
    Teams_57_SyncCell(unsafe { 
    {
        let mut __v: TeamHeapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Teams_57: std::sync::OnceLock<Teams_57_SyncCell<TeamHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_57_get() -> &'static TeamHeapClass {
    &Teams_57.get_or_init(|| unsafe { __static_init_Teams_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_57_get_mut() -> &'static mut TeamHeapClass {
    let cell = Teams_57.get_or_init(|| unsafe { __static_init_Teams_57() });
    &mut (*(cell as *const Teams_57_SyncCell<TeamHeapClass> as *mut Teams_57_SyncCell<TeamHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_58_SyncCell<T> {}
unsafe impl<T> Send for Logic_58_SyncCell<T> {}

unsafe fn __static_init_Logic_58() -> Logic_58_SyncCell<LogicClass> {
    Logic_58_SyncCell(unsafe { 
    {
        let mut __v: LogicClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_58: std::sync::OnceLock<Logic_58_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_58_get() -> &'static LogicClass {
    &Logic_58.get_or_init(|| unsafe { __static_init_Logic_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_58_get_mut() -> &'static mut LogicClass {
    let cell = Logic_58.get_or_init(|| unsafe { __static_init_Logic_58() });
    &mut (*(cell as *const Logic_58_SyncCell<LogicClass> as *mut Logic_58_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_59_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_59_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_59_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_59() -> SeenBuff_59_SyncCell<GraphicBufferClass> {
    SeenBuff_59_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_59: std::sync::OnceLock<SeenBuff_59_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_59_get() -> &'static GraphicBufferClass {
    &SeenBuff_59.get_or_init(|| unsafe { __static_init_SeenBuff_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_59_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenBuff_59.get_or_init(|| unsafe { __static_init_SeenBuff_59() });
    &mut (*(cell as *const SeenBuff_59_SyncCell<GraphicBufferClass> as *mut SeenBuff_59_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_60_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_60_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_60_SyncCell<T> {}

unsafe fn __static_init_LogicPage_60() -> LogicPage_60_SyncCell<*mut GraphicBufferClass> {
    LogicPage_60_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static LogicPage_60: std::sync::OnceLock<LogicPage_60_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_60_get() -> &'static *mut GraphicBufferClass {
    &LogicPage_60.get_or_init(|| unsafe { __static_init_LogicPage_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_60_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = LogicPage_60.get_or_init(|| unsafe { __static_init_LogicPage_60() });
    &mut (*(cell as *const LogicPage_60_SyncCell<*mut GraphicBufferClass> as *mut LogicPage_60_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_61_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_61_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_61_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_61() -> GameToPlay_61_SyncCell<GameType> {
    GameToPlay_61_SyncCell(unsafe {  GameType_GAME_NORMAL 
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_61: std::sync::OnceLock<GameToPlay_61_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_61_get() -> &'static GameType {
    &GameToPlay_61.get_or_init(|| unsafe { __static_init_GameToPlay_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_61_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_61.get_or_init(|| unsafe { __static_init_GameToPlay_61() });
    &mut (*(cell as *const GameToPlay_61_SyncCell<GameType> as *mut GameToPlay_61_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Weapons_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Weapons_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Weapons_62_SyncCell<T> {}
unsafe impl<T> Send for Weapons_62_SyncCell<T> {}

unsafe fn __static_init_Weapons_62() -> Weapons_62_SyncCell<[WeaponTypeClass; 25]> {
    Weapons_62_SyncCell(unsafe { 
        std::array::from_fn::<_, 25, _>(|_| {
            let mut __v: WeaponTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static Weapons_62: std::sync::OnceLock<Weapons_62_SyncCell<[WeaponTypeClass; 25]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Weapons_62_get() -> &'static [WeaponTypeClass; 25] {
    &Weapons_62.get_or_init(|| unsafe { __static_init_Weapons_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Weapons_62_get_mut() -> &'static mut [WeaponTypeClass; 25] {
    let cell = Weapons_62.get_or_init(|| unsafe { __static_init_Weapons_62() });
    &mut (*(cell as *const Weapons_62_SyncCell<[WeaponTypeClass; 25]> as *mut Weapons_62_SyncCell<[WeaponTypeClass; 25]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMouseX_21_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMouseX_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMouseX_21_SyncCell<T> {}
unsafe impl<T> Send for StubMouseX_21_SyncCell<T> {}

unsafe fn __static_init_StubMouseX_21() -> StubMouseX_21_SyncCell<i32> {
    StubMouseX_21_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubMouseX_21: std::sync::OnceLock<StubMouseX_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMouseX_21_get() -> &'static i32 {
    &StubMouseX_21.get_or_init(|| unsafe { __static_init_StubMouseX_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMouseX_21_get_mut() -> &'static mut i32 {
    let cell = StubMouseX_21.get_or_init(|| unsafe { __static_init_StubMouseX_21() });
    &mut (*(cell as *const StubMouseX_21_SyncCell<i32> as *mut StubMouseX_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMouseY_22_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMouseY_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMouseY_22_SyncCell<T> {}
unsafe impl<T> Send for StubMouseY_22_SyncCell<T> {}

unsafe fn __static_init_StubMouseY_22() -> StubMouseY_22_SyncCell<i32> {
    StubMouseY_22_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubMouseY_22: std::sync::OnceLock<StubMouseY_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMouseY_22_get() -> &'static i32 {
    &StubMouseY_22.get_or_init(|| unsafe { __static_init_StubMouseY_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMouseY_22_get_mut() -> &'static mut i32 {
    let cell = StubMouseY_22.get_or_init(|| unsafe { __static_init_StubMouseY_22() });
    &mut (*(cell as *const StubMouseY_22_SyncCell<i32> as *mut StubMouseY_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSoundCalls_23_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSoundCalls_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSoundCalls_23_SyncCell<T> {}
unsafe impl<T> Send for StubSoundCalls_23_SyncCell<T> {}

unsafe fn __static_init_StubSoundCalls_23() -> StubSoundCalls_23_SyncCell<i32> {
    StubSoundCalls_23_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubSoundCalls_23: std::sync::OnceLock<StubSoundCalls_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSoundCalls_23_get() -> &'static i32 {
    &StubSoundCalls_23.get_or_init(|| unsafe { __static_init_StubSoundCalls_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSoundCalls_23_get_mut() -> &'static mut i32 {
    let cell = StubSoundCalls_23.get_or_init(|| unsafe { __static_init_StubSoundCalls_23() });
    &mut (*(cell as *const StubSoundCalls_23_SyncCell<i32> as *mut StubSoundCalls_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubExplosionCalls_24_SyncCell<T>(T);
impl<T> std::ops::Deref for StubExplosionCalls_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubExplosionCalls_24_SyncCell<T> {}
unsafe impl<T> Send for StubExplosionCalls_24_SyncCell<T> {}

unsafe fn __static_init_StubExplosionCalls_24() -> StubExplosionCalls_24_SyncCell<i32> {
    StubExplosionCalls_24_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubExplosionCalls_24: std::sync::OnceLock<StubExplosionCalls_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionCalls_24_get() -> &'static i32 {
    &StubExplosionCalls_24.get_or_init(|| unsafe { __static_init_StubExplosionCalls_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionCalls_24_get_mut() -> &'static mut i32 {
    let cell = StubExplosionCalls_24.get_or_init(|| unsafe { __static_init_StubExplosionCalls_24() });
    &mut (*(cell as *const StubExplosionCalls_24_SyncCell<i32> as *mut StubExplosionCalls_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubExplosionStrength_25_SyncCell<T>(T);
impl<T> std::ops::Deref for StubExplosionStrength_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubExplosionStrength_25_SyncCell<T> {}
unsafe impl<T> Send for StubExplosionStrength_25_SyncCell<T> {}

unsafe fn __static_init_StubExplosionStrength_25() -> StubExplosionStrength_25_SyncCell<u32> {
    StubExplosionStrength_25_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static StubExplosionStrength_25: std::sync::OnceLock<StubExplosionStrength_25_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionStrength_25_get() -> &'static u32 {
    &StubExplosionStrength_25.get_or_init(|| unsafe { __static_init_StubExplosionStrength_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionStrength_25_get_mut() -> &'static mut u32 {
    let cell = StubExplosionStrength_25.get_or_init(|| unsafe { __static_init_StubExplosionStrength_25() });
    &mut (*(cell as *const StubExplosionStrength_25_SyncCell<u32> as *mut StubExplosionStrength_25_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubExplosionCoord_26_SyncCell<T>(T);
impl<T> std::ops::Deref for StubExplosionCoord_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubExplosionCoord_26_SyncCell<T> {}
unsafe impl<T> Send for StubExplosionCoord_26_SyncCell<T> {}

unsafe fn __static_init_StubExplosionCoord_26() -> StubExplosionCoord_26_SyncCell<u32> {
    StubExplosionCoord_26_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static StubExplosionCoord_26: std::sync::OnceLock<StubExplosionCoord_26_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionCoord_26_get() -> &'static u32 {
    &StubExplosionCoord_26.get_or_init(|| unsafe { __static_init_StubExplosionCoord_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionCoord_26_get_mut() -> &'static mut u32 {
    let cell = StubExplosionCoord_26.get_or_init(|| unsafe { __static_init_StubExplosionCoord_26() });
    &mut (*(cell as *const StubExplosionCoord_26_SyncCell<u32> as *mut StubExplosionCoord_26_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubExplosionWarhead_27_SyncCell<T>(T);
impl<T> std::ops::Deref for StubExplosionWarhead_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubExplosionWarhead_27_SyncCell<T> {}
unsafe impl<T> Send for StubExplosionWarhead_27_SyncCell<T> {}

unsafe fn __static_init_StubExplosionWarhead_27() -> StubExplosionWarhead_27_SyncCell<WarheadType> {
    StubExplosionWarhead_27_SyncCell(unsafe {  WarheadType_WARHEAD_NONE 
    })
}

/// The static, initialised exactly once.
pub static StubExplosionWarhead_27: std::sync::OnceLock<StubExplosionWarhead_27_SyncCell<WarheadType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionWarhead_27_get() -> &'static WarheadType {
    &StubExplosionWarhead_27.get_or_init(|| unsafe { __static_init_StubExplosionWarhead_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubExplosionWarhead_27_get_mut() -> &'static mut WarheadType {
    let cell = StubExplosionWarhead_27.get_or_init(|| unsafe { __static_init_StubExplosionWarhead_27() });
    &mut (*(cell as *const StubExplosionWarhead_27_SyncCell<WarheadType> as *mut StubExplosionWarhead_27_SyncCell<WarheadType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubGdiEndingCalls_28_SyncCell<T>(T);
impl<T> std::ops::Deref for StubGdiEndingCalls_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubGdiEndingCalls_28_SyncCell<T> {}
unsafe impl<T> Send for StubGdiEndingCalls_28_SyncCell<T> {}

unsafe fn __static_init_StubGdiEndingCalls_28() -> StubGdiEndingCalls_28_SyncCell<i32> {
    StubGdiEndingCalls_28_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubGdiEndingCalls_28: std::sync::OnceLock<StubGdiEndingCalls_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubGdiEndingCalls_28_get() -> &'static i32 {
    &StubGdiEndingCalls_28.get_or_init(|| unsafe { __static_init_StubGdiEndingCalls_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubGdiEndingCalls_28_get_mut() -> &'static mut i32 {
    let cell = StubGdiEndingCalls_28.get_or_init(|| unsafe { __static_init_StubGdiEndingCalls_28() });
    &mut (*(cell as *const StubGdiEndingCalls_28_SyncCell<i32> as *mut StubGdiEndingCalls_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubHeapSize_29_SyncCell<T>(T);
impl<T> std::ops::Deref for StubHeapSize_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubHeapSize_29_SyncCell<T> {}
unsafe impl<T> Send for StubHeapSize_29_SyncCell<T> {}

unsafe fn __static_init_StubHeapSize_29() -> StubHeapSize_29_SyncCell<i64> {
    StubHeapSize_29_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static StubHeapSize_29: std::sync::OnceLock<StubHeapSize_29_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubHeapSize_29_get() -> &'static i64 {
    &StubHeapSize_29.get_or_init(|| unsafe { __static_init_StubHeapSize_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubHeapSize_29_get_mut() -> &'static mut i64 {
    let cell = StubHeapSize_29.get_or_init(|| unsafe { __static_init_StubHeapSize_29() });
    &mut (*(cell as *const StubHeapSize_29_SyncCell<i64> as *mut StubHeapSize_29_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubRamFree_30_SyncCell<T>(T);
impl<T> std::ops::Deref for StubRamFree_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubRamFree_30_SyncCell<T> {}
unsafe impl<T> Send for StubRamFree_30_SyncCell<T> {}

unsafe fn __static_init_StubRamFree_30() -> StubRamFree_30_SyncCell<i64> {
    StubRamFree_30_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static StubRamFree_30: std::sync::OnceLock<StubRamFree_30_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubRamFree_30_get() -> &'static i64 {
    &StubRamFree_30.get_or_init(|| unsafe { __static_init_StubRamFree_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubRamFree_30_get_mut() -> &'static mut i64 {
    let cell = StubRamFree_30.get_or_init(|| unsafe { __static_init_StubRamFree_30() });
    &mut (*(cell as *const StubRamFree_30_SyncCell<i64> as *mut StubRamFree_30_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTotalRamFree_31_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTotalRamFree_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTotalRamFree_31_SyncCell<T> {}
unsafe impl<T> Send for StubTotalRamFree_31_SyncCell<T> {}

unsafe fn __static_init_StubTotalRamFree_31() -> StubTotalRamFree_31_SyncCell<i64> {
    StubTotalRamFree_31_SyncCell(unsafe {  0_i64 
    })
}

/// The static, initialised exactly once.
pub static StubTotalRamFree_31: std::sync::OnceLock<StubTotalRamFree_31_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTotalRamFree_31_get() -> &'static i64 {
    &StubTotalRamFree_31.get_or_init(|| unsafe { __static_init_StubTotalRamFree_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTotalRamFree_31_get_mut() -> &'static mut i64 {
    let cell = StubTotalRamFree_31.get_or_init(|| unsafe { __static_init_StubTotalRamFree_31() });
    &mut (*(cell as *const StubTotalRamFree_31_SyncCell<i64> as *mut StubTotalRamFree_31_SyncCell<i64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSetLogicPageCalls_32_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSetLogicPageCalls_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSetLogicPageCalls_32_SyncCell<T> {}
unsafe impl<T> Send for StubSetLogicPageCalls_32_SyncCell<T> {}

unsafe fn __static_init_StubSetLogicPageCalls_32() -> StubSetLogicPageCalls_32_SyncCell<i32> {
    StubSetLogicPageCalls_32_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubSetLogicPageCalls_32: std::sync::OnceLock<StubSetLogicPageCalls_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSetLogicPageCalls_32_get() -> &'static i32 {
    &StubSetLogicPageCalls_32.get_or_init(|| unsafe { __static_init_StubSetLogicPageCalls_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSetLogicPageCalls_32_get_mut() -> &'static mut i32 {
    let cell = StubSetLogicPageCalls_32.get_or_init(|| unsafe { __static_init_StubSetLogicPageCalls_32() });
    &mut (*(cell as *const StubSetLogicPageCalls_32_SyncCell<i32> as *mut StubSetLogicPageCalls_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubAircraftConstructCalls_7_SyncCell<T>(T);
impl<T> std::ops::Deref for StubAircraftConstructCalls_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubAircraftConstructCalls_7_SyncCell<T> {}
unsafe impl<T> Send for StubAircraftConstructCalls_7_SyncCell<T> {}

unsafe fn __static_init_StubAircraftConstructCalls_7() -> StubAircraftConstructCalls_7_SyncCell<i32> {
    StubAircraftConstructCalls_7_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubAircraftConstructCalls_7: std::sync::OnceLock<StubAircraftConstructCalls_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubAircraftConstructCalls_7_get() -> &'static i32 {
    &StubAircraftConstructCalls_7.get_or_init(|| unsafe { __static_init_StubAircraftConstructCalls_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubAircraftConstructCalls_7_get_mut() -> &'static mut i32 {
    let cell = StubAircraftConstructCalls_7.get_or_init(|| unsafe { __static_init_StubAircraftConstructCalls_7() });
    &mut (*(cell as *const StubAircraftConstructCalls_7_SyncCell<i32> as *mut StubAircraftConstructCalls_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLastAircraftType_8_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLastAircraftType_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLastAircraftType_8_SyncCell<T> {}
unsafe impl<T> Send for StubLastAircraftType_8_SyncCell<T> {}

unsafe fn __static_init_StubLastAircraftType_8() -> StubLastAircraftType_8_SyncCell<AircraftType> {
    StubLastAircraftType_8_SyncCell(unsafe {  AircraftType_AIRCRAFT_NONE 
    })
}

/// The static, initialised exactly once.
pub static StubLastAircraftType_8: std::sync::OnceLock<StubLastAircraftType_8_SyncCell<AircraftType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLastAircraftType_8_get() -> &'static AircraftType {
    &StubLastAircraftType_8.get_or_init(|| unsafe { __static_init_StubLastAircraftType_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLastAircraftType_8_get_mut() -> &'static mut AircraftType {
    let cell = StubLastAircraftType_8.get_or_init(|| unsafe { __static_init_StubLastAircraftType_8() });
    &mut (*(cell as *const StubLastAircraftType_8_SyncCell<AircraftType> as *mut StubLastAircraftType_8_SyncCell<AircraftType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLastAircraftHouse_9_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLastAircraftHouse_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLastAircraftHouse_9_SyncCell<T> {}
unsafe impl<T> Send for StubLastAircraftHouse_9_SyncCell<T> {}

unsafe fn __static_init_StubLastAircraftHouse_9() -> StubLastAircraftHouse_9_SyncCell<HousesType> {
    StubLastAircraftHouse_9_SyncCell(unsafe {  HousesType_HOUSE_NONE 
    })
}

/// The static, initialised exactly once.
pub static StubLastAircraftHouse_9: std::sync::OnceLock<StubLastAircraftHouse_9_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLastAircraftHouse_9_get() -> &'static HousesType {
    &StubLastAircraftHouse_9.get_or_init(|| unsafe { __static_init_StubLastAircraftHouse_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLastAircraftHouse_9_get_mut() -> &'static mut HousesType {
    let cell = StubLastAircraftHouse_9.get_or_init(|| unsafe { __static_init_StubLastAircraftHouse_9() });
    &mut (*(cell as *const StubLastAircraftHouse_9_SyncCell<HousesType> as *mut StubLastAircraftHouse_9_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubAircraftUnlimboCalls_10_SyncCell<T>(T);
impl<T> std::ops::Deref for StubAircraftUnlimboCalls_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubAircraftUnlimboCalls_10_SyncCell<T> {}
unsafe impl<T> Send for StubAircraftUnlimboCalls_10_SyncCell<T> {}

unsafe fn __static_init_StubAircraftUnlimboCalls_10() -> StubAircraftUnlimboCalls_10_SyncCell<i32> {
    StubAircraftUnlimboCalls_10_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubAircraftUnlimboCalls_10: std::sync::OnceLock<StubAircraftUnlimboCalls_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubAircraftUnlimboCalls_10_get() -> &'static i32 {
    &StubAircraftUnlimboCalls_10.get_or_init(|| unsafe { __static_init_StubAircraftUnlimboCalls_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubAircraftUnlimboCalls_10_get_mut() -> &'static mut i32 {
    let cell = StubAircraftUnlimboCalls_10.get_or_init(|| unsafe { __static_init_StubAircraftUnlimboCalls_10() });
    &mut (*(cell as *const StubAircraftUnlimboCalls_10_SyncCell<i32> as *mut StubAircraftUnlimboCalls_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLastUnlimboCoord_11_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLastUnlimboCoord_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLastUnlimboCoord_11_SyncCell<T> {}
unsafe impl<T> Send for StubLastUnlimboCoord_11_SyncCell<T> {}

unsafe fn __static_init_StubLastUnlimboCoord_11() -> StubLastUnlimboCoord_11_SyncCell<u32> {
    StubLastUnlimboCoord_11_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static StubLastUnlimboCoord_11: std::sync::OnceLock<StubLastUnlimboCoord_11_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLastUnlimboCoord_11_get() -> &'static u32 {
    &StubLastUnlimboCoord_11.get_or_init(|| unsafe { __static_init_StubLastUnlimboCoord_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLastUnlimboCoord_11_get_mut() -> &'static mut u32 {
    let cell = StubLastUnlimboCoord_11.get_or_init(|| unsafe { __static_init_StubLastUnlimboCoord_11() });
    &mut (*(cell as *const StubLastUnlimboCoord_11_SyncCell<u32> as *mut StubLastUnlimboCoord_11_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLastUnlimboDir_12_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLastUnlimboDir_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLastUnlimboDir_12_SyncCell<T> {}
unsafe impl<T> Send for StubLastUnlimboDir_12_SyncCell<T> {}

unsafe fn __static_init_StubLastUnlimboDir_12() -> StubLastUnlimboDir_12_SyncCell<DirType> {
    StubLastUnlimboDir_12_SyncCell(unsafe {  DirType_DIR_N 
    })
}

/// The static, initialised exactly once.
pub static StubLastUnlimboDir_12: std::sync::OnceLock<StubLastUnlimboDir_12_SyncCell<DirType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLastUnlimboDir_12_get() -> &'static DirType {
    &StubLastUnlimboDir_12.get_or_init(|| unsafe { __static_init_StubLastUnlimboDir_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLastUnlimboDir_12_get_mut() -> &'static mut DirType {
    let cell = StubLastUnlimboDir_12.get_or_init(|| unsafe { __static_init_StubLastUnlimboDir_12() });
    &mut (*(cell as *const StubLastUnlimboDir_12_SyncCell<DirType> as *mut StubLastUnlimboDir_12_SyncCell<DirType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubAnimCalls_13_SyncCell<T>(T);
impl<T> std::ops::Deref for StubAnimCalls_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubAnimCalls_13_SyncCell<T> {}
unsafe impl<T> Send for StubAnimCalls_13_SyncCell<T> {}

unsafe fn __static_init_StubAnimCalls_13() -> StubAnimCalls_13_SyncCell<i32> {
    StubAnimCalls_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StubAnimCalls_13: std::sync::OnceLock<StubAnimCalls_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubAnimCalls_13_get() -> &'static i32 {
    &StubAnimCalls_13.get_or_init(|| unsafe { __static_init_StubAnimCalls_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubAnimCalls_13_get_mut() -> &'static mut i32 {
    let cell = StubAnimCalls_13.get_or_init(|| unsafe { __static_init_StubAnimCalls_13() });
    &mut (*(cell as *const StubAnimCalls_13_SyncCell<i32> as *mut StubAnimCalls_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLastAnim_14_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLastAnim_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLastAnim_14_SyncCell<T> {}
unsafe impl<T> Send for StubLastAnim_14_SyncCell<T> {}

unsafe fn __static_init_StubLastAnim_14() -> StubLastAnim_14_SyncCell<AnimType> {
    StubLastAnim_14_SyncCell(unsafe {  AnimType_ANIM_NONE 
    })
}

/// The static, initialised exactly once.
pub static StubLastAnim_14: std::sync::OnceLock<StubLastAnim_14_SyncCell<AnimType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLastAnim_14_get() -> &'static AnimType {
    &StubLastAnim_14.get_or_init(|| unsafe { __static_init_StubLastAnim_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLastAnim_14_get_mut() -> &'static mut AnimType {
    let cell = StubLastAnim_14.get_or_init(|| unsafe { __static_init_StubLastAnim_14() });
    &mut (*(cell as *const StubLastAnim_14_SyncCell<AnimType> as *mut StubLastAnim_14_SyncCell<AnimType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLastAnimCoord_15_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLastAnimCoord_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLastAnimCoord_15_SyncCell<T> {}
unsafe impl<T> Send for StubLastAnimCoord_15_SyncCell<T> {}

unsafe fn __static_init_StubLastAnimCoord_15() -> StubLastAnimCoord_15_SyncCell<u32> {
    StubLastAnimCoord_15_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static StubLastAnimCoord_15: std::sync::OnceLock<StubLastAnimCoord_15_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLastAnimCoord_15_get() -> &'static u32 {
    &StubLastAnimCoord_15.get_or_init(|| unsafe { __static_init_StubLastAnimCoord_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLastAnimCoord_15_get_mut() -> &'static mut u32 {
    let cell = StubLastAnimCoord_15.get_or_init(|| unsafe { __static_init_StubLastAnimCoord_15() });
    &mut (*(cell as *const StubLastAnimCoord_15_SyncCell<u32> as *mut StubLastAnimCoord_15_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Enabled_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Enabled_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Enabled_3_SyncCell<T> {}
unsafe impl<T> Send for Enabled_3_SyncCell<T> {}

unsafe fn __static_init_Enabled_3() -> Enabled_3_SyncCell<i32> {
    Enabled_3_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Enabled_3: std::sync::OnceLock<Enabled_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Enabled_3_get() -> &'static i32 {
    &Enabled_3.get_or_init(|| unsafe { __static_init_Enabled_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Enabled_3_get_mut() -> &'static mut i32 {
    let cell = Enabled_3.get_or_init(|| unsafe { __static_init_Enabled_3() });
    &mut (*(cell as *const Enabled_3_SyncCell<i32> as *mut Enabled_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PageUsage_4_SyncCell<T>(T);
impl<T> std::ops::Deref for PageUsage_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PageUsage_4_SyncCell<T> {}
unsafe impl<T> Send for PageUsage_4_SyncCell<T> {}

unsafe fn __static_init_PageUsage_4() -> PageUsage_4_SyncCell<[*mut MonoClass; 16]> {
    PageUsage_4_SyncCell(unsafe {  [std::ptr::null_mut(); 16] 
    })
}

/// The static, initialised exactly once.
pub static PageUsage_4: std::sync::OnceLock<PageUsage_4_SyncCell<[*mut MonoClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PageUsage_4_get() -> &'static [*mut MonoClass; 16] {
    &PageUsage_4.get_or_init(|| unsafe { __static_init_PageUsage_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PageUsage_4_get_mut() -> &'static mut [*mut MonoClass; 16] {
    let cell = PageUsage_4.get_or_init(|| unsafe { __static_init_PageUsage_4() });
    &mut (*(cell as *const PageUsage_4_SyncCell<[*mut MonoClass; 16]> as *mut PageUsage_4_SyncCell<[*mut MonoClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EnableCalls_5_SyncCell<T>(T);
impl<T> std::ops::Deref for EnableCalls_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EnableCalls_5_SyncCell<T> {}
unsafe impl<T> Send for EnableCalls_5_SyncCell<T> {}

unsafe fn __static_init_EnableCalls_5() -> EnableCalls_5_SyncCell<i32> {
    EnableCalls_5_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static EnableCalls_5: std::sync::OnceLock<EnableCalls_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EnableCalls_5_get() -> &'static i32 {
    &EnableCalls_5.get_or_init(|| unsafe { __static_init_EnableCalls_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EnableCalls_5_get_mut() -> &'static mut i32 {
    let cell = EnableCalls_5.get_or_init(|| unsafe { __static_init_EnableCalls_5() });
    &mut (*(cell as *const EnableCalls_5_SyncCell<i32> as *mut EnableCalls_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DisableCalls_6_SyncCell<T>(T);
impl<T> std::ops::Deref for DisableCalls_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DisableCalls_6_SyncCell<T> {}
unsafe impl<T> Send for DisableCalls_6_SyncCell<T> {}

unsafe fn __static_init_DisableCalls_6() -> DisableCalls_6_SyncCell<i32> {
    DisableCalls_6_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static DisableCalls_6: std::sync::OnceLock<DisableCalls_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DisableCalls_6_get() -> &'static i32 {
    &DisableCalls_6.get_or_init(|| unsafe { __static_init_DisableCalls_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DisableCalls_6_get_mut() -> &'static mut i32 {
    let cell = DisableCalls_6.get_or_init(|| unsafe { __static_init_DisableCalls_6() });
    &mut (*(cell as *const DisableCalls_6_SyncCell<i32> as *mut DisableCalls_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AsPointerResult_0_SyncCell<T>(T);
impl<T> std::ops::Deref for AsPointerResult_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AsPointerResult_0_SyncCell<T> {}
unsafe impl<T> Send for AsPointerResult_0_SyncCell<T> {}

unsafe fn __static_init_AsPointerResult_0() -> AsPointerResult_0_SyncCell<*mut HouseClass> {
    AsPointerResult_0_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static AsPointerResult_0: std::sync::OnceLock<AsPointerResult_0_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AsPointerResult_0_get() -> &'static *mut HouseClass {
    &AsPointerResult_0.get_or_init(|| unsafe { __static_init_AsPointerResult_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AsPointerResult_0_get_mut() -> &'static mut *mut HouseClass {
    let cell = AsPointerResult_0.get_or_init(|| unsafe { __static_init_AsPointerResult_0() });
    &mut (*(cell as *const AsPointerResult_0_SyncCell<*mut HouseClass> as *mut AsPointerResult_0_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AsPointerCalls_1_SyncCell<T>(T);
impl<T> std::ops::Deref for AsPointerCalls_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AsPointerCalls_1_SyncCell<T> {}
unsafe impl<T> Send for AsPointerCalls_1_SyncCell<T> {}

unsafe fn __static_init_AsPointerCalls_1() -> AsPointerCalls_1_SyncCell<i32> {
    AsPointerCalls_1_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static AsPointerCalls_1: std::sync::OnceLock<AsPointerCalls_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AsPointerCalls_1_get() -> &'static i32 {
    &AsPointerCalls_1.get_or_init(|| unsafe { __static_init_AsPointerCalls_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AsPointerCalls_1_get_mut() -> &'static mut i32 {
    let cell = AsPointerCalls_1.get_or_init(|| unsafe { __static_init_AsPointerCalls_1() });
    &mut (*(cell as *const AsPointerCalls_1_SyncCell<i32> as *mut AsPointerCalls_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastAsPointerHouse_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LastAsPointerHouse_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastAsPointerHouse_2_SyncCell<T> {}
unsafe impl<T> Send for LastAsPointerHouse_2_SyncCell<T> {}

unsafe fn __static_init_LastAsPointerHouse_2() -> LastAsPointerHouse_2_SyncCell<HousesType> {
    LastAsPointerHouse_2_SyncCell(unsafe {  HousesType_HOUSE_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastAsPointerHouse_2: std::sync::OnceLock<LastAsPointerHouse_2_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastAsPointerHouse_2_get() -> &'static HousesType {
    &LastAsPointerHouse_2.get_or_init(|| unsafe { __static_init_LastAsPointerHouse_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastAsPointerHouse_2_get_mut() -> &'static mut HousesType {
    let cell = LastAsPointerHouse_2.get_or_init(|| unsafe { __static_init_LastAsPointerHouse_2() });
    &mut (*(cell as *const LastAsPointerHouse_2_SyncCell<HousesType> as *mut LastAsPointerHouse_2_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClearCalls_16_SyncCell<T>(T);
impl<T> std::ops::Deref for ClearCalls_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClearCalls_16_SyncCell<T> {}
unsafe impl<T> Send for ClearCalls_16_SyncCell<T> {}

unsafe fn __static_init_ClearCalls_16() -> ClearCalls_16_SyncCell<i32> {
    ClearCalls_16_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ClearCalls_16: std::sync::OnceLock<ClearCalls_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClearCalls_16_get() -> &'static i32 {
    &ClearCalls_16.get_or_init(|| unsafe { __static_init_ClearCalls_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClearCalls_16_get_mut() -> &'static mut i32 {
    let cell = ClearCalls_16.get_or_init(|| unsafe { __static_init_ClearCalls_16() });
    &mut (*(cell as *const ClearCalls_16_SyncCell<i32> as *mut ClearCalls_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CheckCalls_17_SyncCell<T>(T);
impl<T> std::ops::Deref for CheckCalls_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CheckCalls_17_SyncCell<T> {}
unsafe impl<T> Send for CheckCalls_17_SyncCell<T> {}

unsafe fn __static_init_CheckCalls_17() -> CheckCalls_17_SyncCell<i32> {
    CheckCalls_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CheckCalls_17: std::sync::OnceLock<CheckCalls_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CheckCalls_17_get() -> &'static i32 {
    &CheckCalls_17.get_or_init(|| unsafe { __static_init_CheckCalls_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CheckCalls_17_get_mut() -> &'static mut i32 {
    let cell = CheckCalls_17.get_or_init(|| unsafe { __static_init_CheckCalls_17() });
    &mut (*(cell as *const CheckCalls_17_SyncCell<i32> as *mut CheckCalls_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GetCalls_18_SyncCell<T>(T);
impl<T> std::ops::Deref for GetCalls_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GetCalls_18_SyncCell<T> {}
unsafe impl<T> Send for GetCalls_18_SyncCell<T> {}

unsafe fn __static_init_GetCalls_18() -> GetCalls_18_SyncCell<i32> {
    GetCalls_18_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GetCalls_18: std::sync::OnceLock<GetCalls_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GetCalls_18_get() -> &'static i32 {
    &GetCalls_18.get_or_init(|| unsafe { __static_init_GetCalls_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GetCalls_18_get_mut() -> &'static mut i32 {
    let cell = GetCalls_18.get_or_init(|| unsafe { __static_init_GetCalls_18() });
    &mut (*(cell as *const GetCalls_18_SyncCell<i32> as *mut GetCalls_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CheckResult_19_SyncCell<T>(T);
impl<T> std::ops::Deref for CheckResult_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CheckResult_19_SyncCell<T> {}
unsafe impl<T> Send for CheckResult_19_SyncCell<T> {}

unsafe fn __static_init_CheckResult_19() -> CheckResult_19_SyncCell<i32> {
    CheckResult_19_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CheckResult_19: std::sync::OnceLock<CheckResult_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CheckResult_19_get() -> &'static i32 {
    &CheckResult_19.get_or_init(|| unsafe { __static_init_CheckResult_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CheckResult_19_get_mut() -> &'static mut i32 {
    let cell = CheckResult_19.get_or_init(|| unsafe { __static_init_CheckResult_19() });
    &mut (*(cell as *const CheckResult_19_SyncCell<i32> as *mut CheckResult_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GetResult_20_SyncCell<T>(T);
impl<T> std::ops::Deref for GetResult_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GetResult_20_SyncCell<T> {}
unsafe impl<T> Send for GetResult_20_SyncCell<T> {}

unsafe fn __static_init_GetResult_20() -> GetResult_20_SyncCell<i32> {
    GetResult_20_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static GetResult_20: std::sync::OnceLock<GetResult_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GetResult_20_get() -> &'static i32 {
    &GetResult_20.get_or_init(|| unsafe { __static_init_GetResult_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GetResult_20_get_mut() -> &'static mut i32 {
    let cell = GetResult_20.get_or_init(|| unsafe { __static_init_GetResult_20() });
    &mut (*(cell as *const GetResult_20_SyncCell<i32> as *mut GetResult_20_SyncCell<i32>)).0
}
pub unsafe fn Debug_Key_65(mut input: u32) {
    if (!(input != 0)) || (((input) & (KeyNumType_KN_BUTTON as u32)) != 0) {
        return;
    }
    if (*Debug_Flag_41_get_mut()) {
        'switch: {
            match { input } {
                __v if __v == (KeyNumType_KN_L as u32) => {
                    if ((*NetMonoMode_48_get_mut()) != 0) {
                        (*NetMonoMode_48_get_mut()) = 0;
                    } else {
                        (*NetMonoMode_48_get_mut()) = 1;
                    }
                    (*NewMonoMode_49_get_mut()) = 1;
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_K as i32) | (KeyNumType_KN_CTRL_BIT as i32)) as u32) =>
                {
                    (*ScreenRecording_47_get_mut()) = true;
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_K as u32) => {
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_P as u32) => {
                    (unsafe { Keyboard::Clear() });
                    'loop_: while !((unsafe { Keyboard::Check() }) != 0) {
                        (unsafe { Self_Regulate_70() });
                        (unsafe { Sound_Callback_35() });
                    }
                    (unsafe { Keyboard::Clear() });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_O as u32) => {
                    {
                        let mut air: *mut AircraftClass = {
                            let mut __p: *mut AircraftClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            AircraftClass::construct(
                                __p,
                                AircraftType_AIRCRAFT_ORCA,
                                (*(*(*PlayerPtr_53_get_mut()))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !(air).is_null() {
                            (*air).Altitude = 0;
                            (unsafe {
                                AircraftClass::Unlimbo(
                                    &raw mut (*air),
                                    (unsafe {
                                        MapClass::Pixel_To_Coord(
                                            &raw mut (*Map_54_get_mut()),
                                            (unsafe { Get_Mouse_X_33() }),
                                            (unsafe { Get_Mouse_Y_34() }),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_B as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    {
                        (*Debug_Instant_Build_46_get_mut()) =
                            (((*Debug_Instant_Build_46_get_mut()) as i32)
                                ^ 1)
                                != 0;
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_B as u32) => {
                    {
                        let mut air: *mut AircraftClass = {
                            let mut __p: *mut AircraftClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            AircraftClass::construct(
                                __p,
                                AircraftType_AIRCRAFT_HELICOPTER,
                                (*(*(*PlayerPtr_53_get_mut()))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !(air).is_null() {
                            (*air).Altitude = 0;
                            (unsafe {
                                AircraftClass::Unlimbo(
                                    &raw mut (*air),
                                    (unsafe {
                                        MapClass::Pixel_To_Coord(
                                            &raw mut (*Map_54_get_mut()),
                                            (unsafe { Get_Mouse_X_33() }),
                                            (unsafe { Get_Mouse_Y_34() }),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_T as u32) => {
                    {
                        let mut air: *mut AircraftClass = {
                            let mut __p: *mut AircraftClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            AircraftClass::construct(
                                __p,
                                AircraftType_AIRCRAFT_TRANSPORT,
                                (*(*(*PlayerPtr_53_get_mut()))
                                .Class)
                                    .House,
                            );
                            __p
                        };
                        if !(air).is_null() {
                            (*air).Altitude = 0;
                            (unsafe {
                                AircraftClass::Unlimbo(
                                    &raw mut (*air),
                                    (unsafe {
                                        MapClass::Pixel_To_Coord(
                                            &raw mut (*Map_54_get_mut()),
                                            (unsafe { Get_Mouse_X_33() }),
                                            (unsafe { Get_Mouse_Y_34() }),
                                        )
                                    }),
                                    DirType_DIR_N,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_GRAVE as u32) => {
                    {
                        let mut __p: *mut AnimClass = Box::leak(Box::new(std::mem::zeroed()));
                        AnimClass::construct(
                            __p,
                            AnimType_ANIM_ART_EXP1,
                            (unsafe {
                                MapClass::Pixel_To_Coord(
                                    &raw mut (*Map_54_get_mut()),
                                    (unsafe { Get_Mouse_X_33() }),
                                    (unsafe { Get_Mouse_Y_34() }),
                                )
                            }),
                        );
                        __p
                    };
                    (unsafe {
                        Explosion_Damage_64(
                            (unsafe {
                                MapClass::Pixel_To_Coord(
                                    &raw mut (*Map_54_get_mut()),
                                    (unsafe { Get_Mouse_X_33() }),
                                    (unsafe { Get_Mouse_Y_34() }),
                                )
                            }),
                            250_u32,
                            std::ptr::null_mut(),
                            WarheadType_WARHEAD_HE,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_Z as u32) => {
                    (unsafe { GDI_Ending_36() });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_C as u32) => {
                    (*Debug_Cheat_42_get_mut()) =
                        (((*Debug_Cheat_42_get_mut()) as i32)
                            == (false as i32));
                    (*(*PlayerPtr_53_get_mut()))
                        .IsRecalcNeeded = true;
                    (unsafe {
                        HouseClass::Add_Nuke_Piece(
                            &raw mut (*(*PlayerPtr_53_get_mut())),
                            -1_i32,
                        )
                    });
                    (unsafe {
                        HouseClass::Add_Nuke_Piece(
                            &raw mut (*(*PlayerPtr_53_get_mut())),
                            -1_i32,
                        )
                    });
                    (unsafe {
                        HouseClass::Add_Nuke_Piece(
                            &raw mut (*(*PlayerPtr_53_get_mut())),
                            -1_i32,
                        )
                    });
                    if !((*ScenarioInit_52_get_mut()) != 0) {
                        (unsafe {
                            MapClass::Recalc(
                                &raw mut (*Map_54_get_mut()),
                            )
                        });
                        {
                            let mut index: i32 = 0;
                            'loop_: while ((index)
                                < (unsafe {
                                    BuildingHeapClass::Count(
                                        &raw mut (*Buildings_56_get_mut()),
                                    )
                                }))
                            {
                                'for_body: {
                                    (unsafe {
                                        BuildingClass::Update_Buildables(
                                            &raw mut (*(unsafe {
                                                BuildingHeapClass::Ptr(
                                                    &raw mut (*Buildings_56_get_mut()),
                                                    index,
                                                )
                                            })),
                                        )
                                    });
                                }
                                index.postfix_inc();
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_Z as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    if ((*map_x_66_get_mut()) == (-1_i32)) {
                        (*map_x_66_get_mut()) =
                            (*Map_54_get_mut()).MapCellX;
                        (*map_y_67_get_mut()) =
                            (*Map_54_get_mut()).MapCellY;
                        (*map_width_68_get_mut()) =
                            (*Map_54_get_mut()).MapCellWidth;
                        (*map_height_69_get_mut()) =
                            (*Map_54_get_mut()).MapCellHeight;
                        (*Map_54_get_mut()).MapCellX = 1;
                        (*Map_54_get_mut()).MapCellY = 1;
                        (*Map_54_get_mut()).MapCellWidth = 62;
                        (*Map_54_get_mut()).MapCellHeight = 62;
                    } else {
                        (*Map_54_get_mut()).MapCellX =
                            (*map_x_66_get_mut());
                        (*Map_54_get_mut()).MapCellY =
                            (*map_y_67_get_mut());
                        (*Map_54_get_mut()).MapCellWidth =
                            (*map_width_68_get_mut());
                        (*Map_54_get_mut()).MapCellHeight =
                            (*map_height_69_get_mut());
                        (*map_x_66_get_mut()) = -1_i32;
                        (*map_y_67_get_mut()) = -1_i32;
                        (*map_width_68_get_mut()) = -1_i32;
                        (*map_height_69_get_mut()) = -1_i32;
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_R as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*CurrentObject_55_get_mut()),
                        )
                    }) != 0)
                    {
                        (*((unsafe {
                            SelectedObjectsClass::operator_index(
                                &raw mut (*CurrentObject_55_get_mut()),
                                0,
                            )
                        }) as *mut ObjectClass))
                            .IsCloakable = true;
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_M as u32) => {
                    if (*Debug_Flag_41_get_mut()) {
                        if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
                            (unsafe { MonoClass::Disable() });
                        } else {
                            (unsafe { MonoClass::Enable() });
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_W as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    (unsafe {
                        HouseClass::Flag_To_Win(
                            &raw mut (*(*PlayerPtr_53_get_mut())),
                        )
                    });
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_L as i32) | (KeyNumType_KN_ALT_BIT as i32)) as u32) =>
                {
                    (unsafe {
                        HouseClass::Flag_To_Lose(
                            &raw mut (*(*PlayerPtr_53_get_mut())),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F as u32) => {
                    (*Debug_Find_Path_43_get_mut()) =
                        (((*Debug_Find_Path_43_get_mut())
                            as i32)
                            ^ 1)
                            != 0;
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_DELETE as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*CurrentObject_55_get_mut()),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            MapClass::Recalc(
                                &raw mut (*Map_54_get_mut()),
                            )
                        });
                        {
                            let mut __p = (unsafe {
                                SelectedObjectsClass::operator_index(
                                    &raw mut (*CurrentObject_55_get_mut()),
                                    0,
                                )
                            });
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_D as u32) => {
                    if !(unsafe {
                        TeamHeapClass::Ptr(
                            &raw mut (*Teams_57_get_mut()),
                            0,
                        )
                    })
                    .is_null()
                    {
                        {
                            let mut __p = (unsafe {
                                TeamHeapClass::Ptr(
                                    &raw mut (*Teams_57_get_mut()),
                                    0,
                                )
                            });
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_DELETE as i32) | (KeyNumType_KN_SHIFT_BIT as i32))
                        as u32) =>
                {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*CurrentObject_55_get_mut()),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            MapClass::Recalc(
                                &raw mut (*Map_54_get_mut()),
                            )
                        });
                        let mut damage: i32 = 50;
                        (unsafe {
                            ObjectClass::Take_Damage(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*CurrentObject_55_get_mut()),
                                        0,
                                    )
                                })),
                                &mut damage,
                                0,
                                WarheadType_WARHEAD_SA,
                                std::ptr::null_mut(),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_INSERT as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*CurrentObject_55_get_mut()),
                        )
                    }) != 0)
                    {
                        (*Map_54_get_mut()).PendingObject = (unsafe {
                            ObjectClass::Class_Of(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*CurrentObject_55_get_mut()),
                                        0,
                                    )
                                })),
                            )
                        });
                        if !((*Map_54_get_mut()).PendingObject)
                            .is_null()
                        {
                            (*Map_54_get_mut()).PendingHouse =
                                (unsafe {
                                    ObjectClass::Owner(
                                        &raw mut (*(unsafe {
                                            SelectedObjectsClass::operator_index(
                                                &raw mut (*CurrentObject_55_get_mut()),
                                                0,
                                            )
                                        })),
                                    )
                                });
                            (*Map_54_get_mut())
                                .PendingObjectPtr = (unsafe {
                                let _house: *mut HouseClass = (unsafe {
                                    HouseClass::As_Pointer(
                                        (*Map_54_get_mut())
                                            .PendingHouse,
                                    )
                                });
                                TechnoTypeClass::Create_One_Of(
                                    &raw mut (*(*Map_54_get_mut())
                                    .PendingObject),
                                    _house,
                                )
                            });
                            if !((*Map_54_get_mut())
                                .PendingObjectPtr)
                                .is_null()
                            {
                                (unsafe {
                                    MapClass::Set_Cursor_Pos(
                                        &raw mut (*Map_54_get_mut()),
                                    )
                                });
                                (unsafe {
                                    let _shape: i32 = (unsafe {
                                        TechnoTypeClass::Occupy_List(
                                            &raw mut (*(*Map_54_get_mut())
                                            .PendingObject),
                                        )
                                    });
                                    MapClass::Set_Cursor_Shape(
                                        &raw mut (*Map_54_get_mut()),
                                        _shape,
                                    )
                                });
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F3 as u32) => {
                    (*Debug_Icon_44_get_mut()) =
                        (((*Debug_Icon_44_get_mut()) as i32)
                            == (false as i32));
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*Map_54_get_mut()),
                            true,
                        )
                    });
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F4 as u32) => {
                    if (((*GameToPlay_61_get_mut()) as i32)
                        == (GameType_GAME_NORMAL as i32))
                    {
                        (*Debug_Unshroud_45_get_mut()) =
                            (((*Debug_Unshroud_45_get_mut())
                                as i32)
                                == (false as i32));
                        (unsafe {
                            MapClass::Flag_To_Redraw(
                                &raw mut (*Map_54_get_mut()),
                                true,
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == (KeyNumType_KN_F7 as u32) => {
                    if ((unsafe {
                        SelectedObjectsClass::Count(
                            &raw mut (*CurrentObject_55_get_mut()),
                        )
                    }) != 0)
                        && (unsafe {
                            ObjectClass::Is_Techno(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*CurrentObject_55_get_mut()),
                                        0,
                                    )
                                })),
                            )
                        })
                    {
                        let ttype: *const TechnoTypeClass = (unsafe {
                            ObjectClass::Class_Of(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*CurrentObject_55_get_mut()),
                                        0,
                                    )
                                })),
                            )
                        })
                        .cast_const();
                        let mut sight: i32 = (((*ttype).SightRange) << (8));
                        let mut weapon: i32 = 0;
                        if (((*ttype).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
                            weapon = (*Weapons_62_get_mut())
                                [((*ttype).Primary) as usize]
                                .Range;
                        }
                        (unsafe {
                            Set_Logic_Page_63(
                                &mut (*SeenBuff_59_get_mut()),
                            )
                        });
                        let mut center: u32 = (unsafe {
                            ObjectClass::Center_Coord(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*CurrentObject_55_get_mut()),
                                        0,
                                    )
                                })),
                            )
                        });
                        let mut center2: u32 = (unsafe {
                            ObjectClass::Fire_Coord(
                                &raw mut (*(unsafe {
                                    SelectedObjectsClass::operator_index(
                                        &raw mut (*CurrentObject_55_get_mut()),
                                        0,
                                    )
                                })),
                                0,
                            )
                        });
                        {
                            let mut r: i32 = 0;
                            'loop_: while ((r) < (255)) {
                                'for_body: {
                                    let mut x: i32 = 0_i32;
                                    let mut y: i32 = 0_i32;
                                    let mut x1: i32 = 0_i32;
                                    let mut y1: i32 = 0_i32;
                                    let mut r1: DirType = ((r) as DirType);
                                    let mut r2: DirType = ((((r) + (10)) & (255)) as DirType);
                                    if (unsafe {
                                        MapClass::Coord_To_Pixel(
                                            &raw mut (*Map_54_get_mut()),
                                            (unsafe { Coord_Move_40(center, r1, (sight as u16)) }),
                                            &mut x,
                                            &mut y,
                                        )
                                    }) {
                                        (unsafe {
                                            MapClass::Coord_To_Pixel(
                                                &raw mut (*Map_54_get_mut()),
                                                (unsafe {
                                                    Coord_Move_40(center, r2, (sight as u16))
                                                }),
                                                &mut x1,
                                                &mut y1,
                                            )
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Draw_Line(
                                                &raw mut (*(*LogicPage_60_get_mut())),
                                                x,
                                                ((y) + (8)),
                                                x1,
                                                ((y1) + (8)),
                                                (DebugTdColor_DEBUGTD_WHITE as i32),
                                            )
                                        });
                                    }
                                    if (unsafe {
                                        MapClass::Coord_To_Pixel(
                                            &raw mut (*Map_54_get_mut()),
                                            (unsafe {
                                                Coord_Move_40(center2, r1, (weapon as u16))
                                            }),
                                            &mut x,
                                            &mut y,
                                        )
                                    }) {
                                        (unsafe {
                                            MapClass::Coord_To_Pixel(
                                                &raw mut (*Map_54_get_mut()),
                                                (unsafe {
                                                    Coord_Move_40(center2, r2, (weapon as u16))
                                                }),
                                                &mut x1,
                                                &mut y1,
                                            )
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Draw_Line(
                                                &raw mut (*(*LogicPage_60_get_mut())),
                                                x,
                                                ((y) + (8)),
                                                x1,
                                                ((y1) + (8)),
                                                (DebugTdColor_DEBUGTD_RED as i32),
                                            )
                                        });
                                    }
                                }
                                r += 10;
                            }
                        }
                    }
                    break 'switch;
                }
                __v if __v
                    == (((KeyNumType_KN_F4 as i32) | (KeyNumType_KN_CTRL_BIT as i32)) as u32) =>
                {
                    (*Debug_Unshroud_45_get_mut()) =
                        (((*Debug_Unshroud_45_get_mut())
                            as i32)
                            == (false as i32));
                    (unsafe {
                        MapClass::Flag_To_Redraw(
                            &raw mut (*Map_54_get_mut()),
                            true,
                        )
                    });
                    break 'switch;
                }
                _ => {}
            }
        };
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct map_x_66_SyncCell<T>(T);
impl<T> std::ops::Deref for map_x_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for map_x_66_SyncCell<T> {}
unsafe impl<T> Send for map_x_66_SyncCell<T> {}

unsafe fn __static_init_map_x_66() -> map_x_66_SyncCell<i32> {
    map_x_66_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static map_x_66: std::sync::OnceLock<map_x_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn map_x_66_get() -> &'static i32 {
    &map_x_66.get_or_init(|| unsafe { __static_init_map_x_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn map_x_66_get_mut() -> &'static mut i32 {
    let cell = map_x_66.get_or_init(|| unsafe { __static_init_map_x_66() });
    &mut (*(cell as *const map_x_66_SyncCell<i32> as *mut map_x_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct map_y_67_SyncCell<T>(T);
impl<T> std::ops::Deref for map_y_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for map_y_67_SyncCell<T> {}
unsafe impl<T> Send for map_y_67_SyncCell<T> {}

unsafe fn __static_init_map_y_67() -> map_y_67_SyncCell<i32> {
    map_y_67_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static map_y_67: std::sync::OnceLock<map_y_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn map_y_67_get() -> &'static i32 {
    &map_y_67.get_or_init(|| unsafe { __static_init_map_y_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn map_y_67_get_mut() -> &'static mut i32 {
    let cell = map_y_67.get_or_init(|| unsafe { __static_init_map_y_67() });
    &mut (*(cell as *const map_y_67_SyncCell<i32> as *mut map_y_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct map_width_68_SyncCell<T>(T);
impl<T> std::ops::Deref for map_width_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for map_width_68_SyncCell<T> {}
unsafe impl<T> Send for map_width_68_SyncCell<T> {}

unsafe fn __static_init_map_width_68() -> map_width_68_SyncCell<i32> {
    map_width_68_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static map_width_68: std::sync::OnceLock<map_width_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn map_width_68_get() -> &'static i32 {
    &map_width_68.get_or_init(|| unsafe { __static_init_map_width_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn map_width_68_get_mut() -> &'static mut i32 {
    let cell = map_width_68.get_or_init(|| unsafe { __static_init_map_width_68() });
    &mut (*(cell as *const map_width_68_SyncCell<i32> as *mut map_width_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct map_height_69_SyncCell<T>(T);
impl<T> std::ops::Deref for map_height_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for map_height_69_SyncCell<T> {}
unsafe impl<T> Send for map_height_69_SyncCell<T> {}

unsafe fn __static_init_map_height_69() -> map_height_69_SyncCell<i32> {
    map_height_69_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static map_height_69: std::sync::OnceLock<map_height_69_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn map_height_69_get() -> &'static i32 {
    &map_height_69.get_or_init(|| unsafe { __static_init_map_height_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn map_height_69_get_mut() -> &'static mut i32 {
    let cell = map_height_69.get_or_init(|| unsafe { __static_init_map_height_69() });
    &mut (*(cell as *const map_height_69_SyncCell<i32> as *mut map_height_69_SyncCell<i32>)).0
}
pub unsafe fn Self_Regulate_70() {
    if !((unsafe {
        CountDownTimerClass::Time(
            &raw mut (*DebugTimer_71_get_mut()),
        )
    }) != 0)
    {
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*DebugTimer_71_get_mut()),
                60_i64,
            )
        });
        if ((unsafe { MonoClass::Is_Enabled() }) != 0) {
            let mut mono: *mut MonoClass = (unsafe { MonoClass::Get_Current() });
            (unsafe { MonoClass::Set_Default_Attribute(&raw mut (*mono), (2 as c_char)) });
            'switch: {
                match { (*MonoPage_50_get_mut()) } {
                    __v if __v == 0 => {
                        mono = (&mut (*MonoArray_51_get_mut())
                            [(0) as usize] as *mut MonoClass);
                        (unsafe { MonoClass::Clear(&raw mut (*mono)) });
                        if ((unsafe {
                            SelectedObjectsClass::Count(
                                &raw mut (*CurrentObject_55_get_mut()),
                            )
                        }) != 0)
                        {
                            (*_lastobject_72_get_mut()) = (unsafe {
                                SelectedObjectsClass::operator_index(
                                    &raw mut (*CurrentObject_55_get_mut()),
                                    0,
                                )
                            });
                        }
                        if (!(*_lastobject_72_get_mut())
                            .is_null())
                            && (!((*(*_lastobject_72_get_mut()))
                            .IsActive))
                        {
                            (*_lastobject_72_get_mut()) =
                                std::ptr::null_mut();
                        }
                        if !(*_lastobject_72_get_mut())
                            .is_null()
                        {
                            (unsafe {
                                ObjectClass::Debug_Dump(
                                    &raw mut (*(*_lastobject_72_get_mut())),
                                    mono,
                                )
                            });
                        }
                        (unsafe {
                            LogicClass::Debug_Dump(
                                &raw mut (*Logic_58_get_mut()),
                                mono,
                            )
                        });
                        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 0, 20) });
                        (unsafe {
                            let _b: i64 = (unsafe { Ram_Free_38(MemoryFlagType_MEM_NORMAL) });
                            let _c: i64 = (unsafe { Total_Ram_Free_39(MemoryFlagType_MEM_NORMAL) });
                            let _d: i64 =
                                ((unsafe { Total_Ram_Free_39(MemoryFlagType_MEM_NORMAL) })
                                    - (unsafe { Ram_Free_38(MemoryFlagType_MEM_NORMAL) }));
                            MonoClass :: Printf ( &raw mut ( * mono ) , c"Heap size:%10ld \rLargest:  %10ld \rTtl Free: %10ld \rFrag:     %10ld \r" .as_ptr() , ( unsafe { Heap_Size_37 ( MemoryFlagType_MEM_NORMAL , ) } ) , _b , _c , _d , )
                        });
                        (*(unsafe { MonoClass::Get_Current() })) = (*mono);
                        break 'switch;
                    }
                    _ => {}
                }
            };
            (*MonoArray_51_get_mut())
                [(*MonoPage_50_get_mut()) as usize] = (*mono);
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugTimer_71_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugTimer_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugTimer_71_SyncCell<T> {}
unsafe impl<T> Send for DebugTimer_71_SyncCell<T> {}

unsafe fn __static_init_DebugTimer_71() -> DebugTimer_71_SyncCell<CountDownTimerClass> {
    DebugTimer_71_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM);
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DebugTimer_71: std::sync::OnceLock<DebugTimer_71_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugTimer_71_get() -> &'static CountDownTimerClass {
    &DebugTimer_71.get_or_init(|| unsafe { __static_init_DebugTimer_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugTimer_71_get_mut() -> &'static mut CountDownTimerClass {
    let cell = DebugTimer_71.get_or_init(|| unsafe { __static_init_DebugTimer_71() });
    &mut (*(cell as *const DebugTimer_71_SyncCell<CountDownTimerClass> as *mut DebugTimer_71_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _lastobject_72_SyncCell<T>(T);
impl<T> std::ops::Deref for _lastobject_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _lastobject_72_SyncCell<T> {}
unsafe impl<T> Send for _lastobject_72_SyncCell<T> {}

unsafe fn __static_init__lastobject_72() -> _lastobject_72_SyncCell<*mut ObjectClass> {
    _lastobject_72_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static _lastobject_72: std::sync::OnceLock<_lastobject_72_SyncCell<*mut ObjectClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _lastobject_72_get() -> &'static *mut ObjectClass {
    &_lastobject_72.get_or_init(|| unsafe { __static_init__lastobject_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _lastobject_72_get_mut() -> &'static mut *mut ObjectClass {
    let cell = _lastobject_72.get_or_init(|| unsafe { __static_init__lastobject_72() });
    &mut (*(cell as *const _lastobject_72_SyncCell<*mut ObjectClass> as *mut _lastobject_72_SyncCell<*mut ObjectClass>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Debug_Flag_41_get();
    *Debug_Cheat_42_get();
    *Debug_Find_Path_43_get();
    *Debug_Icon_44_get();
    *Debug_Unshroud_45_get();
    *Debug_Instant_Build_46_get();
    *ScreenRecording_47_get();
    *NetMonoMode_48_get();
    *NewMonoMode_49_get();
    *MonoPage_50_get();
    *MonoArray_51_get();
    *ScenarioInit_52_get();
    *PlayerPtr_53_get();
    *Map_54_get();
    *CurrentObject_55_get();
    *Buildings_56_get();
    *Teams_57_get();
    *Logic_58_get();
    *SeenBuff_59_get();
    *LogicPage_60_get();
    *GameToPlay_61_get();
    *Weapons_62_get();
    *StubMouseX_21_get();
    *StubMouseY_22_get();
    *StubSoundCalls_23_get();
    *StubExplosionCalls_24_get();
    *StubExplosionStrength_25_get();
    *StubExplosionCoord_26_get();
    *StubExplosionWarhead_27_get();
    *StubGdiEndingCalls_28_get();
    *StubHeapSize_29_get();
    *StubRamFree_30_get();
    *StubTotalRamFree_31_get();
    *StubSetLogicPageCalls_32_get();
    *StubAircraftConstructCalls_7_get();
    *StubLastAircraftType_8_get();
    *StubLastAircraftHouse_9_get();
    *StubAircraftUnlimboCalls_10_get();
    *StubLastUnlimboCoord_11_get();
    *StubLastUnlimboDir_12_get();
    *StubAnimCalls_13_get();
    *StubLastAnim_14_get();
    *StubLastAnimCoord_15_get();
    *Enabled_3_get();
    *PageUsage_4_get();
    *EnableCalls_5_get();
    *DisableCalls_6_get();
    *AsPointerResult_0_get();
    *AsPointerCalls_1_get();
    *LastAsPointerHouse_2_get();
    *ClearCalls_16_get();
    *CheckCalls_17_get();
    *GetCalls_18_get();
    *CheckResult_19_get();
    *GetResult_20_get();
}
