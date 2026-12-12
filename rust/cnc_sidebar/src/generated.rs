use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type RTTIType = u32;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type SpecialWeaponType = i32;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = -1;
pub const SpecialWeaponType_SPC_SONAR_PULSE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_CHRONOSPHERE: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_PARA_BOMB: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_PARA_INFANTRY: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_SPY_MISSION: SpecialWeaponType = 5;
pub const SpecialWeaponType_SPC_IRON_CURTAIN: SpecialWeaponType = 6;
pub const SpecialWeaponType_SPC_GPS: SpecialWeaponType = 7;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 8;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub unsafe fn operator_inc_0(mut n: *mut SpecialWeaponType) -> *mut SpecialWeaponType {
    (*n) = ((((*n) as i32) + (1)) as SpecialWeaponType);
    return n;
}
pub unsafe fn operator_post_inc_1(mut n: *mut SpecialWeaponType, mut _a1: i32) -> SpecialWeaponType {
    let mut o: SpecialWeaponType = (*n);
    (unsafe {
        let _n: *mut SpecialWeaponType = n;
        operator_inc_0(_n)
    });
    return o;
}
pub type HousesType = i32;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_BAD: HousesType = 8;
pub const HousesType_HOUSE_GOOD: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_TAB: KeyNumType = 9;
pub const KeyNumType_KN_UP: KeyNumType = 256;
pub const KeyNumType_KN_DOWN: KeyNumType = 257;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type MouseType = u32;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_DUMMY: MouseType = 1;
pub type WindowNumberType = u32;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_NORMAL_2_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_NORMAL_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_NORMAL_2_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_NORMAL_2_SyncCell<T> {}

unsafe fn __static_init_SHAPE_NORMAL_2() -> SHAPE_NORMAL_2_SyncCell<i32> {
    SHAPE_NORMAL_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SHAPE_NORMAL_2: std::sync::OnceLock<SHAPE_NORMAL_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_2_get() -> &'static i32 {
    &SHAPE_NORMAL_2.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_2_get_mut() -> &'static mut i32 {
    let cell = SHAPE_NORMAL_2.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_2() });
    &mut (*(cell as *const SHAPE_NORMAL_2_SyncCell<i32> as *mut SHAPE_NORMAL_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_WIN_REL_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_WIN_REL_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_WIN_REL_3_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_WIN_REL_3_SyncCell<T> {}

unsafe fn __static_init_SHAPE_WIN_REL_3() -> SHAPE_WIN_REL_3_SyncCell<i32> {
    SHAPE_WIN_REL_3_SyncCell(unsafe {  16
    })
}

/// The static, initialised exactly once.
pub static SHAPE_WIN_REL_3: std::sync::OnceLock<SHAPE_WIN_REL_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_3_get() -> &'static i32 {
    &SHAPE_WIN_REL_3.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_3_get_mut() -> &'static mut i32 {
    let cell = SHAPE_WIN_REL_3.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_3() });
    &mut (*(cell as *const SHAPE_WIN_REL_3_SyncCell<i32> as *mut SHAPE_WIN_REL_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_CENTER_4_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_CENTER_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_CENTER_4_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_CENTER_4_SyncCell<T> {}

unsafe fn __static_init_SHAPE_CENTER_4() -> SHAPE_CENTER_4_SyncCell<i32> {
    SHAPE_CENTER_4_SyncCell(unsafe {  32
    })
}

/// The static, initialised exactly once.
pub static SHAPE_CENTER_4: std::sync::OnceLock<SHAPE_CENTER_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_4_get() -> &'static i32 {
    &SHAPE_CENTER_4.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_4_get_mut() -> &'static mut i32 {
    let cell = SHAPE_CENTER_4.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_4() });
    &mut (*(cell as *const SHAPE_CENTER_4_SyncCell<i32> as *mut SHAPE_CENTER_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_FADING_5_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_FADING_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_FADING_5_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_FADING_5_SyncCell<T> {}

unsafe fn __static_init_SHAPE_FADING_5() -> SHAPE_FADING_5_SyncCell<i32> {
    SHAPE_FADING_5_SyncCell(unsafe {  256
    })
}

/// The static, initialised exactly once.
pub static SHAPE_FADING_5: std::sync::OnceLock<SHAPE_FADING_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_5_get() -> &'static i32 {
    &SHAPE_FADING_5.get_or_init(|| unsafe { __static_init_SHAPE_FADING_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_5_get_mut() -> &'static mut i32 {
    let cell = SHAPE_FADING_5.get_or_init(|| unsafe { __static_init_SHAPE_FADING_5() });
    &mut (*(cell as *const SHAPE_FADING_5_SyncCell<i32> as *mut SHAPE_FADING_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_GHOST_6_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_GHOST_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_GHOST_6_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_GHOST_6_SyncCell<T> {}

unsafe fn __static_init_SHAPE_GHOST_6() -> SHAPE_GHOST_6_SyncCell<i32> {
    SHAPE_GHOST_6_SyncCell(unsafe {  4096
    })
}

/// The static, initialised exactly once.
pub static SHAPE_GHOST_6: std::sync::OnceLock<SHAPE_GHOST_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_6_get() -> &'static i32 {
    &SHAPE_GHOST_6.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_6_get_mut() -> &'static mut i32 {
    let cell = SHAPE_GHOST_6.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_6() });
    &mut (*(cell as *const SHAPE_GHOST_6_SyncCell<i32> as *mut SHAPE_GHOST_6_SyncCell<i32>)).0
}
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub type BenchType = u32;
pub const BenchType_BENCH_NONE: BenchType = 0;
pub const BenchType_BENCH_SIDEBAR: BenchType = 1;
pub type PipEnum = u32;
pub const PipEnum_PIP_EMPTY: PipEnum = 0;
pub const PipEnum_PIP_FULL: PipEnum = 1;
pub const PipEnum_PIP_PRIMARY: PipEnum = 2;
pub const PipEnum_PIP_READY: PipEnum = 3;
pub const PipEnum_PIP_HOLDING: PipEnum = 4;
pub type VoxType = i32;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_STRUCTURE_DESTROYED: VoxType = 7;
pub const VoxType_VOX_INSUFFICIENT_POWER: VoxType = 8;
pub const VoxType_VOX_NO_CASH: VoxType = 9;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 10;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 11;
pub const VoxType_VOX_CANCELED: VoxType = 12;
pub const VoxType_VOX_BUILDING: VoxType = 13;
pub const VoxType_VOX_LOW_POWER: VoxType = 14;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 15;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 16;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 17;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 18;
pub const VoxType_VOX_MADTANK_DEPLOYED: VoxType = 19;
pub const VoxType_VOX_none3: VoxType = 20;
pub const VoxType_VOX_none4: VoxType = 21;
pub const VoxType_VOX_UNIT_LOST: VoxType = 22;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 23;
pub const VoxType_VOX_PREPARE: VoxType = 24;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 25;
pub const VoxType_VOX_SUSPENDED: VoxType = 26;
pub const VoxType_VOX_REPAIRING: VoxType = 27;
pub const VoxType_VOX_none5: VoxType = 28;
pub const VoxType_VOX_none6: VoxType = 29;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 30;
pub const VoxType_VOX_none7: VoxType = 31;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 32;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 33;
pub const VoxType_VOX_none8: VoxType = 34;
pub const VoxType_VOX_none9: VoxType = 35;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 36;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 37;
pub const VoxType_VOX_none10: VoxType = 38;
pub const VoxType_VOX_none11: VoxType = 39;
pub const VoxType_VOX_none12: VoxType = 40;
pub const VoxType_VOX_none13: VoxType = 41;
pub const VoxType_VOX_none14: VoxType = 42;
pub const VoxType_VOX_none15: VoxType = 43;
pub const VoxType_VOX_none16: VoxType = 44;
pub const VoxType_VOX_none17: VoxType = 45;
pub const VoxType_VOX_none18: VoxType = 46;
pub const VoxType_VOX_none19: VoxType = 47;
pub const VoxType_VOX_none20: VoxType = 48;
pub const VoxType_VOX_TRAINING: VoxType = 52;
pub type VocType = i32;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_SCOLD: VocType = 72;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TLucentType {
    pub SourceColor: u8,
    pub DestColor: u8,
    pub Fading: u8,
    pub reserved: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionStub {
    pub Type: i32,
    pub Play: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Straw {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Pipe {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).Timer).write(0);
        (&raw mut (*this).Rate).write(0);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = stage;
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = rate;
        (*this).Rate = rate;
    }
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return ((((*this).Timer) == (0)) && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = (*this).Rate;
            return (true);
        }
        return (false);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Color: i32,
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = {
            (*this).Y = {
                (*this).Width = {
                    (*this).Height = 0;
                    (*this).Height
                };
                (*this).Width
            };
            (*this).Y
        };
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = {
            (*this).IsSticky = {
                (*this).IsDisabled = 0_u32;
                (*this).IsDisabled
            };
            (*this).IsSticky
        };
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Zap(&mut self) {
        self.IsToRepaint = (false as u32);
        (*Stub_Gadget_Zap_Count_18_get_mut()).postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        (*Stub_Gadget_Flag_Redraw_Count_19_get_mut())
            .postfix_inc();
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*StubScheme_140_get_mut())
            as *mut RemapControlType);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,
}
impl ControlClass {
pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
        (&raw mut (*this).ID).write(0_u32);
        (*this).ID = id;
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_u32);
        (*this).ID = 0_u32;
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        (*Stub_Control_Action_Count_20_get_mut())
            .postfix_inc();
        return (1);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Flags).write((((1) | (4)) as u32));
        (&raw mut (*this).IsToRepaint).write((false as u32));
        (&raw mut (*this).IsSticky).write((true as u32));
        (&raw mut (*this).IsDisabled).write((false as u32));
        (*this).Flags |= (((1) | (4)) as u32);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { (*this).Flag_To_Redraw() });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { (*this).Flag_To_Redraw() });
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ShapeButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub ShapeData: *const c_void,
    pub ReflectButtonState: u32,
}
impl ShapeButtonClass {
pub unsafe fn construct_1(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write((((1) | (4)) as u32));
        (&raw mut (*this).IsToRepaint).write((false as u32));
        (&raw mut (*this).IsSticky).write((true as u32));
        (&raw mut (*this).IsDisabled).write((false as u32));
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (&raw mut (*this).ReflectButtonState).write(0_u32);
    }
pub unsafe fn Set_Shape(this: *mut Self, mut data: *const c_void) {
        (*this).ShapeData = data;
    }
pub unsafe fn Enable(this: *mut Self) {
        (*this).IsDisabled = (false as u32);
    }
pub unsafe fn Disable(this: *mut Self) {
        (*this).IsDisabled = (true as u32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        (*Stub_Shape_Draw_Count_21_get_mut()).postfix_inc();
        (*Stub_Shape_Last_Data_22_get_mut()) =
            (self.ShapeData as u32).clone();
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ShapeButtonClass as *mut GadgetClass), forced) });
    }
}
impl Default for ShapeButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ShapeButtonClass = std::mem::zeroed();

                __v
            }
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Type: RTTIType,
}
impl TechnoClass {
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).Type);
    }
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
    }
pub unsafe fn Who_Can_Build_Me(
        this: *mut Self,
        mut a: bool,
        mut b: bool,
    ) -> *mut BuildingClass {
        if ((*StubBuilderPresent_138_get_mut()) != 0) {
            return (&raw mut (*StubBuilder_137_get_mut())
                as *mut BuildingClass);
        }
        return std::ptr::null_mut();
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FactoryClass {
    pub Changed: bool,
    pub Blocked: bool,
    pub Completed: bool,
    pub Building: bool,
    pub ObjectRTTI: i32,
    pub SpecialItem: bool,
    pub AbandonCount: i32,
    pub Stage: i32,
    pub Obj: TechnoClass,
}
impl FactoryClass {
pub unsafe fn Has_Changed(this: *const Self) -> bool {
        return ((*this).Changed);
    }
pub unsafe fn Is_Blocked(this: *const Self) -> bool {
        return ((*this).Blocked);
    }
pub unsafe fn Has_Completed(this: *const Self) -> bool {
        return ((*this).Completed);
    }
pub unsafe fn Is_Building(this: *const Self) -> bool {
        return ((*this).Building);
    }
pub unsafe fn Completion(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
pub unsafe fn Get_Special_Item(this: *const Self) -> bool {
        return ((*this).SpecialItem);
    }
pub unsafe fn Get_Object(this: *mut Self) -> *mut TechnoClass {
        if (((*this).ObjectRTTI) < (0)) {
            return std::ptr::null_mut();
        }
        (*this).Obj.Type = (((*this).ObjectRTTI) as RTTIType);
        return (&mut (*this).Obj as *mut TechnoClass);
    }
pub unsafe fn Abandon(this: *mut Self) {
        (*this).AbandonCount.postfix_inc();
    }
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
#[derive(Copy, Clone, Default)]
pub struct FactoryListClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub CameoData: *const c_void,
    pub Cost: i32,
}
impl ObjectTypeClass {
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return ((*this).CameoData);
    }
    pub unsafe fn Full_Name(this: *const Self) -> *const c_char {
        return (c"StubType").as_ptr();
    }
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub CameoData: *const std::ffi::c_void,
    pub Cost: i32,
    pub Remap: i32,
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
pub struct SuperWeaponStubClass {
    pub Present: bool,
    pub Ready: bool,
    pub Stage: i32,
    pub ImpatientCount: i32,
}
impl SuperWeaponStubClass {
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return ((*this).Present);
    }
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return ((*this).Ready);
    }
    pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Impatient_Click(this: *mut Self) {
        (*this).ImpatientCount.postfix_inc();
    }
}
impl Default for SuperWeaponStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperWeaponStubClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeStub {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *mut HouseTypeStub,
    pub SuperWeapon: [SuperWeaponStubClass; 8],
    pub ActLike: i32,
    pub BScan: bool,
    pub CostBias: i32,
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
pub type EventClass_EventEnum = u32;
pub const EventClass_EventEnum_PLACE: EventClass_EventEnum = 10;
pub const EventClass_EventEnum_PRODUCE: EventClass_EventEnum = 11;
pub const EventClass_EventEnum_SUSPEND: EventClass_EventEnum = 12;
pub const EventClass_EventEnum_ABANDON: EventClass_EventEnum = 13;
pub const EventClass_EventEnum_SPECIAL_PLACE: EventClass_EventEnum = 14;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: i32,
    pub ID: i32,
    pub Param: i32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut id: i32, mut param: i32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Param).write(param);
    }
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventListClass {
    pub Count: i32,
    pub Last: EventClass,
}
impl Default for EventListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventListClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub data: [u8; 768],
}
impl PaletteClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut i: i32) -> *mut u8 {
        return &mut ((*this).data[(i) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut i: i32) -> *const u8 {
        return &((*this).data[(i) as usize]);
    }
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
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PowerClass {
    pub IsRadarActive: bool,
    pub IsRepairMode: bool,
    pub IsSellMode: bool,
}
impl PowerClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsRadarActive).write(false);
        (&raw mut (*this).IsRepairMode).write(false);
        (&raw mut (*this).IsSellMode).write(false);
    }
pub unsafe fn One_Time(&mut self) {
        (*PowerOneTimeCount_68_get_mut()).postfix_inc();
    }
pub unsafe fn Init_Clear(&mut self) {
        (*PowerInitClearCount_69_get_mut()).postfix_inc();
    }
pub unsafe fn Init_IO(&mut self) {
        (*PowerInitIOCount_70_get_mut()).postfix_inc();
    }
pub unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (*PowerInitTheaterLast_72_get_mut()) =
            (theater as i32);
        (*PowerInitTheaterCount_71_get_mut()).postfix_inc();
    }
pub unsafe fn Draw_It(&mut self, complete: bool) {
        (*PowerDrawItLast_74_get_mut()) =
            if complete { 1 } else { 0 };
        (*PowerDrawItCount_73_get_mut()).postfix_inc();
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, mut y: i32) {
        (*PowerAICount_75_get_mut()).postfix_inc();
    }
pub unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        (*PowerRefreshCount_76_get_mut()).postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        (*FlagRedrawLast_78_get_mut()) =
            if complete { 1 } else { 0 };
        (*FlagRedrawCount_77_get_mut()).postfix_inc();
    }
pub unsafe fn Add_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*AddButtonLast_80_get_mut()) = ((gadget) as u32);
        (*AddButtonCount_79_get_mut()).postfix_inc();
    }
pub unsafe fn Remove_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*RemoveButtonLast_82_get_mut()) = ((gadget) as u32);
        (*RemoveButtonCount_81_get_mut()).postfix_inc();
    }
pub unsafe fn Set_View_Dimensions(&mut self, x: i32, mut y: i32, width: i32, height: i32) {
        (*ViewDimsLastX_84_get_mut()) = x;
        (*ViewDimsLastY_85_get_mut()) = y;
        (*ViewDimsLastW_86_get_mut()) = width;
        (*ViewDimsLastH_87_get_mut()) = height;
        (*ViewDimsCount_83_get_mut()).postfix_inc();
    }
pub unsafe fn Help_Text_14(&mut self, text: i32, x: i32, mut y: i32, color: i32, try_you: bool) {
        (*HelpTextLastText_89_get_mut()) = text;
        (*HelpTextLastX_90_get_mut()) = x;
        (*HelpTextLastY_91_get_mut()) = y;
        (*HelpTextLastColor_92_get_mut()) = color;
        (*HelpTextLastTry_93_get_mut()) =
            if try_you { 1 } else { 0 };
        (*HelpTextCount_88_get_mut()).postfix_inc();
    }
unsafe fn Help_Text_15(
        &mut self,
        text: *const c_char,
        x: i32,
        mut y: i32,
        color: i32,
        try_you: bool,
    ) {
        let mut sum: i32 = 0;
        let len: i32 = if !(text).is_null() {
            ((cnc_strlen(text)) as i32)
        } else {
            0
        };
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (len)) {
                'for_body: {
                    sum += (((*text.offset((i) as isize)) as u8) as i32);
                }
                i.postfix_inc();
            }
        }
        (*HelpTextLastStrSum_94_get_mut()) = sum;
        (*HelpTextLastStrLen_95_get_mut()) = len;
        (*HelpTextLastText_89_get_mut()) = -77_i32;
        (*HelpTextLastX_90_get_mut()) = x;
        (*HelpTextLastY_91_get_mut()) = y;
        (*HelpTextLastColor_92_get_mut()) = color;
        (*HelpTextLastTry_93_get_mut()) =
            if try_you { 1 } else { 0 };
        (*HelpTextCount_88_get_mut()).postfix_inc();
    }
pub unsafe fn Repair_Mode_Control(this: *mut Self, mut control: i32) {
        (*RepairModeLast_97_get_mut()) = control;
        (*RepairModeCount_96_get_mut()).postfix_inc();
    }
pub unsafe fn Sell_Mode_Control(this: *mut Self, mut control: i32) {
        (*SellModeLast_99_get_mut()) = control;
        (*SellModeCount_98_get_mut()).postfix_inc();
    }
pub unsafe fn Is_Zoomable(this: *mut Self) -> bool {
        return ((*IsZoomableFlag_67_get_mut()) != (0));
    }
}
impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InitClass {}
pub type SidebarClass_SideBarClassEnums = u32;
pub const SidebarClass_SideBarClassEnums_BUTTON_ACTIVATOR: SidebarClass_SideBarClassEnums = 100;
pub const SidebarClass_SideBarClassEnums_SIDE_X: SidebarClass_SideBarClassEnums = 240;
pub const SidebarClass_SideBarClassEnums_SIDE_Y: SidebarClass_SideBarClassEnums = 77;
pub const SidebarClass_SideBarClassEnums_SIDE_WIDTH: SidebarClass_SideBarClassEnums = 80;
pub const SidebarClass_SideBarClassEnums_SIDE_HEIGHT: SidebarClass_SideBarClassEnums = 123;
pub const SidebarClass_SideBarClassEnums_TOP_HEIGHT: SidebarClass_SideBarClassEnums = 13;
pub const SidebarClass_SideBarClassEnums_COLUMN_ONE_X: SidebarClass_SideBarClassEnums = 248;
pub const SidebarClass_SideBarClassEnums_COLUMN_ONE_Y: SidebarClass_SideBarClassEnums = 90;
pub const SidebarClass_SideBarClassEnums_COLUMN_TWO_X: SidebarClass_SideBarClassEnums = 283;
pub const SidebarClass_SideBarClassEnums_COLUMN_TWO_Y: SidebarClass_SideBarClassEnums = 90;
pub const SidebarClass_SideBarClassEnums_BUTTON_ONE_WIDTH: SidebarClass_SideBarClassEnums = 32;
pub const SidebarClass_SideBarClassEnums_BUTTON_TWO_WIDTH: SidebarClass_SideBarClassEnums = 20;
pub const SidebarClass_SideBarClassEnums_BUTTON_THREE_WIDTH: SidebarClass_SideBarClassEnums = 20;
pub const SidebarClass_SideBarClassEnums_BUTTON_HEIGHT: SidebarClass_SideBarClassEnums = 9;
pub const SidebarClass_SideBarClassEnums_BUTTON_ONE_X: SidebarClass_SideBarClassEnums = 242;
pub const SidebarClass_SideBarClassEnums_BUTTON_ONE_Y: SidebarClass_SideBarClassEnums = 79;
pub const SidebarClass_SideBarClassEnums_BUTTON_TWO_X: SidebarClass_SideBarClassEnums = 276;
pub const SidebarClass_SideBarClassEnums_BUTTON_TWO_Y: SidebarClass_SideBarClassEnums = 79;
pub const SidebarClass_SideBarClassEnums_BUTTON_THREE_X: SidebarClass_SideBarClassEnums = 298;
pub const SidebarClass_SideBarClassEnums_BUTTON_THREE_Y: SidebarClass_SideBarClassEnums = 79;
pub const SidebarClass_SideBarClassEnums_COLUMNS: SidebarClass_SideBarClassEnums = 2;
pub type SidebarClass_StripClass_SideBarGeneralEnums = u32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP:
    SidebarClass_StripClass_SideBarGeneralEnums = 200;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN:
    SidebarClass_StripClass_SideBarGeneralEnums = 210;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT:
    SidebarClass_StripClass_SideBarGeneralEnums = 220;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES:
    SidebarClass_StripClass_SideBarGeneralEnums = 75;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 24;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 35;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE:
    SidebarClass_StripClass_SideBarGeneralEnums = 4;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE:
    SidebarClass_StripClass_SideBarGeneralEnums = 12;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 2;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 18;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SBUTTON_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 16;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SBUTTON_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 12;
pub const SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 2;
pub const SidebarClass_StripClass_SideBarGeneralEnums_TEXT_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 18;
pub const SidebarClass_StripClass_SideBarGeneralEnums_TEXT_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 15;
pub const SidebarClass_StripClass_SideBarGeneralEnums_TEXT_COLOR:
    SidebarClass_StripClass_SideBarGeneralEnums = 255;
pub type SidebarClass_StripClass_SideBarStipShapeEnums = u32;
pub const SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK:
    SidebarClass_StripClass_SideBarStipShapeEnums = 0;
pub const SidebarClass_StripClass_SideBarStipShapeEnums_SB_FRAME:
    SidebarClass_StripClass_SideBarStipShapeEnums = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass_StripClass_SelectClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Strip: *mut SidebarClass_StripClass,
    pub Index: i32,
}
impl SidebarClass_StripClass_SelectClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Strip).write(std::ptr::null_mut());
        (&raw mut (*this).Index).write(0_i32);
    }
pub unsafe fn Set_Owner(this: *mut Self, strip: *mut SidebarClass_StripClass, mut index: i32) {
        (*this).Strip = (strip);
        (*this).Index = index;
        (*this).X = (*strip).X;
        (*this).Y = (((*strip).Y)
            + (((index) * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32))
                * (2)));
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut index: i32 = (((*self.Strip).TopIndex) + (self.Index));
        let otype: RTTIType = (*self.Strip).Buildables[(index) as usize].BuildableType;
        let oid: i32 = (*self.Strip).Buildables[(index) as usize].BuildableID;
        let fnumber: i32 = (*self.Strip).Buildables[(index) as usize].Factory;
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut choice: *const ObjectTypeClass = std::ptr::null();
        let mut spc: SpecialWeaponType = SpecialWeaponType_SPC_NONE;
        let mut factory: *mut FactoryClass = (unsafe {
            HouseClass::Fetch_Factory(
                &raw mut (*(*PlayerPtr_15_get_mut())),
                otype,
            )
        });
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*Map_44_get_mut()),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((index) < ((*self.Strip).BuildableCount)) {
            if ((otype as i32) != (RTTIType_RTTI_SPECIAL as i32)) {
                choice = (unsafe { Fetch_Techno_Type_159(otype, oid) } as *const ObjectTypeClass);
            } else {
                spc = ((oid) as SpecialWeaponType);
            }
            if ((fnumber) != (-1_i32)) {
                factory = (unsafe {
                    FactoryListClass::Raw_Ptr(
                        &raw mut (*Factories_23_get_mut()),
                        fnumber,
                    )
                });
            }
        } else {
            (unsafe {
                (*Map_44_get_mut())
                    .Help_Text_14(0, -1_i32, -1_i32, 0, false)
            });
        }
        if ((spc as i32) != (SpecialWeaponType_SPC_NONE as i32)) {
            if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    (*Map_44_get_mut()).Help_Text_14(
                        (*SpecialWeaponHelp_16_get_mut())
                            [(spc) as usize],
                        _x,
                        _y,
                        (*scheme).Color,
                        true,
                    )
                });
                flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
            }
            if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                (*Map_44_get_mut()).IsTargettingMode =
                    (SpecialWeaponType_SPC_NONE as i32);
            }
            if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                if ((spc as u32) < (SpecialWeaponType_SPC_COUNT as u32)) {
                    if (unsafe {
                        SuperWeaponStubClass::Is_Ready(
                            &raw const (*(*PlayerPtr_15_get_mut()))
                            .SuperWeapon[(spc) as usize],
                        )
                    }) {
                        if ((spc as i32) != (SpecialWeaponType_SPC_SONAR_PULSE as i32)) {
                            (*Map_44_get_mut())
                                .IsTargettingMode = (spc as i32);
                            (unsafe { Unselect_All_145() });
                            (unsafe { Speak_142(VoxType_VOX_SELECT_TARGET) });
                        } else {
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_SPECIAL_PLACE as i32),
                                    (SpecialWeaponType_SPC_SONAR_PULSE as i32),
                                    0,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_25_get_mut()),
                                    &mut _ev,
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            SuperWeaponStubClass::Impatient_Click(
                                &raw mut (*(*PlayerPtr_15_get_mut()))
                                .SuperWeapon[(spc) as usize],
                            )
                        });
                    }
                }
            }
        } else {
            if !((choice).is_null()) {
                if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                    (unsafe {
                        let _x: i32 = self.X;
                        let _y: i32 = self.Y;
                        (*Map_44_get_mut()).Help_Text_15(
                            (unsafe { ObjectTypeClass::Full_Name(&raw const (*choice)) }),
                            _x,
                            _y,
                            (*scheme).Color,
                            true,
                        )
                    });
                    (unsafe {
                        DisplayStubClass::Set_Cost(
                            &raw mut (*Map_44_get_mut()),
                            ((unsafe { ObjectTypeClass::Cost_Of(&raw const (*choice)) })
                                * ((*(*PlayerPtr_15_get_mut()))
                                .CostBias)),
                        )
                    });
                    flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
                }
                if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                    if !((factory).is_null()) {
                        if (!((*Map_44_get_mut())
                            .PendingObjectPtr)
                            .is_null())
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*((*Map_44_get_mut())
                                    .PendingObjectPtr)
                                        .cast_const()),
                                )
                            })
                        {
                            (*Map_44_get_mut())
                                .PendingObjectPtr = std::ptr::null_mut();
                            (*Map_44_get_mut())
                                .PendingObject = 0;
                            (*Map_44_get_mut()).PendingHouse =
                                HousesType_HOUSE_NONE;
                            (unsafe {
                                DisplayStubClass::Set_Cursor_Shape(
                                    &raw mut (*Map_44_get_mut()),
                                    0,
                                )
                            });
                        }
                        if !(unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_142(VoxType_VOX_CANCELED) });
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_ABANDON as i32),
                                    (otype as i32),
                                    oid,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_25_get_mut()),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe { Speak_142(VoxType_VOX_SUSPENDED) });
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_SUSPEND as i32),
                                    (otype as i32),
                                    oid,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_25_get_mut()),
                                    &mut _ev,
                                )
                            });
                            (*Map_44_get_mut()).Column
                                [(0) as usize].set_IsToRedraw( (true as u32));
                            (*Map_44_get_mut()).Column
                                [(1) as usize].set_IsToRedraw( (true as u32));
                        }
                    }
                }
                if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                    if ((fnumber) == (-1_i32)) && (!((factory).is_null())) {
                        (unsafe { Speak_142(VoxType_VOX_NO_FACTORY) });
                        (unsafe { ControlClass::Action(&mut *(self as *mut SidebarClass_StripClass_SelectClass as *mut ControlClass), flags, key) });
                        return ((true) as i32);
                    }
                    if !((factory).is_null()) {
                        if (unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_142(VoxType_VOX_NO_FACTORY) });
                        } else {
                            if (unsafe {
                                FactoryClass::Has_Completed(&raw const (*(factory).cast_const()))
                            }) {
                                let pending: *mut TechnoClass =
                                    (unsafe { FactoryClass::Get_Object(&raw mut (*factory)) });
                                if (!(!(pending).is_null()))
                                    && (unsafe {
                                        FactoryClass::Get_Special_Item(
                                            &raw const (*(factory).cast_const()),
                                        )
                                    })
                                {
                                    (*Map_44_get_mut())
                                        .IsTargettingMode = (SpecialWeaponType_SPC_ANY as i32);
                                } else {
                                    let builder: *mut BuildingClass = (unsafe {
                                        TechnoClass::Who_Can_Build_Me(
                                            &raw mut (*pending),
                                            false,
                                            false,
                                        )
                                    });
                                    if !(!(builder).is_null()) {
                                        (unsafe {
                                            let mut _ev: EventClass = std::mem::zeroed();
                                            EventClass::construct_1(
                                                &raw mut _ev,
                                                (EventClass_EventEnum_ABANDON as i32),
                                                (otype as i32),
                                                oid,
                                            );
                                            EventListClass::Add(
                                                &raw mut (*OutList_25_get_mut()),
                                                &mut _ev,
                                            )
                                        });
                                        (unsafe { Speak_142(VoxType_VOX_NO_FACTORY) });
                                    } else {
                                        if (((unsafe {
                                            TechnoClass::What_Am_I(
                                                &raw const (*(pending).cast_const()),
                                            )
                                        }) as i32)
                                            == (RTTIType_RTTI_BUILDING as i32))
                                        {
                                            (unsafe {
                                                HouseClass::Manual_Place(
                                                    &raw mut (*(*PlayerPtr_15_get_mut())),
                                                    builder,
                                                    (pending as *mut BuildingClass),
                                                )
                                            });
                                        } else {
                                            (unsafe {
                                                let mut _ev: EventClass = std::mem::zeroed();
                                                EventClass::construct_1(
                                                    &raw mut _ev,
                                                    (EventClass_EventEnum_PLACE as i32),
                                                    (otype as i32),
                                                    -1_i32,
                                                );
                                                EventListClass::Add(
                                                    &raw mut (*OutList_25_get_mut()),
                                                    &mut _ev,
                                                )
                                            });
                                        }
                                    }
                                }
                            } else {
                                if (unsafe {
                                    HouseClass::Is_Hack_Prevented(
                                        &raw mut (*(*PlayerPtr_15_get_mut())),
                                        otype,
                                        oid,
                                    )
                                }) {
                                } else {
                                    if ((otype as i32) == (RTTIType_RTTI_INFANTRYTYPE as i32)) {
                                        (unsafe { Speak_142(VoxType_VOX_TRAINING) });
                                    } else {
                                        (unsafe { Speak_142(VoxType_VOX_BUILDING) });
                                    }
                                    (unsafe {
                                        let mut _ev: EventClass = std::mem::zeroed();
                                        EventClass::construct_1(
                                            &raw mut _ev,
                                            (EventClass_EventEnum_PRODUCE as i32),
                                            ((*self.Strip).Buildables[(index) as usize]
                                                .BuildableType
                                                as i32),
                                            (*self.Strip).Buildables[(index) as usize].BuildableID,
                                        );
                                        EventListClass::Add(
                                            &raw mut (*OutList_25_get_mut()),
                                            &mut _ev,
                                        )
                                    });
                                }
                            }
                        }
                    } else {
                        if (unsafe {
                            HouseClass::Is_Hack_Prevented(
                                &raw mut (*(*PlayerPtr_15_get_mut())),
                                otype,
                                oid,
                            )
                        }) {
                        } else {
                            if ((otype as i32) == (RTTIType_RTTI_INFANTRYTYPE as i32)) {
                                (unsafe { Speak_142(VoxType_VOX_TRAINING) });
                            } else {
                                (unsafe { Speak_142(VoxType_VOX_BUILDING) });
                            }
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_PRODUCE as i32),
                                    ((*self.Strip).Buildables[(index) as usize].BuildableType
                                        as i32),
                                    (*self.Strip).Buildables[(index) as usize].BuildableID,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_25_get_mut()),
                                    &mut _ev,
                                )
                            });
                        }
                    }
                }
            } else {
                flags = 0_u32;
            }
        }
        (unsafe { ControlClass::Action(&mut *(self as *mut SidebarClass_StripClass_SelectClass as *mut ControlClass), flags, key) });
        return ((true) as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass_StripClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub Factory: i32,
    pub BuildableViaCapture: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SidebarClass_StripClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
    pub X: i32,
    pub Y: i32,
    pub ID: i32,
    /// Packed bitfields: IsToRedraw bits 0..1, IsBuilding bits 1..2, IsScrollingDown bits 2..3, IsScrolling bits 3..4.
    pub Bits: u32,
    pub Flasher: i32,
    pub TopIndex: i32,
    pub Scroller: i32,
    pub Slid: i32,
    pub LastSlid: i32,
    pub BuildableCount: i32,
    pub Buildables: [SidebarClass_StripClass_BuildType; 75],
}
impl SidebarClass_StripClass {
    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBuilding(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBuilding(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsScrollingDown(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScrollingDown(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsScrolling(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsScrolling(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

}

impl SidebarClass_StripClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (*this).set_IsToRedraw(0_u32);
        (*this).set_IsBuilding(0_u32);
        (*this).set_IsScrollingDown(0_u32);
        (*this).set_IsScrolling(0_u32);
        (&raw mut (*this).Flasher).write(0_i32);
        (&raw mut (*this).TopIndex).write(0_i32);
        (&raw mut (*this).Scroller).write(0_i32);
        (&raw mut (*this).Slid).write(0_i32);
        (&raw mut (*this).LastSlid).write(0_i32);
        (&raw mut (*this).BuildableCount).write(0_i32);
        (&raw mut (*this).Buildables).write([<SidebarClass_StripClass_BuildType>::default(); 75]);
    }
pub unsafe fn One_Time(this: *mut Self, mut _a0: i32) {
        (*ClockShapes_38_get_mut()) =
            (unsafe { MFCD::Retrieve(c"CLOCK.SHP".as_ptr()) });
        {
            let mut lp: SpecialWeaponType = SpecialWeaponType_SPC_FIRST;
            'loop_: while ((lp as i32) < (SpecialWeaponType_SPC_COUNT as i32)) {
                'for_body: {
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%sICON".as_ptr(),
                            Box::new([CrtArg::Str(
                                (*SpecialWeaponFile_14_get_mut())[(lp) as usize],
                            )]),
                        )
                    });
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    (unsafe {
                        _makepath_155(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*SpecialShapes_39_get_mut())
                        [(lp) as usize] =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                (unsafe {
                    let _n: *mut SpecialWeaponType = &mut lp;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
    }
pub unsafe fn Get_Special_Cameo(
        this: *mut Self,
        mut type_: SpecialWeaponType,
    ) -> *const c_void {
        if ((type_ as u32) < (SpecialWeaponType_SPC_COUNT as u32)) {
            return ((*SpecialShapes_39_get_mut())
                [(type_) as usize]);
        }
        return std::ptr::null();
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (*this).set_IsScrollingDown( (false as u32));
        (*this).set_IsScrolling( (false as u32));
        (*this).set_IsBuilding( (false as u32));
        (*this).Flasher = -1_i32;
        (*this).TopIndex = 0;
        (*this).Slid = 0;
        (*this).BuildableCount = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
            {
                'for_body: {
                    (*this).Buildables[(index) as usize].BuildableID = 0;
                    (*this).Buildables[(index) as usize].BuildableType = RTTIType_RTTI_NONE;
                    (*this).Buildables[(index) as usize].Factory = -1_i32;
                    (*this).Buildables[(index) as usize].BuildableViaCapture = false;
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Init_IO(this: *mut Self, mut id: i32) {
        (*this).ID = id;
        (*UpButton_40_get_mut())[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*UpButton_40_get_mut())[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP as i32) + (id)) as u32);
        (*UpButton_40_get_mut())[((*this).ID) as usize].X =
            (((*this).X)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_UP_X_OFFSET as i32) * (2)));
        (*UpButton_40_get_mut())[((*this).ID) as usize].Y =
            (((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_UP_Y_OFFSET as i32) * (2)));
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*UpButton_40_get_mut())
                    [((*this).ID) as usize],
                (unsafe { MFCD::Retrieve(c"STRIPUP.SHP".as_ptr()) }),
            )
        });
        (*DownButton_41_get_mut())[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*DownButton_41_get_mut())[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN as i32) + (id)) as u32);
        (*DownButton_41_get_mut())[((*this).ID) as usize].X =
            (((*this).X)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_DOWN_X_OFFSET as i32) * (2)));
        (*DownButton_41_get_mut())[((*this).ID) as usize].Y =
            (((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_DOWN_Y_OFFSET as i32) * (2)));
        (*UpButton_40_get_mut())[((*this).ID) as usize]
            .Y
            .postfix_dec();
        (*DownButton_41_get_mut())[((*this).ID) as usize]
            .Y
            .postfix_dec();
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*DownButton_41_get_mut())
                    [((*this).ID) as usize],
                (unsafe { MFCD::Retrieve(c"STRIPDN.SHP".as_ptr()) }),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    let g: *mut SidebarClass_StripClass_SelectClass =
                        &mut (*SelectButton_42_get_mut())
                            [((*this).ID) as usize][(index) as usize];
                    (*g).ID = (SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT as u32);
                    (*g).X = (*this).X;
                    (*g).Y = (((*this).Y)
                        + (((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32)
                            * (index))
                            * (2)));
                    (*g).Width =
                        ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH as i32) * (2));
                    (*g).Height =
                        ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32) * (2));
                    (unsafe {
                        SidebarClass_StripClass_SelectClass::Set_Owner(
                            &raw mut (*g),
                            &mut (*this),
                            index,
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        (unsafe { SidebarClass_StripClass::Reload_LogoShapes(this) });
        if ((theater as i32) != (TheaterType_THEATER_NONE as i32))
            && ((theater as i32)
                != ((*LastTheater_12_get_mut()) as i32))
        {
            let mut pal: PaletteClass =
                (*OriginalPalette_28_get_mut());
            {
                let mut __tmp_2 = {
                    ((&mut (*(unsafe {
                        PaletteClass::operator_index_2(&raw mut pal, (((6) * (16)) * (3)))
                    })) as *mut u8) as *mut c_void)
                };
                let mut byte_0 = __tmp_2 as *mut u8;
                for offset in 0..(((7) * (3)) as usize) {
                    *byte_0.offset(offset as isize) = 63 as u8;
                }
                __tmp_2
            };
            (unsafe {
                Build_Translucent_Table_163(
                    &pal,
                    (&(*ClockCols_264_get_mut())[(0) as usize]
                        as *const TLucentType),
                    1,
                    ((*ClockTranslucentTable_43_get_mut())
                        .as_mut_ptr() as *mut c_void),
                )
            });
            (unsafe {
                Conquer_Build_Fading_Table_164(
                    &(*GamePalette_29_get_mut()),
                    ((&mut (*ClockTranslucentTable_43_get_mut())[(256) as usize] as *mut c_char)
                        as *mut c_void),
                    0,
                    100,
                )
            });
        }
    }
pub unsafe fn Reload_LogoShapes(this: *mut Self) {
        let mut houseloaded: i32 = 0;
        if !(*PlayerPtr_15_get_mut()).is_null() {
            houseloaded = (*(*PlayerPtr_15_get_mut())).ActLike;
        }
        (*LogoShapes_37_get_mut()) = ((unsafe {
            MFCD::Retrieve(
                ((*stripnames_265_get_mut())
                    [(houseloaded) as usize])
                    .cast_const(),
            )
        })
            as *mut c_void);
    }
pub unsafe fn Activate(this: *mut Self) {
        (unsafe {
            (*UpButton_40_get_mut())[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*Map_44_get_mut()).Add_A_Button(
                &mut (*UpButton_40_get_mut())
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*DownButton_41_get_mut())[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*Map_44_get_mut()).Add_A_Button(
                &mut (*DownButton_41_get_mut())
                    [((*this).ID) as usize],
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    (unsafe {
                        (*SelectButton_42_get_mut())
                            [((*this).ID) as usize][(index) as usize]
                            .Zap()
                    });
                    (unsafe {
                        (*Map_44_get_mut()).Add_A_Button(
                            &mut (*SelectButton_42_get_mut())
                                [((*this).ID) as usize][(index) as usize],
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Deactivate(this: *mut Self) {
        (unsafe {
            (*Map_44_get_mut()).Remove_A_Button(
                &mut (*UpButton_40_get_mut())
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*Map_44_get_mut()).Remove_A_Button(
                &mut (*DownButton_41_get_mut())
                    [((*this).ID) as usize],
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    (unsafe {
                        (*Map_44_get_mut()).Remove_A_Button(
                            &mut (*SelectButton_42_get_mut())
                                [((*this).ID) as usize][(index) as usize],
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        if (((*this).BuildableCount)
            <= (SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).BuildableCount)) {
                    'for_body: {
                        if (((*this).Buildables[(index) as usize].BuildableType as i32)
                            == (type_ as i32))
                            && (((*this).Buildables[(index) as usize].BuildableID) == (id))
                        {
                            return (false);
                        }
                    }
                    index.postfix_inc();
                }
            }
            if (!(*ScenarioInit_8_get_mut()))
                && ((type_ as i32) != (RTTIType_RTTI_SPECIAL as i32))
            {
                (unsafe { Speak_142(VoxType_VOX_NEW_CONSTRUCT) });
            }
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableType = type_;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableID = id;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableViaCapture = via_capture;
            (*this).BuildableCount.postfix_inc();
            (*this).set_IsToRedraw( (true as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn Scroll(this: *mut Self, mut up: bool) -> bool {
        if up {
            if !((*this).TopIndex != 0) {
                return (false);
            }
            (*this).Scroller.postfix_dec();
        } else {
            if ((((*this).TopIndex)
                + (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
                >= ((*this).BuildableCount))
            {
                return (false);
            }
            (*this).Scroller.postfix_inc();
        }
        return (true);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).set_IsToRedraw( (true as u32));
        (unsafe { (*Map_44_get_mut()).Flag_To_Redraw(false) });
    }
pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut _a1: i32, mut _a2: i32) -> bool {
        let mut redraw: bool = false;
        if (((*input) as u32)
            == (((*UpButton_40_get_mut())
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*UpButton_40_get_mut())[((*this).ID) as usize]
                .IsPressed = (false as u32);
            if !(unsafe { SidebarClass_StripClass::Scroll(this, true) }) {
                (unsafe { Sound_Effect_143(VocType_VOC_SCOLD) });
            }
        }
        if (((*input) as u32)
            == (((*DownButton_41_get_mut())
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*DownButton_41_get_mut())
                [((*this).ID) as usize]
                .IsPressed = (false as u32);
            if !(unsafe { SidebarClass_StripClass::Scroll(this, false) }) {
                (unsafe { Sound_Effect_143(VocType_VOC_SCOLD) });
            }
        }
        if (!((*this).get_IsScrolling() != 0)) && ((*this).Scroller != 0) {
            if (((*this).BuildableCount)
                <= (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                (*this).Scroller = 0;
            } else {
                if (((*this).Scroller) < (0)) {
                    if !((*this).TopIndex != 0) {
                        (*this).Scroller = 0;
                    } else {
                        (*this).Scroller.postfix_inc();
                        (*this).set_IsScrollingDown( (false as u32));
                        (*this).set_IsScrolling( (true as u32));
                        (*this).TopIndex.postfix_dec();
                        (*this).Slid = 0;
                    }
                } else {
                    if ((((*this).TopIndex)
                        + (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
                        >= ((*this).BuildableCount))
                    {
                        (*this).Scroller = 0;
                    } else {
                        (*this).Scroller.postfix_dec();
                        (*this).Slid =
                            (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32);
                        (*this).set_IsScrollingDown( (true as u32));
                        (*this).set_IsScrolling( (true as u32));
                    }
                }
            }
        }
        if ((*this).get_IsScrolling() != 0) {
            if ((*this).get_IsScrollingDown() != 0) {
                (*this).Slid -= (SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE as i32);
                if (((*this).Slid) <= (0)) {
                    (*this).set_IsScrolling( (false as u32));
                    (*this).Slid = 0;
                    (*this).TopIndex.postfix_inc();
                }
            } else {
                (*this).Slid += (SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE as i32);
                if (((*this).Slid)
                    >= (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32))
                {
                    (*this).set_IsScrolling( (false as u32));
                    (*this).Slid = 0;
                }
            }
            redraw = true;
        }
        if (((*this).Flasher) != (-1_i32)) {
            if (unsafe { StageClass::Graphic_Logic(this as *mut StageClass) }) {
                redraw = true;
                if ((unsafe { StageClass::Fetch_Stage(this as *const StageClass) }) >= (7)) {
                    (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
                    (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
                    (*this).Flasher = -1_i32;
                }
            }
        }
        if ((*this).get_IsBuilding() != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).BuildableCount)) {
                    'for_body: {
                        let mut factoryid: i32 = (*this).Buildables[(index) as usize].Factory;
                        if ((factoryid) != (-1_i32)) {
                            let mut factory: *mut FactoryClass = (unsafe {
                                FactoryListClass::Raw_Ptr(
                                    &raw mut (*Factories_23_get_mut()),
                                    factoryid,
                                )
                            });
                            if (!(factory).is_null())
                                && ((unsafe {
                                    FactoryClass::Has_Changed(&raw const (*(factory).cast_const()))
                                }) || (unsafe {
                                    FactoryClass::Is_Blocked(&raw const (*(factory).cast_const()))
                                }))
                            {
                                redraw = true;
                                if (unsafe {
                                    FactoryClass::Has_Completed(
                                        &raw const (*(factory).cast_const()),
                                    )
                                }) {
                                    let mut pending: *mut TechnoClass =
                                        (unsafe { FactoryClass::Get_Object(&raw mut (*factory)) });
                                    if !((pending).is_null()) {
                                        'switch: {
                                            match {
                                                ((unsafe {
                                                    TechnoClass::What_Am_I(
                                                        &raw const (*(pending).cast_const()),
                                                    )
                                                })
                                                    as i32)
                                            } {
                                                __v if __v == (RTTIType_RTTI_VESSEL as i32)
                                                    || __v == (RTTIType_RTTI_UNIT as i32)
                                                    || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                                                {
                                                    (unsafe {
                                                        let mut _ev: EventClass =
                                                            std::mem::zeroed();
                                                        EventClass::construct_1(
                                                            &raw mut _ev,
                                                            (EventClass_EventEnum_PLACE as i32),
                                                            ((unsafe {
                                                                TechnoClass::What_Am_I(
                                                                    &raw const (*(pending)
                                                                        .cast_const()),
                                                                )
                                                            })
                                                                as i32),
                                                            -1_i32,
                                                        );
                                                        EventListClass :: Add ( &raw mut (*OutList_25_get_mut()) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_142(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                    (unsafe {
                                                        Speak_142(VoxType_VOX_CONSTRUCTION)
                                                    });
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                                    (unsafe {
                                                        let mut _ev: EventClass =
                                                            std::mem::zeroed();
                                                        EventClass::construct_1(
                                                            &raw mut _ev,
                                                            (EventClass_EventEnum_PLACE as i32),
                                                            ((unsafe {
                                                                TechnoClass::What_Am_I(
                                                                    &raw const (*(pending)
                                                                        .cast_const()),
                                                                )
                                                            })
                                                                as i32),
                                                            -1_i32,
                                                        );
                                                        EventListClass :: Add ( &raw mut (*OutList_25_get_mut()) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_142(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                _ => {}
                                            }
                                        };
                                    }
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if redraw {
            (unsafe { SidebarClass_StripClass::Flag_To_Redraw(this) });
        }
        return (redraw);
    }
pub unsafe fn Draw_It(this: *mut Self, mut complete: bool) {
        if ((*this).get_IsToRedraw() != 0) || (complete) {
            (*this).set_IsToRedraw( (false as u32));
            if (*RunningAsDLL_9_get_mut()) {
                return;
            }
            (*SidebarRedraws_10_get_mut()).postfix_inc();
            if (((*this).BuildableCount)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                (unsafe {
                    let _shapenum: i32 = (*this).ID;
                    let _x: i32 = (((*this).X) + ((2) * (2)));
                    let _y: i32 = (*this).Y;
                    CC_Draw_Shape_167(
                        (*LogoShapes_37_get_mut())
                            .cast_const(),
                        _shapenum,
                        _x,
                        _y,
                        WindowNumberType_WINDOW_MAIN,
                        ((*SHAPE_WIN_REL_3_get_mut())
                            | (*SHAPE_NORMAL_2_get_mut())),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
            }
            (unsafe {
                (*UpButton_40_get_mut())[((*this).ID) as usize]
                    .Draw_Me((true as i32))
            });
            (unsafe {
                (*DownButton_41_get_mut())
                    [((*this).ID) as usize]
                    .Draw_Me((true as i32))
            });
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                        + (if ((*this).get_IsScrolling() != 0) { 1 } else { 0 })))
                {
                    'for_body: {
                        let mut production: bool = false;
                        let mut completed: bool = false;
                        let mut stage: i32 = 0_i32;
                        let mut darken: bool = false;
                        let mut shapefile: *const c_void = std::ptr::null();
                        let mut shapenum: i32 = 0;
                        let mut remapper: *const c_void = std::ptr::null();
                        let mut factory: *mut FactoryClass = std::ptr::null_mut();
                        let mut index: i32 = ((i) + ((*this).TopIndex));
                        let mut x: i32 = (*this).X;
                        let mut y: i32 = (((*this).Y)
                            + (((i)
                                * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT
                                    as i32))
                                * (2)));
                        if ((*this).get_IsScrolling() != 0) {
                            y -= (((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT
                                as i32)
                                - ((*this).Slid))
                                * (2));
                        }
                        if ((index) < ((*this).BuildableCount)) {
                            let mut obj: *const ObjectTypeClass = std::ptr::null();
                            let mut spc: SpecialWeaponType = SpecialWeaponType_SPC_NONE;
                            if (((*this).Buildables[(index) as usize].BuildableType as i32)
                                != (RTTIType_RTTI_SPECIAL as i32))
                            {
                                obj = (unsafe {
                                    let _type_: RTTIType =
                                        (*this).Buildables[(index) as usize].BuildableType;
                                    let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                                    Fetch_Techno_Type_159(_type_, _id) as *const ObjectTypeClass
                                });
                                if !((obj).is_null()) {
                                    remapper = (unsafe {
                                        HouseClass::Remap_Table(
                                            &raw mut (*(*PlayerPtr_15_get_mut())),
                                            false,
                                            (*(obj as *const TechnoTypeClass)).Remap,
                                        )
                                    })
                                    .cast_const();
                                    let mut isbusy: bool = (!((unsafe {
                                        HouseClass::Fetch_Factory(
                                            &raw mut (*(*PlayerPtr_15_get_mut())),
                                            (*this).Buildables[(index) as usize].BuildableType,
                                        )
                                    })
                                    .is_null()));
                                    if (!(isbusy))
                                        && (unsafe {
                                            let _type_: RTTIType =
                                                (*this).Buildables[(index) as usize].BuildableType;
                                            let _id: i32 =
                                                (*this).Buildables[(index) as usize].BuildableID;
                                            HouseClass::Is_Hack_Prevented(
                                                &raw mut (*(*PlayerPtr_15_get_mut())),
                                                _type_,
                                                _id,
                                            )
                                        })
                                    {
                                        isbusy = true;
                                    }
                                    if (((*this).Buildables[(index) as usize].BuildableType as i32)
                                        == (RTTIType_RTTI_INFANTRYTYPE as i32))
                                    {
                                        remapper = std::ptr::null();
                                    }
                                    shapefile = (unsafe {
                                        ObjectTypeClass::Get_Cameo_Data(&raw const (*obj))
                                    });
                                    shapenum = 0;
                                    if (((*this).Buildables[(index) as usize].Factory) != (-1_i32))
                                    {
                                        factory = (unsafe {
                                            FactoryListClass::Raw_Ptr(
                                                &raw mut (*Factories_23_get_mut()),
                                                (*this).Buildables[(index) as usize].Factory,
                                            )
                                        });
                                        production = true;
                                        completed = (unsafe {
                                            FactoryClass::Has_Completed(
                                                &raw const (*(factory).cast_const()),
                                            )
                                        });
                                        stage = (unsafe {
                                            FactoryClass::Completion(
                                                &raw const (*(factory).cast_const()),
                                            )
                                        });
                                        darken = false;
                                    } else {
                                        production = false;
                                        darken = isbusy;
                                    }
                                } else {
                                    darken = (unsafe {
                                        let _type_: RTTIType =
                                            (*this).Buildables[(index) as usize].BuildableType;
                                        let _id: i32 =
                                            (*this).Buildables[(index) as usize].BuildableID;
                                        HouseClass::Is_Hack_Prevented(
                                            &raw mut (*(*PlayerPtr_15_get_mut())),
                                            _type_,
                                            _id,
                                        )
                                    });
                                }
                            } else {
                                spc = (((*this).Buildables[(index) as usize].BuildableID)
                                    as SpecialWeaponType);
                                shapefile = (unsafe {
                                    SidebarClass_StripClass::Get_Special_Cameo(this, spc)
                                });
                                shapenum = 0;
                                production = true;
                                completed = (unsafe {
                                    SuperWeaponStubClass::Is_Ready(
                                        &raw const (*(*PlayerPtr_15_get_mut()))
                                        .SuperWeapon[(spc) as usize],
                                    )
                                });
                                stage = (unsafe {
                                    SuperWeaponStubClass::Anim_Stage(
                                        &raw const (*(*PlayerPtr_15_get_mut()))
                                        .SuperWeapon[(spc) as usize],
                                    )
                                });
                                darken = false;
                            }
                            if (!((obj).is_null()))
                                || ((spc as i32) != (SpecialWeaponType_SPC_NONE as i32))
                            {
                                if (((*this).Flasher) == (index))
                                    && (((unsafe { StageClass::Fetch_Stage(this as *const StageClass) }) & (1)) != 0)
                                {
                                    remapper =
                                        (*Map_44_get_mut())
                                            .FadingLight;
                                }
                            } else {
                                shapefile =
                                    (*LogoShapes_37_get_mut())
                                        .cast_const();
                                if !(darken) {
                                    shapenum =
                                        (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK
                                            as i32);
                                }
                            }
                        } else {
                            shapefile =
                                (*LogoShapes_37_get_mut())
                                    .cast_const();
                            shapenum =
                                (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32);
                            production = false;
                        }
                        remapper = std::ptr::null();
                        if ((shapenum)
                            != (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32))
                            || ((shapefile)
                                != ((*LogoShapes_37_get_mut())
                                .cast_const()))
                        {
                            (unsafe {
                                let _x: i32 = (((x)
                                    - ((*WindowList_11_get_mut())
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWX) as usize]))
                                    + ((SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET
                                        as i32)
                                        * (2)));
                                let _y: i32 = ((y)
                                    - ((*WindowList_11_get_mut())
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWY) as usize]));
                                let _flags: i32 = (((*SHAPE_NORMAL_2_get_mut()) | (*SHAPE_WIN_REL_3_get_mut())) | (if !(remapper).is_null() {
                                    (*SHAPE_FADING_5_get_mut())
                                } else {
                                    (*SHAPE_NORMAL_2_get_mut())
                                }));
                                let _fadingdata: *const c_void = remapper;
                                CC_Draw_Shape_167(
                                    shapefile,
                                    shapenum,
                                    _x,
                                    _y,
                                    WindowNumberType_WINDOW_SIDEBAR,
                                    _flags,
                                    _fadingdata,
                                    std::ptr::null(),
                                    0,
                                )
                            });
                            if darken {
                                (unsafe {
                                    let _x: i32  = ( ( ( ( x ) - ( ( (*WindowList_11_get_mut()) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) + ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) * ( 2 ) ) ) ) ) ;
                                    let _y: i32 = ((y)
                                        - ((*WindowList_11_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_167(
                                        (*ClockShapes_38_get_mut()),
                                        0,
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*SHAPE_NORMAL_2_get_mut()) | (*SHAPE_WIN_REL_3_get_mut())) | (*SHAPE_GHOST_6_get_mut())),
                                        std::ptr::null(),
                                        ((*ClockTranslucentTable_43_get_mut())
                                        .as_mut_ptr()
                                            as *const c_void),
                                        0,
                                    )
                                });
                            }
                        }
                        if production {
                            if completed {
                                (unsafe {
                                    let _x: i32  = ( ( ( ( ( x ) - ( ( (*WindowList_11_get_mut()) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) ) + ( ( ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) + ( 15 ) ) ) ) * ( 2 ) ) ) ) ;
                                    let _y: i32 = (((y)
                                        - ((*WindowList_11_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]))
                                        + ((4) * (2)));
                                    CC_Draw_Shape_167(
                                        (*PipShapes_24_get_mut()),
                                        (PipEnum_PIP_READY as i32),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (*SHAPE_CENTER_4_get_mut()),
                                        std::ptr::null(),
                                        std::ptr::null(),
                                        0,
                                    )
                                });
                            } else {
                                (unsafe {
                                    let _x: i32  = ( ( ( ( x ) - ( ( (*WindowList_11_get_mut()) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) + ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) * ( 2 ) ) ) ) ) ;
                                    let _y: i32 = ((y)
                                        - ((*WindowList_11_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_167(
                                        (*ClockShapes_38_get_mut()),
                                        ((stage) + (1)),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*SHAPE_NORMAL_2_get_mut()) | (*SHAPE_WIN_REL_3_get_mut())) | (*SHAPE_GHOST_6_get_mut())),
                                        std::ptr::null(),
                                        ((*ClockTranslucentTable_43_get_mut())
                                        .as_mut_ptr()
                                            as *const c_void),
                                        0,
                                    )
                                });
                                if (!(factory).is_null())
                                    && (!(unsafe {
                                        FactoryClass::Is_Building(
                                            &raw const (*(factory).cast_const()),
                                        )
                                    }))
                                {
                                    (unsafe {
                                        let _x: i32  = ( ( ( ( ( x ) - ( ( (*WindowList_11_get_mut()) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) ) + ( ( ( ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) + ( 15 ) ) ) ) * ( 2 ) ) ) ) ) ;
                                        let _y: i32 = (((y)
                                            - ((*WindowList_11_get_mut())
                                                [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                                [(WindowIndexType_WINDOWY) as usize]))
                                            + ((4) * (2)));
                                        CC_Draw_Shape_167(
                                            (*PipShapes_24_get_mut()),
                                            (PipEnum_PIP_HOLDING as i32),
                                            _x,
                                            _y,
                                            WindowNumberType_WINDOW_SIDEBAR,
                                            (*SHAPE_CENTER_4_get_mut()),
                                            std::ptr::null(),
                                            std::ptr::null(),
                                            0,
                                        )
                                    });
                                }
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            (*this).LastSlid = (*this).Slid;
        }
    }
pub unsafe fn Recalc(this: *mut Self) -> bool {
        let mut ok: i32 = 0_i32;
        if (*Debug_Map_7_get_mut())
            || (!((*this).BuildableCount != 0))
        {
            return (false);
        }
        let mut redraw: bool = false;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    let mut tech: *const TechnoTypeClass = (unsafe {
                        let _type_: RTTIType = (*this).Buildables[(index) as usize].BuildableType;
                        let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                        Fetch_Techno_Type_159(_type_, _id)
                    });
                    if !((tech).is_null()) {
                        ok = ((!((unsafe {
                            TechnoTypeClass::Who_Can_Build_Me(
                                &raw const (*tech),
                                true,
                                false,
                                (*(*(*PlayerPtr_15_get_mut()))
                                .Class)
                                    .House,
                            )
                        })
                        .is_null())) as i32);
                    } else {
                        if (((*this).Buildables[(index) as usize].BuildableID as u32)
                            < (SpecialWeaponType_SPC_COUNT as u32))
                        {
                            ok = ((unsafe {
                                SuperWeaponStubClass::Is_Present(
                                    &raw const (*(*PlayerPtr_15_get_mut()))
                                    .SuperWeapon[((*this)
                                        .Buildables[(index) as usize]
                                        .BuildableID)
                                        as usize],
                                )
                            }) as i32);
                        } else {
                            ok = (false as i32);
                        }
                    }
                    if !(ok != 0) {
                        if (((*this).BuildableCount) > (1))
                            && ((index) < (((*this).BuildableCount) - (1)))
                        {
                            {
                                let mut __tmp_3 = {
                                    ((&mut (*this).Buildables[(index) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *mut c_void)
                                };
                                let mut __tmp_4 = {
                                    ((&mut (*this).Buildables[((index) + (1)) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *const c_void)
                                };
                                let mut __tmp_5 = {
                                    (::std::mem::size_of::<SidebarClass_StripClass_BuildType>()
                                        as usize)
                                        .wrapping_mul(
                                            (((((*this).BuildableCount) - (index)) - (1)) as usize),
                                        )
                                };
                                if __tmp_5 != 0 {
                                    ::std::ptr::copy(__tmp_4, __tmp_3, __tmp_5)
                                }
                                __tmp_3
                            };
                        }
                        (*this).TopIndex = 0;
                        (*this).set_IsToRedraw( (true as u32));
                        redraw = true;
                        (*this).BuildableCount.postfix_dec();
                        index.postfix_dec();
                    }
                }
                index.postfix_inc();
            }
        }
        return (redraw);
    }
pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    if (((*this).Buildables[(index) as usize].BuildableType as i32)
                        == (type_ as i32))
                        && (((*this).Buildables[(index) as usize].BuildableID) == (id))
                    {
                        (*this).Buildables[(index) as usize].Factory = factory;
                        (*this).set_IsBuilding( (true as u32));
                        (unsafe { SidebarClass_StripClass::Flag_To_Redraw(this) });
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn Abandon_Production(this: *mut Self, mut factory: i32) -> bool {
        let mut noprod: bool = true;
        let mut abandon: bool = false;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    if (((*this).Buildables[(index) as usize].Factory) == (factory)) {
                        (unsafe {
                            FactoryClass::Abandon(
                                &raw mut (*(unsafe {
                                    FactoryListClass::Raw_Ptr(
                                        &raw mut (*Factories_23_get_mut()),
                                        factory,
                                    )
                                })),
                            )
                        });
                        (*this).Buildables[(index) as usize].Factory = -1_i32;
                        abandon = true;
                    } else {
                        if (((*this).Buildables[(index) as usize].Factory) != (-1_i32)) {
                            noprod = false;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if abandon {
            (unsafe { SidebarClass_StripClass::Flag_To_Redraw(this) });
        }
        if noprod {
            (*this).set_IsBuilding( (false as u32));
        }
        return (abandon);
    }
}
impl Default for SidebarClass_StripClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass_StripClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SidebarClass_SBGadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl Default for SidebarClass_SBGadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass_SBGadgetClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass {
    pub IsRadarActive: bool,
    pub IsRepairMode: bool,
    pub IsSellMode: bool,

    pub Column: [SidebarClass_StripClass; 2],
    /// Packed bitfields: IsSidebarActive bits 0..1, IsToRedraw bits 1..2.
    pub Bits_IsSidebarActive: u32,
    /// Packed bitfields: IsRepairActive bits 0..1, IsUpgradeActive bits 1..2, IsDemolishActive bits 2..3.
    Bits_IsRepairActive: u32,
}
impl SidebarClass {
    #[inline]
    pub fn get_IsSidebarActive(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSidebarActive(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToRedraw(&self) -> u32 {
        (((self.Bits_IsSidebarActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToRedraw(&mut self, value: u32) {
        self.Bits_IsSidebarActive = (self.Bits_IsSidebarActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsRepairActive(&self) -> u32 {
        (((self.Bits_IsRepairActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRepairActive(&mut self, value: u32) {
        self.Bits_IsRepairActive = (self.Bits_IsRepairActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsUpgradeActive(&self) -> u32 {
        (((self.Bits_IsRepairActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUpgradeActive(&mut self, value: u32) {
        self.Bits_IsRepairActive = (self.Bits_IsRepairActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsDemolishActive(&self) -> u32 {
        (((self.Bits_IsRepairActive >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDemolishActive(&mut self, value: u32) {
        self.Bits_IsRepairActive = (self.Bits_IsRepairActive & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayStubClass {
    pub IsRadarActive: bool,
    pub IsRepairMode: bool,
    pub IsSellMode: bool,
    pub Column: [SidebarClass_StripClass; 2],
    pub IsSidebarActive: u32,
    pub IsToRedraw: u32,
    pub IsRepairActive: u32,
    pub IsUpgradeActive: u32,
    pub IsDemolishActive: u32,
    pub RadarButton: ShapeButtonClass,
    pub PowerButton: ShapeButtonClass,
    pub FadingLight: *const c_void,
    pub IsTargettingMode: i32,
    pub PendingObjectPtr: *mut TechnoClass,
    pub PendingObject: i32,
    pub PendingHouse: HousesType,
}
impl Default for DisplayStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayStubClass = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_7_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_7_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_7() -> Debug_Map_7_SyncCell<bool> {
    Debug_Map_7_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_7: std::sync::OnceLock<Debug_Map_7_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_7_get() -> &'static bool {
    &Debug_Map_7.get_or_init(|| unsafe { __static_init_Debug_Map_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_7_get_mut() -> &'static mut bool {
    let cell = Debug_Map_7.get_or_init(|| unsafe { __static_init_Debug_Map_7() });
    &mut (*(cell as *const Debug_Map_7_SyncCell<bool> as *mut Debug_Map_7_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_8_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_8_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_8_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_8() -> ScenarioInit_8_SyncCell<bool> {
    ScenarioInit_8_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_8: std::sync::OnceLock<ScenarioInit_8_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_8_get() -> &'static bool {
    &ScenarioInit_8.get_or_init(|| unsafe { __static_init_ScenarioInit_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_8_get_mut() -> &'static mut bool {
    let cell = ScenarioInit_8.get_or_init(|| unsafe { __static_init_ScenarioInit_8() });
    &mut (*(cell as *const ScenarioInit_8_SyncCell<bool> as *mut ScenarioInit_8_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_9_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_9_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_9_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_9() -> RunningAsDLL_9_SyncCell<bool> {
    RunningAsDLL_9_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_9: std::sync::OnceLock<RunningAsDLL_9_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_9_get() -> &'static bool {
    &RunningAsDLL_9.get_or_init(|| unsafe { __static_init_RunningAsDLL_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_9_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_9.get_or_init(|| unsafe { __static_init_RunningAsDLL_9() });
    &mut (*(cell as *const RunningAsDLL_9_SyncCell<bool> as *mut RunningAsDLL_9_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarRedraws_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarRedraws_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarRedraws_10_SyncCell<T> {}
unsafe impl<T> Send for SidebarRedraws_10_SyncCell<T> {}

unsafe fn __static_init_SidebarRedraws_10() -> SidebarRedraws_10_SyncCell<i32> {
    SidebarRedraws_10_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SidebarRedraws_10: std::sync::OnceLock<SidebarRedraws_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarRedraws_10_get() -> &'static i32 {
    &SidebarRedraws_10.get_or_init(|| unsafe { __static_init_SidebarRedraws_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarRedraws_10_get_mut() -> &'static mut i32 {
    let cell = SidebarRedraws_10.get_or_init(|| unsafe { __static_init_SidebarRedraws_10() });
    &mut (*(cell as *const SidebarRedraws_10_SyncCell<i32> as *mut SidebarRedraws_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_11_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_11_SyncCell<T> {}
unsafe impl<T> Send for WindowList_11_SyncCell<T> {}

unsafe fn __static_init_WindowList_11() -> WindowList_11_SyncCell<[[i32; 9]; 9]> {
    WindowList_11_SyncCell(unsafe {  [[0_i32; 9]; 9]
    })
}

/// The static, initialised exactly once.
pub static WindowList_11: std::sync::OnceLock<WindowList_11_SyncCell<[[i32; 9]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_11_get() -> &'static [[i32; 9]; 9] {
    &WindowList_11.get_or_init(|| unsafe { __static_init_WindowList_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_11_get_mut() -> &'static mut [[i32; 9]; 9] {
    let cell = WindowList_11.get_or_init(|| unsafe { __static_init_WindowList_11() });
    &mut (*(cell as *const WindowList_11_SyncCell<[[i32; 9]; 9]> as *mut WindowList_11_SyncCell<[[i32; 9]; 9]>)).0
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

unsafe fn __static_init_LastTheater_12() -> LastTheater_12_SyncCell<TheaterType> {
    LastTheater_12_SyncCell(unsafe {  TheaterType_THEATER_NONE
    })
}

/// The static, initialised exactly once.
pub static LastTheater_12: std::sync::OnceLock<LastTheater_12_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_12_get() -> &'static TheaterType {
    &LastTheater_12.get_or_init(|| unsafe { __static_init_LastTheater_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_12_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_12.get_or_init(|| unsafe { __static_init_LastTheater_12() });
    &mut (*(cell as *const LastTheater_12_SyncCell<TheaterType> as *mut LastTheater_12_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TacticalCoord_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TacticalCoord_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TacticalCoord_13_SyncCell<T> {}
unsafe impl<T> Send for TacticalCoord_13_SyncCell<T> {}

unsafe fn __static_init_TacticalCoord_13() -> TacticalCoord_13_SyncCell<i32> {
    TacticalCoord_13_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TacticalCoord_13: std::sync::OnceLock<TacticalCoord_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TacticalCoord_13_get() -> &'static i32 {
    &TacticalCoord_13.get_or_init(|| unsafe { __static_init_TacticalCoord_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TacticalCoord_13_get_mut() -> &'static mut i32 {
    let cell = TacticalCoord_13.get_or_init(|| unsafe { __static_init_TacticalCoord_13() });
    &mut (*(cell as *const TacticalCoord_13_SyncCell<i32> as *mut TacticalCoord_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialWeaponFile_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialWeaponFile_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialWeaponFile_14_SyncCell<T> {}
unsafe impl<T> Send for SpecialWeaponFile_14_SyncCell<T> {}

unsafe fn __static_init_SpecialWeaponFile_14() -> SpecialWeaponFile_14_SyncCell<[*const c_char; 8]> {
    SpecialWeaponFile_14_SyncCell(unsafe {
        [
            c"SONR".as_ptr(),
            c"ATOM".as_ptr(),
            c"WARP".as_ptr(),
            c"PBMB".as_ptr(),
            c"PINF".as_ptr(),
            c"CAM".as_ptr(),
            c"INFX".as_ptr(),
            c"GPSS".as_ptr(),
        ]

    })
}

/// The static, initialised exactly once.
pub static SpecialWeaponFile_14: std::sync::OnceLock<SpecialWeaponFile_14_SyncCell<[*const c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponFile_14_get() -> &'static [*const c_char; 8] {
    &SpecialWeaponFile_14.get_or_init(|| unsafe { __static_init_SpecialWeaponFile_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponFile_14_get_mut() -> &'static mut [*const c_char; 8] {
    let cell = SpecialWeaponFile_14.get_or_init(|| unsafe { __static_init_SpecialWeaponFile_14() });
    &mut (*(cell as *const SpecialWeaponFile_14_SyncCell<[*const c_char; 8]> as *mut SpecialWeaponFile_14_SyncCell<[*const c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_17_SyncCell<T> {}
unsafe impl<T> Send for Session_17_SyncCell<T> {}

unsafe fn __static_init_Session_17() -> Session_17_SyncCell<SessionStub> {
    Session_17_SyncCell(unsafe {  SessionStub { Type: 0, Play: 0 }
    })
}

/// The static, initialised exactly once.
pub static Session_17: std::sync::OnceLock<Session_17_SyncCell<SessionStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_17_get() -> &'static SessionStub {
    &Session_17.get_or_init(|| unsafe { __static_init_Session_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_17_get_mut() -> &'static mut SessionStub {
    let cell = Session_17.get_or_init(|| unsafe { __static_init_Session_17() });
    &mut (*(cell as *const Session_17_SyncCell<SessionStub> as *mut Session_17_SyncCell<SessionStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_15_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_15_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_15_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_15() -> PlayerPtr_15_SyncCell<*mut HouseClass> {
    PlayerPtr_15_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_15: std::sync::OnceLock<PlayerPtr_15_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_15_get() -> &'static *mut HouseClass {
    &PlayerPtr_15.get_or_init(|| unsafe { __static_init_PlayerPtr_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_15_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_15.get_or_init(|| unsafe { __static_init_PlayerPtr_15() });
    &mut (*(cell as *const PlayerPtr_15_SyncCell<*mut HouseClass> as *mut PlayerPtr_15_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialWeaponHelp_16_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialWeaponHelp_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialWeaponHelp_16_SyncCell<T> {}
unsafe impl<T> Send for SpecialWeaponHelp_16_SyncCell<T> {}

unsafe fn __static_init_SpecialWeaponHelp_16() -> SpecialWeaponHelp_16_SyncCell<[i32; 8]> {
    SpecialWeaponHelp_16_SyncCell(unsafe {  [100, 101, 102, 103, 104, 105, 106, 107]
    })
}

/// The static, initialised exactly once.
pub static SpecialWeaponHelp_16: std::sync::OnceLock<SpecialWeaponHelp_16_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponHelp_16_get() -> &'static [i32; 8] {
    &SpecialWeaponHelp_16.get_or_init(|| unsafe { __static_init_SpecialWeaponHelp_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponHelp_16_get_mut() -> &'static mut [i32; 8] {
    let cell = SpecialWeaponHelp_16.get_or_init(|| unsafe { __static_init_SpecialWeaponHelp_16() });
    &mut (*(cell as *const SpecialWeaponHelp_16_SyncCell<[i32; 8]> as *mut SpecialWeaponHelp_16_SyncCell<[i32; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakCount_45_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakCount_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakCount_45_SyncCell<T> {}
unsafe impl<T> Send for SpeakCount_45_SyncCell<T> {}

unsafe fn __static_init_SpeakCount_45() -> SpeakCount_45_SyncCell<i32> {
    SpeakCount_45_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SpeakCount_45: std::sync::OnceLock<SpeakCount_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakCount_45_get() -> &'static i32 {
    &SpeakCount_45.get_or_init(|| unsafe { __static_init_SpeakCount_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakCount_45_get_mut() -> &'static mut i32 {
    let cell = SpeakCount_45.get_or_init(|| unsafe { __static_init_SpeakCount_45() });
    &mut (*(cell as *const SpeakCount_45_SyncCell<i32> as *mut SpeakCount_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakLast_46_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakLast_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakLast_46_SyncCell<T> {}
unsafe impl<T> Send for SpeakLast_46_SyncCell<T> {}

unsafe fn __static_init_SpeakLast_46() -> SpeakLast_46_SyncCell<i32> {
    SpeakLast_46_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static SpeakLast_46: std::sync::OnceLock<SpeakLast_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakLast_46_get() -> &'static i32 {
    &SpeakLast_46.get_or_init(|| unsafe { __static_init_SpeakLast_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakLast_46_get_mut() -> &'static mut i32 {
    let cell = SpeakLast_46.get_or_init(|| unsafe { __static_init_SpeakLast_46() });
    &mut (*(cell as *const SpeakLast_46_SyncCell<i32> as *mut SpeakLast_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundCount_47_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundCount_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundCount_47_SyncCell<T> {}
unsafe impl<T> Send for SoundCount_47_SyncCell<T> {}

unsafe fn __static_init_SoundCount_47() -> SoundCount_47_SyncCell<i32> {
    SoundCount_47_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SoundCount_47: std::sync::OnceLock<SoundCount_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundCount_47_get() -> &'static i32 {
    &SoundCount_47.get_or_init(|| unsafe { __static_init_SoundCount_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundCount_47_get_mut() -> &'static mut i32 {
    let cell = SoundCount_47.get_or_init(|| unsafe { __static_init_SoundCount_47() });
    &mut (*(cell as *const SoundCount_47_SyncCell<i32> as *mut SoundCount_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundLast_48_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundLast_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundLast_48_SyncCell<T> {}
unsafe impl<T> Send for SoundLast_48_SyncCell<T> {}

unsafe fn __static_init_SoundLast_48() -> SoundLast_48_SyncCell<i32> {
    SoundLast_48_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static SoundLast_48: std::sync::OnceLock<SoundLast_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundLast_48_get() -> &'static i32 {
    &SoundLast_48.get_or_init(|| unsafe { __static_init_SoundLast_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundLast_48_get_mut() -> &'static mut i32 {
    let cell = SoundLast_48.get_or_init(|| unsafe { __static_init_SoundLast_48() });
    &mut (*(cell as *const SoundLast_48_SyncCell<i32> as *mut SoundLast_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ManualPlaceCount_49_SyncCell<T>(T);
impl<T> std::ops::Deref for ManualPlaceCount_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ManualPlaceCount_49_SyncCell<T> {}
unsafe impl<T> Send for ManualPlaceCount_49_SyncCell<T> {}

unsafe fn __static_init_ManualPlaceCount_49() -> ManualPlaceCount_49_SyncCell<i32> {
    ManualPlaceCount_49_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ManualPlaceCount_49: std::sync::OnceLock<ManualPlaceCount_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ManualPlaceCount_49_get() -> &'static i32 {
    &ManualPlaceCount_49.get_or_init(|| unsafe { __static_init_ManualPlaceCount_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ManualPlaceCount_49_get_mut() -> &'static mut i32 {
    let cell = ManualPlaceCount_49.get_or_init(|| unsafe { __static_init_ManualPlaceCount_49() });
    &mut (*(cell as *const ManualPlaceCount_49_SyncCell<i32> as *mut ManualPlaceCount_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDefaultMouseCount_50_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDefaultMouseCount_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDefaultMouseCount_50_SyncCell<T> {}
unsafe impl<T> Send for SetDefaultMouseCount_50_SyncCell<T> {}

unsafe fn __static_init_SetDefaultMouseCount_50() -> SetDefaultMouseCount_50_SyncCell<i32> {
    SetDefaultMouseCount_50_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetDefaultMouseCount_50: std::sync::OnceLock<SetDefaultMouseCount_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseCount_50_get() -> &'static i32 {
    &SetDefaultMouseCount_50.get_or_init(|| unsafe { __static_init_SetDefaultMouseCount_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseCount_50_get_mut() -> &'static mut i32 {
    let cell = SetDefaultMouseCount_50.get_or_init(|| unsafe { __static_init_SetDefaultMouseCount_50() });
    &mut (*(cell as *const SetDefaultMouseCount_50_SyncCell<i32> as *mut SetDefaultMouseCount_50_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDefaultMouseLast_51_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDefaultMouseLast_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDefaultMouseLast_51_SyncCell<T> {}
unsafe impl<T> Send for SetDefaultMouseLast_51_SyncCell<T> {}

unsafe fn __static_init_SetDefaultMouseLast_51() -> SetDefaultMouseLast_51_SyncCell<i32> {
    SetDefaultMouseLast_51_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static SetDefaultMouseLast_51: std::sync::OnceLock<SetDefaultMouseLast_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLast_51_get() -> &'static i32 {
    &SetDefaultMouseLast_51.get_or_init(|| unsafe { __static_init_SetDefaultMouseLast_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLast_51_get_mut() -> &'static mut i32 {
    let cell = SetDefaultMouseLast_51.get_or_init(|| unsafe { __static_init_SetDefaultMouseLast_51() });
    &mut (*(cell as *const SetDefaultMouseLast_51_SyncCell<i32> as *mut SetDefaultMouseLast_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDefaultMouseLastHide_52_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDefaultMouseLastHide_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDefaultMouseLastHide_52_SyncCell<T> {}
unsafe impl<T> Send for SetDefaultMouseLastHide_52_SyncCell<T> {}

unsafe fn __static_init_SetDefaultMouseLastHide_52() -> SetDefaultMouseLastHide_52_SyncCell<i32> {
    SetDefaultMouseLastHide_52_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetDefaultMouseLastHide_52: std::sync::OnceLock<SetDefaultMouseLastHide_52_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLastHide_52_get() -> &'static i32 {
    &SetDefaultMouseLastHide_52.get_or_init(|| unsafe { __static_init_SetDefaultMouseLastHide_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLastHide_52_get_mut() -> &'static mut i32 {
    let cell = SetDefaultMouseLastHide_52.get_or_init(|| unsafe { __static_init_SetDefaultMouseLastHide_52() });
    &mut (*(cell as *const SetDefaultMouseLastHide_52_SyncCell<i32> as *mut SetDefaultMouseLastHide_52_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnselectAllCount_53_SyncCell<T>(T);
impl<T> std::ops::Deref for UnselectAllCount_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnselectAllCount_53_SyncCell<T> {}
unsafe impl<T> Send for UnselectAllCount_53_SyncCell<T> {}

unsafe fn __static_init_UnselectAllCount_53() -> UnselectAllCount_53_SyncCell<i32> {
    UnselectAllCount_53_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnselectAllCount_53: std::sync::OnceLock<UnselectAllCount_53_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnselectAllCount_53_get() -> &'static i32 {
    &UnselectAllCount_53.get_or_init(|| unsafe { __static_init_UnselectAllCount_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnselectAllCount_53_get_mut() -> &'static mut i32 {
    let cell = UnselectAllCount_53.get_or_init(|| unsafe { __static_init_UnselectAllCount_53() });
    &mut (*(cell as *const UnselectAllCount_53_SyncCell<i32> as *mut UnselectAllCount_53_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CoordCellCount_54_SyncCell<T>(T);
impl<T> std::ops::Deref for CoordCellCount_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CoordCellCount_54_SyncCell<T> {}
unsafe impl<T> Send for CoordCellCount_54_SyncCell<T> {}

unsafe fn __static_init_CoordCellCount_54() -> CoordCellCount_54_SyncCell<i32> {
    CoordCellCount_54_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CoordCellCount_54: std::sync::OnceLock<CoordCellCount_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CoordCellCount_54_get() -> &'static i32 {
    &CoordCellCount_54.get_or_init(|| unsafe { __static_init_CoordCellCount_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CoordCellCount_54_get_mut() -> &'static mut i32 {
    let cell = CoordCellCount_54.get_or_init(|| unsafe { __static_init_CoordCellCount_54() });
    &mut (*(cell as *const CoordCellCount_54_SyncCell<i32> as *mut CoordCellCount_54_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CoordCellLast_55_SyncCell<T>(T);
impl<T> std::ops::Deref for CoordCellLast_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CoordCellLast_55_SyncCell<T> {}
unsafe impl<T> Send for CoordCellLast_55_SyncCell<T> {}

unsafe fn __static_init_CoordCellLast_55() -> CoordCellLast_55_SyncCell<i32> {
    CoordCellLast_55_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CoordCellLast_55: std::sync::OnceLock<CoordCellLast_55_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CoordCellLast_55_get() -> &'static i32 {
    &CoordCellLast_55.get_or_init(|| unsafe { __static_init_CoordCellLast_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CoordCellLast_55_get_mut() -> &'static mut i32 {
    let cell = CoordCellLast_55.get_or_init(|| unsafe { __static_init_CoordCellLast_55() });
    &mut (*(cell as *const CoordCellLast_55_SyncCell<i32> as *mut CoordCellLast_55_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ZoomedFlag_56_SyncCell<T>(T);
impl<T> std::ops::Deref for ZoomedFlag_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ZoomedFlag_56_SyncCell<T> {}
unsafe impl<T> Send for ZoomedFlag_56_SyncCell<T> {}

unsafe fn __static_init_ZoomedFlag_56() -> ZoomedFlag_56_SyncCell<i32> {
    ZoomedFlag_56_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ZoomedFlag_56: std::sync::OnceLock<ZoomedFlag_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ZoomedFlag_56_get() -> &'static i32 {
    &ZoomedFlag_56.get_or_init(|| unsafe { __static_init_ZoomedFlag_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ZoomedFlag_56_get_mut() -> &'static mut i32 {
    let cell = ZoomedFlag_56.get_or_init(|| unsafe { __static_init_ZoomedFlag_56() });
    &mut (*(cell as *const ZoomedFlag_56_SyncCell<i32> as *mut ZoomedFlag_56_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpyNextFlag_57_SyncCell<T>(T);
impl<T> std::ops::Deref for SpyNextFlag_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpyNextFlag_57_SyncCell<T> {}
unsafe impl<T> Send for SpyNextFlag_57_SyncCell<T> {}

unsafe fn __static_init_SpyNextFlag_57() -> SpyNextFlag_57_SyncCell<i32> {
    SpyNextFlag_57_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SpyNextFlag_57: std::sync::OnceLock<SpyNextFlag_57_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpyNextFlag_57_get() -> &'static i32 {
    &SpyNextFlag_57.get_or_init(|| unsafe { __static_init_SpyNextFlag_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpyNextFlag_57_get_mut() -> &'static mut i32 {
    let cell = SpyNextFlag_57.get_or_init(|| unsafe { __static_init_SpyNextFlag_57() });
    &mut (*(cell as *const SpyNextFlag_57_SyncCell<i32> as *mut SpyNextFlag_57_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpyingFlag_58_SyncCell<T>(T);
impl<T> std::ops::Deref for SpyingFlag_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpyingFlag_58_SyncCell<T> {}
unsafe impl<T> Send for SpyingFlag_58_SyncCell<T> {}

unsafe fn __static_init_SpyingFlag_58() -> SpyingFlag_58_SyncCell<i32> {
    SpyingFlag_58_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SpyingFlag_58: std::sync::OnceLock<SpyingFlag_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpyingFlag_58_get() -> &'static i32 {
    &SpyingFlag_58.get_or_init(|| unsafe { __static_init_SpyingFlag_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpyingFlag_58_get_mut() -> &'static mut i32 {
    let cell = SpyingFlag_58.get_or_init(|| unsafe { __static_init_SpyingFlag_58() });
    &mut (*(cell as *const SpyingFlag_58_SyncCell<i32> as *mut SpyingFlag_58_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerNamesFlag_59_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerNamesFlag_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerNamesFlag_59_SyncCell<T> {}
unsafe impl<T> Send for PlayerNamesFlag_59_SyncCell<T> {}

unsafe fn __static_init_PlayerNamesFlag_59() -> PlayerNamesFlag_59_SyncCell<i32> {
    PlayerNamesFlag_59_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlayerNamesFlag_59: std::sync::OnceLock<PlayerNamesFlag_59_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesFlag_59_get() -> &'static i32 {
    &PlayerNamesFlag_59.get_or_init(|| unsafe { __static_init_PlayerNamesFlag_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesFlag_59_get_mut() -> &'static mut i32 {
    let cell = PlayerNamesFlag_59.get_or_init(|| unsafe { __static_init_PlayerNamesFlag_59() });
    &mut (*(cell as *const PlayerNamesFlag_59_SyncCell<i32> as *mut PlayerNamesFlag_59_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerNamesCount_60_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerNamesCount_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerNamesCount_60_SyncCell<T> {}
unsafe impl<T> Send for PlayerNamesCount_60_SyncCell<T> {}

unsafe fn __static_init_PlayerNamesCount_60() -> PlayerNamesCount_60_SyncCell<i32> {
    PlayerNamesCount_60_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlayerNamesCount_60: std::sync::OnceLock<PlayerNamesCount_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesCount_60_get() -> &'static i32 {
    &PlayerNamesCount_60.get_or_init(|| unsafe { __static_init_PlayerNamesCount_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesCount_60_get_mut() -> &'static mut i32 {
    let cell = PlayerNamesCount_60.get_or_init(|| unsafe { __static_init_PlayerNamesCount_60() });
    &mut (*(cell as *const PlayerNamesCount_60_SyncCell<i32> as *mut PlayerNamesCount_60_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerNamesLast_61_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerNamesLast_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerNamesLast_61_SyncCell<T> {}
unsafe impl<T> Send for PlayerNamesLast_61_SyncCell<T> {}

unsafe fn __static_init_PlayerNamesLast_61() -> PlayerNamesLast_61_SyncCell<i32> {
    PlayerNamesLast_61_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlayerNamesLast_61: std::sync::OnceLock<PlayerNamesLast_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesLast_61_get() -> &'static i32 {
    &PlayerNamesLast_61.get_or_init(|| unsafe { __static_init_PlayerNamesLast_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesLast_61_get_mut() -> &'static mut i32 {
    let cell = PlayerNamesLast_61.get_or_init(|| unsafe { __static_init_PlayerNamesLast_61() });
    &mut (*(cell as *const PlayerNamesLast_61_SyncCell<i32> as *mut PlayerNamesLast_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ZoomModeCount_62_SyncCell<T>(T);
impl<T> std::ops::Deref for ZoomModeCount_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ZoomModeCount_62_SyncCell<T> {}
unsafe impl<T> Send for ZoomModeCount_62_SyncCell<T> {}

unsafe fn __static_init_ZoomModeCount_62() -> ZoomModeCount_62_SyncCell<i32> {
    ZoomModeCount_62_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ZoomModeCount_62: std::sync::OnceLock<ZoomModeCount_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeCount_62_get() -> &'static i32 {
    &ZoomModeCount_62.get_or_init(|| unsafe { __static_init_ZoomModeCount_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeCount_62_get_mut() -> &'static mut i32 {
    let cell = ZoomModeCount_62.get_or_init(|| unsafe { __static_init_ZoomModeCount_62() });
    &mut (*(cell as *const ZoomModeCount_62_SyncCell<i32> as *mut ZoomModeCount_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ZoomModeLast_63_SyncCell<T>(T);
impl<T> std::ops::Deref for ZoomModeLast_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ZoomModeLast_63_SyncCell<T> {}
unsafe impl<T> Send for ZoomModeLast_63_SyncCell<T> {}

unsafe fn __static_init_ZoomModeLast_63() -> ZoomModeLast_63_SyncCell<i32> {
    ZoomModeLast_63_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ZoomModeLast_63: std::sync::OnceLock<ZoomModeLast_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeLast_63_get() -> &'static i32 {
    &ZoomModeLast_63.get_or_init(|| unsafe { __static_init_ZoomModeLast_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeLast_63_get_mut() -> &'static mut i32 {
    let cell = ZoomModeLast_63.get_or_init(|| unsafe { __static_init_ZoomModeLast_63() });
    &mut (*(cell as *const ZoomModeLast_63_SyncCell<i32> as *mut ZoomModeLast_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BStartCount_64_SyncCell<T>(T);
impl<T> std::ops::Deref for BStartCount_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BStartCount_64_SyncCell<T> {}
unsafe impl<T> Send for BStartCount_64_SyncCell<T> {}

unsafe fn __static_init_BStartCount_64() -> BStartCount_64_SyncCell<i32> {
    BStartCount_64_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BStartCount_64: std::sync::OnceLock<BStartCount_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BStartCount_64_get() -> &'static i32 {
    &BStartCount_64.get_or_init(|| unsafe { __static_init_BStartCount_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BStartCount_64_get_mut() -> &'static mut i32 {
    let cell = BStartCount_64.get_or_init(|| unsafe { __static_init_BStartCount_64() });
    &mut (*(cell as *const BStartCount_64_SyncCell<i32> as *mut BStartCount_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BEndCount_65_SyncCell<T>(T);
impl<T> std::ops::Deref for BEndCount_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BEndCount_65_SyncCell<T> {}
unsafe impl<T> Send for BEndCount_65_SyncCell<T> {}

unsafe fn __static_init_BEndCount_65() -> BEndCount_65_SyncCell<i32> {
    BEndCount_65_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BEndCount_65: std::sync::OnceLock<BEndCount_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BEndCount_65_get() -> &'static i32 {
    &BEndCount_65.get_or_init(|| unsafe { __static_init_BEndCount_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BEndCount_65_get_mut() -> &'static mut i32 {
    let cell = BEndCount_65.get_or_init(|| unsafe { __static_init_BEndCount_65() });
    &mut (*(cell as *const BEndCount_65_SyncCell<i32> as *mut BEndCount_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BenchLast_66_SyncCell<T>(T);
impl<T> std::ops::Deref for BenchLast_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BenchLast_66_SyncCell<T> {}
unsafe impl<T> Send for BenchLast_66_SyncCell<T> {}

unsafe fn __static_init_BenchLast_66() -> BenchLast_66_SyncCell<i32> {
    BenchLast_66_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static BenchLast_66: std::sync::OnceLock<BenchLast_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BenchLast_66_get() -> &'static i32 {
    &BenchLast_66.get_or_init(|| unsafe { __static_init_BenchLast_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BenchLast_66_get_mut() -> &'static mut i32 {
    let cell = BenchLast_66.get_or_init(|| unsafe { __static_init_BenchLast_66() });
    &mut (*(cell as *const BenchLast_66_SyncCell<i32> as *mut BenchLast_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsZoomableFlag_67_SyncCell<T>(T);
impl<T> std::ops::Deref for IsZoomableFlag_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsZoomableFlag_67_SyncCell<T> {}
unsafe impl<T> Send for IsZoomableFlag_67_SyncCell<T> {}

unsafe fn __static_init_IsZoomableFlag_67() -> IsZoomableFlag_67_SyncCell<i32> {
    IsZoomableFlag_67_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static IsZoomableFlag_67: std::sync::OnceLock<IsZoomableFlag_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsZoomableFlag_67_get() -> &'static i32 {
    &IsZoomableFlag_67.get_or_init(|| unsafe { __static_init_IsZoomableFlag_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsZoomableFlag_67_get_mut() -> &'static mut i32 {
    let cell = IsZoomableFlag_67.get_or_init(|| unsafe { __static_init_IsZoomableFlag_67() });
    &mut (*(cell as *const IsZoomableFlag_67_SyncCell<i32> as *mut IsZoomableFlag_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerOneTimeCount_68_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerOneTimeCount_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerOneTimeCount_68_SyncCell<T> {}
unsafe impl<T> Send for PowerOneTimeCount_68_SyncCell<T> {}

unsafe fn __static_init_PowerOneTimeCount_68() -> PowerOneTimeCount_68_SyncCell<i32> {
    PowerOneTimeCount_68_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerOneTimeCount_68: std::sync::OnceLock<PowerOneTimeCount_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerOneTimeCount_68_get() -> &'static i32 {
    &PowerOneTimeCount_68.get_or_init(|| unsafe { __static_init_PowerOneTimeCount_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerOneTimeCount_68_get_mut() -> &'static mut i32 {
    let cell = PowerOneTimeCount_68.get_or_init(|| unsafe { __static_init_PowerOneTimeCount_68() });
    &mut (*(cell as *const PowerOneTimeCount_68_SyncCell<i32> as *mut PowerOneTimeCount_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitClearCount_69_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitClearCount_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitClearCount_69_SyncCell<T> {}
unsafe impl<T> Send for PowerInitClearCount_69_SyncCell<T> {}

unsafe fn __static_init_PowerInitClearCount_69() -> PowerInitClearCount_69_SyncCell<i32> {
    PowerInitClearCount_69_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerInitClearCount_69: std::sync::OnceLock<PowerInitClearCount_69_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitClearCount_69_get() -> &'static i32 {
    &PowerInitClearCount_69.get_or_init(|| unsafe { __static_init_PowerInitClearCount_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitClearCount_69_get_mut() -> &'static mut i32 {
    let cell = PowerInitClearCount_69.get_or_init(|| unsafe { __static_init_PowerInitClearCount_69() });
    &mut (*(cell as *const PowerInitClearCount_69_SyncCell<i32> as *mut PowerInitClearCount_69_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitIOCount_70_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitIOCount_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitIOCount_70_SyncCell<T> {}
unsafe impl<T> Send for PowerInitIOCount_70_SyncCell<T> {}

unsafe fn __static_init_PowerInitIOCount_70() -> PowerInitIOCount_70_SyncCell<i32> {
    PowerInitIOCount_70_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerInitIOCount_70: std::sync::OnceLock<PowerInitIOCount_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitIOCount_70_get() -> &'static i32 {
    &PowerInitIOCount_70.get_or_init(|| unsafe { __static_init_PowerInitIOCount_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitIOCount_70_get_mut() -> &'static mut i32 {
    let cell = PowerInitIOCount_70.get_or_init(|| unsafe { __static_init_PowerInitIOCount_70() });
    &mut (*(cell as *const PowerInitIOCount_70_SyncCell<i32> as *mut PowerInitIOCount_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitTheaterCount_71_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitTheaterCount_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitTheaterCount_71_SyncCell<T> {}
unsafe impl<T> Send for PowerInitTheaterCount_71_SyncCell<T> {}

unsafe fn __static_init_PowerInitTheaterCount_71() -> PowerInitTheaterCount_71_SyncCell<i32> {
    PowerInitTheaterCount_71_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerInitTheaterCount_71: std::sync::OnceLock<PowerInitTheaterCount_71_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterCount_71_get() -> &'static i32 {
    &PowerInitTheaterCount_71.get_or_init(|| unsafe { __static_init_PowerInitTheaterCount_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterCount_71_get_mut() -> &'static mut i32 {
    let cell = PowerInitTheaterCount_71.get_or_init(|| unsafe { __static_init_PowerInitTheaterCount_71() });
    &mut (*(cell as *const PowerInitTheaterCount_71_SyncCell<i32> as *mut PowerInitTheaterCount_71_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitTheaterLast_72_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitTheaterLast_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitTheaterLast_72_SyncCell<T> {}
unsafe impl<T> Send for PowerInitTheaterLast_72_SyncCell<T> {}

unsafe fn __static_init_PowerInitTheaterLast_72() -> PowerInitTheaterLast_72_SyncCell<i32> {
    PowerInitTheaterLast_72_SyncCell(unsafe {  -99_i32
    })
}

/// The static, initialised exactly once.
pub static PowerInitTheaterLast_72: std::sync::OnceLock<PowerInitTheaterLast_72_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterLast_72_get() -> &'static i32 {
    &PowerInitTheaterLast_72.get_or_init(|| unsafe { __static_init_PowerInitTheaterLast_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterLast_72_get_mut() -> &'static mut i32 {
    let cell = PowerInitTheaterLast_72.get_or_init(|| unsafe { __static_init_PowerInitTheaterLast_72() });
    &mut (*(cell as *const PowerInitTheaterLast_72_SyncCell<i32> as *mut PowerInitTheaterLast_72_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerDrawItCount_73_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerDrawItCount_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerDrawItCount_73_SyncCell<T> {}
unsafe impl<T> Send for PowerDrawItCount_73_SyncCell<T> {}

unsafe fn __static_init_PowerDrawItCount_73() -> PowerDrawItCount_73_SyncCell<i32> {
    PowerDrawItCount_73_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerDrawItCount_73: std::sync::OnceLock<PowerDrawItCount_73_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItCount_73_get() -> &'static i32 {
    &PowerDrawItCount_73.get_or_init(|| unsafe { __static_init_PowerDrawItCount_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItCount_73_get_mut() -> &'static mut i32 {
    let cell = PowerDrawItCount_73.get_or_init(|| unsafe { __static_init_PowerDrawItCount_73() });
    &mut (*(cell as *const PowerDrawItCount_73_SyncCell<i32> as *mut PowerDrawItCount_73_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerDrawItLast_74_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerDrawItLast_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerDrawItLast_74_SyncCell<T> {}
unsafe impl<T> Send for PowerDrawItLast_74_SyncCell<T> {}

unsafe fn __static_init_PowerDrawItLast_74() -> PowerDrawItLast_74_SyncCell<i32> {
    PowerDrawItLast_74_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerDrawItLast_74: std::sync::OnceLock<PowerDrawItLast_74_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItLast_74_get() -> &'static i32 {
    &PowerDrawItLast_74.get_or_init(|| unsafe { __static_init_PowerDrawItLast_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItLast_74_get_mut() -> &'static mut i32 {
    let cell = PowerDrawItLast_74.get_or_init(|| unsafe { __static_init_PowerDrawItLast_74() });
    &mut (*(cell as *const PowerDrawItLast_74_SyncCell<i32> as *mut PowerDrawItLast_74_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerAICount_75_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerAICount_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerAICount_75_SyncCell<T> {}
unsafe impl<T> Send for PowerAICount_75_SyncCell<T> {}

unsafe fn __static_init_PowerAICount_75() -> PowerAICount_75_SyncCell<i32> {
    PowerAICount_75_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerAICount_75: std::sync::OnceLock<PowerAICount_75_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerAICount_75_get() -> &'static i32 {
    &PowerAICount_75.get_or_init(|| unsafe { __static_init_PowerAICount_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerAICount_75_get_mut() -> &'static mut i32 {
    let cell = PowerAICount_75.get_or_init(|| unsafe { __static_init_PowerAICount_75() });
    &mut (*(cell as *const PowerAICount_75_SyncCell<i32> as *mut PowerAICount_75_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerRefreshCount_76_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerRefreshCount_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerRefreshCount_76_SyncCell<T> {}
unsafe impl<T> Send for PowerRefreshCount_76_SyncCell<T> {}

unsafe fn __static_init_PowerRefreshCount_76() -> PowerRefreshCount_76_SyncCell<i32> {
    PowerRefreshCount_76_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerRefreshCount_76: std::sync::OnceLock<PowerRefreshCount_76_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerRefreshCount_76_get() -> &'static i32 {
    &PowerRefreshCount_76.get_or_init(|| unsafe { __static_init_PowerRefreshCount_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerRefreshCount_76_get_mut() -> &'static mut i32 {
    let cell = PowerRefreshCount_76.get_or_init(|| unsafe { __static_init_PowerRefreshCount_76() });
    &mut (*(cell as *const PowerRefreshCount_76_SyncCell<i32> as *mut PowerRefreshCount_76_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlagRedrawCount_77_SyncCell<T>(T);
impl<T> std::ops::Deref for FlagRedrawCount_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlagRedrawCount_77_SyncCell<T> {}
unsafe impl<T> Send for FlagRedrawCount_77_SyncCell<T> {}

unsafe fn __static_init_FlagRedrawCount_77() -> FlagRedrawCount_77_SyncCell<i32> {
    FlagRedrawCount_77_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FlagRedrawCount_77: std::sync::OnceLock<FlagRedrawCount_77_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawCount_77_get() -> &'static i32 {
    &FlagRedrawCount_77.get_or_init(|| unsafe { __static_init_FlagRedrawCount_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawCount_77_get_mut() -> &'static mut i32 {
    let cell = FlagRedrawCount_77.get_or_init(|| unsafe { __static_init_FlagRedrawCount_77() });
    &mut (*(cell as *const FlagRedrawCount_77_SyncCell<i32> as *mut FlagRedrawCount_77_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlagRedrawLast_78_SyncCell<T>(T);
impl<T> std::ops::Deref for FlagRedrawLast_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlagRedrawLast_78_SyncCell<T> {}
unsafe impl<T> Send for FlagRedrawLast_78_SyncCell<T> {}

unsafe fn __static_init_FlagRedrawLast_78() -> FlagRedrawLast_78_SyncCell<i32> {
    FlagRedrawLast_78_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FlagRedrawLast_78: std::sync::OnceLock<FlagRedrawLast_78_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawLast_78_get() -> &'static i32 {
    &FlagRedrawLast_78.get_or_init(|| unsafe { __static_init_FlagRedrawLast_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawLast_78_get_mut() -> &'static mut i32 {
    let cell = FlagRedrawLast_78.get_or_init(|| unsafe { __static_init_FlagRedrawLast_78() });
    &mut (*(cell as *const FlagRedrawLast_78_SyncCell<i32> as *mut FlagRedrawLast_78_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AddButtonCount_79_SyncCell<T>(T);
impl<T> std::ops::Deref for AddButtonCount_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AddButtonCount_79_SyncCell<T> {}
unsafe impl<T> Send for AddButtonCount_79_SyncCell<T> {}

unsafe fn __static_init_AddButtonCount_79() -> AddButtonCount_79_SyncCell<i32> {
    AddButtonCount_79_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AddButtonCount_79: std::sync::OnceLock<AddButtonCount_79_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AddButtonCount_79_get() -> &'static i32 {
    &AddButtonCount_79.get_or_init(|| unsafe { __static_init_AddButtonCount_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AddButtonCount_79_get_mut() -> &'static mut i32 {
    let cell = AddButtonCount_79.get_or_init(|| unsafe { __static_init_AddButtonCount_79() });
    &mut (*(cell as *const AddButtonCount_79_SyncCell<i32> as *mut AddButtonCount_79_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AddButtonLast_80_SyncCell<T>(T);
impl<T> std::ops::Deref for AddButtonLast_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AddButtonLast_80_SyncCell<T> {}
unsafe impl<T> Send for AddButtonLast_80_SyncCell<T> {}

unsafe fn __static_init_AddButtonLast_80() -> AddButtonLast_80_SyncCell<u32> {
    AddButtonLast_80_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static AddButtonLast_80: std::sync::OnceLock<AddButtonLast_80_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AddButtonLast_80_get() -> &'static u32 {
    &AddButtonLast_80.get_or_init(|| unsafe { __static_init_AddButtonLast_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AddButtonLast_80_get_mut() -> &'static mut u32 {
    let cell = AddButtonLast_80.get_or_init(|| unsafe { __static_init_AddButtonLast_80() });
    &mut (*(cell as *const AddButtonLast_80_SyncCell<u32> as *mut AddButtonLast_80_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemoveButtonCount_81_SyncCell<T>(T);
impl<T> std::ops::Deref for RemoveButtonCount_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemoveButtonCount_81_SyncCell<T> {}
unsafe impl<T> Send for RemoveButtonCount_81_SyncCell<T> {}

unsafe fn __static_init_RemoveButtonCount_81() -> RemoveButtonCount_81_SyncCell<i32> {
    RemoveButtonCount_81_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RemoveButtonCount_81: std::sync::OnceLock<RemoveButtonCount_81_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonCount_81_get() -> &'static i32 {
    &RemoveButtonCount_81.get_or_init(|| unsafe { __static_init_RemoveButtonCount_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonCount_81_get_mut() -> &'static mut i32 {
    let cell = RemoveButtonCount_81.get_or_init(|| unsafe { __static_init_RemoveButtonCount_81() });
    &mut (*(cell as *const RemoveButtonCount_81_SyncCell<i32> as *mut RemoveButtonCount_81_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemoveButtonLast_82_SyncCell<T>(T);
impl<T> std::ops::Deref for RemoveButtonLast_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemoveButtonLast_82_SyncCell<T> {}
unsafe impl<T> Send for RemoveButtonLast_82_SyncCell<T> {}

unsafe fn __static_init_RemoveButtonLast_82() -> RemoveButtonLast_82_SyncCell<u32> {
    RemoveButtonLast_82_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static RemoveButtonLast_82: std::sync::OnceLock<RemoveButtonLast_82_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonLast_82_get() -> &'static u32 {
    &RemoveButtonLast_82.get_or_init(|| unsafe { __static_init_RemoveButtonLast_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonLast_82_get_mut() -> &'static mut u32 {
    let cell = RemoveButtonLast_82.get_or_init(|| unsafe { __static_init_RemoveButtonLast_82() });
    &mut (*(cell as *const RemoveButtonLast_82_SyncCell<u32> as *mut RemoveButtonLast_82_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsCount_83_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsCount_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsCount_83_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsCount_83_SyncCell<T> {}

unsafe fn __static_init_ViewDimsCount_83() -> ViewDimsCount_83_SyncCell<i32> {
    ViewDimsCount_83_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsCount_83: std::sync::OnceLock<ViewDimsCount_83_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsCount_83_get() -> &'static i32 {
    &ViewDimsCount_83.get_or_init(|| unsafe { __static_init_ViewDimsCount_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsCount_83_get_mut() -> &'static mut i32 {
    let cell = ViewDimsCount_83.get_or_init(|| unsafe { __static_init_ViewDimsCount_83() });
    &mut (*(cell as *const ViewDimsCount_83_SyncCell<i32> as *mut ViewDimsCount_83_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastX_84_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastX_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastX_84_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastX_84_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastX_84() -> ViewDimsLastX_84_SyncCell<i32> {
    ViewDimsLastX_84_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastX_84: std::sync::OnceLock<ViewDimsLastX_84_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastX_84_get() -> &'static i32 {
    &ViewDimsLastX_84.get_or_init(|| unsafe { __static_init_ViewDimsLastX_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastX_84_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastX_84.get_or_init(|| unsafe { __static_init_ViewDimsLastX_84() });
    &mut (*(cell as *const ViewDimsLastX_84_SyncCell<i32> as *mut ViewDimsLastX_84_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastY_85_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastY_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastY_85_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastY_85_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastY_85() -> ViewDimsLastY_85_SyncCell<i32> {
    ViewDimsLastY_85_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastY_85: std::sync::OnceLock<ViewDimsLastY_85_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastY_85_get() -> &'static i32 {
    &ViewDimsLastY_85.get_or_init(|| unsafe { __static_init_ViewDimsLastY_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastY_85_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastY_85.get_or_init(|| unsafe { __static_init_ViewDimsLastY_85() });
    &mut (*(cell as *const ViewDimsLastY_85_SyncCell<i32> as *mut ViewDimsLastY_85_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastW_86_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastW_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastW_86_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastW_86_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastW_86() -> ViewDimsLastW_86_SyncCell<i32> {
    ViewDimsLastW_86_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastW_86: std::sync::OnceLock<ViewDimsLastW_86_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastW_86_get() -> &'static i32 {
    &ViewDimsLastW_86.get_or_init(|| unsafe { __static_init_ViewDimsLastW_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastW_86_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastW_86.get_or_init(|| unsafe { __static_init_ViewDimsLastW_86() });
    &mut (*(cell as *const ViewDimsLastW_86_SyncCell<i32> as *mut ViewDimsLastW_86_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastH_87_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastH_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastH_87_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastH_87_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastH_87() -> ViewDimsLastH_87_SyncCell<i32> {
    ViewDimsLastH_87_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastH_87: std::sync::OnceLock<ViewDimsLastH_87_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastH_87_get() -> &'static i32 {
    &ViewDimsLastH_87.get_or_init(|| unsafe { __static_init_ViewDimsLastH_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastH_87_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastH_87.get_or_init(|| unsafe { __static_init_ViewDimsLastH_87() });
    &mut (*(cell as *const ViewDimsLastH_87_SyncCell<i32> as *mut ViewDimsLastH_87_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextCount_88_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextCount_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextCount_88_SyncCell<T> {}
unsafe impl<T> Send for HelpTextCount_88_SyncCell<T> {}

unsafe fn __static_init_HelpTextCount_88() -> HelpTextCount_88_SyncCell<i32> {
    HelpTextCount_88_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextCount_88: std::sync::OnceLock<HelpTextCount_88_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextCount_88_get() -> &'static i32 {
    &HelpTextCount_88.get_or_init(|| unsafe { __static_init_HelpTextCount_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextCount_88_get_mut() -> &'static mut i32 {
    let cell = HelpTextCount_88.get_or_init(|| unsafe { __static_init_HelpTextCount_88() });
    &mut (*(cell as *const HelpTextCount_88_SyncCell<i32> as *mut HelpTextCount_88_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastText_89_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastText_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastText_89_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastText_89_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastText_89() -> HelpTextLastText_89_SyncCell<i32> {
    HelpTextLastText_89_SyncCell(unsafe {  -99_i32
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastText_89: std::sync::OnceLock<HelpTextLastText_89_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastText_89_get() -> &'static i32 {
    &HelpTextLastText_89.get_or_init(|| unsafe { __static_init_HelpTextLastText_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastText_89_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastText_89.get_or_init(|| unsafe { __static_init_HelpTextLastText_89() });
    &mut (*(cell as *const HelpTextLastText_89_SyncCell<i32> as *mut HelpTextLastText_89_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastX_90_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastX_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastX_90_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastX_90_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastX_90() -> HelpTextLastX_90_SyncCell<i32> {
    HelpTextLastX_90_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastX_90: std::sync::OnceLock<HelpTextLastX_90_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastX_90_get() -> &'static i32 {
    &HelpTextLastX_90.get_or_init(|| unsafe { __static_init_HelpTextLastX_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastX_90_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastX_90.get_or_init(|| unsafe { __static_init_HelpTextLastX_90() });
    &mut (*(cell as *const HelpTextLastX_90_SyncCell<i32> as *mut HelpTextLastX_90_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastY_91_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastY_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastY_91_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastY_91_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastY_91() -> HelpTextLastY_91_SyncCell<i32> {
    HelpTextLastY_91_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastY_91: std::sync::OnceLock<HelpTextLastY_91_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastY_91_get() -> &'static i32 {
    &HelpTextLastY_91.get_or_init(|| unsafe { __static_init_HelpTextLastY_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastY_91_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastY_91.get_or_init(|| unsafe { __static_init_HelpTextLastY_91() });
    &mut (*(cell as *const HelpTextLastY_91_SyncCell<i32> as *mut HelpTextLastY_91_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastColor_92_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastColor_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastColor_92_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastColor_92_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastColor_92() -> HelpTextLastColor_92_SyncCell<i32> {
    HelpTextLastColor_92_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastColor_92: std::sync::OnceLock<HelpTextLastColor_92_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastColor_92_get() -> &'static i32 {
    &HelpTextLastColor_92.get_or_init(|| unsafe { __static_init_HelpTextLastColor_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastColor_92_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastColor_92.get_or_init(|| unsafe { __static_init_HelpTextLastColor_92() });
    &mut (*(cell as *const HelpTextLastColor_92_SyncCell<i32> as *mut HelpTextLastColor_92_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastTry_93_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastTry_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastTry_93_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastTry_93_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastTry_93() -> HelpTextLastTry_93_SyncCell<i32> {
    HelpTextLastTry_93_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastTry_93: std::sync::OnceLock<HelpTextLastTry_93_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastTry_93_get() -> &'static i32 {
    &HelpTextLastTry_93.get_or_init(|| unsafe { __static_init_HelpTextLastTry_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastTry_93_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastTry_93.get_or_init(|| unsafe { __static_init_HelpTextLastTry_93() });
    &mut (*(cell as *const HelpTextLastTry_93_SyncCell<i32> as *mut HelpTextLastTry_93_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastStrSum_94_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastStrSum_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastStrSum_94_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastStrSum_94_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastStrSum_94() -> HelpTextLastStrSum_94_SyncCell<i32> {
    HelpTextLastStrSum_94_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastStrSum_94: std::sync::OnceLock<HelpTextLastStrSum_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrSum_94_get() -> &'static i32 {
    &HelpTextLastStrSum_94.get_or_init(|| unsafe { __static_init_HelpTextLastStrSum_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrSum_94_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastStrSum_94.get_or_init(|| unsafe { __static_init_HelpTextLastStrSum_94() });
    &mut (*(cell as *const HelpTextLastStrSum_94_SyncCell<i32> as *mut HelpTextLastStrSum_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastStrLen_95_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastStrLen_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastStrLen_95_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastStrLen_95_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastStrLen_95() -> HelpTextLastStrLen_95_SyncCell<i32> {
    HelpTextLastStrLen_95_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastStrLen_95: std::sync::OnceLock<HelpTextLastStrLen_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrLen_95_get() -> &'static i32 {
    &HelpTextLastStrLen_95.get_or_init(|| unsafe { __static_init_HelpTextLastStrLen_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrLen_95_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastStrLen_95.get_or_init(|| unsafe { __static_init_HelpTextLastStrLen_95() });
    &mut (*(cell as *const HelpTextLastStrLen_95_SyncCell<i32> as *mut HelpTextLastStrLen_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RepairModeCount_96_SyncCell<T>(T);
impl<T> std::ops::Deref for RepairModeCount_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RepairModeCount_96_SyncCell<T> {}
unsafe impl<T> Send for RepairModeCount_96_SyncCell<T> {}

unsafe fn __static_init_RepairModeCount_96() -> RepairModeCount_96_SyncCell<i32> {
    RepairModeCount_96_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RepairModeCount_96: std::sync::OnceLock<RepairModeCount_96_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RepairModeCount_96_get() -> &'static i32 {
    &RepairModeCount_96.get_or_init(|| unsafe { __static_init_RepairModeCount_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RepairModeCount_96_get_mut() -> &'static mut i32 {
    let cell = RepairModeCount_96.get_or_init(|| unsafe { __static_init_RepairModeCount_96() });
    &mut (*(cell as *const RepairModeCount_96_SyncCell<i32> as *mut RepairModeCount_96_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RepairModeLast_97_SyncCell<T>(T);
impl<T> std::ops::Deref for RepairModeLast_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RepairModeLast_97_SyncCell<T> {}
unsafe impl<T> Send for RepairModeLast_97_SyncCell<T> {}

unsafe fn __static_init_RepairModeLast_97() -> RepairModeLast_97_SyncCell<i32> {
    RepairModeLast_97_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RepairModeLast_97: std::sync::OnceLock<RepairModeLast_97_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RepairModeLast_97_get() -> &'static i32 {
    &RepairModeLast_97.get_or_init(|| unsafe { __static_init_RepairModeLast_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RepairModeLast_97_get_mut() -> &'static mut i32 {
    let cell = RepairModeLast_97.get_or_init(|| unsafe { __static_init_RepairModeLast_97() });
    &mut (*(cell as *const RepairModeLast_97_SyncCell<i32> as *mut RepairModeLast_97_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SellModeCount_98_SyncCell<T>(T);
impl<T> std::ops::Deref for SellModeCount_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SellModeCount_98_SyncCell<T> {}
unsafe impl<T> Send for SellModeCount_98_SyncCell<T> {}

unsafe fn __static_init_SellModeCount_98() -> SellModeCount_98_SyncCell<i32> {
    SellModeCount_98_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SellModeCount_98: std::sync::OnceLock<SellModeCount_98_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SellModeCount_98_get() -> &'static i32 {
    &SellModeCount_98.get_or_init(|| unsafe { __static_init_SellModeCount_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SellModeCount_98_get_mut() -> &'static mut i32 {
    let cell = SellModeCount_98.get_or_init(|| unsafe { __static_init_SellModeCount_98() });
    &mut (*(cell as *const SellModeCount_98_SyncCell<i32> as *mut SellModeCount_98_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SellModeLast_99_SyncCell<T>(T);
impl<T> std::ops::Deref for SellModeLast_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SellModeLast_99_SyncCell<T> {}
unsafe impl<T> Send for SellModeLast_99_SyncCell<T> {}

unsafe fn __static_init_SellModeLast_99() -> SellModeLast_99_SyncCell<i32> {
    SellModeLast_99_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SellModeLast_99: std::sync::OnceLock<SellModeLast_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SellModeLast_99_get() -> &'static i32 {
    &SellModeLast_99.get_or_init(|| unsafe { __static_init_SellModeLast_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SellModeLast_99_get_mut() -> &'static mut i32 {
    let cell = SellModeLast_99.get_or_init(|| unsafe { __static_init_SellModeLast_99() });
    &mut (*(cell as *const SellModeLast_99_SyncCell<i32> as *mut SellModeLast_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Gadget_Zap_Count_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Gadget_Zap_Count_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Gadget_Zap_Count_18_SyncCell<T> {}
unsafe impl<T> Send for Stub_Gadget_Zap_Count_18_SyncCell<T> {}

unsafe fn __static_init_Stub_Gadget_Zap_Count_18() -> Stub_Gadget_Zap_Count_18_SyncCell<i32> {
    Stub_Gadget_Zap_Count_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Gadget_Zap_Count_18: std::sync::OnceLock<Stub_Gadget_Zap_Count_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Zap_Count_18_get() -> &'static i32 {
    &Stub_Gadget_Zap_Count_18.get_or_init(|| unsafe { __static_init_Stub_Gadget_Zap_Count_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Zap_Count_18_get_mut() -> &'static mut i32 {
    let cell = Stub_Gadget_Zap_Count_18.get_or_init(|| unsafe { __static_init_Stub_Gadget_Zap_Count_18() });
    &mut (*(cell as *const Stub_Gadget_Zap_Count_18_SyncCell<i32> as *mut Stub_Gadget_Zap_Count_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Gadget_Flag_Redraw_Count_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Gadget_Flag_Redraw_Count_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Gadget_Flag_Redraw_Count_19_SyncCell<T> {}
unsafe impl<T> Send for Stub_Gadget_Flag_Redraw_Count_19_SyncCell<T> {}

unsafe fn __static_init_Stub_Gadget_Flag_Redraw_Count_19() -> Stub_Gadget_Flag_Redraw_Count_19_SyncCell<i32> {
    Stub_Gadget_Flag_Redraw_Count_19_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Gadget_Flag_Redraw_Count_19: std::sync::OnceLock<Stub_Gadget_Flag_Redraw_Count_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Flag_Redraw_Count_19_get() -> &'static i32 {
    &Stub_Gadget_Flag_Redraw_Count_19.get_or_init(|| unsafe { __static_init_Stub_Gadget_Flag_Redraw_Count_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Flag_Redraw_Count_19_get_mut() -> &'static mut i32 {
    let cell = Stub_Gadget_Flag_Redraw_Count_19.get_or_init(|| unsafe { __static_init_Stub_Gadget_Flag_Redraw_Count_19() });
    &mut (*(cell as *const Stub_Gadget_Flag_Redraw_Count_19_SyncCell<i32> as *mut Stub_Gadget_Flag_Redraw_Count_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Control_Action_Count_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Control_Action_Count_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Control_Action_Count_20_SyncCell<T> {}
unsafe impl<T> Send for Stub_Control_Action_Count_20_SyncCell<T> {}

unsafe fn __static_init_Stub_Control_Action_Count_20() -> Stub_Control_Action_Count_20_SyncCell<i32> {
    Stub_Control_Action_Count_20_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Control_Action_Count_20: std::sync::OnceLock<Stub_Control_Action_Count_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Control_Action_Count_20_get() -> &'static i32 {
    &Stub_Control_Action_Count_20.get_or_init(|| unsafe { __static_init_Stub_Control_Action_Count_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Control_Action_Count_20_get_mut() -> &'static mut i32 {
    let cell = Stub_Control_Action_Count_20.get_or_init(|| unsafe { __static_init_Stub_Control_Action_Count_20() });
    &mut (*(cell as *const Stub_Control_Action_Count_20_SyncCell<i32> as *mut Stub_Control_Action_Count_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Shape_Draw_Count_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Shape_Draw_Count_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Shape_Draw_Count_21_SyncCell<T> {}
unsafe impl<T> Send for Stub_Shape_Draw_Count_21_SyncCell<T> {}

unsafe fn __static_init_Stub_Shape_Draw_Count_21() -> Stub_Shape_Draw_Count_21_SyncCell<i32> {
    Stub_Shape_Draw_Count_21_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Shape_Draw_Count_21: std::sync::OnceLock<Stub_Shape_Draw_Count_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Draw_Count_21_get() -> &'static i32 {
    &Stub_Shape_Draw_Count_21.get_or_init(|| unsafe { __static_init_Stub_Shape_Draw_Count_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Draw_Count_21_get_mut() -> &'static mut i32 {
    let cell = Stub_Shape_Draw_Count_21.get_or_init(|| unsafe { __static_init_Stub_Shape_Draw_Count_21() });
    &mut (*(cell as *const Stub_Shape_Draw_Count_21_SyncCell<i32> as *mut Stub_Shape_Draw_Count_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Shape_Last_Data_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Shape_Last_Data_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Shape_Last_Data_22_SyncCell<T> {}
unsafe impl<T> Send for Stub_Shape_Last_Data_22_SyncCell<T> {}

unsafe fn __static_init_Stub_Shape_Last_Data_22() -> Stub_Shape_Last_Data_22_SyncCell<u32> {
    Stub_Shape_Last_Data_22_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Stub_Shape_Last_Data_22: std::sync::OnceLock<Stub_Shape_Last_Data_22_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Last_Data_22_get() -> &'static u32 {
    &Stub_Shape_Last_Data_22.get_or_init(|| unsafe { __static_init_Stub_Shape_Last_Data_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Last_Data_22_get_mut() -> &'static mut u32 {
    let cell = Stub_Shape_Last_Data_22.get_or_init(|| unsafe { __static_init_Stub_Shape_Last_Data_22() });
    &mut (*(cell as *const Stub_Shape_Last_Data_22_SyncCell<u32> as *mut Stub_Shape_Last_Data_22_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideMouseCount_100_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideMouseCount_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideMouseCount_100_SyncCell<T> {}
unsafe impl<T> Send for OverrideMouseCount_100_SyncCell<T> {}

unsafe fn __static_init_OverrideMouseCount_100() -> OverrideMouseCount_100_SyncCell<i32> {
    OverrideMouseCount_100_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OverrideMouseCount_100: std::sync::OnceLock<OverrideMouseCount_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseCount_100_get() -> &'static i32 {
    &OverrideMouseCount_100.get_or_init(|| unsafe { __static_init_OverrideMouseCount_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseCount_100_get_mut() -> &'static mut i32 {
    let cell = OverrideMouseCount_100.get_or_init(|| unsafe { __static_init_OverrideMouseCount_100() });
    &mut (*(cell as *const OverrideMouseCount_100_SyncCell<i32> as *mut OverrideMouseCount_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideMouseLast_101_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideMouseLast_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideMouseLast_101_SyncCell<T> {}
unsafe impl<T> Send for OverrideMouseLast_101_SyncCell<T> {}

unsafe fn __static_init_OverrideMouseLast_101() -> OverrideMouseLast_101_SyncCell<i32> {
    OverrideMouseLast_101_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static OverrideMouseLast_101: std::sync::OnceLock<OverrideMouseLast_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLast_101_get() -> &'static i32 {
    &OverrideMouseLast_101.get_or_init(|| unsafe { __static_init_OverrideMouseLast_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLast_101_get_mut() -> &'static mut i32 {
    let cell = OverrideMouseLast_101.get_or_init(|| unsafe { __static_init_OverrideMouseLast_101() });
    &mut (*(cell as *const OverrideMouseLast_101_SyncCell<i32> as *mut OverrideMouseLast_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideMouseLastHide_102_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideMouseLastHide_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideMouseLastHide_102_SyncCell<T> {}
unsafe impl<T> Send for OverrideMouseLastHide_102_SyncCell<T> {}

unsafe fn __static_init_OverrideMouseLastHide_102() -> OverrideMouseLastHide_102_SyncCell<i32> {
    OverrideMouseLastHide_102_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OverrideMouseLastHide_102: std::sync::OnceLock<OverrideMouseLastHide_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLastHide_102_get() -> &'static i32 {
    &OverrideMouseLastHide_102.get_or_init(|| unsafe { __static_init_OverrideMouseLastHide_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLastHide_102_get_mut() -> &'static mut i32 {
    let cell = OverrideMouseLastHide_102.get_or_init(|| unsafe { __static_init_OverrideMouseLastHide_102() });
    &mut (*(cell as *const OverrideMouseLastHide_102_SyncCell<i32> as *mut OverrideMouseLastHide_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCostCount_103_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCostCount_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCostCount_103_SyncCell<T> {}
unsafe impl<T> Send for SetCostCount_103_SyncCell<T> {}

unsafe fn __static_init_SetCostCount_103() -> SetCostCount_103_SyncCell<i32> {
    SetCostCount_103_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCostCount_103: std::sync::OnceLock<SetCostCount_103_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCostCount_103_get() -> &'static i32 {
    &SetCostCount_103.get_or_init(|| unsafe { __static_init_SetCostCount_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCostCount_103_get_mut() -> &'static mut i32 {
    let cell = SetCostCount_103.get_or_init(|| unsafe { __static_init_SetCostCount_103() });
    &mut (*(cell as *const SetCostCount_103_SyncCell<i32> as *mut SetCostCount_103_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCostLast_104_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCostLast_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCostLast_104_SyncCell<T> {}
unsafe impl<T> Send for SetCostLast_104_SyncCell<T> {}

unsafe fn __static_init_SetCostLast_104() -> SetCostLast_104_SyncCell<i32> {
    SetCostLast_104_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCostLast_104: std::sync::OnceLock<SetCostLast_104_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCostLast_104_get() -> &'static i32 {
    &SetCostLast_104.get_or_init(|| unsafe { __static_init_SetCostLast_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCostLast_104_get_mut() -> &'static mut i32 {
    let cell = SetCostLast_104.get_or_init(|| unsafe { __static_init_SetCostLast_104() });
    &mut (*(cell as *const SetCostLast_104_SyncCell<i32> as *mut SetCostLast_104_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCursorCount_105_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCursorCount_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCursorCount_105_SyncCell<T> {}
unsafe impl<T> Send for SetCursorCount_105_SyncCell<T> {}

unsafe fn __static_init_SetCursorCount_105() -> SetCursorCount_105_SyncCell<i32> {
    SetCursorCount_105_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCursorCount_105: std::sync::OnceLock<SetCursorCount_105_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCursorCount_105_get() -> &'static i32 {
    &SetCursorCount_105.get_or_init(|| unsafe { __static_init_SetCursorCount_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCursorCount_105_get_mut() -> &'static mut i32 {
    let cell = SetCursorCount_105.get_or_init(|| unsafe { __static_init_SetCursorCount_105() });
    &mut (*(cell as *const SetCursorCount_105_SyncCell<i32> as *mut SetCursorCount_105_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCursorLast_106_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCursorLast_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCursorLast_106_SyncCell<T> {}
unsafe impl<T> Send for SetCursorLast_106_SyncCell<T> {}

unsafe fn __static_init_SetCursorLast_106() -> SetCursorLast_106_SyncCell<i32> {
    SetCursorLast_106_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCursorLast_106: std::sync::OnceLock<SetCursorLast_106_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCursorLast_106_get() -> &'static i32 {
    &SetCursorLast_106.get_or_init(|| unsafe { __static_init_SetCursorLast_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCursorLast_106_get_mut() -> &'static mut i32 {
    let cell = SetCursorLast_106.get_or_init(|| unsafe { __static_init_SetCursorLast_106() });
    &mut (*(cell as *const SetCursorLast_106_SyncCell<i32> as *mut SetCursorLast_106_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawCount_107_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawCount_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawCount_107_SyncCell<T> {}
unsafe impl<T> Send for DrawCount_107_SyncCell<T> {}

unsafe fn __static_init_DrawCount_107() -> DrawCount_107_SyncCell<i32> {
    DrawCount_107_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawCount_107: std::sync::OnceLock<DrawCount_107_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawCount_107_get() -> &'static i32 {
    &DrawCount_107.get_or_init(|| unsafe { __static_init_DrawCount_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawCount_107_get_mut() -> &'static mut i32 {
    let cell = DrawCount_107.get_or_init(|| unsafe { __static_init_DrawCount_107() });
    &mut (*(cell as *const DrawCount_107_SyncCell<i32> as *mut DrawCount_107_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastShape_108_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastShape_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastShape_108_SyncCell<T> {}
unsafe impl<T> Send for DrawLastShape_108_SyncCell<T> {}

unsafe fn __static_init_DrawLastShape_108() -> DrawLastShape_108_SyncCell<u32> {
    DrawLastShape_108_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static DrawLastShape_108: std::sync::OnceLock<DrawLastShape_108_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastShape_108_get() -> &'static u32 {
    &DrawLastShape_108.get_or_init(|| unsafe { __static_init_DrawLastShape_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastShape_108_get_mut() -> &'static mut u32 {
    let cell = DrawLastShape_108.get_or_init(|| unsafe { __static_init_DrawLastShape_108() });
    &mut (*(cell as *const DrawLastShape_108_SyncCell<u32> as *mut DrawLastShape_108_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastNum_109_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastNum_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastNum_109_SyncCell<T> {}
unsafe impl<T> Send for DrawLastNum_109_SyncCell<T> {}

unsafe fn __static_init_DrawLastNum_109() -> DrawLastNum_109_SyncCell<i32> {
    DrawLastNum_109_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastNum_109: std::sync::OnceLock<DrawLastNum_109_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastNum_109_get() -> &'static i32 {
    &DrawLastNum_109.get_or_init(|| unsafe { __static_init_DrawLastNum_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastNum_109_get_mut() -> &'static mut i32 {
    let cell = DrawLastNum_109.get_or_init(|| unsafe { __static_init_DrawLastNum_109() });
    &mut (*(cell as *const DrawLastNum_109_SyncCell<i32> as *mut DrawLastNum_109_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastX_110_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastX_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastX_110_SyncCell<T> {}
unsafe impl<T> Send for DrawLastX_110_SyncCell<T> {}

unsafe fn __static_init_DrawLastX_110() -> DrawLastX_110_SyncCell<i32> {
    DrawLastX_110_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastX_110: std::sync::OnceLock<DrawLastX_110_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastX_110_get() -> &'static i32 {
    &DrawLastX_110.get_or_init(|| unsafe { __static_init_DrawLastX_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastX_110_get_mut() -> &'static mut i32 {
    let cell = DrawLastX_110.get_or_init(|| unsafe { __static_init_DrawLastX_110() });
    &mut (*(cell as *const DrawLastX_110_SyncCell<i32> as *mut DrawLastX_110_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastY_111_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastY_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastY_111_SyncCell<T> {}
unsafe impl<T> Send for DrawLastY_111_SyncCell<T> {}

unsafe fn __static_init_DrawLastY_111() -> DrawLastY_111_SyncCell<i32> {
    DrawLastY_111_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastY_111: std::sync::OnceLock<DrawLastY_111_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastY_111_get() -> &'static i32 {
    &DrawLastY_111.get_or_init(|| unsafe { __static_init_DrawLastY_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastY_111_get_mut() -> &'static mut i32 {
    let cell = DrawLastY_111.get_or_init(|| unsafe { __static_init_DrawLastY_111() });
    &mut (*(cell as *const DrawLastY_111_SyncCell<i32> as *mut DrawLastY_111_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastWindow_112_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastWindow_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastWindow_112_SyncCell<T> {}
unsafe impl<T> Send for DrawLastWindow_112_SyncCell<T> {}

unsafe fn __static_init_DrawLastWindow_112() -> DrawLastWindow_112_SyncCell<i32> {
    DrawLastWindow_112_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastWindow_112: std::sync::OnceLock<DrawLastWindow_112_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastWindow_112_get() -> &'static i32 {
    &DrawLastWindow_112.get_or_init(|| unsafe { __static_init_DrawLastWindow_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastWindow_112_get_mut() -> &'static mut i32 {
    let cell = DrawLastWindow_112.get_or_init(|| unsafe { __static_init_DrawLastWindow_112() });
    &mut (*(cell as *const DrawLastWindow_112_SyncCell<i32> as *mut DrawLastWindow_112_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastFlags_113_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastFlags_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastFlags_113_SyncCell<T> {}
unsafe impl<T> Send for DrawLastFlags_113_SyncCell<T> {}

unsafe fn __static_init_DrawLastFlags_113() -> DrawLastFlags_113_SyncCell<i32> {
    DrawLastFlags_113_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastFlags_113: std::sync::OnceLock<DrawLastFlags_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastFlags_113_get() -> &'static i32 {
    &DrawLastFlags_113.get_or_init(|| unsafe { __static_init_DrawLastFlags_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastFlags_113_get_mut() -> &'static mut i32 {
    let cell = DrawLastFlags_113.get_or_init(|| unsafe { __static_init_DrawLastFlags_113() });
    &mut (*(cell as *const DrawLastFlags_113_SyncCell<i32> as *mut DrawLastFlags_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastHasRemap_114_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastHasRemap_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastHasRemap_114_SyncCell<T> {}
unsafe impl<T> Send for DrawLastHasRemap_114_SyncCell<T> {}

unsafe fn __static_init_DrawLastHasRemap_114() -> DrawLastHasRemap_114_SyncCell<i32> {
    DrawLastHasRemap_114_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastHasRemap_114: std::sync::OnceLock<DrawLastHasRemap_114_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasRemap_114_get() -> &'static i32 {
    &DrawLastHasRemap_114.get_or_init(|| unsafe { __static_init_DrawLastHasRemap_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasRemap_114_get_mut() -> &'static mut i32 {
    let cell = DrawLastHasRemap_114.get_or_init(|| unsafe { __static_init_DrawLastHasRemap_114() });
    &mut (*(cell as *const DrawLastHasRemap_114_SyncCell<i32> as *mut DrawLastHasRemap_114_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastHasTrans_115_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastHasTrans_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastHasTrans_115_SyncCell<T> {}
unsafe impl<T> Send for DrawLastHasTrans_115_SyncCell<T> {}

unsafe fn __static_init_DrawLastHasTrans_115() -> DrawLastHasTrans_115_SyncCell<i32> {
    DrawLastHasTrans_115_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastHasTrans_115: std::sync::OnceLock<DrawLastHasTrans_115_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasTrans_115_get() -> &'static i32 {
    &DrawLastHasTrans_115.get_or_init(|| unsafe { __static_init_DrawLastHasTrans_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasTrans_115_get_mut() -> &'static mut i32 {
    let cell = DrawLastHasTrans_115.get_or_init(|| unsafe { __static_init_DrawLastHasTrans_115() });
    &mut (*(cell as *const DrawLastHasTrans_115_SyncCell<i32> as *mut DrawLastHasTrans_115_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDNames_116_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDNames_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDNames_116_SyncCell<T> {}
unsafe impl<T> Send for MFCDNames_116_SyncCell<T> {}

unsafe fn __static_init_MFCDNames_116() -> MFCDNames_116_SyncCell<[[c_char; 32]; 64]> {
    MFCDNames_116_SyncCell(unsafe {  [[(0 as c_char); 32]; 64]
    })
}

/// The static, initialised exactly once.
pub static MFCDNames_116: std::sync::OnceLock<MFCDNames_116_SyncCell<[[c_char; 32]; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDNames_116_get() -> &'static [[c_char; 32]; 64] {
    &MFCDNames_116.get_or_init(|| unsafe { __static_init_MFCDNames_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDNames_116_get_mut() -> &'static mut [[c_char; 32]; 64] {
    let cell = MFCDNames_116.get_or_init(|| unsafe { __static_init_MFCDNames_116() });
    &mut (*(cell as *const MFCDNames_116_SyncCell<[[c_char; 32]; 64]> as *mut MFCDNames_116_SyncCell<[[c_char; 32]; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDSlotCount_117_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDSlotCount_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDSlotCount_117_SyncCell<T> {}
unsafe impl<T> Send for MFCDSlotCount_117_SyncCell<T> {}

unsafe fn __static_init_MFCDSlotCount_117() -> MFCDSlotCount_117_SyncCell<i32> {
    MFCDSlotCount_117_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDSlotCount_117: std::sync::OnceLock<MFCDSlotCount_117_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDSlotCount_117_get() -> &'static i32 {
    &MFCDSlotCount_117.get_or_init(|| unsafe { __static_init_MFCDSlotCount_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDSlotCount_117_get_mut() -> &'static mut i32 {
    let cell = MFCDSlotCount_117.get_or_init(|| unsafe { __static_init_MFCDSlotCount_117() });
    &mut (*(cell as *const MFCDSlotCount_117_SyncCell<i32> as *mut MFCDSlotCount_117_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDCount_118_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDCount_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDCount_118_SyncCell<T> {}
unsafe impl<T> Send for MFCDCount_118_SyncCell<T> {}

unsafe fn __static_init_MFCDCount_118() -> MFCDCount_118_SyncCell<i32> {
    MFCDCount_118_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDCount_118: std::sync::OnceLock<MFCDCount_118_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDCount_118_get() -> &'static i32 {
    &MFCDCount_118.get_or_init(|| unsafe { __static_init_MFCDCount_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDCount_118_get_mut() -> &'static mut i32 {
    let cell = MFCDCount_118.get_or_init(|| unsafe { __static_init_MFCDCount_118() });
    &mut (*(cell as *const MFCDCount_118_SyncCell<i32> as *mut MFCDCount_118_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDLastLen_119_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDLastLen_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDLastLen_119_SyncCell<T> {}
unsafe impl<T> Send for MFCDLastLen_119_SyncCell<T> {}

unsafe fn __static_init_MFCDLastLen_119() -> MFCDLastLen_119_SyncCell<i32> {
    MFCDLastLen_119_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDLastLen_119: std::sync::OnceLock<MFCDLastLen_119_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastLen_119_get() -> &'static i32 {
    &MFCDLastLen_119.get_or_init(|| unsafe { __static_init_MFCDLastLen_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastLen_119_get_mut() -> &'static mut i32 {
    let cell = MFCDLastLen_119.get_or_init(|| unsafe { __static_init_MFCDLastLen_119() });
    &mut (*(cell as *const MFCDLastLen_119_SyncCell<i32> as *mut MFCDLastLen_119_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDLastChecksum_120_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDLastChecksum_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDLastChecksum_120_SyncCell<T> {}
unsafe impl<T> Send for MFCDLastChecksum_120_SyncCell<T> {}

unsafe fn __static_init_MFCDLastChecksum_120() -> MFCDLastChecksum_120_SyncCell<i32> {
    MFCDLastChecksum_120_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDLastChecksum_120: std::sync::OnceLock<MFCDLastChecksum_120_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastChecksum_120_get() -> &'static i32 {
    &MFCDLastChecksum_120.get_or_init(|| unsafe { __static_init_MFCDLastChecksum_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastChecksum_120_get_mut() -> &'static mut i32 {
    let cell = MFCDLastChecksum_120.get_or_init(|| unsafe { __static_init_MFCDLastChecksum_120() });
    &mut (*(cell as *const MFCDLastChecksum_120_SyncCell<i32> as *mut MFCDLastChecksum_120_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentCount_121_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentCount_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentCount_121_SyncCell<T> {}
unsafe impl<T> Send for TranslucentCount_121_SyncCell<T> {}

unsafe fn __static_init_TranslucentCount_121() -> TranslucentCount_121_SyncCell<i32> {
    TranslucentCount_121_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentCount_121: std::sync::OnceLock<TranslucentCount_121_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentCount_121_get() -> &'static i32 {
    &TranslucentCount_121.get_or_init(|| unsafe { __static_init_TranslucentCount_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentCount_121_get_mut() -> &'static mut i32 {
    let cell = TranslucentCount_121.get_or_init(|| unsafe { __static_init_TranslucentCount_121() });
    &mut (*(cell as *const TranslucentCount_121_SyncCell<i32> as *mut TranslucentCount_121_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentLastCount_122_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentLastCount_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentLastCount_122_SyncCell<T> {}
unsafe impl<T> Send for TranslucentLastCount_122_SyncCell<T> {}

unsafe fn __static_init_TranslucentLastCount_122() -> TranslucentLastCount_122_SyncCell<i32> {
    TranslucentLastCount_122_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentLastCount_122: std::sync::OnceLock<TranslucentLastCount_122_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCount_122_get() -> &'static i32 {
    &TranslucentLastCount_122.get_or_init(|| unsafe { __static_init_TranslucentLastCount_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCount_122_get_mut() -> &'static mut i32 {
    let cell = TranslucentLastCount_122.get_or_init(|| unsafe { __static_init_TranslucentLastCount_122() });
    &mut (*(cell as *const TranslucentLastCount_122_SyncCell<i32> as *mut TranslucentLastCount_122_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentLastDestNonnull_123_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentLastDestNonnull_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentLastDestNonnull_123_SyncCell<T> {}
unsafe impl<T> Send for TranslucentLastDestNonnull_123_SyncCell<T> {}

unsafe fn __static_init_TranslucentLastDestNonnull_123() -> TranslucentLastDestNonnull_123_SyncCell<i32> {
    TranslucentLastDestNonnull_123_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentLastDestNonnull_123: std::sync::OnceLock<TranslucentLastDestNonnull_123_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastDestNonnull_123_get() -> &'static i32 {
    &TranslucentLastDestNonnull_123.get_or_init(|| unsafe { __static_init_TranslucentLastDestNonnull_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastDestNonnull_123_get_mut() -> &'static mut i32 {
    let cell = TranslucentLastDestNonnull_123.get_or_init(|| unsafe { __static_init_TranslucentLastDestNonnull_123() });
    &mut (*(cell as *const TranslucentLastDestNonnull_123_SyncCell<i32> as *mut TranslucentLastDestNonnull_123_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentLastCycleSum_124_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentLastCycleSum_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentLastCycleSum_124_SyncCell<T> {}
unsafe impl<T> Send for TranslucentLastCycleSum_124_SyncCell<T> {}

unsafe fn __static_init_TranslucentLastCycleSum_124() -> TranslucentLastCycleSum_124_SyncCell<i32> {
    TranslucentLastCycleSum_124_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentLastCycleSum_124: std::sync::OnceLock<TranslucentLastCycleSum_124_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCycleSum_124_get() -> &'static i32 {
    &TranslucentLastCycleSum_124.get_or_init(|| unsafe { __static_init_TranslucentLastCycleSum_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCycleSum_124_get_mut() -> &'static mut i32 {
    let cell = TranslucentLastCycleSum_124.get_or_init(|| unsafe { __static_init_TranslucentLastCycleSum_124() });
    &mut (*(cell as *const TranslucentLastCycleSum_124_SyncCell<i32> as *mut TranslucentLastCycleSum_124_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingCount_125_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingCount_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingCount_125_SyncCell<T> {}
unsafe impl<T> Send for FadingCount_125_SyncCell<T> {}

unsafe fn __static_init_FadingCount_125() -> FadingCount_125_SyncCell<i32> {
    FadingCount_125_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadingCount_125: std::sync::OnceLock<FadingCount_125_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingCount_125_get() -> &'static i32 {
    &FadingCount_125.get_or_init(|| unsafe { __static_init_FadingCount_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingCount_125_get_mut() -> &'static mut i32 {
    let cell = FadingCount_125.get_or_init(|| unsafe { __static_init_FadingCount_125() });
    &mut (*(cell as *const FadingCount_125_SyncCell<i32> as *mut FadingCount_125_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingLastColor_126_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingLastColor_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingLastColor_126_SyncCell<T> {}
unsafe impl<T> Send for FadingLastColor_126_SyncCell<T> {}

unsafe fn __static_init_FadingLastColor_126() -> FadingLastColor_126_SyncCell<i32> {
    FadingLastColor_126_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadingLastColor_126: std::sync::OnceLock<FadingLastColor_126_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingLastColor_126_get() -> &'static i32 {
    &FadingLastColor_126.get_or_init(|| unsafe { __static_init_FadingLastColor_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingLastColor_126_get_mut() -> &'static mut i32 {
    let cell = FadingLastColor_126.get_or_init(|| unsafe { __static_init_FadingLastColor_126() });
    &mut (*(cell as *const FadingLastColor_126_SyncCell<i32> as *mut FadingLastColor_126_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingLastFrac_127_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingLastFrac_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingLastFrac_127_SyncCell<T> {}
unsafe impl<T> Send for FadingLastFrac_127_SyncCell<T> {}

unsafe fn __static_init_FadingLastFrac_127() -> FadingLastFrac_127_SyncCell<i32> {
    FadingLastFrac_127_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadingLastFrac_127: std::sync::OnceLock<FadingLastFrac_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingLastFrac_127_get() -> &'static i32 {
    &FadingLastFrac_127.get_or_init(|| unsafe { __static_init_FadingLastFrac_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingLastFrac_127_get_mut() -> &'static mut i32 {
    let cell = FadingLastFrac_127.get_or_init(|| unsafe { __static_init_FadingLastFrac_127() });
    &mut (*(cell as *const FadingLastFrac_127_SyncCell<i32> as *mut FadingLastFrac_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LockCount_128_SyncCell<T>(T);
impl<T> std::ops::Deref for LockCount_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LockCount_128_SyncCell<T> {}
unsafe impl<T> Send for LockCount_128_SyncCell<T> {}

unsafe fn __static_init_LockCount_128() -> LockCount_128_SyncCell<i32> {
    LockCount_128_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LockCount_128: std::sync::OnceLock<LockCount_128_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LockCount_128_get() -> &'static i32 {
    &LockCount_128.get_or_init(|| unsafe { __static_init_LockCount_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LockCount_128_get_mut() -> &'static mut i32 {
    let cell = LockCount_128.get_or_init(|| unsafe { __static_init_LockCount_128() });
    &mut (*(cell as *const LockCount_128_SyncCell<i32> as *mut LockCount_128_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnlockCount_129_SyncCell<T>(T);
impl<T> std::ops::Deref for UnlockCount_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnlockCount_129_SyncCell<T> {}
unsafe impl<T> Send for UnlockCount_129_SyncCell<T> {}

unsafe fn __static_init_UnlockCount_129() -> UnlockCount_129_SyncCell<i32> {
    UnlockCount_129_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnlockCount_129: std::sync::OnceLock<UnlockCount_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnlockCount_129_get() -> &'static i32 {
    &UnlockCount_129.get_or_init(|| unsafe { __static_init_UnlockCount_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnlockCount_129_get_mut() -> &'static mut i32 {
    let cell = UnlockCount_129.get_or_init(|| unsafe { __static_init_UnlockCount_129() });
    &mut (*(cell as *const UnlockCount_129_SyncCell<i32> as *mut UnlockCount_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LockResult_130_SyncCell<T>(T);
impl<T> std::ops::Deref for LockResult_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LockResult_130_SyncCell<T> {}
unsafe impl<T> Send for LockResult_130_SyncCell<T> {}

unsafe fn __static_init_LockResult_130() -> LockResult_130_SyncCell<i32> {
    LockResult_130_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static LockResult_130: std::sync::OnceLock<LockResult_130_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LockResult_130_get() -> &'static i32 {
    &LockResult_130.get_or_init(|| unsafe { __static_init_LockResult_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LockResult_130_get_mut() -> &'static mut i32 {
    let cell = LockResult_130.get_or_init(|| unsafe { __static_init_LockResult_130() });
    &mut (*(cell as *const LockResult_130_SyncCell<i32> as *mut LockResult_130_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTech_131_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTech_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTech_131_SyncCell<T> {}
unsafe impl<T> Send for StubTech_131_SyncCell<T> {}

unsafe fn __static_init_StubTech_131() -> StubTech_131_SyncCell<TechnoTypeClass> {
    StubTech_131_SyncCell(unsafe {
        {
            let mut __v: TechnoTypeClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static StubTech_131: std::sync::OnceLock<StubTech_131_SyncCell<TechnoTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTech_131_get() -> &'static TechnoTypeClass {
    &StubTech_131.get_or_init(|| unsafe { __static_init_StubTech_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTech_131_get_mut() -> &'static mut TechnoTypeClass {
    let cell = StubTech_131.get_or_init(|| unsafe { __static_init_StubTech_131() });
    &mut (*(cell as *const StubTech_131_SyncCell<TechnoTypeClass> as *mut StubTech_131_SyncCell<TechnoTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTechPresent_132_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTechPresent_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTechPresent_132_SyncCell<T> {}
unsafe impl<T> Send for StubTechPresent_132_SyncCell<T> {}

unsafe fn __static_init_StubTechPresent_132() -> StubTechPresent_132_SyncCell<i32> {
    StubTechPresent_132_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubTechPresent_132: std::sync::OnceLock<StubTechPresent_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTechPresent_132_get() -> &'static i32 {
    &StubTechPresent_132.get_or_init(|| unsafe { __static_init_StubTechPresent_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTechPresent_132_get_mut() -> &'static mut i32 {
    let cell = StubTechPresent_132.get_or_init(|| unsafe { __static_init_StubTechPresent_132() });
    &mut (*(cell as *const StubTechPresent_132_SyncCell<i32> as *mut StubTechPresent_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTechCanBuild_133_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTechCanBuild_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTechCanBuild_133_SyncCell<T> {}
unsafe impl<T> Send for StubTechCanBuild_133_SyncCell<T> {}

unsafe fn __static_init_StubTechCanBuild_133() -> StubTechCanBuild_133_SyncCell<i32> {
    StubTechCanBuild_133_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubTechCanBuild_133: std::sync::OnceLock<StubTechCanBuild_133_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTechCanBuild_133_get() -> &'static i32 {
    &StubTechCanBuild_133.get_or_init(|| unsafe { __static_init_StubTechCanBuild_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTechCanBuild_133_get_mut() -> &'static mut i32 {
    let cell = StubTechCanBuild_133.get_or_init(|| unsafe { __static_init_StubTechCanBuild_133() });
    &mut (*(cell as *const StubTechCanBuild_133_SyncCell<i32> as *mut StubTechCanBuild_133_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFactory_134_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFactory_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFactory_134_SyncCell<T> {}
unsafe impl<T> Send for StubFactory_134_SyncCell<T> {}

unsafe fn __static_init_StubFactory_134() -> StubFactory_134_SyncCell<FactoryClass> {
    StubFactory_134_SyncCell(unsafe {
        {
            let mut __v: FactoryClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static StubFactory_134: std::sync::OnceLock<StubFactory_134_SyncCell<FactoryClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFactory_134_get() -> &'static FactoryClass {
    &StubFactory_134.get_or_init(|| unsafe { __static_init_StubFactory_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFactory_134_get_mut() -> &'static mut FactoryClass {
    let cell = StubFactory_134.get_or_init(|| unsafe { __static_init_StubFactory_134() });
    &mut (*(cell as *const StubFactory_134_SyncCell<FactoryClass> as *mut StubFactory_134_SyncCell<FactoryClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFactoryPresent_135_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFactoryPresent_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFactoryPresent_135_SyncCell<T> {}
unsafe impl<T> Send for StubFactoryPresent_135_SyncCell<T> {}

unsafe fn __static_init_StubFactoryPresent_135() -> StubFactoryPresent_135_SyncCell<i32> {
    StubFactoryPresent_135_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubFactoryPresent_135: std::sync::OnceLock<StubFactoryPresent_135_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFactoryPresent_135_get() -> &'static i32 {
    &StubFactoryPresent_135.get_or_init(|| unsafe { __static_init_StubFactoryPresent_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFactoryPresent_135_get_mut() -> &'static mut i32 {
    let cell = StubFactoryPresent_135.get_or_init(|| unsafe { __static_init_StubFactoryPresent_135() });
    &mut (*(cell as *const StubFactoryPresent_135_SyncCell<i32> as *mut StubFactoryPresent_135_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubHackPrevented_136_SyncCell<T>(T);
impl<T> std::ops::Deref for StubHackPrevented_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubHackPrevented_136_SyncCell<T> {}
unsafe impl<T> Send for StubHackPrevented_136_SyncCell<T> {}

unsafe fn __static_init_StubHackPrevented_136() -> StubHackPrevented_136_SyncCell<i32> {
    StubHackPrevented_136_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubHackPrevented_136: std::sync::OnceLock<StubHackPrevented_136_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubHackPrevented_136_get() -> &'static i32 {
    &StubHackPrevented_136.get_or_init(|| unsafe { __static_init_StubHackPrevented_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubHackPrevented_136_get_mut() -> &'static mut i32 {
    let cell = StubHackPrevented_136.get_or_init(|| unsafe { __static_init_StubHackPrevented_136() });
    &mut (*(cell as *const StubHackPrevented_136_SyncCell<i32> as *mut StubHackPrevented_136_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuilder_137_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuilder_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuilder_137_SyncCell<T> {}
unsafe impl<T> Send for StubBuilder_137_SyncCell<T> {}

unsafe fn __static_init_StubBuilder_137() -> StubBuilder_137_SyncCell<BuildingClass> {
    StubBuilder_137_SyncCell(unsafe {  <BuildingClass>::default()
    })
}

/// The static, initialised exactly once.
pub static StubBuilder_137: std::sync::OnceLock<StubBuilder_137_SyncCell<BuildingClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuilder_137_get() -> &'static BuildingClass {
    &StubBuilder_137.get_or_init(|| unsafe { __static_init_StubBuilder_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuilder_137_get_mut() -> &'static mut BuildingClass {
    let cell = StubBuilder_137.get_or_init(|| unsafe { __static_init_StubBuilder_137() });
    &mut (*(cell as *const StubBuilder_137_SyncCell<BuildingClass> as *mut StubBuilder_137_SyncCell<BuildingClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuilderPresent_138_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuilderPresent_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuilderPresent_138_SyncCell<T> {}
unsafe impl<T> Send for StubBuilderPresent_138_SyncCell<T> {}

unsafe fn __static_init_StubBuilderPresent_138() -> StubBuilderPresent_138_SyncCell<i32> {
    StubBuilderPresent_138_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubBuilderPresent_138: std::sync::OnceLock<StubBuilderPresent_138_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuilderPresent_138_get() -> &'static i32 {
    &StubBuilderPresent_138.get_or_init(|| unsafe { __static_init_StubBuilderPresent_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuilderPresent_138_get_mut() -> &'static mut i32 {
    let cell = StubBuilderPresent_138.get_or_init(|| unsafe { __static_init_StubBuilderPresent_138() });
    &mut (*(cell as *const StubBuilderPresent_138_SyncCell<i32> as *mut StubBuilderPresent_138_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FactoryPool_139_SyncCell<T>(T);
impl<T> std::ops::Deref for FactoryPool_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FactoryPool_139_SyncCell<T> {}
unsafe impl<T> Send for FactoryPool_139_SyncCell<T> {}

unsafe fn __static_init_FactoryPool_139() -> FactoryPool_139_SyncCell<[FactoryClass; 64]> {
    FactoryPool_139_SyncCell(unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: FactoryClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static FactoryPool_139: std::sync::OnceLock<FactoryPool_139_SyncCell<[FactoryClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FactoryPool_139_get() -> &'static [FactoryClass; 64] {
    &FactoryPool_139.get_or_init(|| unsafe { __static_init_FactoryPool_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FactoryPool_139_get_mut() -> &'static mut [FactoryClass; 64] {
    let cell = FactoryPool_139.get_or_init(|| unsafe { __static_init_FactoryPool_139() });
    &mut (*(cell as *const FactoryPool_139_SyncCell<[FactoryClass; 64]> as *mut FactoryPool_139_SyncCell<[FactoryClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubScheme_140_SyncCell<T>(T);
impl<T> std::ops::Deref for StubScheme_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubScheme_140_SyncCell<T> {}
unsafe impl<T> Send for StubScheme_140_SyncCell<T> {}

unsafe fn __static_init_StubScheme_140() -> StubScheme_140_SyncCell<RemapControlType> {
    StubScheme_140_SyncCell(unsafe {  RemapControlType { Color: 7 }
    })
}

/// The static, initialised exactly once.
pub static StubScheme_140: std::sync::OnceLock<StubScheme_140_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubScheme_140_get() -> &'static RemapControlType {
    &StubScheme_140.get_or_init(|| unsafe { __static_init_StubScheme_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubScheme_140_get_mut() -> &'static mut RemapControlType {
    let cell = StubScheme_140.get_or_init(|| unsafe { __static_init_StubScheme_140() });
    &mut (*(cell as *const StubScheme_140_SyncCell<RemapControlType> as *mut StubScheme_140_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PipShapes_24_SyncCell<T>(T);
impl<T> std::ops::Deref for PipShapes_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PipShapes_24_SyncCell<T> {}
unsafe impl<T> Send for PipShapes_24_SyncCell<T> {}

unsafe fn __static_init_PipShapes_24() -> PipShapes_24_SyncCell<*const c_void> {
    PipShapes_24_SyncCell(unsafe {  (152109056_u32 as *const c_void)
    })
}

/// The static, initialised exactly once.
pub static PipShapes_24: std::sync::OnceLock<PipShapes_24_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_24_get() -> &'static *const c_void {
    &PipShapes_24.get_or_init(|| unsafe { __static_init_PipShapes_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_24_get_mut() -> &'static mut *const c_void {
    let cell = PipShapes_24.get_or_init(|| unsafe { __static_init_PipShapes_24() });
    &mut (*(cell as *const PipShapes_24_SyncCell<*const c_void> as *mut PipShapes_24_SyncCell<*const c_void>)).0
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

unsafe fn __static_init_Factories_23() -> Factories_23_SyncCell<FactoryListClass> {
    Factories_23_SyncCell(unsafe {  <FactoryListClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Factories_23: std::sync::OnceLock<Factories_23_SyncCell<FactoryListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_23_get() -> &'static FactoryListClass {
    &Factories_23.get_or_init(|| unsafe { __static_init_Factories_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_23_get_mut() -> &'static mut FactoryListClass {
    let cell = Factories_23.get_or_init(|| unsafe { __static_init_Factories_23() });
    &mut (*(cell as *const Factories_23_SyncCell<FactoryListClass> as *mut Factories_23_SyncCell<FactoryListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_25_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_25_SyncCell<T> {}
unsafe impl<T> Send for OutList_25_SyncCell<T> {}

unsafe fn __static_init_OutList_25() -> OutList_25_SyncCell<EventListClass> {
    OutList_25_SyncCell(unsafe {
        {
            let mut __v: EventListClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OutList_25: std::sync::OnceLock<OutList_25_SyncCell<EventListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_25_get() -> &'static EventListClass {
    &OutList_25.get_or_init(|| unsafe { __static_init_OutList_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_25_get_mut() -> &'static mut EventListClass {
    let cell = OutList_25.get_or_init(|| unsafe { __static_init_OutList_25() });
    &mut (*(cell as *const OutList_25_SyncCell<EventListClass> as *mut OutList_25_SyncCell<EventListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_27_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_27_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_27_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_27() -> SeenBuff_27_SyncCell<GraphicViewPortClass> {
    SeenBuff_27_SyncCell(unsafe {  <GraphicViewPortClass>::default()
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_27: std::sync::OnceLock<SeenBuff_27_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_27_get() -> &'static GraphicViewPortClass {
    &SeenBuff_27.get_or_init(|| unsafe { __static_init_SeenBuff_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_27_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_27.get_or_init(|| unsafe { __static_init_SeenBuff_27() });
    &mut (*(cell as *const SeenBuff_27_SyncCell<GraphicViewPortClass> as *mut SeenBuff_27_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_26_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_26_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_26_SyncCell<T> {}

unsafe fn __static_init_LogicPage_26() -> LogicPage_26_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_26_SyncCell(unsafe {
        (&raw mut (*SeenBuff_27_get_mut())
            as *mut GraphicViewPortClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_26: std::sync::OnceLock<LogicPage_26_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_26_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_26.get_or_init(|| unsafe { __static_init_LogicPage_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_26_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_26.get_or_init(|| unsafe { __static_init_LogicPage_26() });
    &mut (*(cell as *const LogicPage_26_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_26_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OtherPage_141_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_141_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_141_SyncCell<T> {}

unsafe fn __static_init_OtherPage_141() -> OtherPage_141_SyncCell<GraphicViewPortClass> {
    OtherPage_141_SyncCell(unsafe {  <GraphicViewPortClass>::default()
    })
}

/// The static, initialised exactly once.
pub static OtherPage_141: std::sync::OnceLock<OtherPage_141_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_141_get() -> &'static GraphicViewPortClass {
    &OtherPage_141.get_or_init(|| unsafe { __static_init_OtherPage_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_141_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_141.get_or_init(|| unsafe { __static_init_OtherPage_141() });
    &mut (*(cell as *const OtherPage_141_SyncCell<GraphicViewPortClass> as *mut OtherPage_141_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_28_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_28_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_28_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_28() -> OriginalPalette_28_SyncCell<PaletteClass> {
    OriginalPalette_28_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_28: std::sync::OnceLock<OriginalPalette_28_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_28_get() -> &'static PaletteClass {
    &OriginalPalette_28.get_or_init(|| unsafe { __static_init_OriginalPalette_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_28_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_28.get_or_init(|| unsafe { __static_init_OriginalPalette_28() });
    &mut (*(cell as *const OriginalPalette_28_SyncCell<PaletteClass> as *mut OriginalPalette_28_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_29_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_29_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_29_SyncCell<T> {}

unsafe fn __static_init_GamePalette_29() -> GamePalette_29_SyncCell<PaletteClass> {
    GamePalette_29_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static GamePalette_29: std::sync::OnceLock<GamePalette_29_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_29_get() -> &'static PaletteClass {
    &GamePalette_29.get_or_init(|| unsafe { __static_init_GamePalette_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_29_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_29.get_or_init(|| unsafe { __static_init_GamePalette_29() });
    &mut (*(cell as *const GamePalette_29_SyncCell<PaletteClass> as *mut GamePalette_29_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_44_SyncCell<T> {}
unsafe impl<T> Send for Map_44_SyncCell<T> {}

unsafe fn __static_init_Map_44() -> Map_44_SyncCell<DisplayStubClass> {
    Map_44_SyncCell(unsafe {
        {
            let mut __v: DisplayStubClass = std::mem::zeroed();
            __v.IsTargettingMode = (-1_i32);
            __v.PendingHouse = HousesType_HOUSE_NONE;
            __v.RadarButton.Flags = (5_u32);
            __v.RadarButton.IsSticky = (1_u32);
            __v.PowerButton.Flags = (5_u32);
            __v.PowerButton.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Map_44: std::sync::OnceLock<Map_44_SyncCell<DisplayStubClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_44_get() -> &'static DisplayStubClass {
    &Map_44.get_or_init(|| unsafe { __static_init_Map_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_44_get_mut() -> &'static mut DisplayStubClass {
    let cell = Map_44.get_or_init(|| unsafe { __static_init_Map_44() });
    &mut (*(cell as *const Map_44_SyncCell<DisplayStubClass> as *mut Map_44_SyncCell<DisplayStubClass>)).0
}
pub unsafe fn Speak_142(mut vox: VoxType) {
    (*SpeakLast_46_get_mut()) = (vox as i32);
    (*SpeakCount_45_get_mut()).postfix_inc();
}
pub unsafe fn Sound_Effect_143(mut voc: VocType) {
    (*SoundLast_48_get_mut()) = (voc as i32);
    (*SoundCount_47_get_mut()).postfix_inc();
}
pub unsafe fn Set_Default_Mouse_144(mut mouse: MouseType, mut hide: bool) {
    (*SetDefaultMouseLast_51_get_mut()) = (mouse as i32);
    (*SetDefaultMouseLastHide_52_get_mut()) =
        if hide { 1 } else { 0 };
    (*SetDefaultMouseCount_50_get_mut()).postfix_inc();
}
pub unsafe fn Unselect_All_145() {
    (*UnselectAllCount_53_get_mut()).postfix_inc();
}
pub unsafe fn Coord_Cell_146(mut coord: i32) -> i32 {
    (*CoordCellLast_55_get_mut()) = coord;
    (*CoordCellCount_54_get_mut()).postfix_inc();
    return (coord);
}
pub unsafe fn Is_Zoomed_147() -> bool {
    return ((*ZoomedFlag_56_get_mut()) != (0));
}
pub unsafe fn Spy_Next_House_148() -> bool {
    return ((*SpyNextFlag_57_get_mut()) != (0));
}
pub unsafe fn Spying_On_House_149() -> bool {
    return ((*SpyingFlag_58_get_mut()) != (0));
}
pub unsafe fn Is_Player_Names_150() -> bool {
    return ((*PlayerNamesFlag_59_get_mut()) != (0));
}
pub unsafe fn Player_Names_151(mut on: i32) {
    (*PlayerNamesLast_61_get_mut()) = on;
    (*PlayerNamesCount_60_get_mut()).postfix_inc();
    (*PlayerNamesFlag_59_get_mut()) = on;
}
pub unsafe fn Zoom_Mode_152(mut cell: i32) {
    (*ZoomModeLast_63_get_mut()) = (cell as i32);
    (*ZoomModeCount_62_get_mut()).postfix_inc();
}
pub unsafe fn BStart_153(mut bench: BenchType) {
    (*BenchLast_66_get_mut()) = (bench as i32);
    (*BStartCount_64_get_mut()).postfix_inc();
}
pub unsafe fn BEnd_154(mut bench: BenchType) {
    (*BenchLast_66_get_mut()) = (bench as i32);
    (*BEndCount_65_get_mut()).postfix_inc();
}
pub unsafe fn _makepath_155(
    mut fullname: *mut c_char,
    mut drive: *const c_char,
    mut dir: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    let mut p: *mut c_char = fullname;
    if !(drive).is_null() {
        (unsafe { cnc_strcpy(p, drive) });
        p = (p).wrapping_add(cnc_strlen((p).cast_const()) as usize);
    }
    if !(dir).is_null() {
        (unsafe { cnc_strcpy(p, dir) });
        p = (p).wrapping_add(cnc_strlen((p).cast_const()) as usize);
    }
    if !(name).is_null() {
        (unsafe { cnc_strcpy(p, name) });
        p = (p).wrapping_add(cnc_strlen((p).cast_const()) as usize);
    }
    if !(ext).is_null() {
        (unsafe { cnc_strcpy(p, ext) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubIOBuffer_157_SyncCell<T>(T);
impl<T> std::ops::Deref for StubIOBuffer_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubIOBuffer_157_SyncCell<T> {}
unsafe impl<T> Send for StubIOBuffer_157_SyncCell<T> {}

unsafe fn __static_init_StubIOBuffer_157() -> StubIOBuffer_157_SyncCell<[u8; 16384]> {
    StubIOBuffer_157_SyncCell(unsafe {  [0_u8; 16384]
    })
}

/// The static, initialised exactly once.
pub static StubIOBuffer_157: std::sync::OnceLock<StubIOBuffer_157_SyncCell<[u8; 16384]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubIOBuffer_157_get() -> &'static [u8; 16384] {
    &StubIOBuffer_157.get_or_init(|| unsafe { __static_init_StubIOBuffer_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubIOBuffer_157_get_mut() -> &'static mut [u8; 16384] {
    let cell = StubIOBuffer_157.get_or_init(|| unsafe { __static_init_StubIOBuffer_157() });
    &mut (*(cell as *const StubIOBuffer_157_SyncCell<[u8; 16384]> as *mut StubIOBuffer_157_SyncCell<[u8; 16384]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubIOLen_158_SyncCell<T>(T);
impl<T> std::ops::Deref for StubIOLen_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubIOLen_158_SyncCell<T> {}
unsafe impl<T> Send for StubIOLen_158_SyncCell<T> {}

unsafe fn __static_init_StubIOLen_158() -> StubIOLen_158_SyncCell<i32> {
    StubIOLen_158_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubIOLen_158: std::sync::OnceLock<StubIOLen_158_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubIOLen_158_get() -> &'static i32 {
    &StubIOLen_158.get_or_init(|| unsafe { __static_init_StubIOLen_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubIOLen_158_get_mut() -> &'static mut i32 {
    let cell = StubIOLen_158.get_or_init(|| unsafe { __static_init_StubIOLen_158() });
    &mut (*(cell as *const StubIOLen_158_SyncCell<i32> as *mut StubIOLen_158_SyncCell<i32>)).0
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> i32 {
        let mut n: i32 = len;
        if ((n) > (*StubIOLen_158_get_mut())) {
            n = (*StubIOLen_158_get_mut());
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy(
                        ((*StubIOBuffer_157_get_mut())
                            .as_mut_ptr() as *const c_void),
                        buf,
                        __tmp_1,
                    )
                }
                buf
            };
        }
        return (n);
    }
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut buf: *const c_void, mut len: i32) {
        let mut n: i32 = len;
        if ((n) > (::std::mem::size_of::<[u8; 16384]>() as i32)) {
            n = (::std::mem::size_of::<[u8; 16384]>() as i32);
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_2 = { (n as usize) };
                if __tmp_2 != 0 {
                    ::std::ptr::copy(
                        buf,
                        ((*StubIOBuffer_157_get_mut())
                            .as_mut_ptr() as *mut c_void),
                        __tmp_2,
                    )
                }
                ((*StubIOBuffer_157_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
        (*StubIOLen_158_get_mut()) = n;
    }
}

impl FactoryListClass {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut id: i32) -> *mut FactoryClass {
        if ((id) < (0)) || ((id) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*FactoryPool_139_get_mut())
            [(id) as usize] as *mut FactoryClass);
    }
}
impl TechnoTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut a: bool,
        mut b: bool,
        mut house: HousesType,
    ) -> *mut c_void {
        if ((*StubTechCanBuild_133_get_mut()) != 0) {
            return ((&raw mut (*StubTech_131_get_mut())
                as *mut TechnoTypeClass) as *mut c_void);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn Fetch_Techno_Type_159(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    if ((*StubTechPresent_132_get_mut()) != 0) {
        return (&raw mut (*StubTech_131_get_mut())
            as *mut TechnoTypeClass)
            .cast_const();
    }
    return std::ptr::null();
}
impl HouseClass {
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (16)) {
            return std::ptr::null_mut();
        }
        if !((*init_162_get_mut())[(idx) as usize] != 0) {
            (*types_161_get_mut())[(idx) as usize].House =
                house;
            (*houses_160_get_mut())[(idx) as usize].Class =
                (&mut (*types_161_get_mut())[(idx) as usize]
                    as *mut HouseTypeStub);
            (*init_162_get_mut())[(idx) as usize] = 1;
        }
        return (&mut (*houses_160_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
pub unsafe fn Remap_Table(this: *mut Self, mut a: bool, mut remap: i32) -> *mut c_void {
        return ((((65536) + (remap)) as u32) as *mut c_void);
    }
pub unsafe fn Fetch_Factory(this: *mut Self, mut type_: RTTIType) -> *mut FactoryClass {
        if ((*StubFactoryPresent_135_get_mut()) != 0) {
            return (&raw mut (*StubFactory_134_get_mut())
                as *mut FactoryClass);
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Is_Hack_Prevented(this: *mut Self, mut type_: RTTIType, mut id: i32) -> bool {
        return ((*StubHackPrevented_136_get_mut()) != (0));
    }
pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut pending: *mut BuildingClass,
    ) {
        (*ManualPlaceCount_49_get_mut()).postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct houses_160_SyncCell<T>(T);
impl<T> std::ops::Deref for houses_160_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for houses_160_SyncCell<T> {}
unsafe impl<T> Send for houses_160_SyncCell<T> {}

unsafe fn __static_init_houses_160() -> houses_160_SyncCell<[HouseClass; 16]> {
    houses_160_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static houses_160: std::sync::OnceLock<houses_160_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn houses_160_get() -> &'static [HouseClass; 16] {
    &houses_160.get_or_init(|| unsafe { __static_init_houses_160() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn houses_160_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = houses_160.get_or_init(|| unsafe { __static_init_houses_160() });
    &mut (*(cell as *const houses_160_SyncCell<[HouseClass; 16]> as *mut houses_160_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct types_161_SyncCell<T>(T);
impl<T> std::ops::Deref for types_161_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for types_161_SyncCell<T> {}
unsafe impl<T> Send for types_161_SyncCell<T> {}

unsafe fn __static_init_types_161() -> types_161_SyncCell<[HouseTypeStub; 16]> {
    types_161_SyncCell(unsafe {  [<HouseTypeStub>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static types_161: std::sync::OnceLock<types_161_SyncCell<[HouseTypeStub; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn types_161_get() -> &'static [HouseTypeStub; 16] {
    &types_161.get_or_init(|| unsafe { __static_init_types_161() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn types_161_get_mut() -> &'static mut [HouseTypeStub; 16] {
    let cell = types_161.get_or_init(|| unsafe { __static_init_types_161() });
    &mut (*(cell as *const types_161_SyncCell<[HouseTypeStub; 16]> as *mut types_161_SyncCell<[HouseTypeStub; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct init_162_SyncCell<T>(T);
impl<T> std::ops::Deref for init_162_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for init_162_SyncCell<T> {}
unsafe impl<T> Send for init_162_SyncCell<T> {}

unsafe fn __static_init_init_162() -> init_162_SyncCell<[i32; 16]> {
    init_162_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static init_162: std::sync::OnceLock<init_162_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn init_162_get() -> &'static [i32; 16] {
    &init_162.get_or_init(|| unsafe { __static_init_init_162() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn init_162_get_mut() -> &'static mut [i32; 16] {
    let cell = init_162.get_or_init(|| unsafe { __static_init_init_162() });
    &mut (*(cell as *const init_162_SyncCell<[i32; 16]> as *mut init_162_SyncCell<[i32; 16]>)).0
}

impl EventListClass {
    pub unsafe fn Add(this: *mut Self, ev: *const EventClass) {
        (*this).Last = (*ev);
        (*this).Count.postfix_inc();
    }
}
impl GraphicViewPortClass {
pub unsafe fn Lock(this: *mut Self) -> bool {
        (*LockCount_128_get_mut()).postfix_inc();
        return ((*LockResult_130_get_mut()) != (0));
    }
pub unsafe fn Unlock(this: *mut Self) {
        (*UnlockCount_129_get_mut()).postfix_inc();
    }
}

pub unsafe fn Build_Translucent_Table_163(
    palette: *const PaletteClass,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut c_void,
) -> *mut c_void {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = (((6) * (16)) * (3));
        'loop_: while ((i) < ((((6) * (16)) + (7)) * (3))) {
            'for_body: {
                sum += ((*palette).data[(i) as usize] as i32);
            }
            i.postfix_inc();
        }
    }
    (*TranslucentLastCycleSum_124_get_mut()) = sum;
    (*TranslucentLastCount_122_get_mut()) = count;
    (*TranslucentLastDestNonnull_123_get_mut()) =
        if !((buffer).is_null()) { 1 } else { 0 };
    (*TranslucentCount_121_get_mut()).postfix_inc();
    return (buffer);
}
pub unsafe fn Conquer_Build_Fading_Table_164(
    palette: *const PaletteClass,
    mut dest: *mut c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut c_void {
    (*FadingLastColor_126_get_mut()) = color;
    (*FadingLastFrac_127_get_mut()) = frac;
    (*FadingCount_125_get_mut()).postfix_inc();
    return (dest);
}
impl MFCD {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        let mut len: i32 = if !(name).is_null() {
            ((cnc_strlen(name)) as i32)
        } else {
            0
        };
        let mut sum: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (len)) {
                'for_body: {
                    sum += (((*name.offset((i) as isize)) as u8) as i32);
                }
                i.postfix_inc();
            }
        }
        (*MFCDLastLen_119_get_mut()) = len;
        (*MFCDLastChecksum_120_get_mut()) = sum;
        (*MFCDCount_118_get_mut()).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*MFCDSlotCount_117_get_mut()))
            {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*MFCDNames_116_get_mut())
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        if !(name).is_null() {
                            name
                        } else {
                            c"".as_ptr()
                        },
                    )) == (0))
                    {
                        return ((((131072) + ((i) * (16))) as u32) as *const c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        let mut slot: i32 = (*MFCDSlotCount_117_get_mut());
        if ((slot) < (64)) {
            (unsafe {
                cnc_strncpy(
                    (*MFCDNames_116_get_mut())
                        [(slot) as usize]
                        .as_mut_ptr(),
                    if !(name).is_null() {
                        name
                    } else {
                        c"".as_ptr()
                    },
                    31_usize,
                )
            });
            (*MFCDNames_116_get_mut())[(slot) as usize]
                [(31) as usize] = ('\0' as c_char);
            (*MFCDSlotCount_117_get_mut()).postfix_inc();
        }
        return ((((131072) + ((slot) * (16))) as u32) as *const c_void);
    }
}
pub unsafe fn Record_Draw_166(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut remapper: *const c_void,
    mut translucent: *const c_void,
) {
    (*DrawLastShape_108_get_mut()) =
        (shapefile as u32).clone();
    (*DrawLastNum_109_get_mut()) = shapenum;
    (*DrawLastX_110_get_mut()) = x;
    (*DrawLastY_111_get_mut()) = y;
    (*DrawLastWindow_112_get_mut()) = (window as i32);
    (*DrawLastFlags_113_get_mut()) = (flags as i32);
    (*DrawLastHasRemap_114_get_mut()) =
        if !((remapper).is_null()) { 1 } else { 0 };
    (*DrawLastHasTrans_115_get_mut()) =
        if !((translucent).is_null()) { 1 } else { 0 };
    (*DrawCount_107_get_mut()).postfix_inc();
}
pub unsafe fn CC_Draw_Shape_167(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
    mut rotation: i32,
) {
    (unsafe {
        Record_Draw_166(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}

impl DisplayStubClass {
pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut mouse: MouseType, mut hide: bool) {
        (*OverrideMouseLast_101_get_mut()) = (mouse as i32);
        (*OverrideMouseLastHide_102_get_mut()) =
            if hide { 1 } else { 0 };
        (*OverrideMouseCount_100_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {
        (*SetCursorLast_106_get_mut()) = shape;
        (*SetCursorCount_105_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Cost(this: *mut Self, mut cost: i32) {
        (*SetCostLast_104_get_mut()) = cost;
        (*SetCostCount_103_get_mut()).postfix_inc();
    }
}

pub unsafe fn Stub_Set_Tech_Present_168(mut present: i32) {
    (*StubTechPresent_132_get_mut()) = present;
}
pub unsafe fn Stub_Set_Tech_Can_Build_169(mut can: i32) {
    (*StubTechCanBuild_133_get_mut()) = can;
}
pub unsafe fn Stub_Set_Tech_Remap_170(mut remap: i32) {
    (*StubTech_131_get_mut()).Remap = remap;
}
pub unsafe fn Stub_Set_Tech_Cost_171(mut cost: i32) {
    (*StubTech_131_get_mut()).Cost = cost;
}
pub unsafe fn Stub_Set_Tech_Cameo_172(mut cameo: *const c_void) {
    (*StubTech_131_get_mut()).CameoData = cameo;
}
pub unsafe fn Stub_Set_Factory_Present_173(mut present: i32) {
    (*StubFactoryPresent_135_get_mut()) = present;
}
pub unsafe fn Stub_Set_Hack_Prevented_174(mut prevented: i32) {
    (*StubHackPrevented_136_get_mut()) = prevented;
}
pub unsafe fn Stub_Set_Builder_Present_175(mut present: i32) {
    (*StubBuilderPresent_138_get_mut()) = present;
}
pub unsafe fn Stub_Set_Lock_Result_176(mut result: i32) {
    (*LockResult_130_get_mut()) = result;
}
pub unsafe fn Stub_Set_Is_Zoomable_177(mut v: i32) {
    (*IsZoomableFlag_67_get_mut()) = v;
}
pub unsafe fn Stub_Set_Zoom_Flags_178(
    mut zoomed: i32,
    mut spy_next: i32,
    mut spying: i32,
    mut player_names: i32,
) {
    (*ZoomedFlag_56_get_mut()) = zoomed;
    (*SpyNextFlag_57_get_mut()) = spy_next;
    (*SpyingFlag_58_get_mut()) = spying;
    (*PlayerNamesFlag_59_get_mut()) = player_names;
}
pub unsafe fn Stub_Reset_Recorders_179() {
    (*SpeakCount_45_get_mut()) = 0;
    (*SpeakLast_46_get_mut()) = -1_i32;
    (*SoundCount_47_get_mut()) = 0;
    (*SoundLast_48_get_mut()) = -1_i32;
    (*ManualPlaceCount_49_get_mut()) = 0;
    (*SetDefaultMouseCount_50_get_mut()) = 0;
    (*SetDefaultMouseLast_51_get_mut()) = -1_i32;
    (*SetDefaultMouseLastHide_52_get_mut()) = 0;
    (*UnselectAllCount_53_get_mut()) = 0;
    (*CoordCellCount_54_get_mut()) = 0;
    (*CoordCellLast_55_get_mut()) = 0;
    (*PlayerNamesCount_60_get_mut()) = 0;
    (*PlayerNamesLast_61_get_mut()) = 0;
    (*ZoomModeCount_62_get_mut()) = 0;
    (*ZoomModeLast_63_get_mut()) = 0;
    (*BStartCount_64_get_mut()) = 0;
    (*BEndCount_65_get_mut()) = 0;
    (*BenchLast_66_get_mut()) = -1_i32;
    (*PowerOneTimeCount_68_get_mut()) = 0;
    (*PowerInitClearCount_69_get_mut()) = 0;
    (*PowerInitIOCount_70_get_mut()) = 0;
    (*PowerInitTheaterCount_71_get_mut()) = 0;
    (*PowerInitTheaterLast_72_get_mut()) = -99_i32;
    (*PowerDrawItCount_73_get_mut()) = 0;
    (*PowerDrawItLast_74_get_mut()) = 0;
    (*PowerAICount_75_get_mut()) = 0;
    (*PowerRefreshCount_76_get_mut()) = 0;
    (*FlagRedrawCount_77_get_mut()) = 0;
    (*FlagRedrawLast_78_get_mut()) = 0;
    (*AddButtonCount_79_get_mut()) = 0;
    (*AddButtonLast_80_get_mut()) = 0_u32;
    (*RemoveButtonCount_81_get_mut()) = 0;
    (*RemoveButtonLast_82_get_mut()) = 0_u32;
    (*ViewDimsCount_83_get_mut()) = 0;
    (*ViewDimsLastX_84_get_mut()) = {
        (*ViewDimsLastY_85_get_mut()) = {
            (*ViewDimsLastW_86_get_mut()) = {
                (*ViewDimsLastH_87_get_mut()) = 0;
                (*ViewDimsLastH_87_get_mut())
            };
            (*ViewDimsLastW_86_get_mut())
        };
        (*ViewDimsLastY_85_get_mut())
    };
    (*HelpTextCount_88_get_mut()) = 0;
    (*HelpTextLastText_89_get_mut()) = -99_i32;
    (*HelpTextLastX_90_get_mut()) = {
        (*HelpTextLastY_91_get_mut()) = {
            (*HelpTextLastColor_92_get_mut()) = {
                (*HelpTextLastTry_93_get_mut()) = 0;
                (*HelpTextLastTry_93_get_mut())
            };
            (*HelpTextLastColor_92_get_mut())
        };
        (*HelpTextLastY_91_get_mut())
    };
    (*HelpTextLastStrSum_94_get_mut()) = 0;
    (*HelpTextLastStrLen_95_get_mut()) = 0;
    (*RepairModeCount_96_get_mut()) = 0;
    (*RepairModeLast_97_get_mut()) = 0;
    (*SellModeCount_98_get_mut()) = 0;
    (*SellModeLast_99_get_mut()) = 0;
    (*Stub_Gadget_Zap_Count_18_get_mut()) = 0;
    (*Stub_Gadget_Flag_Redraw_Count_19_get_mut()) = 0;
    (*Stub_Control_Action_Count_20_get_mut()) = 0;
    (*Stub_Shape_Draw_Count_21_get_mut()) = 0;
    (*Stub_Shape_Last_Data_22_get_mut()) = 0_u32;
    (*OverrideMouseCount_100_get_mut()) = 0;
    (*OverrideMouseLast_101_get_mut()) = -1_i32;
    (*OverrideMouseLastHide_102_get_mut()) = 0;
    (*SetCostCount_103_get_mut()) = 0;
    (*SetCostLast_104_get_mut()) = 0;
    (*SetCursorCount_105_get_mut()) = 0;
    (*SetCursorLast_106_get_mut()) = 0;
    (*DrawCount_107_get_mut()) = 0;
    (*DrawLastShape_108_get_mut()) = 0_u32;
    (*DrawLastNum_109_get_mut()) = {
        (*DrawLastX_110_get_mut()) = {
            (*DrawLastY_111_get_mut()) = {
                (*DrawLastWindow_112_get_mut()) = {
                    (*DrawLastFlags_113_get_mut()) = {
                        (*DrawLastHasRemap_114_get_mut()) = {
                            (*DrawLastHasTrans_115_get_mut()) = 0;
                            (*DrawLastHasTrans_115_get_mut())
                        };
                        (*DrawLastHasRemap_114_get_mut())
                    };
                    (*DrawLastFlags_113_get_mut())
                };
                (*DrawLastWindow_112_get_mut())
            };
            (*DrawLastY_111_get_mut())
        };
        (*DrawLastX_110_get_mut())
    };
    (*MFCDSlotCount_117_get_mut()) = 0;
    (*MFCDCount_118_get_mut()) = 0;
    (*MFCDLastLen_119_get_mut()) = 0;
    (*MFCDLastChecksum_120_get_mut()) = 0;
    (*TranslucentCount_121_get_mut()) = 0;
    (*TranslucentLastCount_122_get_mut()) = 0;
    (*TranslucentLastDestNonnull_123_get_mut()) = 0;
    (*TranslucentLastCycleSum_124_get_mut()) = 0;
    (*FadingCount_125_get_mut()) = 0;
    (*FadingLastColor_126_get_mut()) = 0;
    (*FadingLastFrac_127_get_mut()) = 0;
    (*LockCount_128_get_mut()) = 0;
    (*UnlockCount_129_get_mut()) = 0;
    (*LockResult_130_get_mut()) = 1;
    (*IsZoomableFlag_67_get_mut()) = 0;
    (*ZoomedFlag_56_get_mut()) = {
        (*SpyNextFlag_57_get_mut()) = {
            (*SpyingFlag_58_get_mut()) = {
                (*PlayerNamesFlag_59_get_mut()) = 0;
                (*PlayerNamesFlag_59_get_mut())
            };
            (*SpyingFlag_58_get_mut())
        };
        (*SpyNextFlag_57_get_mut())
    };
    (*StubFactoryPresent_135_get_mut()) = 0;
    (*StubHackPrevented_136_get_mut()) = 0;
    (*StubBuilderPresent_138_get_mut()) = 0;
    (*StubTechPresent_132_get_mut()) = 0;
    (*StubTechCanBuild_133_get_mut()) = 0;
    (*OutList_25_get_mut()).Count = 0;
    (*OutList_25_get_mut()).Last = {
        let mut __v: EventClass = std::mem::zeroed();

        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*FactoryPool_139_get_mut())[(i) as usize] = {
                    let mut __v: FactoryClass = std::mem::zeroed();

                    __v
                };
            }
            i.postfix_inc();
        }
    }
    (*StubFactory_134_get_mut()) = {
        let mut __v: FactoryClass = std::mem::zeroed();

        __v
    };
    (*LogicPage_26_get_mut()) =
        (&raw mut (*SeenBuff_27_get_mut())
            as *mut GraphicViewPortClass);
}
pub unsafe fn Stub_Speak_Count_180() -> i32 {
    return (*SpeakCount_45_get_mut());
}
pub unsafe fn Stub_Speak_Last_181() -> i32 {
    return (*SpeakLast_46_get_mut());
}
pub unsafe fn Stub_Sound_Count_182() -> i32 {
    return (*SoundCount_47_get_mut());
}
pub unsafe fn Stub_Sound_Last_183() -> i32 {
    return (*SoundLast_48_get_mut());
}
pub unsafe fn Stub_Event_Count_184() -> i32 {
    return ((*OutList_25_get_mut()).Count);
}
pub unsafe fn Stub_Event_Last_Type_185() -> i32 {
    return ((*OutList_25_get_mut())
        .Last
        .Type);
}
pub unsafe fn Stub_Event_Last_ID_186() -> i32 {
    return ((*OutList_25_get_mut())
        .Last
        .ID);
}
pub unsafe fn Stub_Event_Last_Param_187() -> i32 {
    return ((*OutList_25_get_mut())
        .Last
        .Param);
}
pub unsafe fn Stub_Manual_Place_Count_188() -> i32 {
    return (*ManualPlaceCount_49_get_mut());
}
pub unsafe fn Stub_Power_One_Time_Count_189() -> i32 {
    return (*PowerOneTimeCount_68_get_mut());
}
pub unsafe fn Stub_Power_Init_Clear_Count_190() -> i32 {
    return (*PowerInitClearCount_69_get_mut());
}
pub unsafe fn Stub_Power_Init_IO_Count_191() -> i32 {
    return (*PowerInitIOCount_70_get_mut());
}
pub unsafe fn Stub_Power_Init_Theater_Count_192() -> i32 {
    return (*PowerInitTheaterCount_71_get_mut());
}
pub unsafe fn Stub_Power_Init_Theater_Last_193() -> i32 {
    return (*PowerInitTheaterLast_72_get_mut());
}
pub unsafe fn Stub_Power_Draw_It_Count_194() -> i32 {
    return (*PowerDrawItCount_73_get_mut());
}
pub unsafe fn Stub_Power_Draw_It_Last_195() -> i32 {
    return (*PowerDrawItLast_74_get_mut());
}
pub unsafe fn Stub_Power_AI_Count_196() -> i32 {
    return (*PowerAICount_75_get_mut());
}
pub unsafe fn Stub_Power_Refresh_Count_197() -> i32 {
    return (*PowerRefreshCount_76_get_mut());
}
pub unsafe fn Stub_Flag_Redraw_Count_198() -> i32 {
    return (*FlagRedrawCount_77_get_mut());
}
pub unsafe fn Stub_Flag_Redraw_Last_199() -> i32 {
    return (*FlagRedrawLast_78_get_mut());
}
pub unsafe fn Stub_Add_Button_Count_200() -> i32 {
    return (*AddButtonCount_79_get_mut());
}
pub unsafe fn Stub_Add_Button_Last_201() -> u32 {
    return (*AddButtonLast_80_get_mut());
}
pub unsafe fn Stub_Remove_Button_Count_202() -> i32 {
    return (*RemoveButtonCount_81_get_mut());
}
pub unsafe fn Stub_Remove_Button_Last_203() -> u32 {
    return (*RemoveButtonLast_82_get_mut());
}
pub unsafe fn Stub_View_Dims_Count_204() -> i32 {
    return (*ViewDimsCount_83_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_X_205() -> i32 {
    return (*ViewDimsLastX_84_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_Y_206() -> i32 {
    return (*ViewDimsLastY_85_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_W_207() -> i32 {
    return (*ViewDimsLastW_86_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_H_208() -> i32 {
    return (*ViewDimsLastH_87_get_mut());
}
pub unsafe fn Stub_Help_Text_Count_209() -> i32 {
    return (*HelpTextCount_88_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Text_210() -> i32 {
    return (*HelpTextLastText_89_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_X_211() -> i32 {
    return (*HelpTextLastX_90_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Y_212() -> i32 {
    return (*HelpTextLastY_91_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Color_213() -> i32 {
    return (*HelpTextLastColor_92_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Try_214() -> i32 {
    return (*HelpTextLastTry_93_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Str_Sum_215() -> i32 {
    return (*HelpTextLastStrSum_94_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Str_Len_216() -> i32 {
    return (*HelpTextLastStrLen_95_get_mut());
}
pub unsafe fn Stub_Repair_Mode_Count_217() -> i32 {
    return (*RepairModeCount_96_get_mut());
}
pub unsafe fn Stub_Repair_Mode_Last_218() -> i32 {
    return (*RepairModeLast_97_get_mut());
}
pub unsafe fn Stub_Sell_Mode_Count_219() -> i32 {
    return (*SellModeCount_98_get_mut());
}
pub unsafe fn Stub_Sell_Mode_Last_220() -> i32 {
    return (*SellModeLast_99_get_mut());
}
pub unsafe fn Stub_Set_Default_Mouse_Count_221() -> i32 {
    return (*SetDefaultMouseCount_50_get_mut());
}
pub unsafe fn Stub_Set_Default_Mouse_Last_222() -> i32 {
    return (*SetDefaultMouseLast_51_get_mut());
}
pub unsafe fn Stub_Set_Default_Mouse_Last_Hide_223() -> i32 {
    return (*SetDefaultMouseLastHide_52_get_mut());
}
pub unsafe fn Stub_Unselect_All_Count_224() -> i32 {
    return (*UnselectAllCount_53_get_mut());
}
pub unsafe fn Stub_Coord_Cell_Count_225() -> i32 {
    return (*CoordCellCount_54_get_mut());
}
pub unsafe fn Stub_Coord_Cell_Last_226() -> i32 {
    return (*CoordCellLast_55_get_mut());
}
pub unsafe fn Stub_Player_Names_Count_227() -> i32 {
    return (*PlayerNamesCount_60_get_mut());
}
pub unsafe fn Stub_Player_Names_Last_228() -> i32 {
    return (*PlayerNamesLast_61_get_mut());
}
pub unsafe fn Stub_Zoom_Mode_Count_229() -> i32 {
    return (*ZoomModeCount_62_get_mut());
}
pub unsafe fn Stub_Zoom_Mode_Last_230() -> i32 {
    return (*ZoomModeLast_63_get_mut());
}
pub unsafe fn Stub_BStart_Count_231() -> i32 {
    return (*BStartCount_64_get_mut());
}
pub unsafe fn Stub_BEnd_Count_232() -> i32 {
    return (*BEndCount_65_get_mut());
}
pub unsafe fn Stub_Bench_Last_233() -> i32 {
    return (*BenchLast_66_get_mut());
}
pub unsafe fn Stub_Draw_Count_234() -> i32 {
    return (*DrawCount_107_get_mut());
}
pub unsafe fn Stub_Draw_Last_Shape_235() -> u32 {
    return (*DrawLastShape_108_get_mut());
}
pub unsafe fn Stub_Draw_Last_Num_236() -> i32 {
    return (*DrawLastNum_109_get_mut());
}
pub unsafe fn Stub_Draw_Last_X_237() -> i32 {
    return (*DrawLastX_110_get_mut());
}
pub unsafe fn Stub_Draw_Last_Y_238() -> i32 {
    return (*DrawLastY_111_get_mut());
}
pub unsafe fn Stub_Draw_Last_Window_239() -> i32 {
    return (*DrawLastWindow_112_get_mut());
}
pub unsafe fn Stub_Draw_Last_Flags_240() -> i32 {
    return (*DrawLastFlags_113_get_mut());
}
pub unsafe fn Stub_Draw_Last_Has_Remap_241() -> i32 {
    return (*DrawLastHasRemap_114_get_mut());
}
pub unsafe fn Stub_Draw_Last_Has_Trans_242() -> i32 {
    return (*DrawLastHasTrans_115_get_mut());
}
pub unsafe fn Stub_MFCD_Count_243() -> i32 {
    return (*MFCDCount_118_get_mut());
}
pub unsafe fn Stub_MFCD_Last_Len_244() -> i32 {
    return (*MFCDLastLen_119_get_mut());
}
pub unsafe fn Stub_MFCD_Last_Checksum_245() -> i32 {
    return (*MFCDLastChecksum_120_get_mut());
}
pub unsafe fn Stub_Translucent_Count_246() -> i32 {
    return (*TranslucentCount_121_get_mut());
}
pub unsafe fn Stub_Translucent_Last_Count_247() -> i32 {
    return (*TranslucentLastCount_122_get_mut());
}
pub unsafe fn Stub_Translucent_Last_Dest_Nonnull_248() -> i32 {
    return (*TranslucentLastDestNonnull_123_get_mut());
}
pub unsafe fn Stub_Translucent_Last_Cycle_Sum_249() -> i32 {
    return (*TranslucentLastCycleSum_124_get_mut());
}
pub unsafe fn Stub_Fading_Count_250() -> i32 {
    return (*FadingCount_125_get_mut());
}
pub unsafe fn Stub_Fading_Last_Color_251() -> i32 {
    return (*FadingLastColor_126_get_mut());
}
pub unsafe fn Stub_Fading_Last_Frac_252() -> i32 {
    return (*FadingLastFrac_127_get_mut());
}
pub unsafe fn Stub_Lock_Count_253() -> i32 {
    return (*LockCount_128_get_mut());
}
pub unsafe fn Stub_Unlock_Count_254() -> i32 {
    return (*UnlockCount_129_get_mut());
}
pub unsafe fn Stub_Override_Mouse_Count_255() -> i32 {
    return (*OverrideMouseCount_100_get_mut());
}
pub unsafe fn Stub_Override_Mouse_Last_256() -> i32 {
    return (*OverrideMouseLast_101_get_mut());
}
pub unsafe fn Stub_Override_Mouse_Last_Hide_257() -> i32 {
    return (*OverrideMouseLastHide_102_get_mut());
}
pub unsafe fn Stub_Set_Cost_Count_258() -> i32 {
    return (*SetCostCount_103_get_mut());
}
pub unsafe fn Stub_Set_Cost_Last_259() -> i32 {
    return (*SetCostLast_104_get_mut());
}
pub unsafe fn Stub_Set_Cursor_Count_260() -> i32 {
    return (*SetCursorCount_105_get_mut());
}
pub unsafe fn Stub_Set_Cursor_Last_261() -> i32 {
    return (*SetCursorLast_106_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl SidebarClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass = std::mem::zeroed();

            __v
        }));
        (*this).set_IsSidebarActive(0_u32);
        (*this).set_IsToRedraw(0_u32);
        (*this).set_IsRepairActive(0_u32);
        (*this).set_IsUpgradeActive(0_u32);
        (*this).set_IsDemolishActive(0_u32);
    }
pub unsafe fn Reload_Sidebar(this: *mut Self) {
        let mut houseloaded: i32 = 0;
        if !(*PlayerPtr_15_get_mut()).is_null() {
            houseloaded = (*(*PlayerPtr_15_get_mut())).ActLike;
        }
        let mut sb_name: [c_char; 16] = [(0 as c_char); 16];
        (unsafe {
            cnc_strcpy(
                sb_name.as_mut_ptr(),
                ((*sidebarnames_262_get_mut())
                    [(houseloaded) as usize])
                    .cast_const(),
            )
        });
        sb_name[(4) as usize] = ('1' as c_char);
        (*SidebarShape_30_get_mut()) =
            ((unsafe { MFCD::Retrieve((sb_name.as_mut_ptr()).cast_const()) })
                as *mut c_void);
        sb_name[(4) as usize] = ('2' as c_char);
        (*SidebarMiddleShape_31_get_mut()) =
            ((unsafe { MFCD::Retrieve((sb_name.as_mut_ptr()).cast_const()) })
                as *mut c_void);
        sb_name[(4) as usize] = ('3' as c_char);
        (*SidebarBottomShape_32_get_mut()) =
            ((unsafe { MFCD::Retrieve((sb_name.as_mut_ptr()).cast_const()) })
                as *mut c_void);
        (unsafe {
            SidebarClass_StripClass::Reload_LogoShapes(&raw mut (*this).Column[(0) as usize])
        });
        (unsafe {
            SidebarClass_StripClass::Reload_LogoShapes(&raw mut (*this).Column[(1) as usize])
        });
    }
pub unsafe fn Which_Column(this: *mut Self, mut type_: RTTIType) -> i32 {
        if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
            || ((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            return (0);
        }
        return (1);
    }
pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        assert!(((type_ as u32) < (RTTIType_RTTI_COUNT as u32)));
        assert!(((id) >= (0)));
        return (unsafe {
            let _type_: RTTIType = type_;
            SidebarClass_StripClass::Factory_Link(
                &raw mut (*this).Column
                    [(unsafe { SidebarClass::Which_Column(this, type_) }) as usize],
                factory,
                _type_,
                id,
            )
        });
    }
pub unsafe fn Activate_Repair(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).get_IsRepairActive() != 0);
        if ((control) == (-1_i32)) {
            control = if ((*this).get_IsRepairActive() != 0) { 0 } else { 1 };
        }
        'switch: {
            match { control } {
                __v if __v == 1 => {
                    (*this).set_IsRepairActive( (true as u32));
                    break 'switch;
                }
                _ => {
                    (*this).set_IsRepairActive( (false as u32));
                    break 'switch;
                }
            }
        };
        if ((old as u32) != ((*this).get_IsRepairActive())) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            (*this).set_IsToRedraw( (true as u32));
            if !((*this).get_IsRepairActive() != 0) {
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { Set_Default_Mouse_144(MouseType_MOUSE_NORMAL, false) });
            }
        }
        return (old);
    }
pub unsafe fn Activate_Upgrade(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).get_IsUpgradeActive() != 0);
        if ((control) == (-1_i32)) {
            control = if ((*this).get_IsUpgradeActive() != 0) { 0 } else { 1 };
        }
        'switch: {
            match { control } {
                __v if __v == 1 => {
                    (*this).set_IsUpgradeActive( (true as u32));
                    break 'switch;
                }
                _ => {
                    (*this).set_IsUpgradeActive( (false as u32));
                    break 'switch;
                }
            }
        };
        if ((old as u32) != ((*this).get_IsUpgradeActive())) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            (*this).set_IsToRedraw( (true as u32));
            if !((*this).get_IsUpgradeActive() != 0) {
                (unsafe { Set_Default_Mouse_144(MouseType_MOUSE_NORMAL, false) });
            }
        }
        return (old);
    }
pub unsafe fn Activate_Demolish(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).get_IsDemolishActive() != 0);
        if ((control) == (-1_i32)) {
            control = if ((*this).get_IsDemolishActive() != 0) {
                0
            } else {
                1
            };
        }
        'switch: {
            match { control } {
                __v if __v == 1 => {
                    (*this).set_IsDemolishActive( (true as u32));
                    break 'switch;
                }
                _ => {
                    (*this).set_IsDemolishActive( (false as u32));
                    break 'switch;
                }
            }
        };
        if ((old as u32) != ((*this).get_IsDemolishActive())) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            (*this).set_IsToRedraw( (true as u32));
            if !((*this).get_IsDemolishActive() != 0) {
                (unsafe { Set_Default_Mouse_144(MouseType_MOUSE_NORMAL, false) });
            }
        }
        return (old);
    }
pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        assert!(((type_ as u32) < (RTTIType_RTTI_COUNT as u32)));
        if !(*Debug_Map_7_get_mut()) {
            let mut column: i32 = (unsafe { SidebarClass::Which_Column(this, type_) });
            if (unsafe {
                SidebarClass_StripClass::Add(
                    &raw mut (*this).Column[(column) as usize],
                    type_,
                    id,
                    via_capture,
                )
            }) {
                (unsafe { SidebarClass::Activate(this, 1) });
                (*this).set_IsToRedraw( (true as u32));
                (unsafe { (*this).Flag_To_Redraw(false) });
                return (true);
            }
            return (false);
        }
        return (false);
    }
pub unsafe fn Scroll(this: *mut Self, mut up: bool, mut column: i32) -> bool {
        if ((column) == (-1_i32)) {
            let mut scr: bool = false;
            scr = ((scr as i32)
                | ((unsafe {
                    SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(0) as usize], up)
                }) as i32))
                != 0;
            scr = ((scr as i32)
                | ((unsafe {
                    SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(1) as usize], up)
                }) as i32))
                != 0;
            if !(scr) {
                (unsafe { Sound_Effect_143(VocType_VOC_SCOLD) });
            }
            if scr {
                (*this).set_IsToRedraw( (true as u32));
                (unsafe { (*this).Flag_To_Redraw(false) });
                return (true);
            }
            return (false);
        }
        if (unsafe {
            SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(column) as usize], up)
        }) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Recalc(this: *mut Self) {
        let mut redraw: bool = false;
        if (((*Session_17_get_mut()).Type)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            return;
        }
        redraw = ((redraw as i32)
            | ((unsafe { SidebarClass_StripClass::Recalc(&raw mut (*this).Column[(0) as usize]) })
                as i32))
            != 0;
        redraw = ((redraw as i32)
            | ((unsafe { SidebarClass_StripClass::Recalc(&raw mut (*this).Column[(1) as usize]) })
                as i32))
            != 0;
        if redraw {
            (*this).set_IsToRedraw( (true as u32));
            (unsafe { (*this).Flag_To_Redraw(false) });
        }
    }
pub unsafe fn Activate(this: *mut Self, mut control: i32) -> bool {
        if ((control) < (100)) {
            return ((*this).get_IsSidebarActive() != 0);
        }
        let mut old: bool = ((*this).get_IsSidebarActive() != 0);
        if ((*Session_17_get_mut()).Play != 0) {
            return (old);
        }
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    (*this).set_IsSidebarActive(
                        ((((*this).get_IsSidebarActive()) == (false as u32)) as u32));
                    break 'switch;
                }
                __v if __v == 1 => {
                    (*this).set_IsSidebarActive( (true as u32));
                    break 'switch;
                }
                _ => {
                    (*this).set_IsSidebarActive( (false as u32));
                    break 'switch;
                }
            }
        };
        if (((*this).get_IsSidebarActive()) != (old as u32)) {
            if ((*this).get_IsSidebarActive() != 0) {
                (unsafe {
                    (*this).Set_View_Dimensions(
                        0,
                        ((8) * (2)),
                        ((((320) - (SidebarClass_SideBarClassEnums_SIDE_WIDTH as i32)) / (24))
                            * (2)),
                        -1_i32,
                    )
                });
                (*this).set_IsToRedraw( (true as u32));
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { (*Repair_33_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Repair_33_get_mut()),
                    )
                });
                (unsafe { (*Upgrade_34_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Upgrade_34_get_mut()),
                    )
                });
                (unsafe { (*Zoom_35_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Zoom_35_get_mut()),
                    )
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(1) as usize])
                });
                (unsafe { (*Background_36_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Background_36_get_mut()),
                    )
                });
                (unsafe {
                    (*Map_44_get_mut())
                        .RadarButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Map_44_get_mut()).RadarButton,
                    )
                });
                (unsafe {
                    (*Map_44_get_mut())
                        .PowerButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Map_44_get_mut()).PowerButton,
                    )
                });
            } else {
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { (*this).Set_View_Dimensions(0, ((8) * (2)), -1_i32, -1_i32) });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Repair_33_get_mut()),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Upgrade_34_get_mut()),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Zoom_35_get_mut()),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Background_36_get_mut()),
                    )
                });
                (unsafe {
                    SidebarClass_StripClass::Deactivate(&raw mut (*this).Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Deactivate(&raw mut (*this).Column[(1) as usize])
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Map_44_get_mut()).RadarButton,
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Map_44_get_mut()).PowerButton,
                    )
                });
            }
            (unsafe { (*this).Flag_To_Redraw(true) });
        }
        return (old);
    }
pub unsafe fn Abandon_Production(
        this: *mut Self,
        mut type_: RTTIType,
        mut factory: i32,
    ) -> bool {
        return (unsafe {
            SidebarClass_StripClass::Abandon_Production(
                &raw mut (*this).Column
                    [(unsafe { SidebarClass::Which_Column(this, type_) }) as usize],
                factory,
            )
        });
    }
pub unsafe fn Zoom_Mode_Control(this: *mut Self) {
        if (*this).IsRadarActive {
            if (unsafe { Is_Zoomed_147() })
                || (((*Session_17_get_mut()).Type)
                    == (GameType_GAME_NORMAL as i32))
            {
                if (unsafe { Is_Zoomed_147() }) || (!(unsafe { Spy_Next_House_148() })) {
                    (unsafe {
                        Zoom_Mode_152(
                            (unsafe {
                                Coord_Cell_146(
                                    (*TacticalCoord_13_get_mut()),
                                )
                            }),
                        )
                    });
                }
            } else {
                if (!(unsafe { Spying_On_House_149() })) && (!(unsafe { Is_Player_Names_150() })) {
                    (unsafe { Player_Names_151(1) });
                } else {
                    (unsafe { Player_Names_151(0) });
                    if !(unsafe { Spy_Next_House_148() }) {
                        (unsafe {
                            Zoom_Mode_152(
                                (unsafe {
                                    Coord_Cell_146(
                                        (*TacticalCoord_13_get_mut()),
                                    )
                                }),
                            )
                        });
                    }
                }
            }
        } else {
            if (((*Session_17_get_mut()).Type)
                != (GameType_GAME_NORMAL as i32))
            {
                (unsafe {
                    Player_Names_151(((((unsafe { Is_Player_Names_150() }) as i32) == (0)) as i32))
                });
            }
        }
    }
pub unsafe fn One_Time(&mut self) {
        (unsafe { PowerClass::One_Time(&mut *(self as *mut SidebarClass as *mut PowerClass)) });
        (*WindowList_11_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWX) as usize] =
            (((SidebarClass_SideBarClassEnums_SIDE_X as i32) + (8)) * (2));
        (*WindowList_11_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] =
            ((((SidebarClass_SideBarClassEnums_SIDE_Y as i32) + (1))
                + (SidebarClass_SideBarClassEnums_TOP_HEIGHT as i32))
                * (2));
        (*WindowList_11_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            (((SidebarClass_SideBarClassEnums_SIDE_WIDTH) as i32) * (2));
        (*WindowList_11_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] =
            (((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32))
                * (2));
        (*WindowList_11_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] -=
            ((1) * (2));
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(0) as usize], 0) });
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(1) as usize], 1) });
        if (*SidebarShape_30_get_mut()).is_null() {
            (*SidebarShape_30_get_mut()) =
                ((unsafe { MFCD::Retrieve(c"SIDEBAR.SHP".as_ptr()) }) as *mut c_void);
        }
    }
pub unsafe fn Init_Clear(&mut self) {
        (unsafe { PowerClass::Init_Clear(&mut *(self as *mut SidebarClass as *mut PowerClass)) });
        self.set_IsToRedraw( (true as u32));
        self.set_IsRepairActive( (false as u32));
        self.set_IsUpgradeActive( (false as u32));
        self.set_IsDemolishActive( (false as u32));
        (unsafe { SidebarClass_StripClass::Init_Clear(&raw mut self.Column[(0) as usize]) });
        (unsafe { SidebarClass_StripClass::Init_Clear(&raw mut self.Column[(1) as usize]) });
        (unsafe { SidebarClass::Activate((self as *mut SidebarClass), (false as i32)) });
    }
pub unsafe fn Init_IO(&mut self) {
        (unsafe { PowerClass::Init_IO(&mut *(self as *mut SidebarClass as *mut PowerClass)) });
        if !(*Debug_Map_7_get_mut()) {
            (*Repair_33_get_mut()).IsSticky = (true as u32);
            (*Repair_33_get_mut()).ID =
                (ButtonNumberType_BUTTON_REPAIR as u32);
            (*Repair_33_get_mut()).X = (((498) / (2)) * (2));
            (*Repair_33_get_mut()).Y = (((150) / (2)) * (2));
            (*Repair_33_get_mut()).IsPressed = (false as u32);
            (*Repair_33_get_mut()).IsToggleType =
                (true as u32);
            (*Repair_33_get_mut()).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*Repair_33_get_mut()),
                    (unsafe { MFCD::Retrieve(c"REPAIR.SHP".as_ptr()) }),
                )
            });
            (*Upgrade_34_get_mut()).IsSticky = (true as u32);
            (*Upgrade_34_get_mut()).ID =
                (ButtonNumberType_BUTTON_UPGRADE as u32);
            (*Upgrade_34_get_mut()).X = 543;
            (*Upgrade_34_get_mut()).Y = (((150) / (2)) * (2));
            (*Upgrade_34_get_mut()).IsPressed = (false as u32);
            (*Upgrade_34_get_mut()).IsToggleType =
                (true as u32);
            (*Upgrade_34_get_mut()).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*Upgrade_34_get_mut()),
                    (unsafe { MFCD::Retrieve(c"SELL.SHP".as_ptr()) }),
                )
            });
            (*Zoom_35_get_mut()).IsSticky = (true as u32);
            (*Zoom_35_get_mut()).ID =
                (ButtonNumberType_BUTTON_ZOOM as u32);
            (*Zoom_35_get_mut()).X = (((588) / (2)) * (2));
            (*Zoom_35_get_mut()).Y = (((150) / (2)) * (2));
            (*Zoom_35_get_mut()).IsPressed = (false as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*Zoom_35_get_mut()),
                    (unsafe { MFCD::Retrieve(c"MAP.SHP".as_ptr()) }),
                )
            });
            if ((self.IsRadarActive)
                && (unsafe { PowerClass::Is_Zoomable((self as *mut SidebarClass as *mut PowerClass)) }))
                || (((*Session_17_get_mut()).Type)
                    != (GameType_GAME_NORMAL as i32))
            {
                (unsafe {
                    ShapeButtonClass::Enable(
                        &raw mut (*Zoom_35_get_mut()),
                    )
                });
            } else {
                (unsafe {
                    ShapeButtonClass::Disable(
                        &raw mut (*Zoom_35_get_mut()),
                    )
                });
            }
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(0) as usize], 0) });
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(1) as usize], 1) });
            if (self.get_IsSidebarActive() != 0) {
                self.set_IsSidebarActive( (false as u32));
                (unsafe { SidebarClass::Activate((self as *mut SidebarClass), 1) });
            }
        }
    }
pub unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (unsafe { SidebarClass::Reload_Sidebar((self as *mut SidebarClass)) });
        (unsafe { PowerClass::Init_Theater(&mut *(self as *mut SidebarClass as *mut PowerClass), theater) });
        (unsafe {
            SidebarClass_StripClass::Init_Theater(&raw mut self.Column[(0) as usize], theater)
        });
        (unsafe {
            SidebarClass_StripClass::Init_Theater(&raw mut self.Column[(1) as usize], theater)
        });
    }
pub unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.set_IsToRedraw( (true as u32));
            self.Column[(0) as usize].set_IsToRedraw( (true as u32));
            self.Column[(1) as usize].set_IsToRedraw( (true as u32));
            (unsafe { self.Flag_To_Redraw(false) });
        }
        (unsafe { PowerClass::Refresh_Cells(&mut *(self as *mut SidebarClass as *mut PowerClass), cell, list) });
    }
pub unsafe fn Draw_It(&mut self, complete: bool) {
        (unsafe { PowerClass::Draw_It(&mut *(self as *mut SidebarClass as *mut PowerClass), complete) });
        (unsafe { BStart_153(BenchType_BENCH_SIDEBAR) });
        if ((self.get_IsSidebarActive() != 0) && ((self.get_IsToRedraw() != 0) || (complete)))
            && (!(*Debug_Map_7_get_mut()))
        {
            self.set_IsToRedraw( (false as u32));
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*LogicPage_26_get_mut())),
                )
            }) {
                let shape: i32 = if complete { 0 } else { 1 };
                (unsafe {
                    CC_Draw_Shape_167(
                        (*SidebarShape_30_get_mut())
                            .cast_const(),
                        0,
                        ((SidebarClass_SideBarClassEnums_SIDE_X as i32) * (2)),
                        ((8) * (2)),
                        WindowNumberType_WINDOW_MAIN,
                        (*SHAPE_WIN_REL_3_get_mut()),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_167(
                        (*SidebarMiddleShape_31_get_mut())
                            .cast_const(),
                        shape,
                        ((SidebarClass_SideBarClassEnums_SIDE_X as i32) * (2)),
                        (((8) + (80)) * (2)),
                        WindowNumberType_WINDOW_MAIN,
                        (*SHAPE_WIN_REL_3_get_mut()),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_167(
                        (*SidebarBottomShape_32_get_mut())
                            .cast_const(),
                        shape,
                        ((SidebarClass_SideBarClassEnums_SIDE_X as i32) * (2)),
                        ((((8) + (80)) + (50)) * (2)),
                        WindowNumberType_WINDOW_MAIN,
                        (*SHAPE_WIN_REL_3_get_mut()),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    (*Repair_33_get_mut())
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*Upgrade_34_get_mut())
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*Zoom_35_get_mut()).Draw_Me((true as i32))
                });
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*LogicPage_26_get_mut())),
                    )
                });
            }
        }
        if (self.get_IsSidebarActive() != 0) {
            (unsafe {
                SidebarClass_StripClass::Draw_It(&raw mut self.Column[(0) as usize], complete)
            });
            (unsafe {
                SidebarClass_StripClass::Draw_It(&raw mut self.Column[(1) as usize], complete)
            });
            if (complete) || (self.get_IsToRedraw() != 0) {
                (unsafe {
                    (*Repair_33_get_mut())
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*Upgrade_34_get_mut())
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*Zoom_35_get_mut()).Draw_Me((true as i32))
                });
            }
        }
        self.set_IsToRedraw( (false as u32));
        (unsafe { BEnd_154(BenchType_BENCH_SIDEBAR) });
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, mut y: i32) {
        let mut redraw: bool = false;
        if (((*Session_17_get_mut()).Type)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { PowerClass::AI(&mut *(self as *mut SidebarClass as *mut PowerClass), input, x, y) });
            return;
        }
        if !(*Debug_Map_7_get_mut()) {
            (unsafe { SidebarClass::Activate((self as *mut SidebarClass), 1) });
        }
        if !(*Debug_Map_7_get_mut()) {
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(0) as usize], input, x, y)
            });
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(1) as usize], input, x, y)
            });
        }
        if (self.get_IsSidebarActive() != 0) {
            if (*(*PlayerPtr_15_get_mut())).BScan {
                (unsafe {
                    SidebarClass::Activate_Repair((self as *mut SidebarClass), (true as i32))
                });
            } else {
                (unsafe {
                    SidebarClass::Activate_Repair((self as *mut SidebarClass), (false as i32))
                });
            }
            if (((*input) as i32)
                == ((ButtonNumberType_BUTTON_REPAIR as i32) | (KeyNumType_KN_BUTTON as i32)))
            {
                (unsafe { PowerClass::Repair_Mode_Control((self as *mut SidebarClass as *mut PowerClass), -1_i32) });
            }
            if (((*input) as i32)
                == ((ButtonNumberType_BUTTON_ZOOM as i32) | (KeyNumType_KN_BUTTON as i32)))
            {
                (unsafe { SidebarClass::Zoom_Mode_Control((self as *mut SidebarClass)) });
            }
            if (((*input) as i32)
                == ((ButtonNumberType_BUTTON_UPGRADE as i32) | (KeyNumType_KN_BUTTON as i32)))
            {
                (unsafe { PowerClass::Sell_Mode_Control((self as *mut SidebarClass as *mut PowerClass), -1_i32) });
            }
            if redraw {
                (unsafe {
                    SidebarClass_StripClass::Flag_To_Redraw(&raw mut self.Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Flag_To_Redraw(&raw mut self.Column[(1) as usize])
                });
                (unsafe { self.Flag_To_Redraw(false) });
            }
        }
        if (!(self.IsRepairMode))
            && ((*Repair_33_get_mut()).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*Repair_33_get_mut()) as *mut ToggleClass,
                )
            });
        }
        if (!(self.IsSellMode))
            && ((*Upgrade_34_get_mut()).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*Upgrade_34_get_mut()) as *mut ToggleClass,
                )
            });
        }
        (unsafe { PowerClass::AI(&mut *(self as *mut SidebarClass as *mut PowerClass), input, x, y) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarShape_30_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarShape_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarShape_30_SyncCell<T> {}
unsafe impl<T> Send for SidebarShape_30_SyncCell<T> {}

unsafe fn __static_init_SidebarShape_30() -> SidebarShape_30_SyncCell<*mut c_void> {
    SidebarShape_30_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static SidebarShape_30: std::sync::OnceLock<SidebarShape_30_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarShape_30_get() -> &'static *mut c_void {
    &SidebarShape_30.get_or_init(|| unsafe { __static_init_SidebarShape_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarShape_30_get_mut() -> &'static mut *mut c_void {
    let cell = SidebarShape_30.get_or_init(|| unsafe { __static_init_SidebarShape_30() });
    &mut (*(cell as *const SidebarShape_30_SyncCell<*mut c_void> as *mut SidebarShape_30_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarMiddleShape_31_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarMiddleShape_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarMiddleShape_31_SyncCell<T> {}
unsafe impl<T> Send for SidebarMiddleShape_31_SyncCell<T> {}

unsafe fn __static_init_SidebarMiddleShape_31() -> SidebarMiddleShape_31_SyncCell<*mut c_void> {
    SidebarMiddleShape_31_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static SidebarMiddleShape_31: std::sync::OnceLock<SidebarMiddleShape_31_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarMiddleShape_31_get() -> &'static *mut c_void {
    &SidebarMiddleShape_31.get_or_init(|| unsafe { __static_init_SidebarMiddleShape_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarMiddleShape_31_get_mut() -> &'static mut *mut c_void {
    let cell = SidebarMiddleShape_31.get_or_init(|| unsafe { __static_init_SidebarMiddleShape_31() });
    &mut (*(cell as *const SidebarMiddleShape_31_SyncCell<*mut c_void> as *mut SidebarMiddleShape_31_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarBottomShape_32_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarBottomShape_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarBottomShape_32_SyncCell<T> {}
unsafe impl<T> Send for SidebarBottomShape_32_SyncCell<T> {}

unsafe fn __static_init_SidebarBottomShape_32() -> SidebarBottomShape_32_SyncCell<*mut c_void> {
    SidebarBottomShape_32_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static SidebarBottomShape_32: std::sync::OnceLock<SidebarBottomShape_32_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarBottomShape_32_get() -> &'static *mut c_void {
    &SidebarBottomShape_32.get_or_init(|| unsafe { __static_init_SidebarBottomShape_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarBottomShape_32_get_mut() -> &'static mut *mut c_void {
    let cell = SidebarBottomShape_32.get_or_init(|| unsafe { __static_init_SidebarBottomShape_32() });
    &mut (*(cell as *const SidebarBottomShape_32_SyncCell<*mut c_void> as *mut SidebarBottomShape_32_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClockTranslucentTable_43_SyncCell<T>(T);
impl<T> std::ops::Deref for ClockTranslucentTable_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClockTranslucentTable_43_SyncCell<T> {}
unsafe impl<T> Send for ClockTranslucentTable_43_SyncCell<T> {}

unsafe fn __static_init_ClockTranslucentTable_43() -> ClockTranslucentTable_43_SyncCell<[c_char; 512]> {
    ClockTranslucentTable_43_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static ClockTranslucentTable_43: std::sync::OnceLock<ClockTranslucentTable_43_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClockTranslucentTable_43_get() -> &'static [c_char; 512] {
    &ClockTranslucentTable_43.get_or_init(|| unsafe { __static_init_ClockTranslucentTable_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClockTranslucentTable_43_get_mut() -> &'static mut [c_char; 512] {
    let cell = ClockTranslucentTable_43.get_or_init(|| unsafe { __static_init_ClockTranslucentTable_43() });
    &mut (*(cell as *const ClockTranslucentTable_43_SyncCell<[c_char; 512]> as *mut ClockTranslucentTable_43_SyncCell<[c_char; 512]>)).0
}
pub type ButtonNumberType = u32;
pub const ButtonNumberType_BUTTON_RADAR: ButtonNumberType = 100;
pub const ButtonNumberType_BUTTON_REPAIR: ButtonNumberType = 101;
pub const ButtonNumberType_BUTTON_DEMOLISH: ButtonNumberType = 102;
pub const ButtonNumberType_BUTTON_UPGRADE: ButtonNumberType = 103;
pub const ButtonNumberType_BUTTON_SELECT: ButtonNumberType = 104;
pub const ButtonNumberType_BUTTON_ZOOM: ButtonNumberType = 105;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Background_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Background_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Background_36_SyncCell<T> {}
unsafe impl<T> Send for Background_36_SyncCell<T> {}

unsafe fn __static_init_Background_36() -> Background_36_SyncCell<SidebarClass_SBGadgetClass> {
    Background_36_SyncCell(unsafe {
        {
            let mut __v: SidebarClass_SBGadgetClass = std::mem::zeroed();
            __v.X = (496_i32);
            __v.Y = (154_i32);
            __v.Width = (157_i32);
            __v.Height = (244_i32);
            __v.Flags = (8_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Background_36: std::sync::OnceLock<Background_36_SyncCell<SidebarClass_SBGadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Background_36_get() -> &'static SidebarClass_SBGadgetClass {
    &Background_36.get_or_init(|| unsafe { __static_init_Background_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Background_36_get_mut() -> &'static mut SidebarClass_SBGadgetClass {
    let cell = Background_36.get_or_init(|| unsafe { __static_init_Background_36() });
    &mut (*(cell as *const Background_36_SyncCell<SidebarClass_SBGadgetClass> as *mut Background_36_SyncCell<SidebarClass_SBGadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Repair_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Repair_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Repair_33_SyncCell<T> {}
unsafe impl<T> Send for Repair_33_SyncCell<T> {}

unsafe fn __static_init_Repair_33() -> Repair_33_SyncCell<ShapeButtonClass> {
    Repair_33_SyncCell(unsafe {
        {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Repair_33: std::sync::OnceLock<Repair_33_SyncCell<ShapeButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Repair_33_get() -> &'static ShapeButtonClass {
    &Repair_33.get_or_init(|| unsafe { __static_init_Repair_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Repair_33_get_mut() -> &'static mut ShapeButtonClass {
    let cell = Repair_33.get_or_init(|| unsafe { __static_init_Repair_33() });
    &mut (*(cell as *const Repair_33_SyncCell<ShapeButtonClass> as *mut Repair_33_SyncCell<ShapeButtonClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Upgrade_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Upgrade_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Upgrade_34_SyncCell<T> {}
unsafe impl<T> Send for Upgrade_34_SyncCell<T> {}

unsafe fn __static_init_Upgrade_34() -> Upgrade_34_SyncCell<ShapeButtonClass> {
    Upgrade_34_SyncCell(unsafe {
        {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Upgrade_34: std::sync::OnceLock<Upgrade_34_SyncCell<ShapeButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Upgrade_34_get() -> &'static ShapeButtonClass {
    &Upgrade_34.get_or_init(|| unsafe { __static_init_Upgrade_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Upgrade_34_get_mut() -> &'static mut ShapeButtonClass {
    let cell = Upgrade_34.get_or_init(|| unsafe { __static_init_Upgrade_34() });
    &mut (*(cell as *const Upgrade_34_SyncCell<ShapeButtonClass> as *mut Upgrade_34_SyncCell<ShapeButtonClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Zoom_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Zoom_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Zoom_35_SyncCell<T> {}
unsafe impl<T> Send for Zoom_35_SyncCell<T> {}

unsafe fn __static_init_Zoom_35() -> Zoom_35_SyncCell<ShapeButtonClass> {
    Zoom_35_SyncCell(unsafe {
        {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Zoom_35: std::sync::OnceLock<Zoom_35_SyncCell<ShapeButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Zoom_35_get() -> &'static ShapeButtonClass {
    &Zoom_35.get_or_init(|| unsafe { __static_init_Zoom_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Zoom_35_get_mut() -> &'static mut ShapeButtonClass {
    let cell = Zoom_35.get_or_init(|| unsafe { __static_init_Zoom_35() });
    &mut (*(cell as *const Zoom_35_SyncCell<ShapeButtonClass> as *mut Zoom_35_SyncCell<ShapeButtonClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UpButton_40_SyncCell<T>(T);
impl<T> std::ops::Deref for UpButton_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UpButton_40_SyncCell<T> {}
unsafe impl<T> Send for UpButton_40_SyncCell<T> {}

unsafe fn __static_init_UpButton_40() -> UpButton_40_SyncCell<[ShapeButtonClass; 2]> {
    UpButton_40_SyncCell(unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static UpButton_40: std::sync::OnceLock<UpButton_40_SyncCell<[ShapeButtonClass; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UpButton_40_get() -> &'static [ShapeButtonClass; 2] {
    &UpButton_40.get_or_init(|| unsafe { __static_init_UpButton_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UpButton_40_get_mut() -> &'static mut [ShapeButtonClass; 2] {
    let cell = UpButton_40.get_or_init(|| unsafe { __static_init_UpButton_40() });
    &mut (*(cell as *const UpButton_40_SyncCell<[ShapeButtonClass; 2]> as *mut UpButton_40_SyncCell<[ShapeButtonClass; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DownButton_41_SyncCell<T>(T);
impl<T> std::ops::Deref for DownButton_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DownButton_41_SyncCell<T> {}
unsafe impl<T> Send for DownButton_41_SyncCell<T> {}

unsafe fn __static_init_DownButton_41() -> DownButton_41_SyncCell<[ShapeButtonClass; 2]> {
    DownButton_41_SyncCell(unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static DownButton_41: std::sync::OnceLock<DownButton_41_SyncCell<[ShapeButtonClass; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DownButton_41_get() -> &'static [ShapeButtonClass; 2] {
    &DownButton_41.get_or_init(|| unsafe { __static_init_DownButton_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DownButton_41_get_mut() -> &'static mut [ShapeButtonClass; 2] {
    let cell = DownButton_41.get_or_init(|| unsafe { __static_init_DownButton_41() });
    &mut (*(cell as *const DownButton_41_SyncCell<[ShapeButtonClass; 2]> as *mut DownButton_41_SyncCell<[ShapeButtonClass; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SelectButton_42_SyncCell<T>(T);
impl<T> std::ops::Deref for SelectButton_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SelectButton_42_SyncCell<T> {}
unsafe impl<T> Send for SelectButton_42_SyncCell<T> {}

unsafe fn __static_init_SelectButton_42() -> SelectButton_42_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]> {
    SelectButton_42_SyncCell(unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            std::array::from_fn::<_, 4, _>(|_| {
                let mut __v: SidebarClass_StripClass_SelectClass =
                    std::mem::zeroed();
                __v.Width = (62_i32);
                __v.Height = (48_i32);
                __v.Flags = (25_u32);
                __v
            })
        })

    })
}

/// The static, initialised exactly once.
pub static SelectButton_42: std::sync::OnceLock<SelectButton_42_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SelectButton_42_get() -> &'static [[SidebarClass_StripClass_SelectClass; 4]; 2] {
    &SelectButton_42.get_or_init(|| unsafe { __static_init_SelectButton_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SelectButton_42_get_mut() -> &'static mut [[SidebarClass_StripClass_SelectClass; 4]; 2] {
    let cell = SelectButton_42.get_or_init(|| unsafe { __static_init_SelectButton_42() });
    &mut (*(cell as *const SelectButton_42_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]> as *mut SelectButton_42_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogoShapes_37_SyncCell<T>(T);
impl<T> std::ops::Deref for LogoShapes_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogoShapes_37_SyncCell<T> {}
unsafe impl<T> Send for LogoShapes_37_SyncCell<T> {}

unsafe fn __static_init_LogoShapes_37() -> LogoShapes_37_SyncCell<*mut c_void> {
    LogoShapes_37_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LogoShapes_37: std::sync::OnceLock<LogoShapes_37_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogoShapes_37_get() -> &'static *mut c_void {
    &LogoShapes_37.get_or_init(|| unsafe { __static_init_LogoShapes_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogoShapes_37_get_mut() -> &'static mut *mut c_void {
    let cell = LogoShapes_37.get_or_init(|| unsafe { __static_init_LogoShapes_37() });
    &mut (*(cell as *const LogoShapes_37_SyncCell<*mut c_void> as *mut LogoShapes_37_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClockShapes_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ClockShapes_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClockShapes_38_SyncCell<T> {}
unsafe impl<T> Send for ClockShapes_38_SyncCell<T> {}

unsafe fn __static_init_ClockShapes_38() -> ClockShapes_38_SyncCell<*const c_void> {
    ClockShapes_38_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static ClockShapes_38: std::sync::OnceLock<ClockShapes_38_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClockShapes_38_get() -> &'static *const c_void {
    &ClockShapes_38.get_or_init(|| unsafe { __static_init_ClockShapes_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClockShapes_38_get_mut() -> &'static mut *const c_void {
    let cell = ClockShapes_38.get_or_init(|| unsafe { __static_init_ClockShapes_38() });
    &mut (*(cell as *const ClockShapes_38_SyncCell<*const c_void> as *mut ClockShapes_38_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialShapes_39_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialShapes_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialShapes_39_SyncCell<T> {}
unsafe impl<T> Send for SpecialShapes_39_SyncCell<T> {}

unsafe fn __static_init_SpecialShapes_39() -> SpecialShapes_39_SyncCell<[*const c_void; 8]> {
    SpecialShapes_39_SyncCell(unsafe {  [std::ptr::null(); 8]
    })
}

/// The static, initialised exactly once.
pub static SpecialShapes_39: std::sync::OnceLock<SpecialShapes_39_SyncCell<[*const c_void; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialShapes_39_get() -> &'static [*const c_void; 8] {
    &SpecialShapes_39.get_or_init(|| unsafe { __static_init_SpecialShapes_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialShapes_39_get_mut() -> &'static mut [*const c_void; 8] {
    let cell = SpecialShapes_39.get_or_init(|| unsafe { __static_init_SpecialShapes_39() });
    &mut (*(cell as *const SpecialShapes_39_SyncCell<[*const c_void; 8]> as *mut SpecialShapes_39_SyncCell<[*const c_void; 8]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct sidebarnames_262_SyncCell<T>(T);
impl<T> std::ops::Deref for sidebarnames_262_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for sidebarnames_262_SyncCell<T> {}
unsafe impl<T> Send for sidebarnames_262_SyncCell<T> {}

unsafe fn __static_init_sidebarnames_262() -> sidebarnames_262_SyncCell<[*mut c_char; 10]> {
    sidebarnames_262_SyncCell(unsafe {
        [
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?US.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?US.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?US.SHP".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static sidebarnames_262: std::sync::OnceLock<sidebarnames_262_SyncCell<[*mut c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn sidebarnames_262_get() -> &'static [*mut c_char; 10] {
    &sidebarnames_262.get_or_init(|| unsafe { __static_init_sidebarnames_262() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn sidebarnames_262_get_mut() -> &'static mut [*mut c_char; 10] {
    let cell = sidebarnames_262.get_or_init(|| unsafe { __static_init_sidebarnames_262() });
    &mut (*(cell as *const sidebarnames_262_SyncCell<[*mut c_char; 10]> as *mut sidebarnames_262_SyncCell<[*mut c_char; 10]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClockCols_264_SyncCell<T>(T);
impl<T> std::ops::Deref for ClockCols_264_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClockCols_264_SyncCell<T> {}
unsafe impl<T> Send for ClockCols_264_SyncCell<T> {}

unsafe fn __static_init_ClockCols_264() -> ClockCols_264_SyncCell<[TLucentType; 1]> {
    ClockCols_264_SyncCell(unsafe {
        [TLucentType {
            SourceColor: 4_u8,
            DestColor: 0_u8,
            Fading: 100_u8,
            reserved: 0_u8,
        }]

    })
}

/// The static, initialised exactly once.
pub static ClockCols_264: std::sync::OnceLock<ClockCols_264_SyncCell<[TLucentType; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClockCols_264_get() -> &'static [TLucentType; 1] {
    &ClockCols_264.get_or_init(|| unsafe { __static_init_ClockCols_264() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClockCols_264_get_mut() -> &'static mut [TLucentType; 1] {
    let cell = ClockCols_264.get_or_init(|| unsafe { __static_init_ClockCols_264() });
    &mut (*(cell as *const ClockCols_264_SyncCell<[TLucentType; 1]> as *mut ClockCols_264_SyncCell<[TLucentType; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct stripnames_265_SyncCell<T>(T);
impl<T> std::ops::Deref for stripnames_265_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for stripnames_265_SyncCell<T> {}
unsafe impl<T> Send for stripnames_265_SyncCell<T> {}

unsafe fn __static_init_stripnames_265() -> stripnames_265_SyncCell<[*mut c_char; 10]> {
    stripnames_265_SyncCell(unsafe {
        [
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripus.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripus.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripus.shp".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static stripnames_265: std::sync::OnceLock<stripnames_265_SyncCell<[*mut c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn stripnames_265_get() -> &'static [*mut c_char; 10] {
    &stripnames_265.get_or_init(|| unsafe { __static_init_stripnames_265() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn stripnames_265_get_mut() -> &'static mut [*mut c_char; 10] {
    let cell = stripnames_265.get_or_init(|| unsafe { __static_init_stripnames_265() });
    &mut (*(cell as *const stripnames_265_SyncCell<[*mut c_char; 10]> as *mut stripnames_265_SyncCell<[*mut c_char; 10]>)).0
}

impl SidebarClass_SBGadgetClass {
    pub unsafe fn Action(&mut self, _a0: u32, _a1: *mut KeyNumType) -> i32 {
        (unsafe {
            (*Map_44_get_mut())
                .Help_Text_14(0, -1_i32, -1_i32, 0, false)
        });
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*Map_44_get_mut()),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        return ((true) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *SHAPE_NORMAL_2_get();
    *SHAPE_WIN_REL_3_get();
    *SHAPE_CENTER_4_get();
    *SHAPE_FADING_5_get();
    *SHAPE_GHOST_6_get();
    *Debug_Map_7_get();
    *ScenarioInit_8_get();
    *RunningAsDLL_9_get();
    *SidebarRedraws_10_get();
    *WindowList_11_get();
    *LastTheater_12_get();
    *TacticalCoord_13_get();
    *SpecialWeaponFile_14_get();
    *Session_17_get();
    *PlayerPtr_15_get();
    *SpecialWeaponHelp_16_get();
    *SpeakCount_45_get();
    *SpeakLast_46_get();
    *SoundCount_47_get();
    *SoundLast_48_get();
    *ManualPlaceCount_49_get();
    *SetDefaultMouseCount_50_get();
    *SetDefaultMouseLast_51_get();
    *SetDefaultMouseLastHide_52_get();
    *UnselectAllCount_53_get();
    *CoordCellCount_54_get();
    *CoordCellLast_55_get();
    *ZoomedFlag_56_get();
    *SpyNextFlag_57_get();
    *SpyingFlag_58_get();
    *PlayerNamesFlag_59_get();
    *PlayerNamesCount_60_get();
    *PlayerNamesLast_61_get();
    *ZoomModeCount_62_get();
    *ZoomModeLast_63_get();
    *BStartCount_64_get();
    *BEndCount_65_get();
    *BenchLast_66_get();
    *IsZoomableFlag_67_get();
    *PowerOneTimeCount_68_get();
    *PowerInitClearCount_69_get();
    *PowerInitIOCount_70_get();
    *PowerInitTheaterCount_71_get();
    *PowerInitTheaterLast_72_get();
    *PowerDrawItCount_73_get();
    *PowerDrawItLast_74_get();
    *PowerAICount_75_get();
    *PowerRefreshCount_76_get();
    *FlagRedrawCount_77_get();
    *FlagRedrawLast_78_get();
    *AddButtonCount_79_get();
    *AddButtonLast_80_get();
    *RemoveButtonCount_81_get();
    *RemoveButtonLast_82_get();
    *ViewDimsCount_83_get();
    *ViewDimsLastX_84_get();
    *ViewDimsLastY_85_get();
    *ViewDimsLastW_86_get();
    *ViewDimsLastH_87_get();
    *HelpTextCount_88_get();
    *HelpTextLastText_89_get();
    *HelpTextLastX_90_get();
    *HelpTextLastY_91_get();
    *HelpTextLastColor_92_get();
    *HelpTextLastTry_93_get();
    *HelpTextLastStrSum_94_get();
    *HelpTextLastStrLen_95_get();
    *RepairModeCount_96_get();
    *RepairModeLast_97_get();
    *SellModeCount_98_get();
    *SellModeLast_99_get();
    *Stub_Gadget_Zap_Count_18_get();
    *Stub_Gadget_Flag_Redraw_Count_19_get();
    *Stub_Control_Action_Count_20_get();
    *Stub_Shape_Draw_Count_21_get();
    *Stub_Shape_Last_Data_22_get();
    *OverrideMouseCount_100_get();
    *OverrideMouseLast_101_get();
    *OverrideMouseLastHide_102_get();
    *SetCostCount_103_get();
    *SetCostLast_104_get();
    *SetCursorCount_105_get();
    *SetCursorLast_106_get();
    *DrawCount_107_get();
    *DrawLastShape_108_get();
    *DrawLastNum_109_get();
    *DrawLastX_110_get();
    *DrawLastY_111_get();
    *DrawLastWindow_112_get();
    *DrawLastFlags_113_get();
    *DrawLastHasRemap_114_get();
    *DrawLastHasTrans_115_get();
    *MFCDNames_116_get();
    *MFCDSlotCount_117_get();
    *MFCDCount_118_get();
    *MFCDLastLen_119_get();
    *MFCDLastChecksum_120_get();
    *TranslucentCount_121_get();
    *TranslucentLastCount_122_get();
    *TranslucentLastDestNonnull_123_get();
    *TranslucentLastCycleSum_124_get();
    *FadingCount_125_get();
    *FadingLastColor_126_get();
    *FadingLastFrac_127_get();
    *LockCount_128_get();
    *UnlockCount_129_get();
    *LockResult_130_get();
    *StubTech_131_get();
    *StubTechPresent_132_get();
    *StubTechCanBuild_133_get();
    *StubFactory_134_get();
    *StubFactoryPresent_135_get();
    *StubHackPrevented_136_get();
    *StubBuilder_137_get();
    *StubBuilderPresent_138_get();
    *FactoryPool_139_get();
    *StubScheme_140_get();
    *PipShapes_24_get();
    *Factories_23_get();
    *OutList_25_get();
    *SeenBuff_27_get();
    *LogicPage_26_get();
    *OtherPage_141_get();
    *OriginalPalette_28_get();
    *GamePalette_29_get();
    *Map_44_get();
    *StubIOBuffer_157_get();
    *StubIOLen_158_get();
    *SidebarShape_30_get();
    *SidebarMiddleShape_31_get();
    *SidebarBottomShape_32_get();
    *ClockTranslucentTable_43_get();
    *Background_36_get();
    *Repair_33_get();
    *Upgrade_34_get();
    *Zoom_35_get();
    *UpButton_40_get();
    *DownButton_41_get();
    *SelectButton_42_get();
    *LogoShapes_37_get();
    *ClockShapes_38_get();
    *SpecialShapes_39_get();
}

// ---- inherited-method shims (patch_sidebar.py) -------------------------
// cpp2rust emits SidebarClass/DisplayStubClass calls to the PowerClass
// surface as methods on the derived types. Each shim delegates over the
// identical flattened prefix (PowerClass fields come first in both).

impl SidebarClass {
    pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        PowerClass::Flag_To_Redraw(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            complete,
        )
    }
    pub unsafe fn Add_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Add_A_Button(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Remove_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Remove_A_Button(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Set_View_Dimensions(&mut self, x: i32, y: i32, width: i32, height: i32) {
        PowerClass::Set_View_Dimensions(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            x, y, width, height,
        )
    }
    pub unsafe fn Help_Text_14(&mut self, text: i32, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_14(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
    pub unsafe fn Help_Text_15(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_15(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
}

impl DisplayStubClass {
    pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        PowerClass::Flag_To_Redraw(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            complete,
        )
    }
    pub unsafe fn Add_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Add_A_Button(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Remove_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Remove_A_Button(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Set_View_Dimensions(&mut self, x: i32, y: i32, width: i32, height: i32) {
        PowerClass::Set_View_Dimensions(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            x, y, width, height,
        )
    }
    pub unsafe fn Help_Text_14(&mut self, text: i32, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_14(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
    pub unsafe fn Help_Text_15(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_15(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
}

impl ToggleClass {
    pub unsafe fn Flag_To_Redraw(&mut self) {
        GadgetClass::Flag_To_Redraw(
            &mut *(self as *mut ToggleClass as *mut GadgetClass),
        )
    }
}

impl ShapeButtonClass {
    pub unsafe fn Zap(&mut self) {
        GadgetClass::Zap(
            &mut *(self as *mut ShapeButtonClass as *mut GadgetClass),
        )
    }
}

impl SidebarClass_StripClass_SelectClass {
    pub unsafe fn Zap(&mut self) {
        GadgetClass::Zap(
            &mut *(self as *mut SidebarClass_StripClass_SelectClass as *mut GadgetClass),
        )
    }
}

impl SidebarClass_SBGadgetClass {
    pub unsafe fn Zap(&mut self) {
        GadgetClass::Zap(
            &mut *(self as *mut SidebarClass_SBGadgetClass as *mut GadgetClass),
        )
    }
}
