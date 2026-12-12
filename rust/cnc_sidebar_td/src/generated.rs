use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TPF_6POINT_0_SyncCell<T>(T);
impl<T> std::ops::Deref for TPF_6POINT_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TPF_6POINT_0_SyncCell<T> {}
unsafe impl<T> Send for TPF_6POINT_0_SyncCell<T> {}

unsafe fn __static_init_TPF_6POINT_0() -> TPF_6POINT_0_SyncCell<i32> {
    TPF_6POINT_0_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static TPF_6POINT_0: std::sync::OnceLock<TPF_6POINT_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TPF_6POINT_0_get() -> &'static i32 {
    &TPF_6POINT_0.get_or_init(|| unsafe { __static_init_TPF_6POINT_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TPF_6POINT_0_get_mut() -> &'static mut i32 {
    let cell = TPF_6POINT_0.get_or_init(|| unsafe { __static_init_TPF_6POINT_0() });
    &mut (*(cell as *const TPF_6POINT_0_SyncCell<i32> as *mut TPF_6POINT_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TPF_NOSHADOW_1_SyncCell<T>(T);
impl<T> std::ops::Deref for TPF_NOSHADOW_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TPF_NOSHADOW_1_SyncCell<T> {}
unsafe impl<T> Send for TPF_NOSHADOW_1_SyncCell<T> {}

unsafe fn __static_init_TPF_NOSHADOW_1() -> TPF_NOSHADOW_1_SyncCell<i32> {
    TPF_NOSHADOW_1_SyncCell(unsafe {  16
    })
}

/// The static, initialised exactly once.
pub static TPF_NOSHADOW_1: std::sync::OnceLock<TPF_NOSHADOW_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TPF_NOSHADOW_1_get() -> &'static i32 {
    &TPF_NOSHADOW_1.get_or_init(|| unsafe { __static_init_TPF_NOSHADOW_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TPF_NOSHADOW_1_get_mut() -> &'static mut i32 {
    let cell = TPF_NOSHADOW_1.get_or_init(|| unsafe { __static_init_TPF_NOSHADOW_1() });
    &mut (*(cell as *const TPF_NOSHADOW_1_SyncCell<i32> as *mut TPF_NOSHADOW_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UNIT_HARVESTER_2_SyncCell<T>(T);
impl<T> std::ops::Deref for UNIT_HARVESTER_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UNIT_HARVESTER_2_SyncCell<T> {}
unsafe impl<T> Send for UNIT_HARVESTER_2_SyncCell<T> {}

unsafe fn __static_init_UNIT_HARVESTER_2() -> UNIT_HARVESTER_2_SyncCell<i32> {
    UNIT_HARVESTER_2_SyncCell(unsafe {  10
    })
}

/// The static, initialised exactly once.
pub static UNIT_HARVESTER_2: std::sync::OnceLock<UNIT_HARVESTER_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UNIT_HARVESTER_2_get() -> &'static i32 {
    &UNIT_HARVESTER_2.get_or_init(|| unsafe { __static_init_UNIT_HARVESTER_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UNIT_HARVESTER_2_get_mut() -> &'static mut i32 {
    let cell = UNIT_HARVESTER_2.get_or_init(|| unsafe { __static_init_UNIT_HARVESTER_2() });
    &mut (*(cell as *const UNIT_HARVESTER_2_SyncCell<i32> as *mut UNIT_HARVESTER_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UNIT_MCV_3_SyncCell<T>(T);
impl<T> std::ops::Deref for UNIT_MCV_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UNIT_MCV_3_SyncCell<T> {}
unsafe impl<T> Send for UNIT_MCV_3_SyncCell<T> {}

unsafe fn __static_init_UNIT_MCV_3() -> UNIT_MCV_3_SyncCell<i32> {
    UNIT_MCV_3_SyncCell(unsafe {  16
    })
}

/// The static, initialised exactly once.
pub static UNIT_MCV_3: std::sync::OnceLock<UNIT_MCV_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UNIT_MCV_3_get() -> &'static i32 {
    &UNIT_MCV_3.get_or_init(|| unsafe { __static_init_UNIT_MCV_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UNIT_MCV_3_get_mut() -> &'static mut i32 {
    let cell = UNIT_MCV_3.get_or_init(|| unsafe { __static_init_UNIT_MCV_3() });
    &mut (*(cell as *const UNIT_MCV_3_SyncCell<i32> as *mut UNIT_MCV_3_SyncCell<i32>)).0
}
pub type RTTIType = u32;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub const RTTIType_RTTI_COUNT: RTTIType = 25;
pub type SpecialWeaponType = u32;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub unsafe fn operator_inc_4(mut n: *mut SpecialWeaponType) -> *mut SpecialWeaponType {
    (*n) = ((((*n) as i32) + (1)) as SpecialWeaponType);
    return n;
}
pub unsafe fn operator_post_inc_5(mut n: *mut SpecialWeaponType, mut _a1: i32) -> SpecialWeaponType {
    let mut o: SpecialWeaponType = (*n);
    (unsafe {
        let _n: *mut SpecialWeaponType = n;
        operator_inc_4(_n)
    });
    return o;
}
pub type HousesType = i32;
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
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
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
struct SHAPE_NORMAL_6_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_NORMAL_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_NORMAL_6_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_NORMAL_6_SyncCell<T> {}

unsafe fn __static_init_SHAPE_NORMAL_6() -> SHAPE_NORMAL_6_SyncCell<i32> {
    SHAPE_NORMAL_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SHAPE_NORMAL_6: std::sync::OnceLock<SHAPE_NORMAL_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_6_get() -> &'static i32 {
    &SHAPE_NORMAL_6.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_NORMAL_6_get_mut() -> &'static mut i32 {
    let cell = SHAPE_NORMAL_6.get_or_init(|| unsafe { __static_init_SHAPE_NORMAL_6() });
    &mut (*(cell as *const SHAPE_NORMAL_6_SyncCell<i32> as *mut SHAPE_NORMAL_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_WIN_REL_7_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_WIN_REL_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_WIN_REL_7_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_WIN_REL_7_SyncCell<T> {}

unsafe fn __static_init_SHAPE_WIN_REL_7() -> SHAPE_WIN_REL_7_SyncCell<i32> {
    SHAPE_WIN_REL_7_SyncCell(unsafe {  16
    })
}

/// The static, initialised exactly once.
pub static SHAPE_WIN_REL_7: std::sync::OnceLock<SHAPE_WIN_REL_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_7_get() -> &'static i32 {
    &SHAPE_WIN_REL_7.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_WIN_REL_7_get_mut() -> &'static mut i32 {
    let cell = SHAPE_WIN_REL_7.get_or_init(|| unsafe { __static_init_SHAPE_WIN_REL_7() });
    &mut (*(cell as *const SHAPE_WIN_REL_7_SyncCell<i32> as *mut SHAPE_WIN_REL_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_CENTER_8_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_CENTER_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_CENTER_8_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_CENTER_8_SyncCell<T> {}

unsafe fn __static_init_SHAPE_CENTER_8() -> SHAPE_CENTER_8_SyncCell<i32> {
    SHAPE_CENTER_8_SyncCell(unsafe {  32
    })
}

/// The static, initialised exactly once.
pub static SHAPE_CENTER_8: std::sync::OnceLock<SHAPE_CENTER_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_8_get() -> &'static i32 {
    &SHAPE_CENTER_8.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_CENTER_8_get_mut() -> &'static mut i32 {
    let cell = SHAPE_CENTER_8.get_or_init(|| unsafe { __static_init_SHAPE_CENTER_8() });
    &mut (*(cell as *const SHAPE_CENTER_8_SyncCell<i32> as *mut SHAPE_CENTER_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_FADING_9_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_FADING_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_FADING_9_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_FADING_9_SyncCell<T> {}

unsafe fn __static_init_SHAPE_FADING_9() -> SHAPE_FADING_9_SyncCell<i32> {
    SHAPE_FADING_9_SyncCell(unsafe {  256
    })
}

/// The static, initialised exactly once.
pub static SHAPE_FADING_9: std::sync::OnceLock<SHAPE_FADING_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_9_get() -> &'static i32 {
    &SHAPE_FADING_9.get_or_init(|| unsafe { __static_init_SHAPE_FADING_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_FADING_9_get_mut() -> &'static mut i32 {
    let cell = SHAPE_FADING_9.get_or_init(|| unsafe { __static_init_SHAPE_FADING_9() });
    &mut (*(cell as *const SHAPE_FADING_9_SyncCell<i32> as *mut SHAPE_FADING_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SHAPE_GHOST_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SHAPE_GHOST_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SHAPE_GHOST_10_SyncCell<T> {}
unsafe impl<T> Send for SHAPE_GHOST_10_SyncCell<T> {}

unsafe fn __static_init_SHAPE_GHOST_10() -> SHAPE_GHOST_10_SyncCell<i32> {
    SHAPE_GHOST_10_SyncCell(unsafe {  4096
    })
}

/// The static, initialised exactly once.
pub static SHAPE_GHOST_10: std::sync::OnceLock<SHAPE_GHOST_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_10_get() -> &'static i32 {
    &SHAPE_GHOST_10.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SHAPE_GHOST_10_get_mut() -> &'static mut i32 {
    let cell = SHAPE_GHOST_10.get_or_init(|| unsafe { __static_init_SHAPE_GHOST_10() });
    &mut (*(cell as *const SHAPE_GHOST_10_SyncCell<i32> as *mut SHAPE_GHOST_10_SyncCell<i32>)).0
}
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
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
pub const VoxType_VOX_DEAD_GDI: VoxType = 7;
pub const VoxType_VOX_DEAD_NOD: VoxType = 8;
pub const VoxType_VOX_DEAD_CIV: VoxType = 9;
pub const VoxType_VOX_NO_CASH: VoxType = 10;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 11;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 12;
pub const VoxType_VOX_CANCELED: VoxType = 13;
pub const VoxType_VOX_BUILDING: VoxType = 14;
pub const VoxType_VOX_LOW_POWER: VoxType = 15;
pub const VoxType_VOX_NO_POWER: VoxType = 16;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 17;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 18;
pub const VoxType_VOX_INCOMING_MISSILE: VoxType = 19;
pub const VoxType_VOX_ENEMY_PLANES: VoxType = 20;
pub const VoxType_VOX_INCOMING_NUKE: VoxType = 21;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 22;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 23;
pub const VoxType_VOX_NOD_CAPTURED: VoxType = 24;
pub const VoxType_VOX_GDI_CAPTURED: VoxType = 25;
pub const VoxType_VOX_ION_CHARGING: VoxType = 26;
pub const VoxType_VOX_ION_READY: VoxType = 27;
pub const VoxType_VOX_NUKE_AVAILABLE: VoxType = 28;
pub const VoxType_VOX_NUKE_LAUNCHED: VoxType = 29;
pub const VoxType_VOX_UNIT_LOST: VoxType = 30;
pub const VoxType_VOX_STRUCTURE_LOST: VoxType = 31;
pub const VoxType_VOX_NEED_HARVESTER: VoxType = 32;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 33;
pub const VoxType_VOX_AIRSTRIKE_READY: VoxType = 34;
pub const VoxType_VOX_NOT_READY: VoxType = 35;
pub const VoxType_VOX_TRANSPORT_SIGHTED: VoxType = 36;
pub const VoxType_VOX_TRANSPORT_LOADED: VoxType = 37;
pub const VoxType_VOX_PREPARE: VoxType = 38;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 39;
pub const VoxType_VOX_SUSPENDED: VoxType = 40;
pub const VoxType_VOX_REPAIRING: VoxType = 41;
pub const VoxType_VOX_ENEMY_STRUCTURE: VoxType = 42;
pub const VoxType_VOX_GDI_STRUCTURE: VoxType = 43;
pub const VoxType_VOX_NOD_STRUCTURE: VoxType = 44;
pub const VoxType_VOX_ENEMY_UNIT: VoxType = 45;
pub const VoxType_VOX_COUNT: VoxType = 46;
pub const VoxType_VOX_FIRST: VoxType = 0;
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
pub struct TheaterDataType {
    pub Name: *const c_char,
    pub Dir: *const c_char,
    pub Suffix: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCFileClass {}
impl CCFileClass {
pub unsafe fn construct(this: *mut Self, mut name: *const c_char) {}
pub unsafe fn Write(this: *mut Self, mut buf: *const c_void, mut len: i32) -> bool {
        return (true);
    }
pub unsafe fn Read(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> bool {
        return (true);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub IsWall: bool,
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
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
        (*Stub_Gadget_Zap_Count_29_get_mut()).postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        (*Stub_Gadget_Flag_Redraw_Count_30_get_mut())
            .postfix_inc();
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*StubScheme_157_get_mut())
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
        (*Stub_Control_Action_Count_31_get_mut())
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
        (*Stub_Shape_Draw_Count_32_get_mut()).postfix_inc();
        (*Stub_Shape_Last_Data_33_get_mut()) =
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
        if ((*StubBuilderPresent_155_get_mut()) != 0) {
            return (&raw mut (*StubBuilder_154_get_mut())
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
    pub SuperWeapon: [SuperWeaponStubClass; 4],
    pub IonCannon: SuperWeaponStubClass,
    pub NukeStrike: SuperWeaponStubClass,
    pub AirStrike: SuperWeaponStubClass,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub BuildingFactory: i32,
    pub AircraftFactory: i32,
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
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return ((*this).Width);
    }
pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return ((*this).Height);
    }
pub unsafe fn Lock(this: *mut Self) -> bool {
        (*LockCount_145_get_mut()).postfix_inc();
        return ((*LockResult_147_get_mut()) != (0));
    }
pub unsafe fn Unlock(this: *mut Self) {
        (*UnlockCount_146_get_mut()).postfix_inc();
    }
pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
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
        (*PowerOneTimeCount_85_get_mut()).postfix_inc();
    }
pub unsafe fn Init_Clear(&mut self) {
        (*PowerInitClearCount_86_get_mut()).postfix_inc();
    }
pub unsafe fn Init_IO(&mut self) {
        (*PowerInitIOCount_87_get_mut()).postfix_inc();
    }
pub unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (*PowerInitTheaterLast_89_get_mut()) =
            (theater as i32);
        (*PowerInitTheaterCount_88_get_mut()).postfix_inc();
    }
pub unsafe fn Draw_It(&mut self, complete: bool) {
        (*PowerDrawItLast_91_get_mut()) =
            if complete { 1 } else { 0 };
        (*PowerDrawItCount_90_get_mut()).postfix_inc();
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, mut y: i32) {
        (*PowerAICount_92_get_mut()).postfix_inc();
    }
pub unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        (*PowerRefreshCount_93_get_mut()).postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        (*FlagRedrawLast_95_get_mut()) =
            if complete { 1 } else { 0 };
        (*FlagRedrawCount_94_get_mut()).postfix_inc();
    }
pub unsafe fn Add_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*AddButtonLast_97_get_mut()) = ((gadget) as u32);
        (*AddButtonCount_96_get_mut()).postfix_inc();
    }
pub unsafe fn Remove_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*RemoveButtonLast_99_get_mut()) = ((gadget) as u32);
        (*RemoveButtonCount_98_get_mut()).postfix_inc();
    }
pub unsafe fn Set_View_Dimensions(&mut self, x: i32, mut y: i32, width: i32, height: i32) {
        (*ViewDimsLastX_101_get_mut()) = x;
        (*ViewDimsLastY_102_get_mut()) = y;
        (*ViewDimsLastW_103_get_mut()) = width;
        (*ViewDimsLastH_104_get_mut()) = height;
        (*ViewDimsCount_100_get_mut()).postfix_inc();
    }
pub unsafe fn Help_Text_14(&mut self, text: i32, x: i32, mut y: i32, color: i32, try_you: bool) {
        (*HelpTextLastText_106_get_mut()) = text;
        (*HelpTextLastX_107_get_mut()) = x;
        (*HelpTextLastY_108_get_mut()) = y;
        (*HelpTextLastColor_109_get_mut()) = color;
        (*HelpTextLastTry_110_get_mut()) =
            if try_you { 1 } else { 0 };
        (*HelpTextCount_105_get_mut()).postfix_inc();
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
        (*HelpTextLastStrSum_111_get_mut()) = sum;
        (*HelpTextLastStrLen_112_get_mut()) = len;
        (*HelpTextLastText_106_get_mut()) = -77_i32;
        (*HelpTextLastX_107_get_mut()) = x;
        (*HelpTextLastY_108_get_mut()) = y;
        (*HelpTextLastColor_109_get_mut()) = color;
        (*HelpTextLastTry_110_get_mut()) =
            if try_you { 1 } else { 0 };
        (*HelpTextCount_105_get_mut()).postfix_inc();
    }
pub unsafe fn Repair_Mode_Control(this: *mut Self, mut control: i32) {
        (*RepairModeLast_114_get_mut()) = control;
        (*RepairModeCount_113_get_mut()).postfix_inc();
    }
pub unsafe fn Sell_Mode_Control(this: *mut Self, mut control: i32) {
        (*SellModeLast_116_get_mut()) = control;
        (*SellModeCount_115_get_mut()).postfix_inc();
    }
pub unsafe fn Is_Zoomable(this: *mut Self) -> bool {
        return ((*IsZoomableFlag_84_get_mut()) != (0));
    }
unsafe fn Help_Text_16(
        &mut self,
        text: *const c_char,
        x: i32,
        mut y: i32,
        color: i32,
        try_you: bool,
        cost: i32,
    ) {
        (*SetCostLast_121_get_mut()) = cost;
        (*SetCostCount_120_get_mut()).postfix_inc();
        (unsafe { self.Help_Text_15(text, x, y, color, try_you) });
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
pub type SidebarClass_SideBarClassEnums = u32;
pub const SidebarClass_SideBarClassEnums_BUTTON_ACTIVATOR: SidebarClass_SideBarClassEnums = 100;
pub const SidebarClass_SideBarClassEnums_SIDEBARWIDTH: SidebarClass_SideBarClassEnums = 80;
pub const SidebarClass_SideBarClassEnums_COLUMNS: SidebarClass_SideBarClassEnums = 2;
pub type SidebarClass_StripClass_SideBarGeneralEnums = u32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP:
    SidebarClass_StripClass_SideBarGeneralEnums = 200;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN:
    SidebarClass_StripClass_SideBarGeneralEnums = 210;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT:
    SidebarClass_StripClass_SideBarGeneralEnums = 220;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES:
    SidebarClass_StripClass_SideBarGeneralEnums = 30;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 24;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 35;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE:
    SidebarClass_StripClass_SideBarGeneralEnums = 4;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE:
    SidebarClass_StripClass_SideBarGeneralEnums = 8;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SPACING_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 4;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 2;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 18;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 16;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 12;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass_StripClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub Factory: i32,
    pub BuildableViaCapture: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SidebarClass_StripClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
    pub ObjectWidth: i32,
    pub ObjectHeight: i32,
    pub StripWidth: i32,
    pub LeftEdgeOffset: i32,
    pub ButtonSpacingOffset: i32,
    pub X: i32,
    pub Y: i32,
    pub ID: i32,
    /// Packed bitfields: IsToRedraw bits 0..1, IsBuilding bits 1..2, IsScrollingDown bits 2..3, IsScrolling bits 3..4.
    pub Bits: u32,
    pub Flasher: i32,
    pub TopIndex: i32,
    pub Scroller: i32,
    pub Slid: i32,
    pub BuildableCount: i32,
    pub Buildables: [SidebarClass_StripClass_BuildType; 30],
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

    pub SideX: i32,
    pub SideY: i32,
    pub SideBarWidth: i32,
    pub SideWidth: i32,
    pub SideHeight: i32,
    pub TopHeight: i32,
    pub MaxVisible: i32,
    pub ButtonOneWidth: i32,
    pub ButtonTwoWidth: i32,
    pub ButtonThreeWidth: i32,
    pub ButtonHeight: i32,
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
    pub SideX: i32,
    pub SideY: i32,
    pub SideBarWidth: i32,
    pub SideWidth: i32,
    pub SideHeight: i32,
    pub TopHeight: i32,
    pub MaxVisible: i32,
    pub ButtonOneWidth: i32,
    pub ButtonTwoWidth: i32,
    pub ButtonThreeWidth: i32,
    pub ButtonHeight: i32,
    pub Column: [SidebarClass_StripClass; 2],
    pub IsSidebarActive: u32,
    pub IsToRedraw: u32,
    pub IsRepairActive: u32,
    pub IsUpgradeActive: u32,
    pub IsDemolishActive: u32,
    pub RadY: i32,
    pub RadHeight: i32,
    pub TabHeight: i32,
    pub RadarButton: ShapeButtonClass,
    pub PowerButton: ShapeButtonClass,
    pub FadingLight: *const c_void,
    pub IsTargettingMode: i32,
    pub PendingObjectPtr: *mut TechnoClass,
    pub PendingObject: i32,
    pub PendingHouse: HousesType,
}
impl DisplayStubClass {
pub unsafe fn Get_Tab_Height(this: *const Self) -> i32 {
        return ((*this).TabHeight);
    }
pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut mouse: MouseType, mut hide: bool) {
        (*OverrideMouseLast_118_get_mut()) = (mouse as i32);
        (*OverrideMouseLastHide_119_get_mut()) =
            if hide { 1 } else { 0 };
        (*OverrideMouseCount_117_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {
        (*SetCursorLast_123_get_mut()) = shape;
        (*SetCursorCount_122_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Cost(this: *mut Self, mut cost: i32) {
        (*SetCostLast_121_get_mut()) = cost;
        (*SetCostCount_120_get_mut()).postfix_inc();
    }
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
struct Debug_Map_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_11_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_11_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_11() -> Debug_Map_11_SyncCell<bool> {
    Debug_Map_11_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_11: std::sync::OnceLock<Debug_Map_11_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_11_get() -> &'static bool {
    &Debug_Map_11.get_or_init(|| unsafe { __static_init_Debug_Map_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_11_get_mut() -> &'static mut bool {
    let cell = Debug_Map_11.get_or_init(|| unsafe { __static_init_Debug_Map_11() });
    &mut (*(cell as *const Debug_Map_11_SyncCell<bool> as *mut Debug_Map_11_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_12_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_12_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_12_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_12() -> ScenarioInit_12_SyncCell<bool> {
    ScenarioInit_12_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_12: std::sync::OnceLock<ScenarioInit_12_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_12_get() -> &'static bool {
    &ScenarioInit_12.get_or_init(|| unsafe { __static_init_ScenarioInit_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_12_get_mut() -> &'static mut bool {
    let cell = ScenarioInit_12.get_or_init(|| unsafe { __static_init_ScenarioInit_12() });
    &mut (*(cell as *const ScenarioInit_12_SyncCell<bool> as *mut ScenarioInit_12_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_13_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_13_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_13_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_13() -> RunningAsDLL_13_SyncCell<bool> {
    RunningAsDLL_13_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_13: std::sync::OnceLock<RunningAsDLL_13_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_13_get() -> &'static bool {
    &RunningAsDLL_13.get_or_init(|| unsafe { __static_init_RunningAsDLL_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_13_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_13.get_or_init(|| unsafe { __static_init_RunningAsDLL_13() });
    &mut (*(cell as *const RunningAsDLL_13_SyncCell<bool> as *mut RunningAsDLL_13_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarRedraws_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarRedraws_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarRedraws_14_SyncCell<T> {}
unsafe impl<T> Send for SidebarRedraws_14_SyncCell<T> {}

unsafe fn __static_init_SidebarRedraws_14() -> SidebarRedraws_14_SyncCell<i32> {
    SidebarRedraws_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SidebarRedraws_14: std::sync::OnceLock<SidebarRedraws_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarRedraws_14_get() -> &'static i32 {
    &SidebarRedraws_14.get_or_init(|| unsafe { __static_init_SidebarRedraws_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarRedraws_14_get_mut() -> &'static mut i32 {
    let cell = SidebarRedraws_14.get_or_init(|| unsafe { __static_init_SidebarRedraws_14() });
    &mut (*(cell as *const SidebarRedraws_14_SyncCell<i32> as *mut SidebarRedraws_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_15_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_15_SyncCell<T> {}
unsafe impl<T> Send for WindowList_15_SyncCell<T> {}

unsafe fn __static_init_WindowList_15() -> WindowList_15_SyncCell<[[i32; 9]; 9]> {
    WindowList_15_SyncCell(unsafe {  [[0_i32; 9]; 9]
    })
}

/// The static, initialised exactly once.
pub static WindowList_15: std::sync::OnceLock<WindowList_15_SyncCell<[[i32; 9]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_15_get() -> &'static [[i32; 9]; 9] {
    &WindowList_15.get_or_init(|| unsafe { __static_init_WindowList_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_15_get_mut() -> &'static mut [[i32; 9]; 9] {
    let cell = WindowList_15.get_or_init(|| unsafe { __static_init_WindowList_15() });
    &mut (*(cell as *const WindowList_15_SyncCell<[[i32; 9]; 9]> as *mut WindowList_15_SyncCell<[[i32; 9]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_16_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_16_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_16_SyncCell<T> {}

unsafe fn __static_init_LastTheater_16() -> LastTheater_16_SyncCell<TheaterType> {
    LastTheater_16_SyncCell(unsafe {  TheaterType_THEATER_NONE
    })
}

/// The static, initialised exactly once.
pub static LastTheater_16: std::sync::OnceLock<LastTheater_16_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_16_get() -> &'static TheaterType {
    &LastTheater_16.get_or_init(|| unsafe { __static_init_LastTheater_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_16_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_16.get_or_init(|| unsafe { __static_init_LastTheater_16() });
    &mut (*(cell as *const LastTheater_16_SyncCell<TheaterType> as *mut LastTheater_16_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TacticalCoord_17_SyncCell<T>(T);
impl<T> std::ops::Deref for TacticalCoord_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TacticalCoord_17_SyncCell<T> {}
unsafe impl<T> Send for TacticalCoord_17_SyncCell<T> {}

unsafe fn __static_init_TacticalCoord_17() -> TacticalCoord_17_SyncCell<i32> {
    TacticalCoord_17_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TacticalCoord_17: std::sync::OnceLock<TacticalCoord_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TacticalCoord_17_get() -> &'static i32 {
    &TacticalCoord_17.get_or_init(|| unsafe { __static_init_TacticalCoord_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TacticalCoord_17_get_mut() -> &'static mut i32 {
    let cell = TacticalCoord_17.get_or_init(|| unsafe { __static_init_TacticalCoord_17() });
    &mut (*(cell as *const TacticalCoord_17_SyncCell<i32> as *mut TacticalCoord_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialWeaponFile_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialWeaponFile_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialWeaponFile_18_SyncCell<T> {}
unsafe impl<T> Send for SpecialWeaponFile_18_SyncCell<T> {}

unsafe fn __static_init_SpecialWeaponFile_18() -> SpecialWeaponFile_18_SyncCell<[*const c_char; 4]> {
    SpecialWeaponFile_18_SyncCell(unsafe {
        [
            c"ION".as_ptr(),
            c"ATOM".as_ptr(),
            c"BOMB".as_ptr(),
            c"".as_ptr(),
        ]

    })
}

/// The static, initialised exactly once.
pub static SpecialWeaponFile_18: std::sync::OnceLock<SpecialWeaponFile_18_SyncCell<[*const c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponFile_18_get() -> &'static [*const c_char; 4] {
    &SpecialWeaponFile_18.get_or_init(|| unsafe { __static_init_SpecialWeaponFile_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponFile_18_get_mut() -> &'static mut [*const c_char; 4] {
    let cell = SpecialWeaponFile_18.get_or_init(|| unsafe { __static_init_SpecialWeaponFile_18() });
    &mut (*(cell as *const SpecialWeaponFile_18_SyncCell<[*const c_char; 4]> as *mut SpecialWeaponFile_18_SyncCell<[*const c_char; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_28_SyncCell<T> {}
unsafe impl<T> Send for Session_28_SyncCell<T> {}

unsafe fn __static_init_Session_28() -> Session_28_SyncCell<SessionStub> {
    Session_28_SyncCell(unsafe {  SessionStub { Type: 0, Play: 0 }
    })
}

/// The static, initialised exactly once.
pub static Session_28: std::sync::OnceLock<Session_28_SyncCell<SessionStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_28_get() -> &'static SessionStub {
    &Session_28.get_or_init(|| unsafe { __static_init_Session_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_28_get_mut() -> &'static mut SessionStub {
    let cell = Session_28.get_or_init(|| unsafe { __static_init_Session_28() });
    &mut (*(cell as *const Session_28_SyncCell<SessionStub> as *mut Session_28_SyncCell<SessionStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_19_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_19_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_19_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_19() -> PlayerPtr_19_SyncCell<*mut HouseClass> {
    PlayerPtr_19_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_19: std::sync::OnceLock<PlayerPtr_19_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_19_get() -> &'static *mut HouseClass {
    &PlayerPtr_19.get_or_init(|| unsafe { __static_init_PlayerPtr_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_19_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_19.get_or_init(|| unsafe { __static_init_PlayerPtr_19() });
    &mut (*(cell as *const PlayerPtr_19_SyncCell<*mut HouseClass> as *mut PlayerPtr_19_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowWidth_20_SyncCell<T>(T);
impl<T> std::ops::Deref for PowWidth_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowWidth_20_SyncCell<T> {}
unsafe impl<T> Send for PowWidth_20_SyncCell<T> {}

unsafe fn __static_init_PowWidth_20() -> PowWidth_20_SyncCell<i32> {
    PowWidth_20_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowWidth_20: std::sync::OnceLock<PowWidth_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowWidth_20_get() -> &'static i32 {
    &PowWidth_20.get_or_init(|| unsafe { __static_init_PowWidth_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowWidth_20_get_mut() -> &'static mut i32 {
    let cell = PowWidth_20.get_or_init(|| unsafe { __static_init_PowWidth_20() });
    &mut (*(cell as *const PowWidth_20_SyncCell<i32> as *mut PowWidth_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_21_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_21_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_21_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_21() -> GameToPlay_21_SyncCell<GameType> {
    GameToPlay_21_SyncCell(unsafe {  GameType_GAME_NORMAL
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_21: std::sync::OnceLock<GameToPlay_21_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_21_get() -> &'static GameType {
    &GameToPlay_21.get_or_init(|| unsafe { __static_init_GameToPlay_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_21_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_21.get_or_init(|| unsafe { __static_init_GameToPlay_21() });
    &mut (*(cell as *const GameToPlay_21_SyncCell<GameType> as *mut GameToPlay_21_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlaybackGame_22_SyncCell<T>(T);
impl<T> std::ops::Deref for PlaybackGame_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlaybackGame_22_SyncCell<T> {}
unsafe impl<T> Send for PlaybackGame_22_SyncCell<T> {}

unsafe fn __static_init_PlaybackGame_22() -> PlaybackGame_22_SyncCell<i32> {
    PlaybackGame_22_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlaybackGame_22: std::sync::OnceLock<PlaybackGame_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlaybackGame_22_get() -> &'static i32 {
    &PlaybackGame_22.get_or_init(|| unsafe { __static_init_PlaybackGame_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlaybackGame_22_get_mut() -> &'static mut i32 {
    let cell = PlaybackGame_22.get_or_init(|| unsafe { __static_init_PlaybackGame_22() });
    &mut (*(cell as *const PlaybackGame_22_SyncCell<i32> as *mut PlaybackGame_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Font6Ptr_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Font6Ptr_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Font6Ptr_23_SyncCell<T> {}
unsafe impl<T> Send for Font6Ptr_23_SyncCell<T> {}

unsafe fn __static_init_Font6Ptr_23() -> Font6Ptr_23_SyncCell<*const c_void> {
    Font6Ptr_23_SyncCell(unsafe {  (15728640_u32 as *const c_void)
    })
}

/// The static, initialised exactly once.
pub static Font6Ptr_23: std::sync::OnceLock<Font6Ptr_23_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_23_get() -> &'static *const c_void {
    &Font6Ptr_23.get_or_init(|| unsafe { __static_init_Font6Ptr_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Font6Ptr_23_get_mut() -> &'static mut *const c_void {
    let cell = Font6Ptr_23.get_or_init(|| unsafe { __static_init_Font6Ptr_23() });
    &mut (*(cell as *const Font6Ptr_23_SyncCell<*const c_void> as *mut Font6Ptr_23_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontXSpacing_24_SyncCell<T>(T);
impl<T> std::ops::Deref for FontXSpacing_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontXSpacing_24_SyncCell<T> {}
unsafe impl<T> Send for FontXSpacing_24_SyncCell<T> {}

unsafe fn __static_init_FontXSpacing_24() -> FontXSpacing_24_SyncCell<i32> {
    FontXSpacing_24_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FontXSpacing_24: std::sync::OnceLock<FontXSpacing_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_24_get() -> &'static i32 {
    &FontXSpacing_24.get_or_init(|| unsafe { __static_init_FontXSpacing_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontXSpacing_24_get_mut() -> &'static mut i32 {
    let cell = FontXSpacing_24.get_or_init(|| unsafe { __static_init_FontXSpacing_24() });
    &mut (*(cell as *const FontXSpacing_24_SyncCell<i32> as *mut FontXSpacing_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_25_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_25_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_25_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_25() -> IsTheaterShape_25_SyncCell<bool> {
    IsTheaterShape_25_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_25: std::sync::OnceLock<IsTheaterShape_25_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_25_get() -> &'static bool {
    &IsTheaterShape_25.get_or_init(|| unsafe { __static_init_IsTheaterShape_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_25_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_25.get_or_init(|| unsafe { __static_init_IsTheaterShape_25() });
    &mut (*(cell as *const IsTheaterShape_25_SyncCell<bool> as *mut IsTheaterShape_25_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_26_SyncCell<T> {}
unsafe impl<T> Send for Theaters_26_SyncCell<T> {}

unsafe fn __static_init_Theaters_26() -> Theaters_26_SyncCell<[TheaterDataType; 4]> {
    Theaters_26_SyncCell(unsafe {
        [
            TheaterDataType {
                Name: c"DESERT".as_ptr(),
                Dir: c"DESERT".as_ptr(),
                Suffix: c"DES".as_ptr(),
            },
            TheaterDataType {
                Name: c"JUNGLE".as_ptr(),
                Dir: c"JUNGLE".as_ptr(),
                Suffix: c"JUN".as_ptr(),
            },
            TheaterDataType {
                Name: c"TEMPERATE".as_ptr(),
                Dir: c"TEMPERAT".as_ptr(),
                Suffix: c"TEM".as_ptr(),
            },
            TheaterDataType {
                Name: c"WINTER".as_ptr(),
                Dir: c"WINTER".as_ptr(),
                Suffix: c"WIN".as_ptr(),
            },
        ]

    })
}

/// The static, initialised exactly once.
pub static Theaters_26: std::sync::OnceLock<Theaters_26_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_26_get() -> &'static [TheaterDataType; 4] {
    &Theaters_26.get_or_init(|| unsafe { __static_init_Theaters_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_26_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_26.get_or_init(|| unsafe { __static_init_Theaters_26() });
    &mut (*(cell as *const Theaters_26_SyncCell<[TheaterDataType; 4]> as *mut Theaters_26_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubResolutionFactor_56_SyncCell<T>(T);
impl<T> std::ops::Deref for StubResolutionFactor_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubResolutionFactor_56_SyncCell<T> {}
unsafe impl<T> Send for StubResolutionFactor_56_SyncCell<T> {}

unsafe fn __static_init_StubResolutionFactor_56() -> StubResolutionFactor_56_SyncCell<i32> {
    StubResolutionFactor_56_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubResolutionFactor_56: std::sync::OnceLock<StubResolutionFactor_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubResolutionFactor_56_get() -> &'static i32 {
    &StubResolutionFactor_56.get_or_init(|| unsafe { __static_init_StubResolutionFactor_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubResolutionFactor_56_get_mut() -> &'static mut i32 {
    let cell = StubResolutionFactor_56.get_or_init(|| unsafe { __static_init_StubResolutionFactor_56() });
    &mut (*(cell as *const StubResolutionFactor_56_SyncCell<i32> as *mut StubResolutionFactor_56_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubCurrentFont_57_SyncCell<T>(T);
impl<T> std::ops::Deref for StubCurrentFont_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubCurrentFont_57_SyncCell<T> {}
unsafe impl<T> Send for StubCurrentFont_57_SyncCell<T> {}

unsafe fn __static_init_StubCurrentFont_57() -> StubCurrentFont_57_SyncCell<*const c_void> {
    StubCurrentFont_57_SyncCell(unsafe {  (15728640_u32 as *const c_void)
    })
}

/// The static, initialised exactly once.
pub static StubCurrentFont_57: std::sync::OnceLock<StubCurrentFont_57_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubCurrentFont_57_get() -> &'static *const c_void {
    &StubCurrentFont_57.get_or_init(|| unsafe { __static_init_StubCurrentFont_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubCurrentFont_57_get_mut() -> &'static mut *const c_void {
    let cell = StubCurrentFont_57.get_or_init(|| unsafe { __static_init_StubCurrentFont_57() });
    &mut (*(cell as *const StubCurrentFont_57_SyncCell<*const c_void> as *mut StubCurrentFont_57_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuildingIsWall_58_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuildingIsWall_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuildingIsWall_58_SyncCell<T> {}
unsafe impl<T> Send for StubBuildingIsWall_58_SyncCell<T> {}

unsafe fn __static_init_StubBuildingIsWall_58() -> StubBuildingIsWall_58_SyncCell<i32> {
    StubBuildingIsWall_58_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubBuildingIsWall_58: std::sync::OnceLock<StubBuildingIsWall_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuildingIsWall_58_get() -> &'static i32 {
    &StubBuildingIsWall_58.get_or_init(|| unsafe { __static_init_StubBuildingIsWall_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuildingIsWall_58_get_mut() -> &'static mut i32 {
    let cell = StubBuildingIsWall_58.get_or_init(|| unsafe { __static_init_StubBuildingIsWall_58() });
    &mut (*(cell as *const StubBuildingIsWall_58_SyncCell<i32> as *mut StubBuildingIsWall_58_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFadingName_59_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFadingName_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFadingName_59_SyncCell<T> {}
unsafe impl<T> Send for StubFadingName_59_SyncCell<T> {}

unsafe fn __static_init_StubFadingName_59() -> StubFadingName_59_SyncCell<[c_char; 256]> {
    StubFadingName_59_SyncCell(unsafe {  [(0 as c_char); 256]
    })
}

/// The static, initialised exactly once.
pub static StubFadingName_59: std::sync::OnceLock<StubFadingName_59_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFadingName_59_get() -> &'static [c_char; 256] {
    &StubFadingName_59.get_or_init(|| unsafe { __static_init_StubFadingName_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFadingName_59_get_mut() -> &'static mut [c_char; 256] {
    let cell = StubFadingName_59.get_or_init(|| unsafe { __static_init_StubFadingName_59() });
    &mut (*(cell as *const StubFadingName_59_SyncCell<[c_char; 256]> as *mut StubFadingName_59_SyncCell<[c_char; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubHiresCounter_60_SyncCell<T>(T);
impl<T> std::ops::Deref for StubHiresCounter_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubHiresCounter_60_SyncCell<T> {}
unsafe impl<T> Send for StubHiresCounter_60_SyncCell<T> {}

unsafe fn __static_init_StubHiresCounter_60() -> StubHiresCounter_60_SyncCell<u32> {
    StubHiresCounter_60_SyncCell(unsafe {  1048576_u32
    })
}

/// The static, initialised exactly once.
pub static StubHiresCounter_60: std::sync::OnceLock<StubHiresCounter_60_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubHiresCounter_60_get() -> &'static u32 {
    &StubHiresCounter_60.get_or_init(|| unsafe { __static_init_StubHiresCounter_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubHiresCounter_60_get_mut() -> &'static mut u32 {
    let cell = StubHiresCounter_60.get_or_init(|| unsafe { __static_init_StubHiresCounter_60() });
    &mut (*(cell as *const StubHiresCounter_60_SyncCell<u32> as *mut StubHiresCounter_60_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubMixCounter_61_SyncCell<T>(T);
impl<T> std::ops::Deref for StubMixCounter_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubMixCounter_61_SyncCell<T> {}
unsafe impl<T> Send for StubMixCounter_61_SyncCell<T> {}

unsafe fn __static_init_StubMixCounter_61() -> StubMixCounter_61_SyncCell<u32> {
    StubMixCounter_61_SyncCell(unsafe {  2097152_u32
    })
}

/// The static, initialised exactly once.
pub static StubMixCounter_61: std::sync::OnceLock<StubMixCounter_61_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubMixCounter_61_get() -> &'static u32 {
    &StubMixCounter_61.get_or_init(|| unsafe { __static_init_StubMixCounter_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubMixCounter_61_get_mut() -> &'static mut u32 {
    let cell = StubMixCounter_61.get_or_init(|| unsafe { __static_init_StubMixCounter_61() });
    &mut (*(cell as *const StubMixCounter_61_SyncCell<u32> as *mut StubMixCounter_61_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialWeaponHelp_27_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialWeaponHelp_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialWeaponHelp_27_SyncCell<T> {}
unsafe impl<T> Send for SpecialWeaponHelp_27_SyncCell<T> {}

unsafe fn __static_init_SpecialWeaponHelp_27() -> SpecialWeaponHelp_27_SyncCell<[i32; 4]> {
    SpecialWeaponHelp_27_SyncCell(unsafe {  [0, 231, 232, 233]
    })
}

/// The static, initialised exactly once.
pub static SpecialWeaponHelp_27: std::sync::OnceLock<SpecialWeaponHelp_27_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponHelp_27_get() -> &'static [i32; 4] {
    &SpecialWeaponHelp_27.get_or_init(|| unsafe { __static_init_SpecialWeaponHelp_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialWeaponHelp_27_get_mut() -> &'static mut [i32; 4] {
    let cell = SpecialWeaponHelp_27.get_or_init(|| unsafe { __static_init_SpecialWeaponHelp_27() });
    &mut (*(cell as *const SpecialWeaponHelp_27_SyncCell<[i32; 4]> as *mut SpecialWeaponHelp_27_SyncCell<[i32; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakCount_62_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakCount_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakCount_62_SyncCell<T> {}
unsafe impl<T> Send for SpeakCount_62_SyncCell<T> {}

unsafe fn __static_init_SpeakCount_62() -> SpeakCount_62_SyncCell<i32> {
    SpeakCount_62_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SpeakCount_62: std::sync::OnceLock<SpeakCount_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakCount_62_get() -> &'static i32 {
    &SpeakCount_62.get_or_init(|| unsafe { __static_init_SpeakCount_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakCount_62_get_mut() -> &'static mut i32 {
    let cell = SpeakCount_62.get_or_init(|| unsafe { __static_init_SpeakCount_62() });
    &mut (*(cell as *const SpeakCount_62_SyncCell<i32> as *mut SpeakCount_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpeakLast_63_SyncCell<T>(T);
impl<T> std::ops::Deref for SpeakLast_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpeakLast_63_SyncCell<T> {}
unsafe impl<T> Send for SpeakLast_63_SyncCell<T> {}

unsafe fn __static_init_SpeakLast_63() -> SpeakLast_63_SyncCell<i32> {
    SpeakLast_63_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static SpeakLast_63: std::sync::OnceLock<SpeakLast_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpeakLast_63_get() -> &'static i32 {
    &SpeakLast_63.get_or_init(|| unsafe { __static_init_SpeakLast_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpeakLast_63_get_mut() -> &'static mut i32 {
    let cell = SpeakLast_63.get_or_init(|| unsafe { __static_init_SpeakLast_63() });
    &mut (*(cell as *const SpeakLast_63_SyncCell<i32> as *mut SpeakLast_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundCount_64_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundCount_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundCount_64_SyncCell<T> {}
unsafe impl<T> Send for SoundCount_64_SyncCell<T> {}

unsafe fn __static_init_SoundCount_64() -> SoundCount_64_SyncCell<i32> {
    SoundCount_64_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SoundCount_64: std::sync::OnceLock<SoundCount_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundCount_64_get() -> &'static i32 {
    &SoundCount_64.get_or_init(|| unsafe { __static_init_SoundCount_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundCount_64_get_mut() -> &'static mut i32 {
    let cell = SoundCount_64.get_or_init(|| unsafe { __static_init_SoundCount_64() });
    &mut (*(cell as *const SoundCount_64_SyncCell<i32> as *mut SoundCount_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SoundLast_65_SyncCell<T>(T);
impl<T> std::ops::Deref for SoundLast_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SoundLast_65_SyncCell<T> {}
unsafe impl<T> Send for SoundLast_65_SyncCell<T> {}

unsafe fn __static_init_SoundLast_65() -> SoundLast_65_SyncCell<i32> {
    SoundLast_65_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static SoundLast_65: std::sync::OnceLock<SoundLast_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SoundLast_65_get() -> &'static i32 {
    &SoundLast_65.get_or_init(|| unsafe { __static_init_SoundLast_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SoundLast_65_get_mut() -> &'static mut i32 {
    let cell = SoundLast_65.get_or_init(|| unsafe { __static_init_SoundLast_65() });
    &mut (*(cell as *const SoundLast_65_SyncCell<i32> as *mut SoundLast_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ManualPlaceCount_66_SyncCell<T>(T);
impl<T> std::ops::Deref for ManualPlaceCount_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ManualPlaceCount_66_SyncCell<T> {}
unsafe impl<T> Send for ManualPlaceCount_66_SyncCell<T> {}

unsafe fn __static_init_ManualPlaceCount_66() -> ManualPlaceCount_66_SyncCell<i32> {
    ManualPlaceCount_66_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ManualPlaceCount_66: std::sync::OnceLock<ManualPlaceCount_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ManualPlaceCount_66_get() -> &'static i32 {
    &ManualPlaceCount_66.get_or_init(|| unsafe { __static_init_ManualPlaceCount_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ManualPlaceCount_66_get_mut() -> &'static mut i32 {
    let cell = ManualPlaceCount_66.get_or_init(|| unsafe { __static_init_ManualPlaceCount_66() });
    &mut (*(cell as *const ManualPlaceCount_66_SyncCell<i32> as *mut ManualPlaceCount_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDefaultMouseCount_67_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDefaultMouseCount_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDefaultMouseCount_67_SyncCell<T> {}
unsafe impl<T> Send for SetDefaultMouseCount_67_SyncCell<T> {}

unsafe fn __static_init_SetDefaultMouseCount_67() -> SetDefaultMouseCount_67_SyncCell<i32> {
    SetDefaultMouseCount_67_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetDefaultMouseCount_67: std::sync::OnceLock<SetDefaultMouseCount_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseCount_67_get() -> &'static i32 {
    &SetDefaultMouseCount_67.get_or_init(|| unsafe { __static_init_SetDefaultMouseCount_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseCount_67_get_mut() -> &'static mut i32 {
    let cell = SetDefaultMouseCount_67.get_or_init(|| unsafe { __static_init_SetDefaultMouseCount_67() });
    &mut (*(cell as *const SetDefaultMouseCount_67_SyncCell<i32> as *mut SetDefaultMouseCount_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDefaultMouseLast_68_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDefaultMouseLast_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDefaultMouseLast_68_SyncCell<T> {}
unsafe impl<T> Send for SetDefaultMouseLast_68_SyncCell<T> {}

unsafe fn __static_init_SetDefaultMouseLast_68() -> SetDefaultMouseLast_68_SyncCell<i32> {
    SetDefaultMouseLast_68_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static SetDefaultMouseLast_68: std::sync::OnceLock<SetDefaultMouseLast_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLast_68_get() -> &'static i32 {
    &SetDefaultMouseLast_68.get_or_init(|| unsafe { __static_init_SetDefaultMouseLast_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLast_68_get_mut() -> &'static mut i32 {
    let cell = SetDefaultMouseLast_68.get_or_init(|| unsafe { __static_init_SetDefaultMouseLast_68() });
    &mut (*(cell as *const SetDefaultMouseLast_68_SyncCell<i32> as *mut SetDefaultMouseLast_68_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDefaultMouseLastHide_69_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDefaultMouseLastHide_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDefaultMouseLastHide_69_SyncCell<T> {}
unsafe impl<T> Send for SetDefaultMouseLastHide_69_SyncCell<T> {}

unsafe fn __static_init_SetDefaultMouseLastHide_69() -> SetDefaultMouseLastHide_69_SyncCell<i32> {
    SetDefaultMouseLastHide_69_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetDefaultMouseLastHide_69: std::sync::OnceLock<SetDefaultMouseLastHide_69_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLastHide_69_get() -> &'static i32 {
    &SetDefaultMouseLastHide_69.get_or_init(|| unsafe { __static_init_SetDefaultMouseLastHide_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDefaultMouseLastHide_69_get_mut() -> &'static mut i32 {
    let cell = SetDefaultMouseLastHide_69.get_or_init(|| unsafe { __static_init_SetDefaultMouseLastHide_69() });
    &mut (*(cell as *const SetDefaultMouseLastHide_69_SyncCell<i32> as *mut SetDefaultMouseLastHide_69_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnselectAllCount_70_SyncCell<T>(T);
impl<T> std::ops::Deref for UnselectAllCount_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnselectAllCount_70_SyncCell<T> {}
unsafe impl<T> Send for UnselectAllCount_70_SyncCell<T> {}

unsafe fn __static_init_UnselectAllCount_70() -> UnselectAllCount_70_SyncCell<i32> {
    UnselectAllCount_70_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnselectAllCount_70: std::sync::OnceLock<UnselectAllCount_70_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnselectAllCount_70_get() -> &'static i32 {
    &UnselectAllCount_70.get_or_init(|| unsafe { __static_init_UnselectAllCount_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnselectAllCount_70_get_mut() -> &'static mut i32 {
    let cell = UnselectAllCount_70.get_or_init(|| unsafe { __static_init_UnselectAllCount_70() });
    &mut (*(cell as *const UnselectAllCount_70_SyncCell<i32> as *mut UnselectAllCount_70_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CoordCellCount_71_SyncCell<T>(T);
impl<T> std::ops::Deref for CoordCellCount_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CoordCellCount_71_SyncCell<T> {}
unsafe impl<T> Send for CoordCellCount_71_SyncCell<T> {}

unsafe fn __static_init_CoordCellCount_71() -> CoordCellCount_71_SyncCell<i32> {
    CoordCellCount_71_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CoordCellCount_71: std::sync::OnceLock<CoordCellCount_71_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CoordCellCount_71_get() -> &'static i32 {
    &CoordCellCount_71.get_or_init(|| unsafe { __static_init_CoordCellCount_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CoordCellCount_71_get_mut() -> &'static mut i32 {
    let cell = CoordCellCount_71.get_or_init(|| unsafe { __static_init_CoordCellCount_71() });
    &mut (*(cell as *const CoordCellCount_71_SyncCell<i32> as *mut CoordCellCount_71_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CoordCellLast_72_SyncCell<T>(T);
impl<T> std::ops::Deref for CoordCellLast_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CoordCellLast_72_SyncCell<T> {}
unsafe impl<T> Send for CoordCellLast_72_SyncCell<T> {}

unsafe fn __static_init_CoordCellLast_72() -> CoordCellLast_72_SyncCell<i32> {
    CoordCellLast_72_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CoordCellLast_72: std::sync::OnceLock<CoordCellLast_72_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CoordCellLast_72_get() -> &'static i32 {
    &CoordCellLast_72.get_or_init(|| unsafe { __static_init_CoordCellLast_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CoordCellLast_72_get_mut() -> &'static mut i32 {
    let cell = CoordCellLast_72.get_or_init(|| unsafe { __static_init_CoordCellLast_72() });
    &mut (*(cell as *const CoordCellLast_72_SyncCell<i32> as *mut CoordCellLast_72_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ZoomedFlag_73_SyncCell<T>(T);
impl<T> std::ops::Deref for ZoomedFlag_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ZoomedFlag_73_SyncCell<T> {}
unsafe impl<T> Send for ZoomedFlag_73_SyncCell<T> {}

unsafe fn __static_init_ZoomedFlag_73() -> ZoomedFlag_73_SyncCell<i32> {
    ZoomedFlag_73_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ZoomedFlag_73: std::sync::OnceLock<ZoomedFlag_73_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ZoomedFlag_73_get() -> &'static i32 {
    &ZoomedFlag_73.get_or_init(|| unsafe { __static_init_ZoomedFlag_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ZoomedFlag_73_get_mut() -> &'static mut i32 {
    let cell = ZoomedFlag_73.get_or_init(|| unsafe { __static_init_ZoomedFlag_73() });
    &mut (*(cell as *const ZoomedFlag_73_SyncCell<i32> as *mut ZoomedFlag_73_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpyNextFlag_74_SyncCell<T>(T);
impl<T> std::ops::Deref for SpyNextFlag_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpyNextFlag_74_SyncCell<T> {}
unsafe impl<T> Send for SpyNextFlag_74_SyncCell<T> {}

unsafe fn __static_init_SpyNextFlag_74() -> SpyNextFlag_74_SyncCell<i32> {
    SpyNextFlag_74_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SpyNextFlag_74: std::sync::OnceLock<SpyNextFlag_74_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpyNextFlag_74_get() -> &'static i32 {
    &SpyNextFlag_74.get_or_init(|| unsafe { __static_init_SpyNextFlag_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpyNextFlag_74_get_mut() -> &'static mut i32 {
    let cell = SpyNextFlag_74.get_or_init(|| unsafe { __static_init_SpyNextFlag_74() });
    &mut (*(cell as *const SpyNextFlag_74_SyncCell<i32> as *mut SpyNextFlag_74_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpyingFlag_75_SyncCell<T>(T);
impl<T> std::ops::Deref for SpyingFlag_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpyingFlag_75_SyncCell<T> {}
unsafe impl<T> Send for SpyingFlag_75_SyncCell<T> {}

unsafe fn __static_init_SpyingFlag_75() -> SpyingFlag_75_SyncCell<i32> {
    SpyingFlag_75_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SpyingFlag_75: std::sync::OnceLock<SpyingFlag_75_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpyingFlag_75_get() -> &'static i32 {
    &SpyingFlag_75.get_or_init(|| unsafe { __static_init_SpyingFlag_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpyingFlag_75_get_mut() -> &'static mut i32 {
    let cell = SpyingFlag_75.get_or_init(|| unsafe { __static_init_SpyingFlag_75() });
    &mut (*(cell as *const SpyingFlag_75_SyncCell<i32> as *mut SpyingFlag_75_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerNamesFlag_76_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerNamesFlag_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerNamesFlag_76_SyncCell<T> {}
unsafe impl<T> Send for PlayerNamesFlag_76_SyncCell<T> {}

unsafe fn __static_init_PlayerNamesFlag_76() -> PlayerNamesFlag_76_SyncCell<i32> {
    PlayerNamesFlag_76_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlayerNamesFlag_76: std::sync::OnceLock<PlayerNamesFlag_76_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesFlag_76_get() -> &'static i32 {
    &PlayerNamesFlag_76.get_or_init(|| unsafe { __static_init_PlayerNamesFlag_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesFlag_76_get_mut() -> &'static mut i32 {
    let cell = PlayerNamesFlag_76.get_or_init(|| unsafe { __static_init_PlayerNamesFlag_76() });
    &mut (*(cell as *const PlayerNamesFlag_76_SyncCell<i32> as *mut PlayerNamesFlag_76_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerNamesCount_77_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerNamesCount_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerNamesCount_77_SyncCell<T> {}
unsafe impl<T> Send for PlayerNamesCount_77_SyncCell<T> {}

unsafe fn __static_init_PlayerNamesCount_77() -> PlayerNamesCount_77_SyncCell<i32> {
    PlayerNamesCount_77_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlayerNamesCount_77: std::sync::OnceLock<PlayerNamesCount_77_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesCount_77_get() -> &'static i32 {
    &PlayerNamesCount_77.get_or_init(|| unsafe { __static_init_PlayerNamesCount_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesCount_77_get_mut() -> &'static mut i32 {
    let cell = PlayerNamesCount_77.get_or_init(|| unsafe { __static_init_PlayerNamesCount_77() });
    &mut (*(cell as *const PlayerNamesCount_77_SyncCell<i32> as *mut PlayerNamesCount_77_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerNamesLast_78_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerNamesLast_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerNamesLast_78_SyncCell<T> {}
unsafe impl<T> Send for PlayerNamesLast_78_SyncCell<T> {}

unsafe fn __static_init_PlayerNamesLast_78() -> PlayerNamesLast_78_SyncCell<i32> {
    PlayerNamesLast_78_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PlayerNamesLast_78: std::sync::OnceLock<PlayerNamesLast_78_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesLast_78_get() -> &'static i32 {
    &PlayerNamesLast_78.get_or_init(|| unsafe { __static_init_PlayerNamesLast_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerNamesLast_78_get_mut() -> &'static mut i32 {
    let cell = PlayerNamesLast_78.get_or_init(|| unsafe { __static_init_PlayerNamesLast_78() });
    &mut (*(cell as *const PlayerNamesLast_78_SyncCell<i32> as *mut PlayerNamesLast_78_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ZoomModeCount_79_SyncCell<T>(T);
impl<T> std::ops::Deref for ZoomModeCount_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ZoomModeCount_79_SyncCell<T> {}
unsafe impl<T> Send for ZoomModeCount_79_SyncCell<T> {}

unsafe fn __static_init_ZoomModeCount_79() -> ZoomModeCount_79_SyncCell<i32> {
    ZoomModeCount_79_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ZoomModeCount_79: std::sync::OnceLock<ZoomModeCount_79_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeCount_79_get() -> &'static i32 {
    &ZoomModeCount_79.get_or_init(|| unsafe { __static_init_ZoomModeCount_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeCount_79_get_mut() -> &'static mut i32 {
    let cell = ZoomModeCount_79.get_or_init(|| unsafe { __static_init_ZoomModeCount_79() });
    &mut (*(cell as *const ZoomModeCount_79_SyncCell<i32> as *mut ZoomModeCount_79_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ZoomModeLast_80_SyncCell<T>(T);
impl<T> std::ops::Deref for ZoomModeLast_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ZoomModeLast_80_SyncCell<T> {}
unsafe impl<T> Send for ZoomModeLast_80_SyncCell<T> {}

unsafe fn __static_init_ZoomModeLast_80() -> ZoomModeLast_80_SyncCell<i32> {
    ZoomModeLast_80_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ZoomModeLast_80: std::sync::OnceLock<ZoomModeLast_80_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeLast_80_get() -> &'static i32 {
    &ZoomModeLast_80.get_or_init(|| unsafe { __static_init_ZoomModeLast_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ZoomModeLast_80_get_mut() -> &'static mut i32 {
    let cell = ZoomModeLast_80.get_or_init(|| unsafe { __static_init_ZoomModeLast_80() });
    &mut (*(cell as *const ZoomModeLast_80_SyncCell<i32> as *mut ZoomModeLast_80_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BStartCount_81_SyncCell<T>(T);
impl<T> std::ops::Deref for BStartCount_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BStartCount_81_SyncCell<T> {}
unsafe impl<T> Send for BStartCount_81_SyncCell<T> {}

unsafe fn __static_init_BStartCount_81() -> BStartCount_81_SyncCell<i32> {
    BStartCount_81_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BStartCount_81: std::sync::OnceLock<BStartCount_81_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BStartCount_81_get() -> &'static i32 {
    &BStartCount_81.get_or_init(|| unsafe { __static_init_BStartCount_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BStartCount_81_get_mut() -> &'static mut i32 {
    let cell = BStartCount_81.get_or_init(|| unsafe { __static_init_BStartCount_81() });
    &mut (*(cell as *const BStartCount_81_SyncCell<i32> as *mut BStartCount_81_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BEndCount_82_SyncCell<T>(T);
impl<T> std::ops::Deref for BEndCount_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BEndCount_82_SyncCell<T> {}
unsafe impl<T> Send for BEndCount_82_SyncCell<T> {}

unsafe fn __static_init_BEndCount_82() -> BEndCount_82_SyncCell<i32> {
    BEndCount_82_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BEndCount_82: std::sync::OnceLock<BEndCount_82_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BEndCount_82_get() -> &'static i32 {
    &BEndCount_82.get_or_init(|| unsafe { __static_init_BEndCount_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BEndCount_82_get_mut() -> &'static mut i32 {
    let cell = BEndCount_82.get_or_init(|| unsafe { __static_init_BEndCount_82() });
    &mut (*(cell as *const BEndCount_82_SyncCell<i32> as *mut BEndCount_82_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BenchLast_83_SyncCell<T>(T);
impl<T> std::ops::Deref for BenchLast_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BenchLast_83_SyncCell<T> {}
unsafe impl<T> Send for BenchLast_83_SyncCell<T> {}

unsafe fn __static_init_BenchLast_83() -> BenchLast_83_SyncCell<i32> {
    BenchLast_83_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static BenchLast_83: std::sync::OnceLock<BenchLast_83_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BenchLast_83_get() -> &'static i32 {
    &BenchLast_83.get_or_init(|| unsafe { __static_init_BenchLast_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BenchLast_83_get_mut() -> &'static mut i32 {
    let cell = BenchLast_83.get_or_init(|| unsafe { __static_init_BenchLast_83() });
    &mut (*(cell as *const BenchLast_83_SyncCell<i32> as *mut BenchLast_83_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsZoomableFlag_84_SyncCell<T>(T);
impl<T> std::ops::Deref for IsZoomableFlag_84_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsZoomableFlag_84_SyncCell<T> {}
unsafe impl<T> Send for IsZoomableFlag_84_SyncCell<T> {}

unsafe fn __static_init_IsZoomableFlag_84() -> IsZoomableFlag_84_SyncCell<i32> {
    IsZoomableFlag_84_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static IsZoomableFlag_84: std::sync::OnceLock<IsZoomableFlag_84_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsZoomableFlag_84_get() -> &'static i32 {
    &IsZoomableFlag_84.get_or_init(|| unsafe { __static_init_IsZoomableFlag_84() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsZoomableFlag_84_get_mut() -> &'static mut i32 {
    let cell = IsZoomableFlag_84.get_or_init(|| unsafe { __static_init_IsZoomableFlag_84() });
    &mut (*(cell as *const IsZoomableFlag_84_SyncCell<i32> as *mut IsZoomableFlag_84_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerOneTimeCount_85_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerOneTimeCount_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerOneTimeCount_85_SyncCell<T> {}
unsafe impl<T> Send for PowerOneTimeCount_85_SyncCell<T> {}

unsafe fn __static_init_PowerOneTimeCount_85() -> PowerOneTimeCount_85_SyncCell<i32> {
    PowerOneTimeCount_85_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerOneTimeCount_85: std::sync::OnceLock<PowerOneTimeCount_85_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerOneTimeCount_85_get() -> &'static i32 {
    &PowerOneTimeCount_85.get_or_init(|| unsafe { __static_init_PowerOneTimeCount_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerOneTimeCount_85_get_mut() -> &'static mut i32 {
    let cell = PowerOneTimeCount_85.get_or_init(|| unsafe { __static_init_PowerOneTimeCount_85() });
    &mut (*(cell as *const PowerOneTimeCount_85_SyncCell<i32> as *mut PowerOneTimeCount_85_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitClearCount_86_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitClearCount_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitClearCount_86_SyncCell<T> {}
unsafe impl<T> Send for PowerInitClearCount_86_SyncCell<T> {}

unsafe fn __static_init_PowerInitClearCount_86() -> PowerInitClearCount_86_SyncCell<i32> {
    PowerInitClearCount_86_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerInitClearCount_86: std::sync::OnceLock<PowerInitClearCount_86_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitClearCount_86_get() -> &'static i32 {
    &PowerInitClearCount_86.get_or_init(|| unsafe { __static_init_PowerInitClearCount_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitClearCount_86_get_mut() -> &'static mut i32 {
    let cell = PowerInitClearCount_86.get_or_init(|| unsafe { __static_init_PowerInitClearCount_86() });
    &mut (*(cell as *const PowerInitClearCount_86_SyncCell<i32> as *mut PowerInitClearCount_86_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitIOCount_87_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitIOCount_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitIOCount_87_SyncCell<T> {}
unsafe impl<T> Send for PowerInitIOCount_87_SyncCell<T> {}

unsafe fn __static_init_PowerInitIOCount_87() -> PowerInitIOCount_87_SyncCell<i32> {
    PowerInitIOCount_87_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerInitIOCount_87: std::sync::OnceLock<PowerInitIOCount_87_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitIOCount_87_get() -> &'static i32 {
    &PowerInitIOCount_87.get_or_init(|| unsafe { __static_init_PowerInitIOCount_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitIOCount_87_get_mut() -> &'static mut i32 {
    let cell = PowerInitIOCount_87.get_or_init(|| unsafe { __static_init_PowerInitIOCount_87() });
    &mut (*(cell as *const PowerInitIOCount_87_SyncCell<i32> as *mut PowerInitIOCount_87_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitTheaterCount_88_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitTheaterCount_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitTheaterCount_88_SyncCell<T> {}
unsafe impl<T> Send for PowerInitTheaterCount_88_SyncCell<T> {}

unsafe fn __static_init_PowerInitTheaterCount_88() -> PowerInitTheaterCount_88_SyncCell<i32> {
    PowerInitTheaterCount_88_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerInitTheaterCount_88: std::sync::OnceLock<PowerInitTheaterCount_88_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterCount_88_get() -> &'static i32 {
    &PowerInitTheaterCount_88.get_or_init(|| unsafe { __static_init_PowerInitTheaterCount_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterCount_88_get_mut() -> &'static mut i32 {
    let cell = PowerInitTheaterCount_88.get_or_init(|| unsafe { __static_init_PowerInitTheaterCount_88() });
    &mut (*(cell as *const PowerInitTheaterCount_88_SyncCell<i32> as *mut PowerInitTheaterCount_88_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerInitTheaterLast_89_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerInitTheaterLast_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerInitTheaterLast_89_SyncCell<T> {}
unsafe impl<T> Send for PowerInitTheaterLast_89_SyncCell<T> {}

unsafe fn __static_init_PowerInitTheaterLast_89() -> PowerInitTheaterLast_89_SyncCell<i32> {
    PowerInitTheaterLast_89_SyncCell(unsafe {  -99_i32
    })
}

/// The static, initialised exactly once.
pub static PowerInitTheaterLast_89: std::sync::OnceLock<PowerInitTheaterLast_89_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterLast_89_get() -> &'static i32 {
    &PowerInitTheaterLast_89.get_or_init(|| unsafe { __static_init_PowerInitTheaterLast_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerInitTheaterLast_89_get_mut() -> &'static mut i32 {
    let cell = PowerInitTheaterLast_89.get_or_init(|| unsafe { __static_init_PowerInitTheaterLast_89() });
    &mut (*(cell as *const PowerInitTheaterLast_89_SyncCell<i32> as *mut PowerInitTheaterLast_89_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerDrawItCount_90_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerDrawItCount_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerDrawItCount_90_SyncCell<T> {}
unsafe impl<T> Send for PowerDrawItCount_90_SyncCell<T> {}

unsafe fn __static_init_PowerDrawItCount_90() -> PowerDrawItCount_90_SyncCell<i32> {
    PowerDrawItCount_90_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerDrawItCount_90: std::sync::OnceLock<PowerDrawItCount_90_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItCount_90_get() -> &'static i32 {
    &PowerDrawItCount_90.get_or_init(|| unsafe { __static_init_PowerDrawItCount_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItCount_90_get_mut() -> &'static mut i32 {
    let cell = PowerDrawItCount_90.get_or_init(|| unsafe { __static_init_PowerDrawItCount_90() });
    &mut (*(cell as *const PowerDrawItCount_90_SyncCell<i32> as *mut PowerDrawItCount_90_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerDrawItLast_91_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerDrawItLast_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerDrawItLast_91_SyncCell<T> {}
unsafe impl<T> Send for PowerDrawItLast_91_SyncCell<T> {}

unsafe fn __static_init_PowerDrawItLast_91() -> PowerDrawItLast_91_SyncCell<i32> {
    PowerDrawItLast_91_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerDrawItLast_91: std::sync::OnceLock<PowerDrawItLast_91_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItLast_91_get() -> &'static i32 {
    &PowerDrawItLast_91.get_or_init(|| unsafe { __static_init_PowerDrawItLast_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerDrawItLast_91_get_mut() -> &'static mut i32 {
    let cell = PowerDrawItLast_91.get_or_init(|| unsafe { __static_init_PowerDrawItLast_91() });
    &mut (*(cell as *const PowerDrawItLast_91_SyncCell<i32> as *mut PowerDrawItLast_91_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerAICount_92_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerAICount_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerAICount_92_SyncCell<T> {}
unsafe impl<T> Send for PowerAICount_92_SyncCell<T> {}

unsafe fn __static_init_PowerAICount_92() -> PowerAICount_92_SyncCell<i32> {
    PowerAICount_92_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerAICount_92: std::sync::OnceLock<PowerAICount_92_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerAICount_92_get() -> &'static i32 {
    &PowerAICount_92.get_or_init(|| unsafe { __static_init_PowerAICount_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerAICount_92_get_mut() -> &'static mut i32 {
    let cell = PowerAICount_92.get_or_init(|| unsafe { __static_init_PowerAICount_92() });
    &mut (*(cell as *const PowerAICount_92_SyncCell<i32> as *mut PowerAICount_92_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PowerRefreshCount_93_SyncCell<T>(T);
impl<T> std::ops::Deref for PowerRefreshCount_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PowerRefreshCount_93_SyncCell<T> {}
unsafe impl<T> Send for PowerRefreshCount_93_SyncCell<T> {}

unsafe fn __static_init_PowerRefreshCount_93() -> PowerRefreshCount_93_SyncCell<i32> {
    PowerRefreshCount_93_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static PowerRefreshCount_93: std::sync::OnceLock<PowerRefreshCount_93_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PowerRefreshCount_93_get() -> &'static i32 {
    &PowerRefreshCount_93.get_or_init(|| unsafe { __static_init_PowerRefreshCount_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PowerRefreshCount_93_get_mut() -> &'static mut i32 {
    let cell = PowerRefreshCount_93.get_or_init(|| unsafe { __static_init_PowerRefreshCount_93() });
    &mut (*(cell as *const PowerRefreshCount_93_SyncCell<i32> as *mut PowerRefreshCount_93_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlagRedrawCount_94_SyncCell<T>(T);
impl<T> std::ops::Deref for FlagRedrawCount_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlagRedrawCount_94_SyncCell<T> {}
unsafe impl<T> Send for FlagRedrawCount_94_SyncCell<T> {}

unsafe fn __static_init_FlagRedrawCount_94() -> FlagRedrawCount_94_SyncCell<i32> {
    FlagRedrawCount_94_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FlagRedrawCount_94: std::sync::OnceLock<FlagRedrawCount_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawCount_94_get() -> &'static i32 {
    &FlagRedrawCount_94.get_or_init(|| unsafe { __static_init_FlagRedrawCount_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawCount_94_get_mut() -> &'static mut i32 {
    let cell = FlagRedrawCount_94.get_or_init(|| unsafe { __static_init_FlagRedrawCount_94() });
    &mut (*(cell as *const FlagRedrawCount_94_SyncCell<i32> as *mut FlagRedrawCount_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlagRedrawLast_95_SyncCell<T>(T);
impl<T> std::ops::Deref for FlagRedrawLast_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlagRedrawLast_95_SyncCell<T> {}
unsafe impl<T> Send for FlagRedrawLast_95_SyncCell<T> {}

unsafe fn __static_init_FlagRedrawLast_95() -> FlagRedrawLast_95_SyncCell<i32> {
    FlagRedrawLast_95_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FlagRedrawLast_95: std::sync::OnceLock<FlagRedrawLast_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawLast_95_get() -> &'static i32 {
    &FlagRedrawLast_95.get_or_init(|| unsafe { __static_init_FlagRedrawLast_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlagRedrawLast_95_get_mut() -> &'static mut i32 {
    let cell = FlagRedrawLast_95.get_or_init(|| unsafe { __static_init_FlagRedrawLast_95() });
    &mut (*(cell as *const FlagRedrawLast_95_SyncCell<i32> as *mut FlagRedrawLast_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AddButtonCount_96_SyncCell<T>(T);
impl<T> std::ops::Deref for AddButtonCount_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AddButtonCount_96_SyncCell<T> {}
unsafe impl<T> Send for AddButtonCount_96_SyncCell<T> {}

unsafe fn __static_init_AddButtonCount_96() -> AddButtonCount_96_SyncCell<i32> {
    AddButtonCount_96_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AddButtonCount_96: std::sync::OnceLock<AddButtonCount_96_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AddButtonCount_96_get() -> &'static i32 {
    &AddButtonCount_96.get_or_init(|| unsafe { __static_init_AddButtonCount_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AddButtonCount_96_get_mut() -> &'static mut i32 {
    let cell = AddButtonCount_96.get_or_init(|| unsafe { __static_init_AddButtonCount_96() });
    &mut (*(cell as *const AddButtonCount_96_SyncCell<i32> as *mut AddButtonCount_96_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AddButtonLast_97_SyncCell<T>(T);
impl<T> std::ops::Deref for AddButtonLast_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AddButtonLast_97_SyncCell<T> {}
unsafe impl<T> Send for AddButtonLast_97_SyncCell<T> {}

unsafe fn __static_init_AddButtonLast_97() -> AddButtonLast_97_SyncCell<u32> {
    AddButtonLast_97_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static AddButtonLast_97: std::sync::OnceLock<AddButtonLast_97_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AddButtonLast_97_get() -> &'static u32 {
    &AddButtonLast_97.get_or_init(|| unsafe { __static_init_AddButtonLast_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AddButtonLast_97_get_mut() -> &'static mut u32 {
    let cell = AddButtonLast_97.get_or_init(|| unsafe { __static_init_AddButtonLast_97() });
    &mut (*(cell as *const AddButtonLast_97_SyncCell<u32> as *mut AddButtonLast_97_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemoveButtonCount_98_SyncCell<T>(T);
impl<T> std::ops::Deref for RemoveButtonCount_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemoveButtonCount_98_SyncCell<T> {}
unsafe impl<T> Send for RemoveButtonCount_98_SyncCell<T> {}

unsafe fn __static_init_RemoveButtonCount_98() -> RemoveButtonCount_98_SyncCell<i32> {
    RemoveButtonCount_98_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RemoveButtonCount_98: std::sync::OnceLock<RemoveButtonCount_98_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonCount_98_get() -> &'static i32 {
    &RemoveButtonCount_98.get_or_init(|| unsafe { __static_init_RemoveButtonCount_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonCount_98_get_mut() -> &'static mut i32 {
    let cell = RemoveButtonCount_98.get_or_init(|| unsafe { __static_init_RemoveButtonCount_98() });
    &mut (*(cell as *const RemoveButtonCount_98_SyncCell<i32> as *mut RemoveButtonCount_98_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemoveButtonLast_99_SyncCell<T>(T);
impl<T> std::ops::Deref for RemoveButtonLast_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemoveButtonLast_99_SyncCell<T> {}
unsafe impl<T> Send for RemoveButtonLast_99_SyncCell<T> {}

unsafe fn __static_init_RemoveButtonLast_99() -> RemoveButtonLast_99_SyncCell<u32> {
    RemoveButtonLast_99_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static RemoveButtonLast_99: std::sync::OnceLock<RemoveButtonLast_99_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonLast_99_get() -> &'static u32 {
    &RemoveButtonLast_99.get_or_init(|| unsafe { __static_init_RemoveButtonLast_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemoveButtonLast_99_get_mut() -> &'static mut u32 {
    let cell = RemoveButtonLast_99.get_or_init(|| unsafe { __static_init_RemoveButtonLast_99() });
    &mut (*(cell as *const RemoveButtonLast_99_SyncCell<u32> as *mut RemoveButtonLast_99_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsCount_100_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsCount_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsCount_100_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsCount_100_SyncCell<T> {}

unsafe fn __static_init_ViewDimsCount_100() -> ViewDimsCount_100_SyncCell<i32> {
    ViewDimsCount_100_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsCount_100: std::sync::OnceLock<ViewDimsCount_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsCount_100_get() -> &'static i32 {
    &ViewDimsCount_100.get_or_init(|| unsafe { __static_init_ViewDimsCount_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsCount_100_get_mut() -> &'static mut i32 {
    let cell = ViewDimsCount_100.get_or_init(|| unsafe { __static_init_ViewDimsCount_100() });
    &mut (*(cell as *const ViewDimsCount_100_SyncCell<i32> as *mut ViewDimsCount_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastX_101_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastX_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastX_101_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastX_101_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastX_101() -> ViewDimsLastX_101_SyncCell<i32> {
    ViewDimsLastX_101_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastX_101: std::sync::OnceLock<ViewDimsLastX_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastX_101_get() -> &'static i32 {
    &ViewDimsLastX_101.get_or_init(|| unsafe { __static_init_ViewDimsLastX_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastX_101_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastX_101.get_or_init(|| unsafe { __static_init_ViewDimsLastX_101() });
    &mut (*(cell as *const ViewDimsLastX_101_SyncCell<i32> as *mut ViewDimsLastX_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastY_102_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastY_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastY_102_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastY_102_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastY_102() -> ViewDimsLastY_102_SyncCell<i32> {
    ViewDimsLastY_102_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastY_102: std::sync::OnceLock<ViewDimsLastY_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastY_102_get() -> &'static i32 {
    &ViewDimsLastY_102.get_or_init(|| unsafe { __static_init_ViewDimsLastY_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastY_102_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastY_102.get_or_init(|| unsafe { __static_init_ViewDimsLastY_102() });
    &mut (*(cell as *const ViewDimsLastY_102_SyncCell<i32> as *mut ViewDimsLastY_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastW_103_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastW_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastW_103_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastW_103_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastW_103() -> ViewDimsLastW_103_SyncCell<i32> {
    ViewDimsLastW_103_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastW_103: std::sync::OnceLock<ViewDimsLastW_103_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastW_103_get() -> &'static i32 {
    &ViewDimsLastW_103.get_or_init(|| unsafe { __static_init_ViewDimsLastW_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastW_103_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastW_103.get_or_init(|| unsafe { __static_init_ViewDimsLastW_103() });
    &mut (*(cell as *const ViewDimsLastW_103_SyncCell<i32> as *mut ViewDimsLastW_103_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ViewDimsLastH_104_SyncCell<T>(T);
impl<T> std::ops::Deref for ViewDimsLastH_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ViewDimsLastH_104_SyncCell<T> {}
unsafe impl<T> Send for ViewDimsLastH_104_SyncCell<T> {}

unsafe fn __static_init_ViewDimsLastH_104() -> ViewDimsLastH_104_SyncCell<i32> {
    ViewDimsLastH_104_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ViewDimsLastH_104: std::sync::OnceLock<ViewDimsLastH_104_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastH_104_get() -> &'static i32 {
    &ViewDimsLastH_104.get_or_init(|| unsafe { __static_init_ViewDimsLastH_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ViewDimsLastH_104_get_mut() -> &'static mut i32 {
    let cell = ViewDimsLastH_104.get_or_init(|| unsafe { __static_init_ViewDimsLastH_104() });
    &mut (*(cell as *const ViewDimsLastH_104_SyncCell<i32> as *mut ViewDimsLastH_104_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextCount_105_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextCount_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextCount_105_SyncCell<T> {}
unsafe impl<T> Send for HelpTextCount_105_SyncCell<T> {}

unsafe fn __static_init_HelpTextCount_105() -> HelpTextCount_105_SyncCell<i32> {
    HelpTextCount_105_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextCount_105: std::sync::OnceLock<HelpTextCount_105_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextCount_105_get() -> &'static i32 {
    &HelpTextCount_105.get_or_init(|| unsafe { __static_init_HelpTextCount_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextCount_105_get_mut() -> &'static mut i32 {
    let cell = HelpTextCount_105.get_or_init(|| unsafe { __static_init_HelpTextCount_105() });
    &mut (*(cell as *const HelpTextCount_105_SyncCell<i32> as *mut HelpTextCount_105_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastText_106_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastText_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastText_106_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastText_106_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastText_106() -> HelpTextLastText_106_SyncCell<i32> {
    HelpTextLastText_106_SyncCell(unsafe {  -99_i32
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastText_106: std::sync::OnceLock<HelpTextLastText_106_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastText_106_get() -> &'static i32 {
    &HelpTextLastText_106.get_or_init(|| unsafe { __static_init_HelpTextLastText_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastText_106_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastText_106.get_or_init(|| unsafe { __static_init_HelpTextLastText_106() });
    &mut (*(cell as *const HelpTextLastText_106_SyncCell<i32> as *mut HelpTextLastText_106_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastX_107_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastX_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastX_107_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastX_107_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastX_107() -> HelpTextLastX_107_SyncCell<i32> {
    HelpTextLastX_107_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastX_107: std::sync::OnceLock<HelpTextLastX_107_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastX_107_get() -> &'static i32 {
    &HelpTextLastX_107.get_or_init(|| unsafe { __static_init_HelpTextLastX_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastX_107_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastX_107.get_or_init(|| unsafe { __static_init_HelpTextLastX_107() });
    &mut (*(cell as *const HelpTextLastX_107_SyncCell<i32> as *mut HelpTextLastX_107_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastY_108_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastY_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastY_108_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastY_108_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastY_108() -> HelpTextLastY_108_SyncCell<i32> {
    HelpTextLastY_108_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastY_108: std::sync::OnceLock<HelpTextLastY_108_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastY_108_get() -> &'static i32 {
    &HelpTextLastY_108.get_or_init(|| unsafe { __static_init_HelpTextLastY_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastY_108_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastY_108.get_or_init(|| unsafe { __static_init_HelpTextLastY_108() });
    &mut (*(cell as *const HelpTextLastY_108_SyncCell<i32> as *mut HelpTextLastY_108_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastColor_109_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastColor_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastColor_109_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastColor_109_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastColor_109() -> HelpTextLastColor_109_SyncCell<i32> {
    HelpTextLastColor_109_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastColor_109: std::sync::OnceLock<HelpTextLastColor_109_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastColor_109_get() -> &'static i32 {
    &HelpTextLastColor_109.get_or_init(|| unsafe { __static_init_HelpTextLastColor_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastColor_109_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastColor_109.get_or_init(|| unsafe { __static_init_HelpTextLastColor_109() });
    &mut (*(cell as *const HelpTextLastColor_109_SyncCell<i32> as *mut HelpTextLastColor_109_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastTry_110_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastTry_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastTry_110_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastTry_110_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastTry_110() -> HelpTextLastTry_110_SyncCell<i32> {
    HelpTextLastTry_110_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastTry_110: std::sync::OnceLock<HelpTextLastTry_110_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastTry_110_get() -> &'static i32 {
    &HelpTextLastTry_110.get_or_init(|| unsafe { __static_init_HelpTextLastTry_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastTry_110_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastTry_110.get_or_init(|| unsafe { __static_init_HelpTextLastTry_110() });
    &mut (*(cell as *const HelpTextLastTry_110_SyncCell<i32> as *mut HelpTextLastTry_110_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastStrSum_111_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastStrSum_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastStrSum_111_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastStrSum_111_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastStrSum_111() -> HelpTextLastStrSum_111_SyncCell<i32> {
    HelpTextLastStrSum_111_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastStrSum_111: std::sync::OnceLock<HelpTextLastStrSum_111_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrSum_111_get() -> &'static i32 {
    &HelpTextLastStrSum_111.get_or_init(|| unsafe { __static_init_HelpTextLastStrSum_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrSum_111_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastStrSum_111.get_or_init(|| unsafe { __static_init_HelpTextLastStrSum_111() });
    &mut (*(cell as *const HelpTextLastStrSum_111_SyncCell<i32> as *mut HelpTextLastStrSum_111_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpTextLastStrLen_112_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpTextLastStrLen_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpTextLastStrLen_112_SyncCell<T> {}
unsafe impl<T> Send for HelpTextLastStrLen_112_SyncCell<T> {}

unsafe fn __static_init_HelpTextLastStrLen_112() -> HelpTextLastStrLen_112_SyncCell<i32> {
    HelpTextLastStrLen_112_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HelpTextLastStrLen_112: std::sync::OnceLock<HelpTextLastStrLen_112_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrLen_112_get() -> &'static i32 {
    &HelpTextLastStrLen_112.get_or_init(|| unsafe { __static_init_HelpTextLastStrLen_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpTextLastStrLen_112_get_mut() -> &'static mut i32 {
    let cell = HelpTextLastStrLen_112.get_or_init(|| unsafe { __static_init_HelpTextLastStrLen_112() });
    &mut (*(cell as *const HelpTextLastStrLen_112_SyncCell<i32> as *mut HelpTextLastStrLen_112_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RepairModeCount_113_SyncCell<T>(T);
impl<T> std::ops::Deref for RepairModeCount_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RepairModeCount_113_SyncCell<T> {}
unsafe impl<T> Send for RepairModeCount_113_SyncCell<T> {}

unsafe fn __static_init_RepairModeCount_113() -> RepairModeCount_113_SyncCell<i32> {
    RepairModeCount_113_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RepairModeCount_113: std::sync::OnceLock<RepairModeCount_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RepairModeCount_113_get() -> &'static i32 {
    &RepairModeCount_113.get_or_init(|| unsafe { __static_init_RepairModeCount_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RepairModeCount_113_get_mut() -> &'static mut i32 {
    let cell = RepairModeCount_113.get_or_init(|| unsafe { __static_init_RepairModeCount_113() });
    &mut (*(cell as *const RepairModeCount_113_SyncCell<i32> as *mut RepairModeCount_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RepairModeLast_114_SyncCell<T>(T);
impl<T> std::ops::Deref for RepairModeLast_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RepairModeLast_114_SyncCell<T> {}
unsafe impl<T> Send for RepairModeLast_114_SyncCell<T> {}

unsafe fn __static_init_RepairModeLast_114() -> RepairModeLast_114_SyncCell<i32> {
    RepairModeLast_114_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RepairModeLast_114: std::sync::OnceLock<RepairModeLast_114_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RepairModeLast_114_get() -> &'static i32 {
    &RepairModeLast_114.get_or_init(|| unsafe { __static_init_RepairModeLast_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RepairModeLast_114_get_mut() -> &'static mut i32 {
    let cell = RepairModeLast_114.get_or_init(|| unsafe { __static_init_RepairModeLast_114() });
    &mut (*(cell as *const RepairModeLast_114_SyncCell<i32> as *mut RepairModeLast_114_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SellModeCount_115_SyncCell<T>(T);
impl<T> std::ops::Deref for SellModeCount_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SellModeCount_115_SyncCell<T> {}
unsafe impl<T> Send for SellModeCount_115_SyncCell<T> {}

unsafe fn __static_init_SellModeCount_115() -> SellModeCount_115_SyncCell<i32> {
    SellModeCount_115_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SellModeCount_115: std::sync::OnceLock<SellModeCount_115_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SellModeCount_115_get() -> &'static i32 {
    &SellModeCount_115.get_or_init(|| unsafe { __static_init_SellModeCount_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SellModeCount_115_get_mut() -> &'static mut i32 {
    let cell = SellModeCount_115.get_or_init(|| unsafe { __static_init_SellModeCount_115() });
    &mut (*(cell as *const SellModeCount_115_SyncCell<i32> as *mut SellModeCount_115_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SellModeLast_116_SyncCell<T>(T);
impl<T> std::ops::Deref for SellModeLast_116_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SellModeLast_116_SyncCell<T> {}
unsafe impl<T> Send for SellModeLast_116_SyncCell<T> {}

unsafe fn __static_init_SellModeLast_116() -> SellModeLast_116_SyncCell<i32> {
    SellModeLast_116_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SellModeLast_116: std::sync::OnceLock<SellModeLast_116_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SellModeLast_116_get() -> &'static i32 {
    &SellModeLast_116.get_or_init(|| unsafe { __static_init_SellModeLast_116() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SellModeLast_116_get_mut() -> &'static mut i32 {
    let cell = SellModeLast_116.get_or_init(|| unsafe { __static_init_SellModeLast_116() });
    &mut (*(cell as *const SellModeLast_116_SyncCell<i32> as *mut SellModeLast_116_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Gadget_Zap_Count_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Gadget_Zap_Count_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Gadget_Zap_Count_29_SyncCell<T> {}
unsafe impl<T> Send for Stub_Gadget_Zap_Count_29_SyncCell<T> {}

unsafe fn __static_init_Stub_Gadget_Zap_Count_29() -> Stub_Gadget_Zap_Count_29_SyncCell<i32> {
    Stub_Gadget_Zap_Count_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Gadget_Zap_Count_29: std::sync::OnceLock<Stub_Gadget_Zap_Count_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Zap_Count_29_get() -> &'static i32 {
    &Stub_Gadget_Zap_Count_29.get_or_init(|| unsafe { __static_init_Stub_Gadget_Zap_Count_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Zap_Count_29_get_mut() -> &'static mut i32 {
    let cell = Stub_Gadget_Zap_Count_29.get_or_init(|| unsafe { __static_init_Stub_Gadget_Zap_Count_29() });
    &mut (*(cell as *const Stub_Gadget_Zap_Count_29_SyncCell<i32> as *mut Stub_Gadget_Zap_Count_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Gadget_Flag_Redraw_Count_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Gadget_Flag_Redraw_Count_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Gadget_Flag_Redraw_Count_30_SyncCell<T> {}
unsafe impl<T> Send for Stub_Gadget_Flag_Redraw_Count_30_SyncCell<T> {}

unsafe fn __static_init_Stub_Gadget_Flag_Redraw_Count_30() -> Stub_Gadget_Flag_Redraw_Count_30_SyncCell<i32> {
    Stub_Gadget_Flag_Redraw_Count_30_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Gadget_Flag_Redraw_Count_30: std::sync::OnceLock<Stub_Gadget_Flag_Redraw_Count_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Flag_Redraw_Count_30_get() -> &'static i32 {
    &Stub_Gadget_Flag_Redraw_Count_30.get_or_init(|| unsafe { __static_init_Stub_Gadget_Flag_Redraw_Count_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Gadget_Flag_Redraw_Count_30_get_mut() -> &'static mut i32 {
    let cell = Stub_Gadget_Flag_Redraw_Count_30.get_or_init(|| unsafe { __static_init_Stub_Gadget_Flag_Redraw_Count_30() });
    &mut (*(cell as *const Stub_Gadget_Flag_Redraw_Count_30_SyncCell<i32> as *mut Stub_Gadget_Flag_Redraw_Count_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Control_Action_Count_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Control_Action_Count_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Control_Action_Count_31_SyncCell<T> {}
unsafe impl<T> Send for Stub_Control_Action_Count_31_SyncCell<T> {}

unsafe fn __static_init_Stub_Control_Action_Count_31() -> Stub_Control_Action_Count_31_SyncCell<i32> {
    Stub_Control_Action_Count_31_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Control_Action_Count_31: std::sync::OnceLock<Stub_Control_Action_Count_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Control_Action_Count_31_get() -> &'static i32 {
    &Stub_Control_Action_Count_31.get_or_init(|| unsafe { __static_init_Stub_Control_Action_Count_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Control_Action_Count_31_get_mut() -> &'static mut i32 {
    let cell = Stub_Control_Action_Count_31.get_or_init(|| unsafe { __static_init_Stub_Control_Action_Count_31() });
    &mut (*(cell as *const Stub_Control_Action_Count_31_SyncCell<i32> as *mut Stub_Control_Action_Count_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Shape_Draw_Count_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Shape_Draw_Count_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Shape_Draw_Count_32_SyncCell<T> {}
unsafe impl<T> Send for Stub_Shape_Draw_Count_32_SyncCell<T> {}

unsafe fn __static_init_Stub_Shape_Draw_Count_32() -> Stub_Shape_Draw_Count_32_SyncCell<i32> {
    Stub_Shape_Draw_Count_32_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Stub_Shape_Draw_Count_32: std::sync::OnceLock<Stub_Shape_Draw_Count_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Draw_Count_32_get() -> &'static i32 {
    &Stub_Shape_Draw_Count_32.get_or_init(|| unsafe { __static_init_Stub_Shape_Draw_Count_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Draw_Count_32_get_mut() -> &'static mut i32 {
    let cell = Stub_Shape_Draw_Count_32.get_or_init(|| unsafe { __static_init_Stub_Shape_Draw_Count_32() });
    &mut (*(cell as *const Stub_Shape_Draw_Count_32_SyncCell<i32> as *mut Stub_Shape_Draw_Count_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_Shape_Last_Data_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_Shape_Last_Data_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_Shape_Last_Data_33_SyncCell<T> {}
unsafe impl<T> Send for Stub_Shape_Last_Data_33_SyncCell<T> {}

unsafe fn __static_init_Stub_Shape_Last_Data_33() -> Stub_Shape_Last_Data_33_SyncCell<u32> {
    Stub_Shape_Last_Data_33_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static Stub_Shape_Last_Data_33: std::sync::OnceLock<Stub_Shape_Last_Data_33_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Last_Data_33_get() -> &'static u32 {
    &Stub_Shape_Last_Data_33.get_or_init(|| unsafe { __static_init_Stub_Shape_Last_Data_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_Shape_Last_Data_33_get_mut() -> &'static mut u32 {
    let cell = Stub_Shape_Last_Data_33.get_or_init(|| unsafe { __static_init_Stub_Shape_Last_Data_33() });
    &mut (*(cell as *const Stub_Shape_Last_Data_33_SyncCell<u32> as *mut Stub_Shape_Last_Data_33_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideMouseCount_117_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideMouseCount_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideMouseCount_117_SyncCell<T> {}
unsafe impl<T> Send for OverrideMouseCount_117_SyncCell<T> {}

unsafe fn __static_init_OverrideMouseCount_117() -> OverrideMouseCount_117_SyncCell<i32> {
    OverrideMouseCount_117_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OverrideMouseCount_117: std::sync::OnceLock<OverrideMouseCount_117_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseCount_117_get() -> &'static i32 {
    &OverrideMouseCount_117.get_or_init(|| unsafe { __static_init_OverrideMouseCount_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseCount_117_get_mut() -> &'static mut i32 {
    let cell = OverrideMouseCount_117.get_or_init(|| unsafe { __static_init_OverrideMouseCount_117() });
    &mut (*(cell as *const OverrideMouseCount_117_SyncCell<i32> as *mut OverrideMouseCount_117_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideMouseLast_118_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideMouseLast_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideMouseLast_118_SyncCell<T> {}
unsafe impl<T> Send for OverrideMouseLast_118_SyncCell<T> {}

unsafe fn __static_init_OverrideMouseLast_118() -> OverrideMouseLast_118_SyncCell<i32> {
    OverrideMouseLast_118_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static OverrideMouseLast_118: std::sync::OnceLock<OverrideMouseLast_118_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLast_118_get() -> &'static i32 {
    &OverrideMouseLast_118.get_or_init(|| unsafe { __static_init_OverrideMouseLast_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLast_118_get_mut() -> &'static mut i32 {
    let cell = OverrideMouseLast_118.get_or_init(|| unsafe { __static_init_OverrideMouseLast_118() });
    &mut (*(cell as *const OverrideMouseLast_118_SyncCell<i32> as *mut OverrideMouseLast_118_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverrideMouseLastHide_119_SyncCell<T>(T);
impl<T> std::ops::Deref for OverrideMouseLastHide_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverrideMouseLastHide_119_SyncCell<T> {}
unsafe impl<T> Send for OverrideMouseLastHide_119_SyncCell<T> {}

unsafe fn __static_init_OverrideMouseLastHide_119() -> OverrideMouseLastHide_119_SyncCell<i32> {
    OverrideMouseLastHide_119_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static OverrideMouseLastHide_119: std::sync::OnceLock<OverrideMouseLastHide_119_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLastHide_119_get() -> &'static i32 {
    &OverrideMouseLastHide_119.get_or_init(|| unsafe { __static_init_OverrideMouseLastHide_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverrideMouseLastHide_119_get_mut() -> &'static mut i32 {
    let cell = OverrideMouseLastHide_119.get_or_init(|| unsafe { __static_init_OverrideMouseLastHide_119() });
    &mut (*(cell as *const OverrideMouseLastHide_119_SyncCell<i32> as *mut OverrideMouseLastHide_119_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCostCount_120_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCostCount_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCostCount_120_SyncCell<T> {}
unsafe impl<T> Send for SetCostCount_120_SyncCell<T> {}

unsafe fn __static_init_SetCostCount_120() -> SetCostCount_120_SyncCell<i32> {
    SetCostCount_120_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCostCount_120: std::sync::OnceLock<SetCostCount_120_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCostCount_120_get() -> &'static i32 {
    &SetCostCount_120.get_or_init(|| unsafe { __static_init_SetCostCount_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCostCount_120_get_mut() -> &'static mut i32 {
    let cell = SetCostCount_120.get_or_init(|| unsafe { __static_init_SetCostCount_120() });
    &mut (*(cell as *const SetCostCount_120_SyncCell<i32> as *mut SetCostCount_120_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCostLast_121_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCostLast_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCostLast_121_SyncCell<T> {}
unsafe impl<T> Send for SetCostLast_121_SyncCell<T> {}

unsafe fn __static_init_SetCostLast_121() -> SetCostLast_121_SyncCell<i32> {
    SetCostLast_121_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCostLast_121: std::sync::OnceLock<SetCostLast_121_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCostLast_121_get() -> &'static i32 {
    &SetCostLast_121.get_or_init(|| unsafe { __static_init_SetCostLast_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCostLast_121_get_mut() -> &'static mut i32 {
    let cell = SetCostLast_121.get_or_init(|| unsafe { __static_init_SetCostLast_121() });
    &mut (*(cell as *const SetCostLast_121_SyncCell<i32> as *mut SetCostLast_121_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCursorCount_122_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCursorCount_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCursorCount_122_SyncCell<T> {}
unsafe impl<T> Send for SetCursorCount_122_SyncCell<T> {}

unsafe fn __static_init_SetCursorCount_122() -> SetCursorCount_122_SyncCell<i32> {
    SetCursorCount_122_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCursorCount_122: std::sync::OnceLock<SetCursorCount_122_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCursorCount_122_get() -> &'static i32 {
    &SetCursorCount_122.get_or_init(|| unsafe { __static_init_SetCursorCount_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCursorCount_122_get_mut() -> &'static mut i32 {
    let cell = SetCursorCount_122.get_or_init(|| unsafe { __static_init_SetCursorCount_122() });
    &mut (*(cell as *const SetCursorCount_122_SyncCell<i32> as *mut SetCursorCount_122_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCursorLast_123_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCursorLast_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCursorLast_123_SyncCell<T> {}
unsafe impl<T> Send for SetCursorLast_123_SyncCell<T> {}

unsafe fn __static_init_SetCursorLast_123() -> SetCursorLast_123_SyncCell<i32> {
    SetCursorLast_123_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCursorLast_123: std::sync::OnceLock<SetCursorLast_123_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCursorLast_123_get() -> &'static i32 {
    &SetCursorLast_123.get_or_init(|| unsafe { __static_init_SetCursorLast_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCursorLast_123_get_mut() -> &'static mut i32 {
    let cell = SetCursorLast_123.get_or_init(|| unsafe { __static_init_SetCursorLast_123() });
    &mut (*(cell as *const SetCursorLast_123_SyncCell<i32> as *mut SetCursorLast_123_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawCount_124_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawCount_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawCount_124_SyncCell<T> {}
unsafe impl<T> Send for DrawCount_124_SyncCell<T> {}

unsafe fn __static_init_DrawCount_124() -> DrawCount_124_SyncCell<i32> {
    DrawCount_124_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawCount_124: std::sync::OnceLock<DrawCount_124_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawCount_124_get() -> &'static i32 {
    &DrawCount_124.get_or_init(|| unsafe { __static_init_DrawCount_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawCount_124_get_mut() -> &'static mut i32 {
    let cell = DrawCount_124.get_or_init(|| unsafe { __static_init_DrawCount_124() });
    &mut (*(cell as *const DrawCount_124_SyncCell<i32> as *mut DrawCount_124_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastShape_125_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastShape_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastShape_125_SyncCell<T> {}
unsafe impl<T> Send for DrawLastShape_125_SyncCell<T> {}

unsafe fn __static_init_DrawLastShape_125() -> DrawLastShape_125_SyncCell<u32> {
    DrawLastShape_125_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static DrawLastShape_125: std::sync::OnceLock<DrawLastShape_125_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastShape_125_get() -> &'static u32 {
    &DrawLastShape_125.get_or_init(|| unsafe { __static_init_DrawLastShape_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastShape_125_get_mut() -> &'static mut u32 {
    let cell = DrawLastShape_125.get_or_init(|| unsafe { __static_init_DrawLastShape_125() });
    &mut (*(cell as *const DrawLastShape_125_SyncCell<u32> as *mut DrawLastShape_125_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastNum_126_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastNum_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastNum_126_SyncCell<T> {}
unsafe impl<T> Send for DrawLastNum_126_SyncCell<T> {}

unsafe fn __static_init_DrawLastNum_126() -> DrawLastNum_126_SyncCell<i32> {
    DrawLastNum_126_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastNum_126: std::sync::OnceLock<DrawLastNum_126_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastNum_126_get() -> &'static i32 {
    &DrawLastNum_126.get_or_init(|| unsafe { __static_init_DrawLastNum_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastNum_126_get_mut() -> &'static mut i32 {
    let cell = DrawLastNum_126.get_or_init(|| unsafe { __static_init_DrawLastNum_126() });
    &mut (*(cell as *const DrawLastNum_126_SyncCell<i32> as *mut DrawLastNum_126_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastX_127_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastX_127_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastX_127_SyncCell<T> {}
unsafe impl<T> Send for DrawLastX_127_SyncCell<T> {}

unsafe fn __static_init_DrawLastX_127() -> DrawLastX_127_SyncCell<i32> {
    DrawLastX_127_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastX_127: std::sync::OnceLock<DrawLastX_127_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastX_127_get() -> &'static i32 {
    &DrawLastX_127.get_or_init(|| unsafe { __static_init_DrawLastX_127() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastX_127_get_mut() -> &'static mut i32 {
    let cell = DrawLastX_127.get_or_init(|| unsafe { __static_init_DrawLastX_127() });
    &mut (*(cell as *const DrawLastX_127_SyncCell<i32> as *mut DrawLastX_127_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastY_128_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastY_128_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastY_128_SyncCell<T> {}
unsafe impl<T> Send for DrawLastY_128_SyncCell<T> {}

unsafe fn __static_init_DrawLastY_128() -> DrawLastY_128_SyncCell<i32> {
    DrawLastY_128_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastY_128: std::sync::OnceLock<DrawLastY_128_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastY_128_get() -> &'static i32 {
    &DrawLastY_128.get_or_init(|| unsafe { __static_init_DrawLastY_128() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastY_128_get_mut() -> &'static mut i32 {
    let cell = DrawLastY_128.get_or_init(|| unsafe { __static_init_DrawLastY_128() });
    &mut (*(cell as *const DrawLastY_128_SyncCell<i32> as *mut DrawLastY_128_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastWindow_129_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastWindow_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastWindow_129_SyncCell<T> {}
unsafe impl<T> Send for DrawLastWindow_129_SyncCell<T> {}

unsafe fn __static_init_DrawLastWindow_129() -> DrawLastWindow_129_SyncCell<i32> {
    DrawLastWindow_129_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastWindow_129: std::sync::OnceLock<DrawLastWindow_129_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastWindow_129_get() -> &'static i32 {
    &DrawLastWindow_129.get_or_init(|| unsafe { __static_init_DrawLastWindow_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastWindow_129_get_mut() -> &'static mut i32 {
    let cell = DrawLastWindow_129.get_or_init(|| unsafe { __static_init_DrawLastWindow_129() });
    &mut (*(cell as *const DrawLastWindow_129_SyncCell<i32> as *mut DrawLastWindow_129_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastFlags_130_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastFlags_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastFlags_130_SyncCell<T> {}
unsafe impl<T> Send for DrawLastFlags_130_SyncCell<T> {}

unsafe fn __static_init_DrawLastFlags_130() -> DrawLastFlags_130_SyncCell<i32> {
    DrawLastFlags_130_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastFlags_130: std::sync::OnceLock<DrawLastFlags_130_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastFlags_130_get() -> &'static i32 {
    &DrawLastFlags_130.get_or_init(|| unsafe { __static_init_DrawLastFlags_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastFlags_130_get_mut() -> &'static mut i32 {
    let cell = DrawLastFlags_130.get_or_init(|| unsafe { __static_init_DrawLastFlags_130() });
    &mut (*(cell as *const DrawLastFlags_130_SyncCell<i32> as *mut DrawLastFlags_130_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastHasRemap_131_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastHasRemap_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastHasRemap_131_SyncCell<T> {}
unsafe impl<T> Send for DrawLastHasRemap_131_SyncCell<T> {}

unsafe fn __static_init_DrawLastHasRemap_131() -> DrawLastHasRemap_131_SyncCell<i32> {
    DrawLastHasRemap_131_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastHasRemap_131: std::sync::OnceLock<DrawLastHasRemap_131_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasRemap_131_get() -> &'static i32 {
    &DrawLastHasRemap_131.get_or_init(|| unsafe { __static_init_DrawLastHasRemap_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasRemap_131_get_mut() -> &'static mut i32 {
    let cell = DrawLastHasRemap_131.get_or_init(|| unsafe { __static_init_DrawLastHasRemap_131() });
    &mut (*(cell as *const DrawLastHasRemap_131_SyncCell<i32> as *mut DrawLastHasRemap_131_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawLastHasTrans_132_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawLastHasTrans_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawLastHasTrans_132_SyncCell<T> {}
unsafe impl<T> Send for DrawLastHasTrans_132_SyncCell<T> {}

unsafe fn __static_init_DrawLastHasTrans_132() -> DrawLastHasTrans_132_SyncCell<i32> {
    DrawLastHasTrans_132_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawLastHasTrans_132: std::sync::OnceLock<DrawLastHasTrans_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasTrans_132_get() -> &'static i32 {
    &DrawLastHasTrans_132.get_or_init(|| unsafe { __static_init_DrawLastHasTrans_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawLastHasTrans_132_get_mut() -> &'static mut i32 {
    let cell = DrawLastHasTrans_132.get_or_init(|| unsafe { __static_init_DrawLastHasTrans_132() });
    &mut (*(cell as *const DrawLastHasTrans_132_SyncCell<i32> as *mut DrawLastHasTrans_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDNames_133_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDNames_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDNames_133_SyncCell<T> {}
unsafe impl<T> Send for MFCDNames_133_SyncCell<T> {}

unsafe fn __static_init_MFCDNames_133() -> MFCDNames_133_SyncCell<[[c_char; 32]; 64]> {
    MFCDNames_133_SyncCell(unsafe {  [[(0 as c_char); 32]; 64]
    })
}

/// The static, initialised exactly once.
pub static MFCDNames_133: std::sync::OnceLock<MFCDNames_133_SyncCell<[[c_char; 32]; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDNames_133_get() -> &'static [[c_char; 32]; 64] {
    &MFCDNames_133.get_or_init(|| unsafe { __static_init_MFCDNames_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDNames_133_get_mut() -> &'static mut [[c_char; 32]; 64] {
    let cell = MFCDNames_133.get_or_init(|| unsafe { __static_init_MFCDNames_133() });
    &mut (*(cell as *const MFCDNames_133_SyncCell<[[c_char; 32]; 64]> as *mut MFCDNames_133_SyncCell<[[c_char; 32]; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDSlotCount_134_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDSlotCount_134_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDSlotCount_134_SyncCell<T> {}
unsafe impl<T> Send for MFCDSlotCount_134_SyncCell<T> {}

unsafe fn __static_init_MFCDSlotCount_134() -> MFCDSlotCount_134_SyncCell<i32> {
    MFCDSlotCount_134_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDSlotCount_134: std::sync::OnceLock<MFCDSlotCount_134_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDSlotCount_134_get() -> &'static i32 {
    &MFCDSlotCount_134.get_or_init(|| unsafe { __static_init_MFCDSlotCount_134() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDSlotCount_134_get_mut() -> &'static mut i32 {
    let cell = MFCDSlotCount_134.get_or_init(|| unsafe { __static_init_MFCDSlotCount_134() });
    &mut (*(cell as *const MFCDSlotCount_134_SyncCell<i32> as *mut MFCDSlotCount_134_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDCount_135_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDCount_135_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDCount_135_SyncCell<T> {}
unsafe impl<T> Send for MFCDCount_135_SyncCell<T> {}

unsafe fn __static_init_MFCDCount_135() -> MFCDCount_135_SyncCell<i32> {
    MFCDCount_135_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDCount_135: std::sync::OnceLock<MFCDCount_135_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDCount_135_get() -> &'static i32 {
    &MFCDCount_135.get_or_init(|| unsafe { __static_init_MFCDCount_135() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDCount_135_get_mut() -> &'static mut i32 {
    let cell = MFCDCount_135.get_or_init(|| unsafe { __static_init_MFCDCount_135() });
    &mut (*(cell as *const MFCDCount_135_SyncCell<i32> as *mut MFCDCount_135_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDLastLen_136_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDLastLen_136_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDLastLen_136_SyncCell<T> {}
unsafe impl<T> Send for MFCDLastLen_136_SyncCell<T> {}

unsafe fn __static_init_MFCDLastLen_136() -> MFCDLastLen_136_SyncCell<i32> {
    MFCDLastLen_136_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDLastLen_136: std::sync::OnceLock<MFCDLastLen_136_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastLen_136_get() -> &'static i32 {
    &MFCDLastLen_136.get_or_init(|| unsafe { __static_init_MFCDLastLen_136() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastLen_136_get_mut() -> &'static mut i32 {
    let cell = MFCDLastLen_136.get_or_init(|| unsafe { __static_init_MFCDLastLen_136() });
    &mut (*(cell as *const MFCDLastLen_136_SyncCell<i32> as *mut MFCDLastLen_136_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MFCDLastChecksum_137_SyncCell<T>(T);
impl<T> std::ops::Deref for MFCDLastChecksum_137_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MFCDLastChecksum_137_SyncCell<T> {}
unsafe impl<T> Send for MFCDLastChecksum_137_SyncCell<T> {}

unsafe fn __static_init_MFCDLastChecksum_137() -> MFCDLastChecksum_137_SyncCell<i32> {
    MFCDLastChecksum_137_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MFCDLastChecksum_137: std::sync::OnceLock<MFCDLastChecksum_137_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastChecksum_137_get() -> &'static i32 {
    &MFCDLastChecksum_137.get_or_init(|| unsafe { __static_init_MFCDLastChecksum_137() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MFCDLastChecksum_137_get_mut() -> &'static mut i32 {
    let cell = MFCDLastChecksum_137.get_or_init(|| unsafe { __static_init_MFCDLastChecksum_137() });
    &mut (*(cell as *const MFCDLastChecksum_137_SyncCell<i32> as *mut MFCDLastChecksum_137_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentCount_138_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentCount_138_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentCount_138_SyncCell<T> {}
unsafe impl<T> Send for TranslucentCount_138_SyncCell<T> {}

unsafe fn __static_init_TranslucentCount_138() -> TranslucentCount_138_SyncCell<i32> {
    TranslucentCount_138_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentCount_138: std::sync::OnceLock<TranslucentCount_138_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentCount_138_get() -> &'static i32 {
    &TranslucentCount_138.get_or_init(|| unsafe { __static_init_TranslucentCount_138() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentCount_138_get_mut() -> &'static mut i32 {
    let cell = TranslucentCount_138.get_or_init(|| unsafe { __static_init_TranslucentCount_138() });
    &mut (*(cell as *const TranslucentCount_138_SyncCell<i32> as *mut TranslucentCount_138_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentLastCount_139_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentLastCount_139_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentLastCount_139_SyncCell<T> {}
unsafe impl<T> Send for TranslucentLastCount_139_SyncCell<T> {}

unsafe fn __static_init_TranslucentLastCount_139() -> TranslucentLastCount_139_SyncCell<i32> {
    TranslucentLastCount_139_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentLastCount_139: std::sync::OnceLock<TranslucentLastCount_139_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCount_139_get() -> &'static i32 {
    &TranslucentLastCount_139.get_or_init(|| unsafe { __static_init_TranslucentLastCount_139() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCount_139_get_mut() -> &'static mut i32 {
    let cell = TranslucentLastCount_139.get_or_init(|| unsafe { __static_init_TranslucentLastCount_139() });
    &mut (*(cell as *const TranslucentLastCount_139_SyncCell<i32> as *mut TranslucentLastCount_139_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentLastDestNonnull_140_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentLastDestNonnull_140_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentLastDestNonnull_140_SyncCell<T> {}
unsafe impl<T> Send for TranslucentLastDestNonnull_140_SyncCell<T> {}

unsafe fn __static_init_TranslucentLastDestNonnull_140() -> TranslucentLastDestNonnull_140_SyncCell<i32> {
    TranslucentLastDestNonnull_140_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentLastDestNonnull_140: std::sync::OnceLock<TranslucentLastDestNonnull_140_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastDestNonnull_140_get() -> &'static i32 {
    &TranslucentLastDestNonnull_140.get_or_init(|| unsafe { __static_init_TranslucentLastDestNonnull_140() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastDestNonnull_140_get_mut() -> &'static mut i32 {
    let cell = TranslucentLastDestNonnull_140.get_or_init(|| unsafe { __static_init_TranslucentLastDestNonnull_140() });
    &mut (*(cell as *const TranslucentLastDestNonnull_140_SyncCell<i32> as *mut TranslucentLastDestNonnull_140_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TranslucentLastCycleSum_141_SyncCell<T>(T);
impl<T> std::ops::Deref for TranslucentLastCycleSum_141_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TranslucentLastCycleSum_141_SyncCell<T> {}
unsafe impl<T> Send for TranslucentLastCycleSum_141_SyncCell<T> {}

unsafe fn __static_init_TranslucentLastCycleSum_141() -> TranslucentLastCycleSum_141_SyncCell<i32> {
    TranslucentLastCycleSum_141_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TranslucentLastCycleSum_141: std::sync::OnceLock<TranslucentLastCycleSum_141_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCycleSum_141_get() -> &'static i32 {
    &TranslucentLastCycleSum_141.get_or_init(|| unsafe { __static_init_TranslucentLastCycleSum_141() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TranslucentLastCycleSum_141_get_mut() -> &'static mut i32 {
    let cell = TranslucentLastCycleSum_141.get_or_init(|| unsafe { __static_init_TranslucentLastCycleSum_141() });
    &mut (*(cell as *const TranslucentLastCycleSum_141_SyncCell<i32> as *mut TranslucentLastCycleSum_141_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingCount_142_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingCount_142_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingCount_142_SyncCell<T> {}
unsafe impl<T> Send for FadingCount_142_SyncCell<T> {}

unsafe fn __static_init_FadingCount_142() -> FadingCount_142_SyncCell<i32> {
    FadingCount_142_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadingCount_142: std::sync::OnceLock<FadingCount_142_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingCount_142_get() -> &'static i32 {
    &FadingCount_142.get_or_init(|| unsafe { __static_init_FadingCount_142() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingCount_142_get_mut() -> &'static mut i32 {
    let cell = FadingCount_142.get_or_init(|| unsafe { __static_init_FadingCount_142() });
    &mut (*(cell as *const FadingCount_142_SyncCell<i32> as *mut FadingCount_142_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingLastColor_143_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingLastColor_143_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingLastColor_143_SyncCell<T> {}
unsafe impl<T> Send for FadingLastColor_143_SyncCell<T> {}

unsafe fn __static_init_FadingLastColor_143() -> FadingLastColor_143_SyncCell<i32> {
    FadingLastColor_143_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadingLastColor_143: std::sync::OnceLock<FadingLastColor_143_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingLastColor_143_get() -> &'static i32 {
    &FadingLastColor_143.get_or_init(|| unsafe { __static_init_FadingLastColor_143() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingLastColor_143_get_mut() -> &'static mut i32 {
    let cell = FadingLastColor_143.get_or_init(|| unsafe { __static_init_FadingLastColor_143() });
    &mut (*(cell as *const FadingLastColor_143_SyncCell<i32> as *mut FadingLastColor_143_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FadingLastFrac_144_SyncCell<T>(T);
impl<T> std::ops::Deref for FadingLastFrac_144_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FadingLastFrac_144_SyncCell<T> {}
unsafe impl<T> Send for FadingLastFrac_144_SyncCell<T> {}

unsafe fn __static_init_FadingLastFrac_144() -> FadingLastFrac_144_SyncCell<i32> {
    FadingLastFrac_144_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FadingLastFrac_144: std::sync::OnceLock<FadingLastFrac_144_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FadingLastFrac_144_get() -> &'static i32 {
    &FadingLastFrac_144.get_or_init(|| unsafe { __static_init_FadingLastFrac_144() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FadingLastFrac_144_get_mut() -> &'static mut i32 {
    let cell = FadingLastFrac_144.get_or_init(|| unsafe { __static_init_FadingLastFrac_144() });
    &mut (*(cell as *const FadingLastFrac_144_SyncCell<i32> as *mut FadingLastFrac_144_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LockCount_145_SyncCell<T>(T);
impl<T> std::ops::Deref for LockCount_145_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LockCount_145_SyncCell<T> {}
unsafe impl<T> Send for LockCount_145_SyncCell<T> {}

unsafe fn __static_init_LockCount_145() -> LockCount_145_SyncCell<i32> {
    LockCount_145_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static LockCount_145: std::sync::OnceLock<LockCount_145_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LockCount_145_get() -> &'static i32 {
    &LockCount_145.get_or_init(|| unsafe { __static_init_LockCount_145() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LockCount_145_get_mut() -> &'static mut i32 {
    let cell = LockCount_145.get_or_init(|| unsafe { __static_init_LockCount_145() });
    &mut (*(cell as *const LockCount_145_SyncCell<i32> as *mut LockCount_145_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnlockCount_146_SyncCell<T>(T);
impl<T> std::ops::Deref for UnlockCount_146_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnlockCount_146_SyncCell<T> {}
unsafe impl<T> Send for UnlockCount_146_SyncCell<T> {}

unsafe fn __static_init_UnlockCount_146() -> UnlockCount_146_SyncCell<i32> {
    UnlockCount_146_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnlockCount_146: std::sync::OnceLock<UnlockCount_146_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnlockCount_146_get() -> &'static i32 {
    &UnlockCount_146.get_or_init(|| unsafe { __static_init_UnlockCount_146() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnlockCount_146_get_mut() -> &'static mut i32 {
    let cell = UnlockCount_146.get_or_init(|| unsafe { __static_init_UnlockCount_146() });
    &mut (*(cell as *const UnlockCount_146_SyncCell<i32> as *mut UnlockCount_146_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LockResult_147_SyncCell<T>(T);
impl<T> std::ops::Deref for LockResult_147_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LockResult_147_SyncCell<T> {}
unsafe impl<T> Send for LockResult_147_SyncCell<T> {}

unsafe fn __static_init_LockResult_147() -> LockResult_147_SyncCell<i32> {
    LockResult_147_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static LockResult_147: std::sync::OnceLock<LockResult_147_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LockResult_147_get() -> &'static i32 {
    &LockResult_147.get_or_init(|| unsafe { __static_init_LockResult_147() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LockResult_147_get_mut() -> &'static mut i32 {
    let cell = LockResult_147.get_or_init(|| unsafe { __static_init_LockResult_147() });
    &mut (*(cell as *const LockResult_147_SyncCell<i32> as *mut LockResult_147_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTech_148_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTech_148_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTech_148_SyncCell<T> {}
unsafe impl<T> Send for StubTech_148_SyncCell<T> {}

unsafe fn __static_init_StubTech_148() -> StubTech_148_SyncCell<TechnoTypeClass> {
    StubTech_148_SyncCell(unsafe {
        {
            let mut __v: TechnoTypeClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static StubTech_148: std::sync::OnceLock<StubTech_148_SyncCell<TechnoTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTech_148_get() -> &'static TechnoTypeClass {
    &StubTech_148.get_or_init(|| unsafe { __static_init_StubTech_148() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTech_148_get_mut() -> &'static mut TechnoTypeClass {
    let cell = StubTech_148.get_or_init(|| unsafe { __static_init_StubTech_148() });
    &mut (*(cell as *const StubTech_148_SyncCell<TechnoTypeClass> as *mut StubTech_148_SyncCell<TechnoTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTechPresent_149_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTechPresent_149_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTechPresent_149_SyncCell<T> {}
unsafe impl<T> Send for StubTechPresent_149_SyncCell<T> {}

unsafe fn __static_init_StubTechPresent_149() -> StubTechPresent_149_SyncCell<i32> {
    StubTechPresent_149_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubTechPresent_149: std::sync::OnceLock<StubTechPresent_149_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTechPresent_149_get() -> &'static i32 {
    &StubTechPresent_149.get_or_init(|| unsafe { __static_init_StubTechPresent_149() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTechPresent_149_get_mut() -> &'static mut i32 {
    let cell = StubTechPresent_149.get_or_init(|| unsafe { __static_init_StubTechPresent_149() });
    &mut (*(cell as *const StubTechPresent_149_SyncCell<i32> as *mut StubTechPresent_149_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTechCanBuild_150_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTechCanBuild_150_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTechCanBuild_150_SyncCell<T> {}
unsafe impl<T> Send for StubTechCanBuild_150_SyncCell<T> {}

unsafe fn __static_init_StubTechCanBuild_150() -> StubTechCanBuild_150_SyncCell<i32> {
    StubTechCanBuild_150_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubTechCanBuild_150: std::sync::OnceLock<StubTechCanBuild_150_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTechCanBuild_150_get() -> &'static i32 {
    &StubTechCanBuild_150.get_or_init(|| unsafe { __static_init_StubTechCanBuild_150() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTechCanBuild_150_get_mut() -> &'static mut i32 {
    let cell = StubTechCanBuild_150.get_or_init(|| unsafe { __static_init_StubTechCanBuild_150() });
    &mut (*(cell as *const StubTechCanBuild_150_SyncCell<i32> as *mut StubTechCanBuild_150_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFactory_151_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFactory_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFactory_151_SyncCell<T> {}
unsafe impl<T> Send for StubFactory_151_SyncCell<T> {}

unsafe fn __static_init_StubFactory_151() -> StubFactory_151_SyncCell<FactoryClass> {
    StubFactory_151_SyncCell(unsafe {
        {
            let mut __v: FactoryClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static StubFactory_151: std::sync::OnceLock<StubFactory_151_SyncCell<FactoryClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFactory_151_get() -> &'static FactoryClass {
    &StubFactory_151.get_or_init(|| unsafe { __static_init_StubFactory_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFactory_151_get_mut() -> &'static mut FactoryClass {
    let cell = StubFactory_151.get_or_init(|| unsafe { __static_init_StubFactory_151() });
    &mut (*(cell as *const StubFactory_151_SyncCell<FactoryClass> as *mut StubFactory_151_SyncCell<FactoryClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubFactoryPresent_152_SyncCell<T>(T);
impl<T> std::ops::Deref for StubFactoryPresent_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubFactoryPresent_152_SyncCell<T> {}
unsafe impl<T> Send for StubFactoryPresent_152_SyncCell<T> {}

unsafe fn __static_init_StubFactoryPresent_152() -> StubFactoryPresent_152_SyncCell<i32> {
    StubFactoryPresent_152_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubFactoryPresent_152: std::sync::OnceLock<StubFactoryPresent_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubFactoryPresent_152_get() -> &'static i32 {
    &StubFactoryPresent_152.get_or_init(|| unsafe { __static_init_StubFactoryPresent_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubFactoryPresent_152_get_mut() -> &'static mut i32 {
    let cell = StubFactoryPresent_152.get_or_init(|| unsafe { __static_init_StubFactoryPresent_152() });
    &mut (*(cell as *const StubFactoryPresent_152_SyncCell<i32> as *mut StubFactoryPresent_152_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubHackPrevented_153_SyncCell<T>(T);
impl<T> std::ops::Deref for StubHackPrevented_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubHackPrevented_153_SyncCell<T> {}
unsafe impl<T> Send for StubHackPrevented_153_SyncCell<T> {}

unsafe fn __static_init_StubHackPrevented_153() -> StubHackPrevented_153_SyncCell<i32> {
    StubHackPrevented_153_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubHackPrevented_153: std::sync::OnceLock<StubHackPrevented_153_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubHackPrevented_153_get() -> &'static i32 {
    &StubHackPrevented_153.get_or_init(|| unsafe { __static_init_StubHackPrevented_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubHackPrevented_153_get_mut() -> &'static mut i32 {
    let cell = StubHackPrevented_153.get_or_init(|| unsafe { __static_init_StubHackPrevented_153() });
    &mut (*(cell as *const StubHackPrevented_153_SyncCell<i32> as *mut StubHackPrevented_153_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuilder_154_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuilder_154_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuilder_154_SyncCell<T> {}
unsafe impl<T> Send for StubBuilder_154_SyncCell<T> {}

unsafe fn __static_init_StubBuilder_154() -> StubBuilder_154_SyncCell<BuildingClass> {
    StubBuilder_154_SyncCell(unsafe {  <BuildingClass>::default()
    })
}

/// The static, initialised exactly once.
pub static StubBuilder_154: std::sync::OnceLock<StubBuilder_154_SyncCell<BuildingClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuilder_154_get() -> &'static BuildingClass {
    &StubBuilder_154.get_or_init(|| unsafe { __static_init_StubBuilder_154() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuilder_154_get_mut() -> &'static mut BuildingClass {
    let cell = StubBuilder_154.get_or_init(|| unsafe { __static_init_StubBuilder_154() });
    &mut (*(cell as *const StubBuilder_154_SyncCell<BuildingClass> as *mut StubBuilder_154_SyncCell<BuildingClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBuilderPresent_155_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBuilderPresent_155_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBuilderPresent_155_SyncCell<T> {}
unsafe impl<T> Send for StubBuilderPresent_155_SyncCell<T> {}

unsafe fn __static_init_StubBuilderPresent_155() -> StubBuilderPresent_155_SyncCell<i32> {
    StubBuilderPresent_155_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubBuilderPresent_155: std::sync::OnceLock<StubBuilderPresent_155_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBuilderPresent_155_get() -> &'static i32 {
    &StubBuilderPresent_155.get_or_init(|| unsafe { __static_init_StubBuilderPresent_155() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBuilderPresent_155_get_mut() -> &'static mut i32 {
    let cell = StubBuilderPresent_155.get_or_init(|| unsafe { __static_init_StubBuilderPresent_155() });
    &mut (*(cell as *const StubBuilderPresent_155_SyncCell<i32> as *mut StubBuilderPresent_155_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FactoryPool_156_SyncCell<T>(T);
impl<T> std::ops::Deref for FactoryPool_156_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FactoryPool_156_SyncCell<T> {}
unsafe impl<T> Send for FactoryPool_156_SyncCell<T> {}

unsafe fn __static_init_FactoryPool_156() -> FactoryPool_156_SyncCell<[FactoryClass; 64]> {
    FactoryPool_156_SyncCell(unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: FactoryClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static FactoryPool_156: std::sync::OnceLock<FactoryPool_156_SyncCell<[FactoryClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FactoryPool_156_get() -> &'static [FactoryClass; 64] {
    &FactoryPool_156.get_or_init(|| unsafe { __static_init_FactoryPool_156() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FactoryPool_156_get_mut() -> &'static mut [FactoryClass; 64] {
    let cell = FactoryPool_156.get_or_init(|| unsafe { __static_init_FactoryPool_156() });
    &mut (*(cell as *const FactoryPool_156_SyncCell<[FactoryClass; 64]> as *mut FactoryPool_156_SyncCell<[FactoryClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubScheme_157_SyncCell<T>(T);
impl<T> std::ops::Deref for StubScheme_157_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubScheme_157_SyncCell<T> {}
unsafe impl<T> Send for StubScheme_157_SyncCell<T> {}

unsafe fn __static_init_StubScheme_157() -> StubScheme_157_SyncCell<RemapControlType> {
    StubScheme_157_SyncCell(unsafe {  RemapControlType { Color: 7 }
    })
}

/// The static, initialised exactly once.
pub static StubScheme_157: std::sync::OnceLock<StubScheme_157_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubScheme_157_get() -> &'static RemapControlType {
    &StubScheme_157.get_or_init(|| unsafe { __static_init_StubScheme_157() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubScheme_157_get_mut() -> &'static mut RemapControlType {
    let cell = StubScheme_157.get_or_init(|| unsafe { __static_init_StubScheme_157() });
    &mut (*(cell as *const StubScheme_157_SyncCell<RemapControlType> as *mut StubScheme_157_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PipShapes_35_SyncCell<T>(T);
impl<T> std::ops::Deref for PipShapes_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PipShapes_35_SyncCell<T> {}
unsafe impl<T> Send for PipShapes_35_SyncCell<T> {}

unsafe fn __static_init_PipShapes_35() -> PipShapes_35_SyncCell<*const c_void> {
    PipShapes_35_SyncCell(unsafe {  (152109056_u32 as *const c_void)
    })
}

/// The static, initialised exactly once.
pub static PipShapes_35: std::sync::OnceLock<PipShapes_35_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_35_get() -> &'static *const c_void {
    &PipShapes_35.get_or_init(|| unsafe { __static_init_PipShapes_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_35_get_mut() -> &'static mut *const c_void {
    let cell = PipShapes_35.get_or_init(|| unsafe { __static_init_PipShapes_35() });
    &mut (*(cell as *const PipShapes_35_SyncCell<*const c_void> as *mut PipShapes_35_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Factories_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Factories_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Factories_34_SyncCell<T> {}
unsafe impl<T> Send for Factories_34_SyncCell<T> {}

unsafe fn __static_init_Factories_34() -> Factories_34_SyncCell<FactoryListClass> {
    Factories_34_SyncCell(unsafe {  <FactoryListClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Factories_34: std::sync::OnceLock<Factories_34_SyncCell<FactoryListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Factories_34_get() -> &'static FactoryListClass {
    &Factories_34.get_or_init(|| unsafe { __static_init_Factories_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Factories_34_get_mut() -> &'static mut FactoryListClass {
    let cell = Factories_34.get_or_init(|| unsafe { __static_init_Factories_34() });
    &mut (*(cell as *const Factories_34_SyncCell<FactoryListClass> as *mut Factories_34_SyncCell<FactoryListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OutList_36_SyncCell<T>(T);
impl<T> std::ops::Deref for OutList_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OutList_36_SyncCell<T> {}
unsafe impl<T> Send for OutList_36_SyncCell<T> {}

unsafe fn __static_init_OutList_36() -> OutList_36_SyncCell<EventListClass> {
    OutList_36_SyncCell(unsafe {
        {
            let mut __v: EventListClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OutList_36: std::sync::OnceLock<OutList_36_SyncCell<EventListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OutList_36_get() -> &'static EventListClass {
    &OutList_36.get_or_init(|| unsafe { __static_init_OutList_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OutList_36_get_mut() -> &'static mut EventListClass {
    let cell = OutList_36.get_or_init(|| unsafe { __static_init_OutList_36() });
    &mut (*(cell as *const OutList_36_SyncCell<EventListClass> as *mut OutList_36_SyncCell<EventListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_38_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_38_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_38_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_38() -> SeenBuff_38_SyncCell<GraphicViewPortClass> {
    SeenBuff_38_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_38: std::sync::OnceLock<SeenBuff_38_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_38_get() -> &'static GraphicViewPortClass {
    &SeenBuff_38.get_or_init(|| unsafe { __static_init_SeenBuff_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_38_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_38.get_or_init(|| unsafe { __static_init_SeenBuff_38() });
    &mut (*(cell as *const SeenBuff_38_SyncCell<GraphicViewPortClass> as *mut SeenBuff_38_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_37_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_37_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_37_SyncCell<T> {}

unsafe fn __static_init_LogicPage_37() -> LogicPage_37_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_37_SyncCell(unsafe {
        (&raw mut (*SeenBuff_38_get_mut())
            as *mut GraphicViewPortClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_37: std::sync::OnceLock<LogicPage_37_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_37_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_37.get_or_init(|| unsafe { __static_init_LogicPage_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_37_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_37.get_or_init(|| unsafe { __static_init_LogicPage_37() });
    &mut (*(cell as *const LogicPage_37_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_37_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OtherPage_158_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_158_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_158_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_158_SyncCell<T> {}

unsafe fn __static_init_OtherPage_158() -> OtherPage_158_SyncCell<GraphicViewPortClass> {
    OtherPage_158_SyncCell(unsafe {
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OtherPage_158: std::sync::OnceLock<OtherPage_158_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_158_get() -> &'static GraphicViewPortClass {
    &OtherPage_158.get_or_init(|| unsafe { __static_init_OtherPage_158() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_158_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_158.get_or_init(|| unsafe { __static_init_OtherPage_158() });
    &mut (*(cell as *const OtherPage_158_SyncCell<GraphicViewPortClass> as *mut OtherPage_158_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OriginalPalette_39_SyncCell<T>(T);
impl<T> std::ops::Deref for OriginalPalette_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OriginalPalette_39_SyncCell<T> {}
unsafe impl<T> Send for OriginalPalette_39_SyncCell<T> {}

unsafe fn __static_init_OriginalPalette_39() -> OriginalPalette_39_SyncCell<PaletteClass> {
    OriginalPalette_39_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OriginalPalette_39: std::sync::OnceLock<OriginalPalette_39_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_39_get() -> &'static PaletteClass {
    &OriginalPalette_39.get_or_init(|| unsafe { __static_init_OriginalPalette_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OriginalPalette_39_get_mut() -> &'static mut PaletteClass {
    let cell = OriginalPalette_39.get_or_init(|| unsafe { __static_init_OriginalPalette_39() });
    &mut (*(cell as *const OriginalPalette_39_SyncCell<PaletteClass> as *mut OriginalPalette_39_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_40_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_40_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_40_SyncCell<T> {}

unsafe fn __static_init_GamePalette_40() -> GamePalette_40_SyncCell<PaletteClass> {
    GamePalette_40_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static GamePalette_40: std::sync::OnceLock<GamePalette_40_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_40_get() -> &'static PaletteClass {
    &GamePalette_40.get_or_init(|| unsafe { __static_init_GamePalette_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_40_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_40.get_or_init(|| unsafe { __static_init_GamePalette_40() });
    &mut (*(cell as *const GamePalette_40_SyncCell<PaletteClass> as *mut GamePalette_40_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_55_SyncCell<T> {}
unsafe impl<T> Send for Map_55_SyncCell<T> {}

unsafe fn __static_init_Map_55() -> Map_55_SyncCell<DisplayStubClass> {
    Map_55_SyncCell(unsafe {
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
pub static Map_55: std::sync::OnceLock<Map_55_SyncCell<DisplayStubClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_55_get() -> &'static DisplayStubClass {
    &Map_55.get_or_init(|| unsafe { __static_init_Map_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_55_get_mut() -> &'static mut DisplayStubClass {
    let cell = Map_55.get_or_init(|| unsafe { __static_init_Map_55() });
    &mut (*(cell as *const Map_55_SyncCell<DisplayStubClass> as *mut Map_55_SyncCell<DisplayStubClass>)).0
}
pub unsafe fn Speak_159(mut vox: VoxType) {
    (*SpeakLast_63_get_mut()) = (vox as i32);
    (*SpeakCount_62_get_mut()).postfix_inc();
}
pub unsafe fn Sound_Effect_160(mut voc: VocType) {
    (*SoundLast_65_get_mut()) = (voc as i32);
    (*SoundCount_64_get_mut()).postfix_inc();
}
pub unsafe fn Set_Default_Mouse_161(mut mouse: MouseType, mut hide: bool) {
    (*SetDefaultMouseLast_68_get_mut()) = (mouse as i32);
    (*SetDefaultMouseLastHide_69_get_mut()) =
        if hide { 1 } else { 0 };
    (*SetDefaultMouseCount_67_get_mut()).postfix_inc();
}
pub unsafe fn Unselect_All_162() {
    (*UnselectAllCount_70_get_mut()).postfix_inc();
}
pub unsafe fn Coord_Cell_163(mut coord: i32) -> i32 {
    (*CoordCellLast_72_get_mut()) = coord;
    (*CoordCellCount_71_get_mut()).postfix_inc();
    return (coord);
}
pub unsafe fn Is_Zoomed_164() -> bool {
    return ((*ZoomedFlag_73_get_mut()) != (0));
}
pub unsafe fn Spy_Next_House_165() -> bool {
    return ((*SpyNextFlag_74_get_mut()) != (0));
}
pub unsafe fn Spying_On_House_166() -> bool {
    return ((*SpyingFlag_75_get_mut()) != (0));
}
pub unsafe fn Is_Player_Names_167() -> bool {
    return ((*PlayerNamesFlag_76_get_mut()) != (0));
}
pub unsafe fn Player_Names_168(mut on: i32) {
    (*PlayerNamesLast_78_get_mut()) = on;
    (*PlayerNamesCount_77_get_mut()).postfix_inc();
    (*PlayerNamesFlag_76_get_mut()) = on;
}
pub unsafe fn Zoom_Mode_169(mut cell: i32) {
    (*ZoomModeLast_80_get_mut()) = (cell as i32);
    (*ZoomModeCount_79_get_mut()).postfix_inc();
}
pub unsafe fn BStart_170(mut bench: BenchType) {
    (*BenchLast_83_get_mut()) = (bench as i32);
    (*BStartCount_81_get_mut()).postfix_inc();
}
pub unsafe fn BEnd_171(mut bench: BenchType) {
    (*BenchLast_83_get_mut()) = (bench as i32);
    (*BEndCount_82_get_mut()).postfix_inc();
}
pub unsafe fn _makepath_172(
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
struct StubIOBuffer_174_SyncCell<T>(T);
impl<T> std::ops::Deref for StubIOBuffer_174_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubIOBuffer_174_SyncCell<T> {}
unsafe impl<T> Send for StubIOBuffer_174_SyncCell<T> {}

unsafe fn __static_init_StubIOBuffer_174() -> StubIOBuffer_174_SyncCell<[u8; 16384]> {
    StubIOBuffer_174_SyncCell(unsafe {  [0_u8; 16384]
    })
}

/// The static, initialised exactly once.
pub static StubIOBuffer_174: std::sync::OnceLock<StubIOBuffer_174_SyncCell<[u8; 16384]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubIOBuffer_174_get() -> &'static [u8; 16384] {
    &StubIOBuffer_174.get_or_init(|| unsafe { __static_init_StubIOBuffer_174() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubIOBuffer_174_get_mut() -> &'static mut [u8; 16384] {
    let cell = StubIOBuffer_174.get_or_init(|| unsafe { __static_init_StubIOBuffer_174() });
    &mut (*(cell as *const StubIOBuffer_174_SyncCell<[u8; 16384]> as *mut StubIOBuffer_174_SyncCell<[u8; 16384]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubIOLen_175_SyncCell<T>(T);
impl<T> std::ops::Deref for StubIOLen_175_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubIOLen_175_SyncCell<T> {}
unsafe impl<T> Send for StubIOLen_175_SyncCell<T> {}

unsafe fn __static_init_StubIOLen_175() -> StubIOLen_175_SyncCell<i32> {
    StubIOLen_175_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubIOLen_175: std::sync::OnceLock<StubIOLen_175_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubIOLen_175_get() -> &'static i32 {
    &StubIOLen_175.get_or_init(|| unsafe { __static_init_StubIOLen_175() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubIOLen_175_get_mut() -> &'static mut i32 {
    let cell = StubIOLen_175.get_or_init(|| unsafe { __static_init_StubIOLen_175() });
    &mut (*(cell as *const StubIOLen_175_SyncCell<i32> as *mut StubIOLen_175_SyncCell<i32>)).0
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut c_void, mut len: i32) -> i32 {
        let mut n: i32 = len;
        if ((n) > (*StubIOLen_175_get_mut())) {
            n = (*StubIOLen_175_get_mut());
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy(
                        ((*StubIOBuffer_174_get_mut())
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
                        ((*StubIOBuffer_174_get_mut())
                            .as_mut_ptr() as *mut c_void),
                        __tmp_2,
                    )
                }
                ((*StubIOBuffer_174_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
        (*StubIOLen_175_get_mut()) = n;
    }
}

impl FactoryListClass {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut id: i32) -> *mut FactoryClass {
        if ((id) < (0)) || ((id) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*FactoryPool_156_get_mut())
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
        if ((*StubTechCanBuild_150_get_mut()) != 0) {
            return ((&raw mut (*StubTech_148_get_mut())
                as *mut TechnoTypeClass) as *mut c_void);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn Fetch_Techno_Type_176(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    if ((*StubTechPresent_149_get_mut()) != 0) {
        return (&raw mut (*StubTech_148_get_mut())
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
        if !((*init_179_get_mut())[(idx) as usize] != 0) {
            (*types_178_get_mut())[(idx) as usize].House =
                house;
            (*houses_177_get_mut())[(idx) as usize].Class =
                (&mut (*types_178_get_mut())[(idx) as usize]
                    as *mut HouseTypeStub);
            (*init_179_get_mut())[(idx) as usize] = 1;
        }
        return (&mut (*houses_177_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
pub unsafe fn Remap_Table(this: *mut Self, mut a: bool, mut remap: i32) -> *mut c_void {
        return ((((65536) + (remap)) as u32) as *mut c_void);
    }
pub unsafe fn Fetch_Factory(this: *mut Self, mut type_: RTTIType) -> *mut FactoryClass {
        if ((*StubFactoryPresent_152_get_mut()) != 0) {
            return (&raw mut (*StubFactory_151_get_mut())
                as *mut FactoryClass);
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Is_Hack_Prevented(this: *mut Self, mut type_: RTTIType, mut id: i32) -> bool {
        return ((*StubHackPrevented_153_get_mut()) != (0));
    }
pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut pending: *mut BuildingClass,
    ) {
        (*ManualPlaceCount_66_get_mut()).postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct houses_177_SyncCell<T>(T);
impl<T> std::ops::Deref for houses_177_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for houses_177_SyncCell<T> {}
unsafe impl<T> Send for houses_177_SyncCell<T> {}

unsafe fn __static_init_houses_177() -> houses_177_SyncCell<[HouseClass; 16]> {
    houses_177_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static houses_177: std::sync::OnceLock<houses_177_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn houses_177_get() -> &'static [HouseClass; 16] {
    &houses_177.get_or_init(|| unsafe { __static_init_houses_177() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn houses_177_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = houses_177.get_or_init(|| unsafe { __static_init_houses_177() });
    &mut (*(cell as *const houses_177_SyncCell<[HouseClass; 16]> as *mut houses_177_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct types_178_SyncCell<T>(T);
impl<T> std::ops::Deref for types_178_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for types_178_SyncCell<T> {}
unsafe impl<T> Send for types_178_SyncCell<T> {}

unsafe fn __static_init_types_178() -> types_178_SyncCell<[HouseTypeStub; 16]> {
    types_178_SyncCell(unsafe {  [<HouseTypeStub>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static types_178: std::sync::OnceLock<types_178_SyncCell<[HouseTypeStub; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn types_178_get() -> &'static [HouseTypeStub; 16] {
    &types_178.get_or_init(|| unsafe { __static_init_types_178() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn types_178_get_mut() -> &'static mut [HouseTypeStub; 16] {
    let cell = types_178.get_or_init(|| unsafe { __static_init_types_178() });
    &mut (*(cell as *const types_178_SyncCell<[HouseTypeStub; 16]> as *mut types_178_SyncCell<[HouseTypeStub; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct init_179_SyncCell<T>(T);
impl<T> std::ops::Deref for init_179_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for init_179_SyncCell<T> {}
unsafe impl<T> Send for init_179_SyncCell<T> {}

unsafe fn __static_init_init_179() -> init_179_SyncCell<[i32; 16]> {
    init_179_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static init_179: std::sync::OnceLock<init_179_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn init_179_get() -> &'static [i32; 16] {
    &init_179.get_or_init(|| unsafe { __static_init_init_179() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn init_179_get_mut() -> &'static mut [i32; 16] {
    let cell = init_179.get_or_init(|| unsafe { __static_init_init_179() });
    &mut (*(cell as *const init_179_SyncCell<[i32; 16]> as *mut init_179_SyncCell<[i32; 16]>)).0
}

impl EventListClass {
    pub unsafe fn Add(this: *mut Self, ev: *const EventClass) {
        (*this).Last = (*ev);
        (*this).Count.postfix_inc();
    }
}

pub unsafe fn Build_Translucent_Table_180(
    palette: *const PaletteClass,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut c_void,
) -> *mut c_void {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = ((32) * (3));
        'loop_: while ((i) < (((32) + (7)) * (3))) {
            'for_body: {
                sum += ((*palette).data[(i) as usize] as i32);
            }
            i.postfix_inc();
        }
    }
    (*TranslucentLastCycleSum_141_get_mut()) = sum;
    (*TranslucentLastCount_139_get_mut()) = count;
    (*TranslucentLastDestNonnull_140_get_mut()) =
        if !((buffer).is_null()) { 1 } else { 0 };
    (*TranslucentCount_138_get_mut()).postfix_inc();
    return (buffer);
}
pub unsafe fn Conquer_Build_Fading_Table_181(
    palette: *const PaletteClass,
    mut dest: *mut c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut c_void {
    (*FadingLastColor_143_get_mut()) = color;
    (*FadingLastFrac_144_get_mut()) = frac;
    (*FadingCount_142_get_mut()).postfix_inc();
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
        (*MFCDLastLen_136_get_mut()) = len;
        (*MFCDLastChecksum_137_get_mut()) = sum;
        (*MFCDCount_135_get_mut()).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*MFCDSlotCount_134_get_mut()))
            {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*MFCDNames_133_get_mut())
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
        let mut slot: i32 = (*MFCDSlotCount_134_get_mut());
        if ((slot) < (64)) {
            (unsafe {
                cnc_strncpy(
                    (*MFCDNames_133_get_mut())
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
            (*MFCDNames_133_get_mut())[(slot) as usize]
                [(31) as usize] = ('\0' as c_char);
            (*MFCDSlotCount_134_get_mut()).postfix_inc();
        }
        return ((((131072) + ((slot) * (16))) as u32) as *const c_void);
    }
}
pub unsafe fn Record_Draw_183(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut remapper: *const c_void,
    mut translucent: *const c_void,
) {
    (*DrawLastShape_125_get_mut()) =
        (shapefile as u32).clone();
    (*DrawLastNum_126_get_mut()) = shapenum;
    (*DrawLastX_127_get_mut()) = x;
    (*DrawLastY_128_get_mut()) = y;
    (*DrawLastWindow_129_get_mut()) = (window as i32);
    (*DrawLastFlags_130_get_mut()) = (flags as i32);
    (*DrawLastHasRemap_131_get_mut()) =
        if !((remapper).is_null()) { 1 } else { 0 };
    (*DrawLastHasTrans_132_get_mut()) =
        if !((translucent).is_null()) { 1 } else { 0 };
    (*DrawCount_124_get_mut()).postfix_inc();
}
pub unsafe fn CC_Draw_Shape_184(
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
        Record_Draw_183(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}

pub unsafe fn Hires_Retrieve_185(mut name: *const c_char) -> *const c_void {
    (*StubHiresCounter_60_get_mut()) =
        (*StubHiresCounter_60_get_mut()).wrapping_add(256_u32);
    return ((*StubHiresCounter_60_get_mut())
        as *const c_void);
}
pub unsafe fn Set_Font_186(mut font: *const c_void) -> *mut c_void {
    let mut old: *const c_void =
        (*StubCurrentFont_57_get_mut());
    (*StubCurrentFont_57_get_mut()) = font;
    return (old as *mut c_void);
}
pub unsafe fn Get_Resolution_Factor_187() -> i32 {
    return (*StubResolutionFactor_56_get_mut());
}
pub unsafe fn Get_Build_Frame_Height_188(mut shapefile: *const c_void) -> i32 {
    return (24);
}
pub unsafe fn Fading_Table_Name_189(
    mut base: *const c_char,
    mut theater: TheaterType,
) -> *const c_char {
    (unsafe {
        cnc_snprintf(
            (*StubFadingName_59_get_mut()).as_mut_ptr()
                as *mut c_char,
            ::std::mem::size_of::<[c_char; 256]>() as usize,
            c"%s%s".as_ptr() as *const c_char,
            (base),
            ((*Theaters_26_get_mut())
                [(theater as i32) as usize]
                .Suffix),
        )
    });
    return ((*StubFadingName_59_get_mut()).as_mut_ptr())
        .cast_const();
}
pub unsafe fn Fancy_Text_Print_190(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flags: i32,
) {
}
pub unsafe fn Text_String_191(mut text: i32) -> *const c_char {
    return (c"StubText").as_ptr();
}
pub unsafe fn String_Pixel_Width_192(mut text: *const c_char) -> i32 {
    return (40);
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        (*StubMixCounter_61_get_mut()) =
            (*StubMixCounter_61_get_mut())
                .wrapping_add(256_u32);
        return ((*StubMixCounter_61_get_mut())
            as *const c_void);
    }
}

impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        (*ref_193_get_mut()).IsWall =
            ((*StubBuildingIsWall_58_get_mut()) != (0));
        return &mut (*ref_193_get_mut());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ref_193_SyncCell<T>(T);
impl<T> std::ops::Deref for ref_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ref_193_SyncCell<T> {}
unsafe impl<T> Send for ref_193_SyncCell<T> {}

unsafe fn __static_init_ref_193() -> ref_193_SyncCell<BuildingTypeClass> {
    ref_193_SyncCell(unsafe {
    {
        let mut __v: BuildingTypeClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static ref_193: std::sync::OnceLock<ref_193_SyncCell<BuildingTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ref_193_get() -> &'static BuildingTypeClass {
    &ref_193.get_or_init(|| unsafe { __static_init_ref_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ref_193_get_mut() -> &'static mut BuildingTypeClass {
    let cell = ref_193.get_or_init(|| unsafe { __static_init_ref_193() });
    &mut (*(cell as *const ref_193_SyncCell<BuildingTypeClass> as *mut ref_193_SyncCell<BuildingTypeClass>)).0
}

pub unsafe fn Stub_Set_Seen_Size_194(mut w: i32, mut h: i32) {
    (*SeenBuff_38_get_mut()).Width = w;
    (*SeenBuff_38_get_mut()).Height = h;
}
pub unsafe fn Stub_Set_Resolution_Factor_195(mut v: i32) {
    (*StubResolutionFactor_56_get_mut()) = v;
}
pub unsafe fn Stub_Set_PowWidth_196(mut v: i32) {
    (*PowWidth_20_get_mut()) = v;
}
pub unsafe fn Stub_Set_GameToPlay_197(mut v: i32) {
    (*GameToPlay_21_get_mut()) = ((v) as GameType);
}
pub unsafe fn Stub_Set_PlaybackGame_198(mut v: i32) {
    (*PlaybackGame_22_get_mut()) = v;
}
pub unsafe fn Stub_Set_Building_IsWall_199(mut v: i32) {
    (*StubBuildingIsWall_58_get_mut()) = v;
}
pub unsafe fn Stub_Set_Tech_Present_200(mut present: i32) {
    (*StubTechPresent_149_get_mut()) = present;
}
pub unsafe fn Stub_Set_Tech_Can_Build_201(mut can: i32) {
    (*StubTechCanBuild_150_get_mut()) = can;
}
pub unsafe fn Stub_Set_Tech_Remap_202(mut remap: i32) {
    (*StubTech_148_get_mut()).Remap = remap;
}
pub unsafe fn Stub_Set_Tech_Cost_203(mut cost: i32) {
    (*StubTech_148_get_mut()).Cost = cost;
}
pub unsafe fn Stub_Set_Tech_Cameo_204(mut cameo: *const c_void) {
    (*StubTech_148_get_mut()).CameoData = cameo;
}
pub unsafe fn Stub_Set_Factory_Present_205(mut present: i32) {
    (*StubFactoryPresent_152_get_mut()) = present;
}
pub unsafe fn Stub_Set_Hack_Prevented_206(mut prevented: i32) {
    (*StubHackPrevented_153_get_mut()) = prevented;
}
pub unsafe fn Stub_Set_Builder_Present_207(mut present: i32) {
    (*StubBuilderPresent_155_get_mut()) = present;
}
pub unsafe fn Stub_Set_Lock_Result_208(mut result: i32) {
    (*LockResult_147_get_mut()) = result;
}
pub unsafe fn Stub_Set_Is_Zoomable_209(mut v: i32) {
    (*IsZoomableFlag_84_get_mut()) = v;
}
pub unsafe fn Stub_Set_Zoom_Flags_210(
    mut zoomed: i32,
    mut spy_next: i32,
    mut spying: i32,
    mut player_names: i32,
) {
    (*ZoomedFlag_73_get_mut()) = zoomed;
    (*SpyNextFlag_74_get_mut()) = spy_next;
    (*SpyingFlag_75_get_mut()) = spying;
    (*PlayerNamesFlag_76_get_mut()) = player_names;
}
pub unsafe fn Stub_Reset_Recorders_211() {
    (*SpeakCount_62_get_mut()) = 0;
    (*SpeakLast_63_get_mut()) = -1_i32;
    (*SoundCount_64_get_mut()) = 0;
    (*SoundLast_65_get_mut()) = -1_i32;
    (*ManualPlaceCount_66_get_mut()) = 0;
    (*SetDefaultMouseCount_67_get_mut()) = 0;
    (*SetDefaultMouseLast_68_get_mut()) = -1_i32;
    (*SetDefaultMouseLastHide_69_get_mut()) = 0;
    (*UnselectAllCount_70_get_mut()) = 0;
    (*CoordCellCount_71_get_mut()) = 0;
    (*CoordCellLast_72_get_mut()) = 0;
    (*PlayerNamesCount_77_get_mut()) = 0;
    (*PlayerNamesLast_78_get_mut()) = 0;
    (*ZoomModeCount_79_get_mut()) = 0;
    (*ZoomModeLast_80_get_mut()) = 0;
    (*BStartCount_81_get_mut()) = 0;
    (*BEndCount_82_get_mut()) = 0;
    (*BenchLast_83_get_mut()) = -1_i32;
    (*PowerOneTimeCount_85_get_mut()) = 0;
    (*PowerInitClearCount_86_get_mut()) = 0;
    (*PowerInitIOCount_87_get_mut()) = 0;
    (*PowerInitTheaterCount_88_get_mut()) = 0;
    (*PowerInitTheaterLast_89_get_mut()) = -99_i32;
    (*PowerDrawItCount_90_get_mut()) = 0;
    (*PowerDrawItLast_91_get_mut()) = 0;
    (*PowerAICount_92_get_mut()) = 0;
    (*PowerRefreshCount_93_get_mut()) = 0;
    (*FlagRedrawCount_94_get_mut()) = 0;
    (*FlagRedrawLast_95_get_mut()) = 0;
    (*AddButtonCount_96_get_mut()) = 0;
    (*AddButtonLast_97_get_mut()) = 0_u32;
    (*RemoveButtonCount_98_get_mut()) = 0;
    (*RemoveButtonLast_99_get_mut()) = 0_u32;
    (*ViewDimsCount_100_get_mut()) = 0;
    (*ViewDimsLastX_101_get_mut()) = {
        (*ViewDimsLastY_102_get_mut()) = {
            (*ViewDimsLastW_103_get_mut()) = {
                (*ViewDimsLastH_104_get_mut()) = 0;
                (*ViewDimsLastH_104_get_mut())
            };
            (*ViewDimsLastW_103_get_mut())
        };
        (*ViewDimsLastY_102_get_mut())
    };
    (*HelpTextCount_105_get_mut()) = 0;
    (*HelpTextLastText_106_get_mut()) = -99_i32;
    (*HelpTextLastX_107_get_mut()) = {
        (*HelpTextLastY_108_get_mut()) = {
            (*HelpTextLastColor_109_get_mut()) = {
                (*HelpTextLastTry_110_get_mut()) = 0;
                (*HelpTextLastTry_110_get_mut())
            };
            (*HelpTextLastColor_109_get_mut())
        };
        (*HelpTextLastY_108_get_mut())
    };
    (*HelpTextLastStrSum_111_get_mut()) = 0;
    (*HelpTextLastStrLen_112_get_mut()) = 0;
    (*RepairModeCount_113_get_mut()) = 0;
    (*RepairModeLast_114_get_mut()) = 0;
    (*SellModeCount_115_get_mut()) = 0;
    (*SellModeLast_116_get_mut()) = 0;
    (*Stub_Gadget_Zap_Count_29_get_mut()) = 0;
    (*Stub_Gadget_Flag_Redraw_Count_30_get_mut()) = 0;
    (*Stub_Control_Action_Count_31_get_mut()) = 0;
    (*Stub_Shape_Draw_Count_32_get_mut()) = 0;
    (*Stub_Shape_Last_Data_33_get_mut()) = 0_u32;
    (*OverrideMouseCount_117_get_mut()) = 0;
    (*OverrideMouseLast_118_get_mut()) = -1_i32;
    (*OverrideMouseLastHide_119_get_mut()) = 0;
    (*SetCostCount_120_get_mut()) = 0;
    (*SetCostLast_121_get_mut()) = 0;
    (*SetCursorCount_122_get_mut()) = 0;
    (*SetCursorLast_123_get_mut()) = 0;
    (*DrawCount_124_get_mut()) = 0;
    (*DrawLastShape_125_get_mut()) = 0_u32;
    (*DrawLastNum_126_get_mut()) = {
        (*DrawLastX_127_get_mut()) = {
            (*DrawLastY_128_get_mut()) = {
                (*DrawLastWindow_129_get_mut()) = {
                    (*DrawLastFlags_130_get_mut()) = {
                        (*DrawLastHasRemap_131_get_mut()) = {
                            (*DrawLastHasTrans_132_get_mut()) = 0;
                            (*DrawLastHasTrans_132_get_mut())
                        };
                        (*DrawLastHasRemap_131_get_mut())
                    };
                    (*DrawLastFlags_130_get_mut())
                };
                (*DrawLastWindow_129_get_mut())
            };
            (*DrawLastY_128_get_mut())
        };
        (*DrawLastX_127_get_mut())
    };
    (*MFCDSlotCount_134_get_mut()) = 0;
    (*MFCDCount_135_get_mut()) = 0;
    (*MFCDLastLen_136_get_mut()) = 0;
    (*MFCDLastChecksum_137_get_mut()) = 0;
    (*TranslucentCount_138_get_mut()) = 0;
    (*TranslucentLastCount_139_get_mut()) = 0;
    (*TranslucentLastDestNonnull_140_get_mut()) = 0;
    (*TranslucentLastCycleSum_141_get_mut()) = 0;
    (*FadingCount_142_get_mut()) = 0;
    (*FadingLastColor_143_get_mut()) = 0;
    (*FadingLastFrac_144_get_mut()) = 0;
    (*LockCount_145_get_mut()) = 0;
    (*UnlockCount_146_get_mut()) = 0;
    (*LockResult_147_get_mut()) = 1;
    (*IsZoomableFlag_84_get_mut()) = 0;
    (*ZoomedFlag_73_get_mut()) = {
        (*SpyNextFlag_74_get_mut()) = {
            (*SpyingFlag_75_get_mut()) = {
                (*PlayerNamesFlag_76_get_mut()) = 0;
                (*PlayerNamesFlag_76_get_mut())
            };
            (*SpyingFlag_75_get_mut())
        };
        (*SpyNextFlag_74_get_mut())
    };
    (*StubFactoryPresent_152_get_mut()) = 0;
    (*StubHackPrevented_153_get_mut()) = 0;
    (*StubBuilderPresent_155_get_mut()) = 0;
    (*StubTechPresent_149_get_mut()) = 0;
    (*StubTechCanBuild_150_get_mut()) = 0;
    (*OutList_36_get_mut()).Count = 0;
    (*OutList_36_get_mut()).Last = {
        let mut __v: EventClass = std::mem::zeroed();

        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*FactoryPool_156_get_mut())[(i) as usize] = {
                    let mut __v: FactoryClass = std::mem::zeroed();

                    __v
                };
            }
            i.postfix_inc();
        }
    }
    (*StubFactory_151_get_mut()) = {
        let mut __v: FactoryClass = std::mem::zeroed();

        __v
    };
    (*StubResolutionFactor_56_get_mut()) = 0;
    (*StubBuildingIsWall_58_get_mut()) = 0;
    (*PowWidth_20_get_mut()) = 0;
    (*GameToPlay_21_get_mut()) = GameType_GAME_NORMAL;
    (*PlaybackGame_22_get_mut()) = 0;
    (*SeenBuff_38_get_mut()).Width = 320;
    (*SeenBuff_38_get_mut()).Height = 200;
    (*IsTheaterShape_25_get_mut()) = false;
    (*StubHiresCounter_60_get_mut()) = 1048576_u32;
    (*StubMixCounter_61_get_mut()) = 2097152_u32;
    (*LogicPage_37_get_mut()) =
        (&raw mut (*SeenBuff_38_get_mut())
            as *mut GraphicViewPortClass);
}
pub unsafe fn Stub_Speak_Count_212() -> i32 {
    return (*SpeakCount_62_get_mut());
}
pub unsafe fn Stub_Speak_Last_213() -> i32 {
    return (*SpeakLast_63_get_mut());
}
pub unsafe fn Stub_Sound_Count_214() -> i32 {
    return (*SoundCount_64_get_mut());
}
pub unsafe fn Stub_Sound_Last_215() -> i32 {
    return (*SoundLast_65_get_mut());
}
pub unsafe fn Stub_Event_Count_216() -> i32 {
    return ((*OutList_36_get_mut()).Count);
}
pub unsafe fn Stub_Event_Last_Type_217() -> i32 {
    return ((*OutList_36_get_mut())
        .Last
        .Type);
}
pub unsafe fn Stub_Event_Last_ID_218() -> i32 {
    return ((*OutList_36_get_mut())
        .Last
        .ID);
}
pub unsafe fn Stub_Event_Last_Param_219() -> i32 {
    return ((*OutList_36_get_mut())
        .Last
        .Param);
}
pub unsafe fn Stub_Manual_Place_Count_220() -> i32 {
    return (*ManualPlaceCount_66_get_mut());
}
pub unsafe fn Stub_Power_One_Time_Count_221() -> i32 {
    return (*PowerOneTimeCount_85_get_mut());
}
pub unsafe fn Stub_Power_Init_Clear_Count_222() -> i32 {
    return (*PowerInitClearCount_86_get_mut());
}
pub unsafe fn Stub_Power_Init_IO_Count_223() -> i32 {
    return (*PowerInitIOCount_87_get_mut());
}
pub unsafe fn Stub_Power_Init_Theater_Count_224() -> i32 {
    return (*PowerInitTheaterCount_88_get_mut());
}
pub unsafe fn Stub_Power_Init_Theater_Last_225() -> i32 {
    return (*PowerInitTheaterLast_89_get_mut());
}
pub unsafe fn Stub_Power_Draw_It_Count_226() -> i32 {
    return (*PowerDrawItCount_90_get_mut());
}
pub unsafe fn Stub_Power_Draw_It_Last_227() -> i32 {
    return (*PowerDrawItLast_91_get_mut());
}
pub unsafe fn Stub_Power_AI_Count_228() -> i32 {
    return (*PowerAICount_92_get_mut());
}
pub unsafe fn Stub_Power_Refresh_Count_229() -> i32 {
    return (*PowerRefreshCount_93_get_mut());
}
pub unsafe fn Stub_Flag_Redraw_Count_230() -> i32 {
    return (*FlagRedrawCount_94_get_mut());
}
pub unsafe fn Stub_Flag_Redraw_Last_231() -> i32 {
    return (*FlagRedrawLast_95_get_mut());
}
pub unsafe fn Stub_Add_Button_Count_232() -> i32 {
    return (*AddButtonCount_96_get_mut());
}
pub unsafe fn Stub_Add_Button_Last_233() -> u32 {
    return (*AddButtonLast_97_get_mut());
}
pub unsafe fn Stub_Remove_Button_Count_234() -> i32 {
    return (*RemoveButtonCount_98_get_mut());
}
pub unsafe fn Stub_Remove_Button_Last_235() -> u32 {
    return (*RemoveButtonLast_99_get_mut());
}
pub unsafe fn Stub_View_Dims_Count_236() -> i32 {
    return (*ViewDimsCount_100_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_X_237() -> i32 {
    return (*ViewDimsLastX_101_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_Y_238() -> i32 {
    return (*ViewDimsLastY_102_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_W_239() -> i32 {
    return (*ViewDimsLastW_103_get_mut());
}
pub unsafe fn Stub_View_Dims_Last_H_240() -> i32 {
    return (*ViewDimsLastH_104_get_mut());
}
pub unsafe fn Stub_Help_Text_Count_241() -> i32 {
    return (*HelpTextCount_105_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Text_242() -> i32 {
    return (*HelpTextLastText_106_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_X_243() -> i32 {
    return (*HelpTextLastX_107_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Y_244() -> i32 {
    return (*HelpTextLastY_108_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Color_245() -> i32 {
    return (*HelpTextLastColor_109_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Try_246() -> i32 {
    return (*HelpTextLastTry_110_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Str_Sum_247() -> i32 {
    return (*HelpTextLastStrSum_111_get_mut());
}
pub unsafe fn Stub_Help_Text_Last_Str_Len_248() -> i32 {
    return (*HelpTextLastStrLen_112_get_mut());
}
pub unsafe fn Stub_Repair_Mode_Count_249() -> i32 {
    return (*RepairModeCount_113_get_mut());
}
pub unsafe fn Stub_Repair_Mode_Last_250() -> i32 {
    return (*RepairModeLast_114_get_mut());
}
pub unsafe fn Stub_Sell_Mode_Count_251() -> i32 {
    return (*SellModeCount_115_get_mut());
}
pub unsafe fn Stub_Sell_Mode_Last_252() -> i32 {
    return (*SellModeLast_116_get_mut());
}
pub unsafe fn Stub_Set_Default_Mouse_Count_253() -> i32 {
    return (*SetDefaultMouseCount_67_get_mut());
}
pub unsafe fn Stub_Set_Default_Mouse_Last_254() -> i32 {
    return (*SetDefaultMouseLast_68_get_mut());
}
pub unsafe fn Stub_Set_Default_Mouse_Last_Hide_255() -> i32 {
    return (*SetDefaultMouseLastHide_69_get_mut());
}
pub unsafe fn Stub_Unselect_All_Count_256() -> i32 {
    return (*UnselectAllCount_70_get_mut());
}
pub unsafe fn Stub_Coord_Cell_Count_257() -> i32 {
    return (*CoordCellCount_71_get_mut());
}
pub unsafe fn Stub_Coord_Cell_Last_258() -> i32 {
    return (*CoordCellLast_72_get_mut());
}
pub unsafe fn Stub_Player_Names_Count_259() -> i32 {
    return (*PlayerNamesCount_77_get_mut());
}
pub unsafe fn Stub_Player_Names_Last_260() -> i32 {
    return (*PlayerNamesLast_78_get_mut());
}
pub unsafe fn Stub_Zoom_Mode_Count_261() -> i32 {
    return (*ZoomModeCount_79_get_mut());
}
pub unsafe fn Stub_Zoom_Mode_Last_262() -> i32 {
    return (*ZoomModeLast_80_get_mut());
}
pub unsafe fn Stub_BStart_Count_263() -> i32 {
    return (*BStartCount_81_get_mut());
}
pub unsafe fn Stub_BEnd_Count_264() -> i32 {
    return (*BEndCount_82_get_mut());
}
pub unsafe fn Stub_Bench_Last_265() -> i32 {
    return (*BenchLast_83_get_mut());
}
pub unsafe fn Stub_Draw_Count_266() -> i32 {
    return (*DrawCount_124_get_mut());
}
pub unsafe fn Stub_Draw_Last_Shape_267() -> u32 {
    return (*DrawLastShape_125_get_mut());
}
pub unsafe fn Stub_Draw_Last_Num_268() -> i32 {
    return (*DrawLastNum_126_get_mut());
}
pub unsafe fn Stub_Draw_Last_X_269() -> i32 {
    return (*DrawLastX_127_get_mut());
}
pub unsafe fn Stub_Draw_Last_Y_270() -> i32 {
    return (*DrawLastY_128_get_mut());
}
pub unsafe fn Stub_Draw_Last_Window_271() -> i32 {
    return (*DrawLastWindow_129_get_mut());
}
pub unsafe fn Stub_Draw_Last_Flags_272() -> i32 {
    return (*DrawLastFlags_130_get_mut());
}
pub unsafe fn Stub_Draw_Last_Has_Remap_273() -> i32 {
    return (*DrawLastHasRemap_131_get_mut());
}
pub unsafe fn Stub_Draw_Last_Has_Trans_274() -> i32 {
    return (*DrawLastHasTrans_132_get_mut());
}
pub unsafe fn Stub_MFCD_Count_275() -> i32 {
    return (*MFCDCount_135_get_mut());
}
pub unsafe fn Stub_MFCD_Last_Len_276() -> i32 {
    return (*MFCDLastLen_136_get_mut());
}
pub unsafe fn Stub_MFCD_Last_Checksum_277() -> i32 {
    return (*MFCDLastChecksum_137_get_mut());
}
pub unsafe fn Stub_Translucent_Count_278() -> i32 {
    return (*TranslucentCount_138_get_mut());
}
pub unsafe fn Stub_Translucent_Last_Count_279() -> i32 {
    return (*TranslucentLastCount_139_get_mut());
}
pub unsafe fn Stub_Translucent_Last_Dest_Nonnull_280() -> i32 {
    return (*TranslucentLastDestNonnull_140_get_mut());
}
pub unsafe fn Stub_Translucent_Last_Cycle_Sum_281() -> i32 {
    return (*TranslucentLastCycleSum_141_get_mut());
}
pub unsafe fn Stub_Fading_Count_282() -> i32 {
    return (*FadingCount_142_get_mut());
}
pub unsafe fn Stub_Fading_Last_Color_283() -> i32 {
    return (*FadingLastColor_143_get_mut());
}
pub unsafe fn Stub_Fading_Last_Frac_284() -> i32 {
    return (*FadingLastFrac_144_get_mut());
}
pub unsafe fn Stub_Lock_Count_285() -> i32 {
    return (*LockCount_145_get_mut());
}
pub unsafe fn Stub_Unlock_Count_286() -> i32 {
    return (*UnlockCount_146_get_mut());
}
pub unsafe fn Stub_Override_Mouse_Count_287() -> i32 {
    return (*OverrideMouseCount_117_get_mut());
}
pub unsafe fn Stub_Override_Mouse_Last_288() -> i32 {
    return (*OverrideMouseLast_118_get_mut());
}
pub unsafe fn Stub_Override_Mouse_Last_Hide_289() -> i32 {
    return (*OverrideMouseLastHide_119_get_mut());
}
pub unsafe fn Stub_Set_Cost_Count_290() -> i32 {
    return (*SetCostCount_120_get_mut());
}
pub unsafe fn Stub_Set_Cost_Last_291() -> i32 {
    return (*SetCostLast_121_get_mut());
}
pub unsafe fn Stub_Set_Cursor_Count_292() -> i32 {
    return (*SetCursorCount_122_get_mut());
}
pub unsafe fn Stub_Set_Cursor_Last_293() -> i32 {
    return (*SetCursorLast_123_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClockTranslucentTable_54_SyncCell<T>(T);
impl<T> std::ops::Deref for ClockTranslucentTable_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClockTranslucentTable_54_SyncCell<T> {}
unsafe impl<T> Send for ClockTranslucentTable_54_SyncCell<T> {}

unsafe fn __static_init_ClockTranslucentTable_54() -> ClockTranslucentTable_54_SyncCell<[c_char; 512]> {
    ClockTranslucentTable_54_SyncCell(unsafe {  [(0 as c_char); 512]
    })
}

/// The static, initialised exactly once.
pub static ClockTranslucentTable_54: std::sync::OnceLock<ClockTranslucentTable_54_SyncCell<[c_char; 512]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClockTranslucentTable_54_get() -> &'static [c_char; 512] {
    &ClockTranslucentTable_54.get_or_init(|| unsafe { __static_init_ClockTranslucentTable_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClockTranslucentTable_54_get_mut() -> &'static mut [c_char; 512] {
    let cell = ClockTranslucentTable_54.get_or_init(|| unsafe { __static_init_ClockTranslucentTable_54() });
    &mut (*(cell as *const ClockTranslucentTable_54_SyncCell<[c_char; 512]> as *mut ClockTranslucentTable_54_SyncCell<[c_char; 512]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_50_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_50_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_50_SyncCell<T> {}

unsafe fn __static_init_LastTheater_50() -> LastTheater_50_SyncCell<TheaterType> {
    LastTheater_50_SyncCell(unsafe {  TheaterType_THEATER_NONE
    })
}

/// The static, initialised exactly once.
pub static LastTheater_50: std::sync::OnceLock<LastTheater_50_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_50_get() -> &'static TheaterType {
    &LastTheater_50.get_or_init(|| unsafe { __static_init_LastTheater_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_50_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_50.get_or_init(|| unsafe { __static_init_LastTheater_50() });
    &mut (*(cell as *const LastTheater_50_SyncCell<TheaterType> as *mut LastTheater_50_SyncCell<TheaterType>)).0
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
struct Background_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Background_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Background_44_SyncCell<T> {}
unsafe impl<T> Send for Background_44_SyncCell<T> {}

unsafe fn __static_init_Background_44() -> Background_44_SyncCell<SidebarClass_SBGadgetClass> {
    Background_44_SyncCell(unsafe {
        {
            let mut __v: SidebarClass_SBGadgetClass = std::mem::zeroed();
            __v.Flags = (8_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Background_44: std::sync::OnceLock<Background_44_SyncCell<SidebarClass_SBGadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Background_44_get() -> &'static SidebarClass_SBGadgetClass {
    &Background_44.get_or_init(|| unsafe { __static_init_Background_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Background_44_get_mut() -> &'static mut SidebarClass_SBGadgetClass {
    let cell = Background_44.get_or_init(|| unsafe { __static_init_Background_44() });
    &mut (*(cell as *const Background_44_SyncCell<SidebarClass_SBGadgetClass> as *mut Background_44_SyncCell<SidebarClass_SBGadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Repair_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Repair_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Repair_41_SyncCell<T> {}
unsafe impl<T> Send for Repair_41_SyncCell<T> {}

unsafe fn __static_init_Repair_41() -> Repair_41_SyncCell<ShapeButtonClass> {
    Repair_41_SyncCell(unsafe {
        {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Repair_41: std::sync::OnceLock<Repair_41_SyncCell<ShapeButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Repair_41_get() -> &'static ShapeButtonClass {
    &Repair_41.get_or_init(|| unsafe { __static_init_Repair_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Repair_41_get_mut() -> &'static mut ShapeButtonClass {
    let cell = Repair_41.get_or_init(|| unsafe { __static_init_Repair_41() });
    &mut (*(cell as *const Repair_41_SyncCell<ShapeButtonClass> as *mut Repair_41_SyncCell<ShapeButtonClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Upgrade_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Upgrade_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Upgrade_42_SyncCell<T> {}
unsafe impl<T> Send for Upgrade_42_SyncCell<T> {}

unsafe fn __static_init_Upgrade_42() -> Upgrade_42_SyncCell<ShapeButtonClass> {
    Upgrade_42_SyncCell(unsafe {
        {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Upgrade_42: std::sync::OnceLock<Upgrade_42_SyncCell<ShapeButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Upgrade_42_get() -> &'static ShapeButtonClass {
    &Upgrade_42.get_or_init(|| unsafe { __static_init_Upgrade_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Upgrade_42_get_mut() -> &'static mut ShapeButtonClass {
    let cell = Upgrade_42.get_or_init(|| unsafe { __static_init_Upgrade_42() });
    &mut (*(cell as *const Upgrade_42_SyncCell<ShapeButtonClass> as *mut Upgrade_42_SyncCell<ShapeButtonClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Zoom_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Zoom_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Zoom_43_SyncCell<T> {}
unsafe impl<T> Send for Zoom_43_SyncCell<T> {}

unsafe fn __static_init_Zoom_43() -> Zoom_43_SyncCell<ShapeButtonClass> {
    Zoom_43_SyncCell(unsafe {
        {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Zoom_43: std::sync::OnceLock<Zoom_43_SyncCell<ShapeButtonClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Zoom_43_get() -> &'static ShapeButtonClass {
    &Zoom_43.get_or_init(|| unsafe { __static_init_Zoom_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Zoom_43_get_mut() -> &'static mut ShapeButtonClass {
    let cell = Zoom_43.get_or_init(|| unsafe { __static_init_Zoom_43() });
    &mut (*(cell as *const Zoom_43_SyncCell<ShapeButtonClass> as *mut Zoom_43_SyncCell<ShapeButtonClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UpButton_51_SyncCell<T>(T);
impl<T> std::ops::Deref for UpButton_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UpButton_51_SyncCell<T> {}
unsafe impl<T> Send for UpButton_51_SyncCell<T> {}

unsafe fn __static_init_UpButton_51() -> UpButton_51_SyncCell<[ShapeButtonClass; 2]> {
    UpButton_51_SyncCell(unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static UpButton_51: std::sync::OnceLock<UpButton_51_SyncCell<[ShapeButtonClass; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UpButton_51_get() -> &'static [ShapeButtonClass; 2] {
    &UpButton_51.get_or_init(|| unsafe { __static_init_UpButton_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UpButton_51_get_mut() -> &'static mut [ShapeButtonClass; 2] {
    let cell = UpButton_51.get_or_init(|| unsafe { __static_init_UpButton_51() });
    &mut (*(cell as *const UpButton_51_SyncCell<[ShapeButtonClass; 2]> as *mut UpButton_51_SyncCell<[ShapeButtonClass; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DownButton_52_SyncCell<T>(T);
impl<T> std::ops::Deref for DownButton_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DownButton_52_SyncCell<T> {}
unsafe impl<T> Send for DownButton_52_SyncCell<T> {}

unsafe fn __static_init_DownButton_52() -> DownButton_52_SyncCell<[ShapeButtonClass; 2]> {
    DownButton_52_SyncCell(unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = std::mem::zeroed();
            __v.Flags = (5_u32);
            __v.IsSticky = (1_u32);

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static DownButton_52: std::sync::OnceLock<DownButton_52_SyncCell<[ShapeButtonClass; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DownButton_52_get() -> &'static [ShapeButtonClass; 2] {
    &DownButton_52.get_or_init(|| unsafe { __static_init_DownButton_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DownButton_52_get_mut() -> &'static mut [ShapeButtonClass; 2] {
    let cell = DownButton_52.get_or_init(|| unsafe { __static_init_DownButton_52() });
    &mut (*(cell as *const DownButton_52_SyncCell<[ShapeButtonClass; 2]> as *mut DownButton_52_SyncCell<[ShapeButtonClass; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SelectButton_53_SyncCell<T>(T);
impl<T> std::ops::Deref for SelectButton_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SelectButton_53_SyncCell<T> {}
unsafe impl<T> Send for SelectButton_53_SyncCell<T> {}

unsafe fn __static_init_SelectButton_53() -> SelectButton_53_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]> {
    SelectButton_53_SyncCell(unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            std::array::from_fn::<_, 4, _>(|_| {
                let mut __v: SidebarClass_StripClass_SelectClass =
                    std::mem::zeroed();
                __v.Width = (32_i32);
                __v.Height = (24_i32);
                __v.Flags = (25_u32);
                __v
            })
        })

    })
}

/// The static, initialised exactly once.
pub static SelectButton_53: std::sync::OnceLock<SelectButton_53_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SelectButton_53_get() -> &'static [[SidebarClass_StripClass_SelectClass; 4]; 2] {
    &SelectButton_53.get_or_init(|| unsafe { __static_init_SelectButton_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SelectButton_53_get_mut() -> &'static mut [[SidebarClass_StripClass_SelectClass; 4]; 2] {
    let cell = SelectButton_53.get_or_init(|| unsafe { __static_init_SelectButton_53() });
    &mut (*(cell as *const SelectButton_53_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]> as *mut SelectButton_53_SyncCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogoShapes_47_SyncCell<T>(T);
impl<T> std::ops::Deref for LogoShapes_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogoShapes_47_SyncCell<T> {}
unsafe impl<T> Send for LogoShapes_47_SyncCell<T> {}

unsafe fn __static_init_LogoShapes_47() -> LogoShapes_47_SyncCell<*const c_void> {
    LogoShapes_47_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static LogoShapes_47: std::sync::OnceLock<LogoShapes_47_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogoShapes_47_get() -> &'static *const c_void {
    &LogoShapes_47.get_or_init(|| unsafe { __static_init_LogoShapes_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogoShapes_47_get_mut() -> &'static mut *const c_void {
    let cell = LogoShapes_47.get_or_init(|| unsafe { __static_init_LogoShapes_47() });
    &mut (*(cell as *const LogoShapes_47_SyncCell<*const c_void> as *mut LogoShapes_47_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClockShapes_48_SyncCell<T>(T);
impl<T> std::ops::Deref for ClockShapes_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClockShapes_48_SyncCell<T> {}
unsafe impl<T> Send for ClockShapes_48_SyncCell<T> {}

unsafe fn __static_init_ClockShapes_48() -> ClockShapes_48_SyncCell<*const c_void> {
    ClockShapes_48_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static ClockShapes_48: std::sync::OnceLock<ClockShapes_48_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClockShapes_48_get() -> &'static *const c_void {
    &ClockShapes_48.get_or_init(|| unsafe { __static_init_ClockShapes_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClockShapes_48_get_mut() -> &'static mut *const c_void {
    let cell = ClockShapes_48.get_or_init(|| unsafe { __static_init_ClockShapes_48() });
    &mut (*(cell as *const ClockShapes_48_SyncCell<*const c_void> as *mut ClockShapes_48_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpecialShapes_49_SyncCell<T>(T);
impl<T> std::ops::Deref for SpecialShapes_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpecialShapes_49_SyncCell<T> {}
unsafe impl<T> Send for SpecialShapes_49_SyncCell<T> {}

unsafe fn __static_init_SpecialShapes_49() -> SpecialShapes_49_SyncCell<[*const c_void; 3]> {
    SpecialShapes_49_SyncCell(unsafe {  [std::ptr::null(); 3]
    })
}

/// The static, initialised exactly once.
pub static SpecialShapes_49: std::sync::OnceLock<SpecialShapes_49_SyncCell<[*const c_void; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpecialShapes_49_get() -> &'static [*const c_void; 3] {
    &SpecialShapes_49.get_or_init(|| unsafe { __static_init_SpecialShapes_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpecialShapes_49_get_mut() -> &'static mut [*const c_void; 3] {
    let cell = SpecialShapes_49.get_or_init(|| unsafe { __static_init_SpecialShapes_49() });
    &mut (*(cell as *const SpecialShapes_49_SyncCell<[*const c_void; 3]> as *mut SpecialShapes_49_SyncCell<[*const c_void; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarShape1_45_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarShape1_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarShape1_45_SyncCell<T> {}
unsafe impl<T> Send for SidebarShape1_45_SyncCell<T> {}

unsafe fn __static_init_SidebarShape1_45() -> SidebarShape1_45_SyncCell<*const c_void> {
    SidebarShape1_45_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static SidebarShape1_45: std::sync::OnceLock<SidebarShape1_45_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarShape1_45_get() -> &'static *const c_void {
    &SidebarShape1_45.get_or_init(|| unsafe { __static_init_SidebarShape1_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarShape1_45_get_mut() -> &'static mut *const c_void {
    let cell = SidebarShape1_45.get_or_init(|| unsafe { __static_init_SidebarShape1_45() });
    &mut (*(cell as *const SidebarShape1_45_SyncCell<*const c_void> as *mut SidebarShape1_45_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SidebarShape2_46_SyncCell<T>(T);
impl<T> std::ops::Deref for SidebarShape2_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SidebarShape2_46_SyncCell<T> {}
unsafe impl<T> Send for SidebarShape2_46_SyncCell<T> {}

unsafe fn __static_init_SidebarShape2_46() -> SidebarShape2_46_SyncCell<*const c_void> {
    SidebarShape2_46_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static SidebarShape2_46: std::sync::OnceLock<SidebarShape2_46_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SidebarShape2_46_get() -> &'static *const c_void {
    &SidebarShape2_46.get_or_init(|| unsafe { __static_init_SidebarShape2_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SidebarShape2_46_get_mut() -> &'static mut *const c_void {
    let cell = SidebarShape2_46.get_or_init(|| unsafe { __static_init_SidebarShape2_46() });
    &mut (*(cell as *const SidebarShape2_46_SyncCell<*const c_void> as *mut SidebarShape2_46_SyncCell<*const c_void>)).0
}
impl SidebarClass {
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
                (unsafe { Set_Default_Mouse_161(MouseType_MOUSE_NORMAL, false) });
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
                (unsafe { Set_Default_Mouse_161(MouseType_MOUSE_NORMAL, false) });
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
                (unsafe { Set_Default_Mouse_161(MouseType_MOUSE_NORMAL, false) });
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
        let mut column: i32 = 0_i32;
        if !(*Debug_Map_11_get_mut()) {
            column = (unsafe { SidebarClass::Which_Column(this, type_) });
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
        if (unsafe {
            SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(column) as usize], up)
        }) {
            (*this).set_IsToRedraw( (true as u32));
            (unsafe { (*this).Flag_To_Redraw(false) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Recalc(this: *mut Self) {
        let mut redraw: bool = false;
        if (((*GameToPlay_21_get_mut()) as i32)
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
        let mut sidex: i32 = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) - ((*this).SideBarWidth));
        let mut sidey: i32 = (((*Map_55_get_mut()).RadY)
            + ((*Map_55_get_mut()).RadHeight));
        let mut topheight: i32 = 13;
        let mut sidewidth: i32 = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) - (sidex));
        let mut sideheight: i32 = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) - (sidey));
        if ((*PlaybackGame_22_get_mut()) != 0) {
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
                        (unsafe {
                            DisplayStubClass::Get_Tab_Height(
                                &raw const (*Map_55_get_mut()),
                            )
                        }),
                        ((unsafe {
                            GraphicViewPortClass::Get_Width(
                                &raw const (*SeenBuff_38_get_mut()),
                            )
                        }) - (sidewidth)),
                        -1_i32,
                    )
                });
                (*this).set_IsToRedraw( (true as u32));
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { (*Repair_41_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Repair_41_get_mut()),
                    )
                });
                (unsafe { (*Upgrade_42_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Upgrade_42_get_mut()),
                    )
                });
                (unsafe { (*Zoom_43_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Zoom_43_get_mut()),
                    )
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(1) as usize])
                });
                (unsafe { (*Background_44_get_mut()).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Background_44_get_mut()),
                    )
                });
                (unsafe {
                    (*Map_55_get_mut())
                        .RadarButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Map_55_get_mut()).RadarButton,
                    )
                });
                (unsafe {
                    (*Map_55_get_mut())
                        .PowerButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*Map_55_get_mut()).PowerButton,
                    )
                });
            } else {
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe {
                    (*this).Set_View_Dimensions(
                        0,
                        (unsafe {
                            DisplayStubClass::Get_Tab_Height(
                                &raw const (*Map_55_get_mut()),
                            )
                        }),
                        -1_i32,
                        -1_i32,
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Repair_41_get_mut()),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Upgrade_42_get_mut()),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Zoom_43_get_mut()),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Background_44_get_mut()),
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
                        &mut (*Map_55_get_mut()).RadarButton,
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*Map_55_get_mut()).PowerButton,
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
pub unsafe fn One_Time(&mut self) {
        (unsafe { PowerClass::One_Time(&mut *(self as *mut SidebarClass as *mut PowerClass)) });
        let factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        self.SideBarWidth = ((SidebarClass_SideBarClassEnums_SIDEBARWIDTH as i32) * (factor));
        self.SideX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) - (self.SideBarWidth));
        self.SideY = ((((*Map_55_get_mut()).RadY)
            + ((*Map_55_get_mut()).RadHeight))
            + (1));
        self.SideWidth = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) - (self.SideX));
        self.SideHeight = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw const (*SeenBuff_38_get_mut()),
            )
        }) - (self.SideY));
        self.MaxVisible = 4;
        self.ButtonHeight = ((9) * (factor));
        self.TopHeight = ((self.ButtonHeight) + ((4) * (factor)));
        (*Background_44_get_mut()).X =
            ((self.SideX) + ((8) * (factor)));
        {
            (*Background_44_get_mut()).Y = self.SideY;
            (*Background_44_get_mut()).Width =
                ((self.SideWidth) - (1))
        };
        (*Background_44_get_mut()).Height =
            ((self.SideHeight) - (1));
        (*WindowList_15_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWX) as usize] =
            (((self.SideX) + (*PowWidth_20_get_mut())) >> (3));
        (*WindowList_15_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] =
            (((self.SideY) + (1)) + (self.TopHeight));
        (*WindowList_15_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            ((self.SideWidth) >> (3));
        (*WindowList_15_get_mut())
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] =
            (((self.MaxVisible)
                * ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32) * (factor)))
                - (1));
        let width: i32 = (((self.SideWidth)
            - (*PowWidth_20_get_mut()))
            - ((((SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH) as i32) * (factor))
                << (1)));
        let spacing: i32 = ((width) / (3));
        self.Column[(0) as usize].X = (((self.SideX)
            + (*PowWidth_20_get_mut()))
            + (spacing));
        self.Column[(0) as usize].Y = (((self.SideY) + (self.TopHeight)) + (1));
        self.Column[(1) as usize].X = ((((self.Column[(0) as usize].X)
            + ((SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH as i32) * (factor)))
            + (spacing))
            - (1));
        self.Column[(1) as usize].Y = (((self.SideY) + (self.TopHeight)) + (1));
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(0) as usize], 0) });
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(1) as usize], 1) });
        (*SidebarShape1_45_get_mut()) =
            (unsafe { Hires_Retrieve_185(c"SIDE1.SHP".as_ptr()) });
        (*SidebarShape2_46_get_mut()) =
            (unsafe { Hires_Retrieve_185(c"SIDE2.SHP".as_ptr()) });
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
        let mut oldfont: *mut c_void = std::ptr::null_mut();
        let mut oldx: i32 = 0_i32;
        (unsafe { PowerClass::Init_IO(&mut *(self as *mut SidebarClass as *mut PowerClass)) });
        let buttonspacing: i32 = (((self.SideBarWidth)
            - (((self.ButtonOneWidth) + (self.ButtonTwoWidth)) + (self.ButtonThreeWidth)))
            / (4));
        if !(*Debug_Map_11_get_mut()) {
            oldfont = (unsafe {
                Set_Font_186((*Font6Ptr_23_get_mut()))
            });
            oldx = (*FontXSpacing_24_get_mut());
            (*FontXSpacing_24_get_mut()) = -1_i32;
            (unsafe {
                Fancy_Text_Print_190(
                    0,
                    0,
                    0,
                    0_u32,
                    0_u32,
                    ((*TPF_6POINT_0_get_mut())
                        | (*TPF_NOSHADOW_1_get_mut())),
                )
            });
            let mut maxwidth: i32 =
                ((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(10) })) }) + (8));
            maxwidth = ((if ((maxwidth as u32)
                > (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(5) })) }) + (8))
                    as u32))
            {
                (maxwidth as u32)
            } else {
                (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(5) })) }) + (8))
                    as u32)
            }) as i32);
            maxwidth = ((if ((maxwidth as u32)
                > (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(612) })) }) + (8))
                    as u32))
            {
                (maxwidth as u32)
            } else {
                (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(612) })) }) + (8))
                    as u32)
            }) as i32);
            (*Repair_41_get_mut()).Width = maxwidth;
            (*Upgrade_42_get_mut()).Width = maxwidth;
            (*Zoom_43_get_mut()).Width = maxwidth;
            let buttonspacing: i32 = (((self.SideBarWidth)
                - ((((*Repair_41_get_mut()).Width)
                    + ((*Upgrade_42_get_mut()).Width))
                    + ((*Zoom_43_get_mut()).Width)))
                / (4));
            (*Repair_41_get_mut()).IsSticky = (true as u32);
            (*Repair_41_get_mut()).ID =
                (ButtonNumberType_BUTTON_REPAIR as u32);
            (*Repair_41_get_mut()).X = 484;
            (*Repair_41_get_mut()).Y = 160;
            (*Repair_41_get_mut()).IsPressed = (false as u32);
            (*Repair_41_get_mut()).IsToggleType =
                (true as u32);
            (*Repair_41_get_mut()).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*Repair_41_get_mut()),
                    (unsafe { Hires_Retrieve_185(c"REPAIR.SHP".as_ptr()) }),
                )
            });
            (*Upgrade_42_get_mut()).IsSticky = (true as u32);
            (*Upgrade_42_get_mut()).ID =
                (ButtonNumberType_BUTTON_UPGRADE as u32);
            (*Upgrade_42_get_mut()).X = ((480) + (57));
            (*Upgrade_42_get_mut()).Y = 160;
            (*Upgrade_42_get_mut()).IsPressed = (false as u32);
            (*Upgrade_42_get_mut()).IsToggleType =
                (true as u32);
            (*Upgrade_42_get_mut()).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*Upgrade_42_get_mut()),
                    (unsafe { Hires_Retrieve_185(c"SELL.SHP".as_ptr()) }),
                )
            });
            (*Zoom_43_get_mut()).IsSticky = (true as u32);
            (*Zoom_43_get_mut()).ID =
                (ButtonNumberType_BUTTON_ZOOM as u32);
            (*Zoom_43_get_mut()).X = ((480) + (110));
            (*Zoom_43_get_mut()).Y = 160;
            (*Zoom_43_get_mut()).IsPressed = (false as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*Zoom_43_get_mut()),
                    (unsafe { Hires_Retrieve_185(c"MAP.SHP".as_ptr()) }),
                )
            });
            if (self.IsRadarActive)
                || (((*GameToPlay_21_get_mut()) as i32)
                    != (GameType_GAME_NORMAL as i32))
            {
                (unsafe {
                    ShapeButtonClass::Enable(
                        &raw mut (*Zoom_43_get_mut()),
                    )
                });
            } else {
                (unsafe {
                    ShapeButtonClass::Disable(
                        &raw mut (*Zoom_43_get_mut()),
                    )
                });
            }
            (unsafe { Set_Font_186((oldfont).cast_const()) });
            (*FontXSpacing_24_get_mut()) = oldx;
            (*FontXSpacing_24_get_mut()) = -1_i32;
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(0) as usize], 0) });
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(1) as usize], 1) });
            if (self.get_IsSidebarActive() != 0) {
                self.set_IsSidebarActive( (false as u32));
                (unsafe { SidebarClass::Activate((self as *mut SidebarClass), 1) });
            }
        }
    }
pub unsafe fn Init_Theater(&mut self, theater: TheaterType) {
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
        if ((self.get_IsSidebarActive() != 0) && ((self.get_IsToRedraw() != 0) || (complete)))
            && (!(*Debug_Map_11_get_mut()))
        {
            self.set_IsToRedraw( (false as u32));
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*LogicPage_37_get_mut())),
                )
            }) {
                (unsafe {
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*LogicPage_37_get_mut())),
                        self.SideX,
                        157,
                        ((unsafe {
                            GraphicViewPortClass::Get_Width(
                                &raw const (*SeenBuff_38_get_mut()),
                            )
                        }) - (1)),
                        157,
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_184(
                        (*SidebarShape1_45_get_mut()),
                        0,
                        self.SideX,
                        158,
                        WindowNumberType_WINDOW_MAIN,
                        (*SHAPE_WIN_REL_7_get_mut()),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_184(
                        (*SidebarShape2_46_get_mut()),
                        0,
                        self.SideX,
                        ((158) + (118)),
                        WindowNumberType_WINDOW_MAIN,
                        (*SHAPE_WIN_REL_7_get_mut()),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*LogicPage_37_get_mut())),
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
            (unsafe {
                (*Repair_41_get_mut()).Draw_Me((true as i32))
            });
            (unsafe {
                (*Upgrade_42_get_mut()).Draw_Me((true as i32))
            });
            (unsafe {
                (*Zoom_43_get_mut()).Draw_Me((true as i32))
            });
        }
        self.set_IsToRedraw( (false as u32));
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, mut y: i32) {
        let mut redraw: bool = false;
        if (((*GameToPlay_21_get_mut()) as i32)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { PowerClass::AI(&mut *(self as *mut SidebarClass as *mut PowerClass), input, x, y) });
            return;
        }
        if (((*input) as i32) == (KeyNumType_KN_TAB as i32)) {
            (unsafe { SidebarClass::Activate((self as *mut SidebarClass), -1_i32) });
        }
        if !(*Debug_Map_11_get_mut()) {
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(0) as usize], input, x, y)
            });
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(1) as usize], input, x, y)
            });
        }
        if (self.get_IsSidebarActive() != 0)
            && (!(*Debug_Map_11_get_mut()))
        {
            if (((*input) as i32) == (KeyNumType_KN_DOWN as i32)) {
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(0) as usize], false)
                    }) as i32))
                    != 0;
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(1) as usize], false)
                    }) as i32))
                    != 0;
                (*input) = KeyNumType_KN_NONE;
            }
            if (((*input) as i32) == (KeyNumType_KN_UP as i32)) {
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(0) as usize], true)
                    }) as i32))
                    != 0;
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(1) as usize], true)
                    }) as i32))
                    != 0;
                (*input) = KeyNumType_KN_NONE;
            }
        }
        if (self.get_IsSidebarActive() != 0) {
            if (*(*PlayerPtr_19_get_mut())).BScan {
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
                if self.IsRadarActive {
                    if (unsafe { Is_Zoomed_164() })
                        || (((*GameToPlay_21_get_mut())
                            as i32)
                            == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            Zoom_Mode_169(
                                (unsafe {
                                    Coord_Cell_163(
                                        (*TacticalCoord_17_get_mut()),
                                    )
                                }),
                            )
                        });
                    } else {
                        if !(unsafe { Is_Player_Names_167() }) {
                            (unsafe { Player_Names_168(1) });
                        } else {
                            (unsafe { Player_Names_168(0) });
                            (unsafe {
                                Zoom_Mode_169(
                                    (unsafe {
                                        Coord_Cell_163(
                                            (*TacticalCoord_17_get_mut()),
                                        )
                                    }),
                                )
                            });
                        }
                    }
                } else {
                    if (((*GameToPlay_21_get_mut()) as i32)
                        != (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            Player_Names_168(
                                ((((unsafe { Is_Player_Names_167() }) as i32) == (0)) as i32),
                            )
                        });
                    }
                }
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
            && ((*Repair_41_get_mut()).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*Repair_41_get_mut()) as *mut ToggleClass,
                )
            });
        }
        if (!(self.IsSellMode))
            && ((*Upgrade_42_get_mut()).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*Upgrade_42_get_mut()) as *mut ToggleClass,
                )
            });
        }
        (unsafe { PowerClass::AI(&mut *(self as *mut SidebarClass as *mut PowerClass), input, x, y) });
    }
}

impl SidebarClass_StripClass {
pub unsafe fn One_Time(this: *mut Self, mut _a0: i32) {
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_187() });
        (*this).ObjectWidth =
            ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH as i32) << (factor));
        (*this).ObjectHeight =
            ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32) << (factor));
        (*this).StripWidth =
            ((SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH as i32) << (factor));
        (*this).LeftEdgeOffset = ((((*this).StripWidth) - ((*this).ObjectWidth)) >> (1));
        (*this).ButtonSpacingOffset = ((((*this).StripWidth)
            - (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_WIDTH as i32) << (factor))
                << (1)))
            / (3));
        (*LogoShapes_47_get_mut()) =
            (unsafe { Hires_Retrieve_185(c"STRIP.SHP".as_ptr()) });
        (*ClockShapes_48_get_mut()) =
            (unsafe { Hires_Retrieve_185(c"CLOCK.SHP".as_ptr()) });
        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
        let mut buffer: [c_char; 256] = [(0 as c_char); 256];
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (3)) {
                'for_body: {
                    if ((unsafe { Get_Resolution_Factor_187() }) != 0) {
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%sICNH".as_ptr(),
                                Box::new([CrtArg::Str(((*_file_294_get_mut())[(lp) as usize]))]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([CrtArg::Str(((*_file_294_get_mut())[(lp) as usize]))]),
                            )
                        });
                    }
                    (unsafe {
                        _makepath_172(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*SpecialShapes_49_get_mut())
                        [(lp) as usize] =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                lp.postfix_inc();
            }
        }
    }
pub unsafe fn Get_Special_Cameo(this: *mut Self, mut type_: i32) -> *const c_void {
        return ((*SpecialShapes_49_get_mut())
            [(type_) as usize]);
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
        (*UpButton_51_get_mut())[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*UpButton_51_get_mut())[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP as i32) + (id)) as u32);
        (*UpButton_51_get_mut())[((*this).ID) as usize].X =
            ((((*this).X) + ((*this).ButtonSpacingOffset)) + (1));
        (*UpButton_51_get_mut())[((*this).ID) as usize].Y =
            ((((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                    * ((*this).ObjectHeight)))
                - (1));
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*UpButton_51_get_mut())
                    [((*this).ID) as usize],
                (unsafe { Hires_Retrieve_185(c"STRIPUP.SHP".as_ptr()) }),
            )
        });
        (*DownButton_52_get_mut())[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*DownButton_52_get_mut())[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN as i32) + (id)) as u32);
        (*DownButton_52_get_mut())[((*this).ID) as usize].X =
            (((((*UpButton_51_get_mut())
                [((*this).ID) as usize]
                .X)
                + ((*UpButton_51_get_mut())
                    [((*this).ID) as usize]
                    .Width))
                + ((*this).ButtonSpacingOffset))
                - (2));
        (*DownButton_52_get_mut())[((*this).ID) as usize].Y =
            ((((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                    * ((*this).ObjectHeight)))
                - (1));
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*DownButton_52_get_mut())
                    [((*this).ID) as usize],
                (unsafe { Hires_Retrieve_185(c"STRIPDN.SHP".as_ptr()) }),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    let g: *mut SidebarClass_StripClass_SelectClass =
                        &mut (*SelectButton_53_get_mut())
                            [((*this).ID) as usize][(index) as usize];
                    (*g).ID = (SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT as u32);
                    (*g).X = (*this).X;
                    (*g).Y = (((*this).Y) + (((*this).ObjectHeight) * (index)));
                    (*g).Width = (*this).ObjectWidth;
                    (*g).Height = (*this).ObjectHeight;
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
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_187() });
        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
        let mut buffer: [c_char; 256] = [(0 as c_char); 256];
        let mut cameo_ptr: *const c_void = std::ptr::null();
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (3)) {
                'for_body: {
                    if ((unsafe { Get_Resolution_Factor_187() }) != 0) {
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%sICNH".as_ptr(),
                                Box::new([CrtArg::Str(((*_file_296_get_mut())[(lp) as usize]))]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([CrtArg::Str(((*_file_296_get_mut())[(lp) as usize]))]),
                            )
                        });
                    }
                    (unsafe {
                        _makepath_172(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            (*Theaters_26_get_mut())
                                [(theater) as usize]
                                .Suffix,
                        )
                    });
                    cameo_ptr =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    if !(cameo_ptr).is_null() {
                        (*SpecialShapes_49_get_mut())
                            [(lp) as usize] = cameo_ptr;
                    }
                }
                lp.postfix_inc();
            }
        }
        {
            let mut __tmp_0: CCFileClass = std::mem::zeroed();
            (unsafe {
                let _buf: *mut c_void =
                    ((*ClockTranslucentTable_54_get_mut())
                        .as_mut_ptr() as *mut c_void);
                let _len: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct(
                            &raw mut __tmp_0,
                            (unsafe { Fading_Table_Name_189(c"CLOCK".as_ptr(), theater) }),
                        );
                        &mut __tmp_0
                    }),
                    _buf,
                    _len,
                )
            })
        };
        (*LastTheater_50_get_mut()) = theater;
    }
pub unsafe fn Activate(this: *mut Self) {
        (unsafe {
            (*UpButton_51_get_mut())[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*Map_55_get_mut()).Add_A_Button(
                &mut (*UpButton_51_get_mut())
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*DownButton_52_get_mut())[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*Map_55_get_mut()).Add_A_Button(
                &mut (*DownButton_52_get_mut())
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
                        (*SelectButton_53_get_mut())
                            [((*this).ID) as usize][(index) as usize]
                            .Zap()
                    });
                    (unsafe {
                        (*Map_55_get_mut()).Add_A_Button(
                            &mut (*SelectButton_53_get_mut())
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
            (*Map_55_get_mut()).Remove_A_Button(
                &mut (*UpButton_51_get_mut())
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*Map_55_get_mut()).Remove_A_Button(
                &mut (*DownButton_52_get_mut())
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
                        (*Map_55_get_mut()).Remove_A_Button(
                            &mut (*SelectButton_53_get_mut())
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
            if (!(*ScenarioInit_12_get_mut()))
                && ((type_ as i32) != (RTTIType_RTTI_SPECIAL as i32))
            {
                (unsafe { Speak_159(VoxType_VOX_NEW_CONSTRUCT) });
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
            (*this).Scroller.postfix_dec();
        } else {
            (*this).Scroller.postfix_inc();
        }
        return (true);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).set_IsToRedraw( (true as u32));
        (unsafe { (*Map_55_get_mut()).Flag_To_Redraw(false) });
    }
pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut _a1: i32, mut _a2: i32) -> bool {
        let mut redraw: bool = false;
        if (((*input) as u32)
            == (((*UpButton_51_get_mut())
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*UpButton_51_get_mut())[((*this).ID) as usize]
                .IsPressed = (false as u32);
            (unsafe { SidebarClass_StripClass::Scroll(this, true) });
        }
        if (((*input) as u32)
            == (((*DownButton_52_get_mut())
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*DownButton_52_get_mut())
                [((*this).ID) as usize]
                .IsPressed = (false as u32);
            (unsafe { SidebarClass_StripClass::Scroll(this, false) });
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
                        (*this).Slid = (*this).ObjectHeight;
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
                if (((*this).Slid) >= ((*this).ObjectHeight)) {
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
                                    &raw mut (*Factories_34_get_mut()),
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
                                    if !(pending).is_null() {
                                        switch!(match ((unsafe {
                                            TechnoClass::What_Am_I(
                                                &raw const (*(pending).cast_const()),
                                            )
                                        })
                                            as i32)
                                        {
                                            __v if __v == (RTTIType_RTTI_UNIT as i32)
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
                                                    EventListClass::Add(
                                                        &raw mut (*OutList_36_get_mut()),
                                                        &mut _ev,
                                                    )
                                                });
                                                if !(unsafe {
                                                    FactoryClass::Is_Blocked(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (unsafe {
                                                        Speak_159(VoxType_VOX_CONSTRUCTION)
                                                    });
                                                }
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                if !(unsafe {
                                                    FactoryClass::Is_Blocked(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (unsafe {
                                                        Speak_159(VoxType_VOX_CONSTRUCTION)
                                                    });
                                                }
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
                                                    EventListClass::Add(
                                                        &raw mut (*OutList_36_get_mut()),
                                                        &mut _ev,
                                                    )
                                                });
                                                if !(unsafe {
                                                    FactoryClass::Is_Blocked(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (unsafe { Speak_159(VoxType_VOX_UNIT_READY) });
                                                }
                                            }
                                            _ => {}
                                        });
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
            if (((*this).BuildableCount)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                (unsafe {
                    let _shapenum: i32 = (*this).ID;
                    let _x: i32 = (((*this).X) + (3));
                    let _y: i32 = (((*this).Y) - (1));
                    CC_Draw_Shape_184(
                        (*LogoShapes_47_get_mut()),
                        _shapenum,
                        _x,
                        _y,
                        WindowNumberType_WINDOW_MAIN,
                        ((*SHAPE_WIN_REL_7_get_mut())
                            | (*SHAPE_NORMAL_6_get_mut())),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
            }
            (unsafe {
                (*UpButton_51_get_mut())[((*this).ID) as usize]
                    .Draw_Me((true as i32))
            });
            (unsafe {
                (*DownButton_52_get_mut())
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
                        let mut y: i32 = (((*this).Y) + ((i) * ((*this).ObjectHeight)));
                        y.postfix_dec();
                        if ((*this).get_IsScrolling() != 0) {
                            y -= (((*this).ObjectHeight) - ((*this).Slid));
                        }
                        if ((index) < ((*this).BuildableCount)) {
                            let mut obj: *const ObjectTypeClass = std::ptr::null();
                            let mut spc: i32 = 0;
                            if (((*this).Buildables[(index) as usize].BuildableType as i32)
                                != (RTTIType_RTTI_SPECIAL as i32))
                            {
                                obj = (unsafe {
                                    let _type_: RTTIType =
                                        (*this).Buildables[(index) as usize].BuildableType;
                                    let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                                    Fetch_Techno_Type_176(_type_, _id) as *const ObjectTypeClass
                                });
                                if !(obj).is_null() {
                                    let mut isbusy: bool = false;
                                    'switch: {
                                        match {
                                            ((*this).Buildables[(index) as usize].BuildableType
                                                as i32)
                                        } {
                                            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                                                isbusy = (((*(*PlayerPtr_19_get_mut()))
                                                .InfantryFactory)
                                                    != (-1_i32));
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                                                isbusy = (((*(*PlayerPtr_19_get_mut()))
                                                .BuildingFactory)
                                                    != (-1_i32));
                                                if !((*(unsafe {
                                                    BuildingTypeClass::As_Reference(
                                                        ((*this).Buildables[(index) as usize]
                                                            .BuildableID
                                                            as i32),
                                                    )
                                                }))
                                                .IsWall)
                                                {
                                                    remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*PlayerPtr_19_get_mut()) ) , false , ( false as i32 ) , ) } ) ) .cast_const() ;
                                                }
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                isbusy = (((*(*PlayerPtr_19_get_mut()))
                                                .UnitFactory)
                                                    != (-1_i32));
                                                'switch_2: {
                                                    match { ( * this ) . Buildables [ ( index ) as usize ] . BuildableID  } { __v if __v == (*UNIT_MCV_3_get_mut()) || __v == (*UNIT_HARVESTER_2_get_mut())  => { remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*PlayerPtr_19_get_mut()) ) , false , ( false as i32 ) , ) } ) ) .cast_const() ;
break 'switch_2 ;
}, _ => { remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*PlayerPtr_19_get_mut()) ) , false , ( true as i32 ) , ) } ) ) .cast_const() ;
break 'switch_2 ;
}, }
                                                };
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                                                isbusy = (((*(*PlayerPtr_19_get_mut()))
                                                .AircraftFactory)
                                                    != (-1_i32));
                                                remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*PlayerPtr_19_get_mut()) ) , false , ( true as i32 ) , ) } ) ) .cast_const() ;
                                                break 'switch;
                                            }
                                            _ => {}
                                        }
                                    };
                                    shapefile = (unsafe {
                                        ObjectTypeClass::Get_Cameo_Data(&raw const (*obj))
                                    });
                                    shapenum = 0;
                                    if (((*this).Buildables[(index) as usize].Factory) != (-1_i32))
                                    {
                                        factory = (unsafe {
                                            FactoryListClass::Raw_Ptr(
                                                &raw mut (*Factories_34_get_mut()),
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
                                }
                            } else {
                                spc = (*this).Buildables[(index) as usize].BuildableID;
                                shapefile = (unsafe {
                                    SidebarClass_StripClass::Get_Special_Cameo(this, ((spc) - (1)))
                                });
                                shapenum = 0;
                                'switch: {
                                    match { spc } {
                                        __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                                            production = true;
                                            completed = (unsafe {
                                                SuperWeaponStubClass::Is_Ready(
                                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                                    .IonCannon,
                                                )
                                            });
                                            stage = (unsafe {
                                                SuperWeaponStubClass::Anim_Stage(
                                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                                    .IonCannon,
                                                )
                                            });
                                            darken = false;
                                            break 'switch;
                                        }
                                        __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                                            production = true;
                                            completed = (unsafe {
                                                SuperWeaponStubClass::Is_Ready(
                                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                                    .AirStrike,
                                                )
                                            });
                                            stage = (unsafe {
                                                SuperWeaponStubClass::Anim_Stage(
                                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                                    .AirStrike,
                                                )
                                            });
                                            darken = false;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) =>
                                        {
                                            production = true;
                                            completed = (unsafe {
                                                SuperWeaponStubClass::Is_Ready(
                                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                                    .NukeStrike,
                                                )
                                            });
                                            stage = (unsafe {
                                                SuperWeaponStubClass::Anim_Stage(
                                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                                    .NukeStrike,
                                                )
                                            });
                                            darken = false;
                                            break 'switch;
                                        }
                                        _ => {}
                                    }
                                };
                            }
                            if (!(obj).is_null()) || (spc != 0) {
                                if (((*this).Flasher) == (index))
                                    && (((unsafe { StageClass::Fetch_Stage(this as *const StageClass) }) & (1)) != 0)
                                {
                                    remapper =
                                        (*Map_55_get_mut())
                                            .FadingLight;
                                }
                            } else {
                                shapefile =
                                    (*LogoShapes_47_get_mut());
                                shapenum =
                                    (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32);
                            }
                        } else {
                            shapefile =
                                (*LogoShapes_47_get_mut());
                            shapenum =
                                (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32);
                            production = false;
                        }
                        remapper = std::ptr::null();
                        if ((shapenum)
                            != (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32))
                            || ((shapefile)
                                != (*LogoShapes_47_get_mut()))
                        {
                            (*IsTheaterShape_25_get_mut()) =
                                true;
                            (unsafe {
                                let _x: i32 = (((x)
                                    - (((*WindowList_15_get_mut())
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWX) as usize])
                                        * (8)))
                                    + ((*this).LeftEdgeOffset));
                                let _y: i32 = ((y)
                                    - ((*WindowList_15_get_mut())
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWY) as usize]));
                                let _flags: i32 = (((*SHAPE_NORMAL_6_get_mut()) | (*SHAPE_WIN_REL_7_get_mut())) | (if !(remapper).is_null() {
                                    (*SHAPE_FADING_9_get_mut())
                                } else {
                                    (*SHAPE_NORMAL_6_get_mut())
                                }));
                                let _fadingdata: *const c_void = remapper;
                                CC_Draw_Shape_184(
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
                            (*IsTheaterShape_25_get_mut()) =
                                false;
                            if darken {
                                (unsafe {
                                    let _x: i32 = (((x)
                                        - (((*WindowList_15_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWX) as usize])
                                            * (8)))
                                        + ((*this).LeftEdgeOffset));
                                    let _y: i32 = ((y)
                                        - ((*WindowList_15_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_184(
                                        (*ClockShapes_48_get_mut()),
                                        0,
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*SHAPE_NORMAL_6_get_mut()) | (*SHAPE_WIN_REL_7_get_mut())) | (*SHAPE_GHOST_10_get_mut())),
                                        std::ptr::null(),
                                        ((*ClockTranslucentTable_54_get_mut())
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
                                    let _shapefile: *const c_void =
                                        (*PipShapes_35_get_mut());
                                    let _x: i32 = ((((x)
                                        - (((*WindowList_15_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWX) as usize])
                                            * (8)))
                                        + ((*this).LeftEdgeOffset))
                                        + (((*this).ObjectWidth) >> (1)));
                                    let _y: i32 = (((((y)
                                        - ((*WindowList_15_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]))
                                        + ((*this).ObjectHeight))
                                        - (unsafe {
                                            Get_Build_Frame_Height_188(
                                                (*PipShapes_35_get_mut()),
                                            )
                                        }))
                                        - (8));
                                    CC_Draw_Shape_184(
                                        _shapefile,
                                        (PipEnum_PIP_READY as i32),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (*SHAPE_CENTER_8_get_mut()),
                                        std::ptr::null(),
                                        std::ptr::null(),
                                        0,
                                    )
                                });
                            } else {
                                (unsafe {
                                    let _x: i32 = (((x)
                                        - (((*WindowList_15_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWX) as usize])
                                            * (8)))
                                        + ((*this).LeftEdgeOffset));
                                    let _y: i32 = ((y)
                                        - ((*WindowList_15_get_mut())
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_184(
                                        (*ClockShapes_48_get_mut()),
                                        ((stage) + (1)),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*SHAPE_NORMAL_6_get_mut()) | (*SHAPE_WIN_REL_7_get_mut())) | (*SHAPE_GHOST_10_get_mut())),
                                        std::ptr::null(),
                                        ((*ClockTranslucentTable_54_get_mut())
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
                                        let _shapefile: *const c_void =
                                            (*PipShapes_35_get_mut());
                                        let _x: i32 = ((((x)
                                            - (((*WindowList_15_get_mut())
                                                [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                                [(WindowIndexType_WINDOWX) as usize])
                                                * (8)))
                                            + ((*this).LeftEdgeOffset))
                                            + (((*this).ObjectWidth) >> (1)));
                                        let _y: i32 = (((((y)
                                            - ((*WindowList_15_get_mut())
                                                [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                                [(WindowIndexType_WINDOWY) as usize]))
                                            + ((*this).ObjectHeight))
                                            - (unsafe {
                                                Get_Build_Frame_Height_188(
                                                    (*PipShapes_35_get_mut()),
                                                )
                                            }))
                                            - (8));
                                        CC_Draw_Shape_184(
                                            _shapefile,
                                            (PipEnum_PIP_HOLDING as i32),
                                            _x,
                                            _y,
                                            WindowNumberType_WINDOW_SIDEBAR,
                                            (*SHAPE_CENTER_8_get_mut()),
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
        }
    }
pub unsafe fn Recalc(this: *mut Self) -> bool {
        let mut ok: i32 = 0_i32;
        if (*Debug_Map_11_get_mut())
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
                        Fetch_Techno_Type_176(_type_, _id)
                    });
                    if !(tech).is_null() {
                        ok = ((!((unsafe {
                            TechnoTypeClass::Who_Can_Build_Me(
                                &raw const (*tech),
                                true,
                                false,
                                (*(*(*PlayerPtr_19_get_mut()))
                                .Class)
                                    .House,
                            )
                        })
                        .is_null())) as i32);
                    } else {
                        'switch: {
                            match { (*this).Buildables[(index) as usize].BuildableID } {
                                __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*PlayerPtr_19_get_mut()))
                                            .IonCannon,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*PlayerPtr_19_get_mut()))
                                            .NukeStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*PlayerPtr_19_get_mut()))
                                            .AirStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                _ => {
                                    ok = (false as i32);
                                    break 'switch;
                                }
                            }
                        };
                    }
                    if !(ok != 0) {
                        if (((*this).BuildableCount) > (1))
                            && ((index) < (((*this).BuildableCount) - (1)))
                        {
                            {
                                let mut __tmp_1 = {
                                    ((&mut (*this).Buildables[(index) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *mut c_void)
                                };
                                let mut __tmp_2 = {
                                    ((&mut (*this).Buildables[((index) + (1)) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *const c_void)
                                };
                                let mut __tmp_3 = {
                                    (::std::mem::size_of::<SidebarClass_StripClass_BuildType>()
                                        as usize)
                                        .wrapping_mul(
                                            (((((*this).BuildableCount) - (index)) - (1)) as usize),
                                        )
                                };
                                if __tmp_3 != 0 {
                                    ::std::ptr::copy(__tmp_2, __tmp_1, __tmp_3)
                                }
                                __tmp_1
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
                                        &raw mut (*Factories_34_get_mut()),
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _file_294_SyncCell<T>(T);
impl<T> std::ops::Deref for _file_294_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _file_294_SyncCell<T> {}
unsafe impl<T> Send for _file_294_SyncCell<T> {}

unsafe fn __static_init__file_294() -> _file_294_SyncCell<[*mut c_char; 3]> {
    _file_294_SyncCell(unsafe {
        [
            (c"ION".as_ptr()).cast_mut(),
            (c"ATOM".as_ptr()).cast_mut(),
            (c"BOMB".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static _file_294: std::sync::OnceLock<_file_294_SyncCell<[*mut c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _file_294_get() -> &'static [*mut c_char; 3] {
    &_file_294.get_or_init(|| unsafe { __static_init__file_294() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _file_294_get_mut() -> &'static mut [*mut c_char; 3] {
    let cell = _file_294.get_or_init(|| unsafe { __static_init__file_294() });
    &mut (*(cell as *const _file_294_SyncCell<[*mut c_char; 3]> as *mut _file_294_SyncCell<[*mut c_char; 3]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _file_296_SyncCell<T>(T);
impl<T> std::ops::Deref for _file_296_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _file_296_SyncCell<T> {}
unsafe impl<T> Send for _file_296_SyncCell<T> {}

unsafe fn __static_init__file_296() -> _file_296_SyncCell<[*mut c_char; 3]> {
    _file_296_SyncCell(unsafe {
        [
            (c"ION".as_ptr()).cast_mut(),
            (c"ATOM".as_ptr()).cast_mut(),
            (c"BOMB".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static _file_296: std::sync::OnceLock<_file_296_SyncCell<[*mut c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _file_296_get() -> &'static [*mut c_char; 3] {
    &_file_296.get_or_init(|| unsafe { __static_init__file_296() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _file_296_get_mut() -> &'static mut [*mut c_char; 3] {
    let cell = _file_296.get_or_init(|| unsafe { __static_init__file_296() });
    &mut (*(cell as *const _file_296_SyncCell<[*mut c_char; 3]> as *mut _file_296_SyncCell<[*mut c_char; 3]>)).0
}

impl SidebarClass_StripClass_SelectClass {
pub unsafe fn Set_Owner(this: *mut Self, strip: *mut SidebarClass_StripClass, mut index: i32) {
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_187() });
        (*this).Strip = (strip);
        (*this).Index = index;
        (*this).X = (*strip).X;
        (*this).Y = (((*strip).Y)
            + ((index)
                * ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32)
                    << (factor))));
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        let mut index: i32 = (((*self.Strip).TopIndex) + (self.Index));
        let otype: RTTIType = (*self.Strip).Buildables[(index) as usize].BuildableType;
        let oid: i32 = (*self.Strip).Buildables[(index) as usize].BuildableID;
        let fnumber: i32 = (*self.Strip).Buildables[(index) as usize].Factory;
        let mut factory: *mut FactoryClass = std::ptr::null_mut();
        let mut choice: *const ObjectTypeClass = std::ptr::null();
        let mut spc: i32 = 0;
        let mut genfactory: i32 = -1_i32;
        'switch: {
            match { (otype as i32) } {
                __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                    genfactory = (*(*PlayerPtr_19_get_mut()))
                        .InfantryFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                    genfactory = (*(*PlayerPtr_19_get_mut()))
                        .UnitFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                    genfactory = (*(*PlayerPtr_19_get_mut()))
                        .AircraftFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                    genfactory = (*(*PlayerPtr_19_get_mut()))
                        .BuildingFactory;
                    break 'switch;
                }
                _ => {
                    genfactory = -1_i32;
                    break 'switch;
                }
            }
        };
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*Map_55_get_mut()),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((index) < ((*self.Strip).BuildableCount)) {
            if ((otype as i32) != (RTTIType_RTTI_SPECIAL as i32)) {
                choice = (unsafe { Fetch_Techno_Type_176(otype, oid) } as *const ObjectTypeClass);
            } else {
                spc = oid;
            }
            if ((fnumber) != (-1_i32)) {
                factory = (unsafe {
                    FactoryListClass::Raw_Ptr(
                        &raw mut (*Factories_34_get_mut()),
                        fnumber,
                    )
                });
            }
        } else {
            (unsafe {
                (*Map_55_get_mut())
                    .Help_Text_14(0, -1_i32, -1_i32, 0, false)
            });
        }
        if (spc != 0) {
            if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                'switch: {
                    match { spc } {
                        __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                            (unsafe {
                                let _x: i32 = self.X;
                                let _y: i32 = self.Y;
                                (*Map_55_get_mut())
                                    .Help_Text_14(231, _x, _y, 3, true)
                            });
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                            (unsafe {
                                let _x: i32 = self.X;
                                let _y: i32 = self.Y;
                                (*Map_55_get_mut())
                                    .Help_Text_14(232, _x, _y, 3, true)
                            });
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                            (unsafe {
                                let _x: i32 = self.X;
                                let _y: i32 = self.Y;
                                (*Map_55_get_mut())
                                    .Help_Text_14(233, _x, _y, 3, true)
                            });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
            }
            if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                (*Map_55_get_mut()).IsTargettingMode =
                    (false as i32);
            }
            if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                'switch: {
                    match { spc } {
                        __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                            if (unsafe {
                                SuperWeaponStubClass::Is_Ready(
                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                    .IonCannon,
                                )
                            }) {
                                (*Map_55_get_mut())
                                    .IsTargettingMode = spc;
                                (unsafe { Unselect_All_162() });
                                (unsafe { Speak_159(VoxType_VOX_SELECT_TARGET) });
                            } else {
                                (unsafe {
                                    SuperWeaponStubClass::Impatient_Click(
                                        &raw mut (*(*PlayerPtr_19_get_mut()))
                                        .IonCannon,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                            if (unsafe {
                                SuperWeaponStubClass::Is_Ready(
                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                    .AirStrike,
                                )
                            }) {
                                (*Map_55_get_mut())
                                    .IsTargettingMode = spc;
                                (unsafe { Unselect_All_162() });
                                (unsafe { Speak_159(VoxType_VOX_SELECT_TARGET) });
                            } else {
                                (unsafe {
                                    SuperWeaponStubClass::Impatient_Click(
                                        &raw mut (*(*PlayerPtr_19_get_mut()))
                                        .AirStrike,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                            if (unsafe {
                                SuperWeaponStubClass::Is_Ready(
                                    &raw const (*(*PlayerPtr_19_get_mut()))
                                    .NukeStrike,
                                )
                            }) {
                                (*Map_55_get_mut())
                                    .IsTargettingMode = spc;
                                (unsafe { Unselect_All_162() });
                                (unsafe { Speak_159(VoxType_VOX_SELECT_TARGET) });
                            } else {
                                (unsafe {
                                    SuperWeaponStubClass::Impatient_Click(
                                        &raw mut (*(*PlayerPtr_19_get_mut()))
                                        .NukeStrike,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
        } else {
            if !(choice).is_null() {
                if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                    (unsafe {
                        let _text: *const c_char =
                            (unsafe { ObjectTypeClass::Full_Name(&raw const (*choice)) });
                        let _x: i32 = self.X;
                        let _y: i32 = self.Y;
                        let _cost: i32 =
                            ((unsafe { ObjectTypeClass::Cost_Of(&raw const (*choice)) })
                                * ((*(*PlayerPtr_19_get_mut()))
                                .CostBias));
                        (*Map_55_get_mut())
                            .Help_Text_16(_text, _x, _y, 3, true, _cost)
                    });
                    flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
                }
                if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                    if !(factory).is_null() {
                        if (!((*Map_55_get_mut())
                            .PendingObjectPtr)
                            .is_null())
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*((*Map_55_get_mut())
                                    .PendingObjectPtr)
                                        .cast_const()),
                                )
                            })
                        {
                            (*Map_55_get_mut())
                                .PendingObjectPtr = std::ptr::null_mut();
                            (*Map_55_get_mut())
                                .PendingObject = 0;
                            (*Map_55_get_mut()).PendingHouse =
                                HousesType_HOUSE_NONE;
                            (unsafe {
                                DisplayStubClass::Set_Cursor_Shape(
                                    &raw mut (*Map_55_get_mut()),
                                    0,
                                )
                            });
                        }
                        if !(unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_159(VoxType_VOX_CANCELED) });
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_ABANDON as i32),
                                    (otype as i32),
                                    oid,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_36_get_mut()),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe { Speak_159(VoxType_VOX_SUSPENDED) });
                            (unsafe {
                                let mut _ev: EventClass = std::mem::zeroed();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_SUSPEND as i32),
                                    (otype as i32),
                                    oid,
                                );
                                EventListClass::Add(
                                    &raw mut (*OutList_36_get_mut()),
                                    &mut _ev,
                                )
                            });
                        }
                    }
                }
                if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                    if ((fnumber) == (-1_i32)) && ((genfactory) != (-1_i32)) {
                        (unsafe { Speak_159(VoxType_VOX_NO_FACTORY) });
                        (unsafe { ControlClass::Action(&mut *(self as *mut SidebarClass_StripClass_SelectClass as *mut ControlClass), flags, key) });
                        return ((true) as i32);
                    }
                    if !(factory).is_null() {
                        if (unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_159(VoxType_VOX_NO_FACTORY) });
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
                                    (*Map_55_get_mut())
                                        .IsTargettingMode = (true as i32);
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
                                                &raw mut (*OutList_36_get_mut()),
                                                &mut _ev,
                                            )
                                        });
                                        (unsafe { Speak_159(VoxType_VOX_NO_FACTORY) });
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
                                                    &raw mut (*(*PlayerPtr_19_get_mut())),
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
                                                    &raw mut (*OutList_36_get_mut()),
                                                    &mut _ev,
                                                )
                                            });
                                        }
                                    }
                                }
                            } else {
                                (unsafe { Speak_159(VoxType_VOX_BUILDING) });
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
                                        &raw mut (*OutList_36_get_mut()),
                                        &mut _ev,
                                    )
                                });
                            }
                        }
                    } else {
                        (unsafe { Speak_159(VoxType_VOX_BUILDING) });
                        (unsafe {
                            let mut _ev: EventClass = std::mem::zeroed();
                            EventClass::construct_1(
                                &raw mut _ev,
                                (EventClass_EventEnum_PRODUCE as i32),
                                ((*self.Strip).Buildables[(index) as usize].BuildableType as i32),
                                (*self.Strip).Buildables[(index) as usize].BuildableID,
                            );
                            EventListClass::Add(
                                &raw mut (*OutList_36_get_mut()),
                                &mut _ev,
                            )
                        });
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
impl SidebarClass_SBGadgetClass {
    pub unsafe fn Action(&mut self, _a0: u32, _a1: *mut KeyNumType) -> i32 {
        (unsafe {
            (*Map_55_get_mut())
                .Help_Text_14(0, -1_i32, -1_i32, 0, false)
        });
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*Map_55_get_mut()),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        return ((true) as i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *TPF_6POINT_0_get();
    *TPF_NOSHADOW_1_get();
    *UNIT_HARVESTER_2_get();
    *UNIT_MCV_3_get();
    *SHAPE_NORMAL_6_get();
    *SHAPE_WIN_REL_7_get();
    *SHAPE_CENTER_8_get();
    *SHAPE_FADING_9_get();
    *SHAPE_GHOST_10_get();
    *Debug_Map_11_get();
    *ScenarioInit_12_get();
    *RunningAsDLL_13_get();
    *SidebarRedraws_14_get();
    *WindowList_15_get();
    *LastTheater_16_get();
    *TacticalCoord_17_get();
    *SpecialWeaponFile_18_get();
    *Session_28_get();
    *PlayerPtr_19_get();
    *PowWidth_20_get();
    *GameToPlay_21_get();
    *PlaybackGame_22_get();
    *Font6Ptr_23_get();
    *FontXSpacing_24_get();
    *IsTheaterShape_25_get();
    *Theaters_26_get();
    *StubResolutionFactor_56_get();
    *StubCurrentFont_57_get();
    *StubBuildingIsWall_58_get();
    *StubFadingName_59_get();
    *StubHiresCounter_60_get();
    *StubMixCounter_61_get();
    *SpecialWeaponHelp_27_get();
    *SpeakCount_62_get();
    *SpeakLast_63_get();
    *SoundCount_64_get();
    *SoundLast_65_get();
    *ManualPlaceCount_66_get();
    *SetDefaultMouseCount_67_get();
    *SetDefaultMouseLast_68_get();
    *SetDefaultMouseLastHide_69_get();
    *UnselectAllCount_70_get();
    *CoordCellCount_71_get();
    *CoordCellLast_72_get();
    *ZoomedFlag_73_get();
    *SpyNextFlag_74_get();
    *SpyingFlag_75_get();
    *PlayerNamesFlag_76_get();
    *PlayerNamesCount_77_get();
    *PlayerNamesLast_78_get();
    *ZoomModeCount_79_get();
    *ZoomModeLast_80_get();
    *BStartCount_81_get();
    *BEndCount_82_get();
    *BenchLast_83_get();
    *IsZoomableFlag_84_get();
    *PowerOneTimeCount_85_get();
    *PowerInitClearCount_86_get();
    *PowerInitIOCount_87_get();
    *PowerInitTheaterCount_88_get();
    *PowerInitTheaterLast_89_get();
    *PowerDrawItCount_90_get();
    *PowerDrawItLast_91_get();
    *PowerAICount_92_get();
    *PowerRefreshCount_93_get();
    *FlagRedrawCount_94_get();
    *FlagRedrawLast_95_get();
    *AddButtonCount_96_get();
    *AddButtonLast_97_get();
    *RemoveButtonCount_98_get();
    *RemoveButtonLast_99_get();
    *ViewDimsCount_100_get();
    *ViewDimsLastX_101_get();
    *ViewDimsLastY_102_get();
    *ViewDimsLastW_103_get();
    *ViewDimsLastH_104_get();
    *HelpTextCount_105_get();
    *HelpTextLastText_106_get();
    *HelpTextLastX_107_get();
    *HelpTextLastY_108_get();
    *HelpTextLastColor_109_get();
    *HelpTextLastTry_110_get();
    *HelpTextLastStrSum_111_get();
    *HelpTextLastStrLen_112_get();
    *RepairModeCount_113_get();
    *RepairModeLast_114_get();
    *SellModeCount_115_get();
    *SellModeLast_116_get();
    *Stub_Gadget_Zap_Count_29_get();
    *Stub_Gadget_Flag_Redraw_Count_30_get();
    *Stub_Control_Action_Count_31_get();
    *Stub_Shape_Draw_Count_32_get();
    *Stub_Shape_Last_Data_33_get();
    *OverrideMouseCount_117_get();
    *OverrideMouseLast_118_get();
    *OverrideMouseLastHide_119_get();
    *SetCostCount_120_get();
    *SetCostLast_121_get();
    *SetCursorCount_122_get();
    *SetCursorLast_123_get();
    *DrawCount_124_get();
    *DrawLastShape_125_get();
    *DrawLastNum_126_get();
    *DrawLastX_127_get();
    *DrawLastY_128_get();
    *DrawLastWindow_129_get();
    *DrawLastFlags_130_get();
    *DrawLastHasRemap_131_get();
    *DrawLastHasTrans_132_get();
    *MFCDNames_133_get();
    *MFCDSlotCount_134_get();
    *MFCDCount_135_get();
    *MFCDLastLen_136_get();
    *MFCDLastChecksum_137_get();
    *TranslucentCount_138_get();
    *TranslucentLastCount_139_get();
    *TranslucentLastDestNonnull_140_get();
    *TranslucentLastCycleSum_141_get();
    *FadingCount_142_get();
    *FadingLastColor_143_get();
    *FadingLastFrac_144_get();
    *LockCount_145_get();
    *UnlockCount_146_get();
    *LockResult_147_get();
    *StubTech_148_get();
    *StubTechPresent_149_get();
    *StubTechCanBuild_150_get();
    *StubFactory_151_get();
    *StubFactoryPresent_152_get();
    *StubHackPrevented_153_get();
    *StubBuilder_154_get();
    *StubBuilderPresent_155_get();
    *FactoryPool_156_get();
    *StubScheme_157_get();
    *PipShapes_35_get();
    *Factories_34_get();
    *OutList_36_get();
    *SeenBuff_38_get();
    *LogicPage_37_get();
    *OtherPage_158_get();
    *OriginalPalette_39_get();
    *GamePalette_40_get();
    *Map_55_get();
    *StubIOBuffer_174_get();
    *StubIOLen_175_get();
    *ClockTranslucentTable_54_get();
    *LastTheater_50_get();
    *Background_44_get();
    *Repair_41_get();
    *Upgrade_42_get();
    *Zoom_43_get();
    *UpButton_51_get();
    *DownButton_52_get();
    *SelectButton_53_get();
    *LogoShapes_47_get();
    *ClockShapes_48_get();
    *SpecialShapes_49_get();
    *SidebarShape1_45_get();
    *SidebarShape2_46_get();
}

// ---- inherited-method shims (patch_sidebar_td.py) -------------------------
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
    pub unsafe fn Help_Text_16(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool, cost: i32) {
        PowerClass::Help_Text_16(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            text, x, y, color, try_you, cost,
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
    pub unsafe fn Help_Text_16(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool, cost: i32) {
        PowerClass::Help_Text_16(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            text, x, y, color, try_you, cost,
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
