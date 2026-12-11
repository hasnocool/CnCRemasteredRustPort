use std::ffi::{c_char, c_void};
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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type RTTIType = u8;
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
pub const RTTIType_RTTI_TERRAIN: RTTIType = 19;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 20;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 21;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 22;
pub const RTTIType_RTTI_UNIT: RTTIType = 23;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 24;
pub type ZoneType = c_char;
pub const ZoneType_ZONE_CORE: ZoneType = 0;
pub const ZoneType_ZONE_NORTH: ZoneType = 1;
pub const ZoneType_ZONE_EAST: ZoneType = 2;
pub const ZoneType_ZONE_SOUTH: ZoneType = 3;
pub const ZoneType_ZONE_WEST: ZoneType = 4;
pub const ZoneType_ZONE_COUNT: ZoneType = 5;
pub const ZoneType_ZONE_FIRST: ZoneType = 0;
pub const ZoneType_ZONE_NONE: ZoneType = -1;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type HousesType = u32;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_MULTI1: HousesType = 3;
pub const HousesType_HOUSE_MULTI2: HousesType = 4;
pub const HousesType_HOUSE_MULTI3: HousesType = 5;
pub const HousesType_HOUSE_MULTI4: HousesType = 6;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub const HousesType_HOUSE_LAST: HousesType = 6;
pub const HousesType_HOUSE_COUNT: HousesType = 7;
pub const HousesType_HOUSE_NONE: HousesType = 7;
pub const HousesType_HOUSE_RANDOM: HousesType = 8;
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_CONCRETE: OverlayType = 0;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 5;
pub const OverlayType_OVERLAY_TIBERIUM1: OverlayType = 6;
pub const OverlayType_OVERLAY_TIBERIUM2: OverlayType = 7;
pub const OverlayType_OVERLAY_TIBERIUM3: OverlayType = 8;
pub const OverlayType_OVERLAY_TIBERIUM4: OverlayType = 9;
pub const OverlayType_OVERLAY_TIBERIUM5: OverlayType = 10;
pub const OverlayType_OVERLAY_TIBERIUM6: OverlayType = 11;
pub const OverlayType_OVERLAY_TIBERIUM7: OverlayType = 12;
pub const OverlayType_OVERLAY_TIBERIUM8: OverlayType = 13;
pub const OverlayType_OVERLAY_TIBERIUM9: OverlayType = 14;
pub const OverlayType_OVERLAY_TIBERIUM10: OverlayType = 15;
pub const OverlayType_OVERLAY_TIBERIUM11: OverlayType = 16;
pub const OverlayType_OVERLAY_TIBERIUM12: OverlayType = 17;
pub const OverlayType_OVERLAY_ROAD: OverlayType = 18;
pub const OverlayType_OVERLAY_SQUISH: OverlayType = 19;
pub const OverlayType_OVERLAY_V12: OverlayType = 20;
pub const OverlayType_OVERLAY_V13: OverlayType = 21;
pub const OverlayType_OVERLAY_V14: OverlayType = 22;
pub const OverlayType_OVERLAY_V15: OverlayType = 23;
pub const OverlayType_OVERLAY_V16: OverlayType = 24;
pub const OverlayType_OVERLAY_V17: OverlayType = 25;
pub const OverlayType_OVERLAY_V18: OverlayType = 26;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 27;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 28;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 29;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 30;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type SmudgeType = c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub type LandType = c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_N_0_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_N_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_N_0_SyncCell<T> {}
unsafe impl<T> Send for FACING_N_0_SyncCell<T> {}

unsafe fn __static_init_FACING_N_0() -> FACING_N_0_SyncCell<i32> {
    FACING_N_0_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static FACING_N_0: std::sync::OnceLock<FACING_N_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_N_0_get() -> &'static i32 {
    &FACING_N_0.get_or_init(|| unsafe { __static_init_FACING_N_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_N_0_get_mut() -> &'static mut i32 {
    let cell = FACING_N_0.get_or_init(|| unsafe { __static_init_FACING_N_0() });
    &mut (*(cell as *const FACING_N_0_SyncCell<i32> as *mut FACING_N_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_NE_1_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_NE_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_NE_1_SyncCell<T> {}
unsafe impl<T> Send for FACING_NE_1_SyncCell<T> {}

unsafe fn __static_init_FACING_NE_1() -> FACING_NE_1_SyncCell<i32> {
    FACING_NE_1_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static FACING_NE_1: std::sync::OnceLock<FACING_NE_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_NE_1_get() -> &'static i32 {
    &FACING_NE_1.get_or_init(|| unsafe { __static_init_FACING_NE_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_NE_1_get_mut() -> &'static mut i32 {
    let cell = FACING_NE_1.get_or_init(|| unsafe { __static_init_FACING_NE_1() });
    &mut (*(cell as *const FACING_NE_1_SyncCell<i32> as *mut FACING_NE_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_E_2_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_E_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_E_2_SyncCell<T> {}
unsafe impl<T> Send for FACING_E_2_SyncCell<T> {}

unsafe fn __static_init_FACING_E_2() -> FACING_E_2_SyncCell<i32> {
    FACING_E_2_SyncCell(unsafe {  2 
    })
}

/// The static, initialised exactly once.
pub static FACING_E_2: std::sync::OnceLock<FACING_E_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_E_2_get() -> &'static i32 {
    &FACING_E_2.get_or_init(|| unsafe { __static_init_FACING_E_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_E_2_get_mut() -> &'static mut i32 {
    let cell = FACING_E_2.get_or_init(|| unsafe { __static_init_FACING_E_2() });
    &mut (*(cell as *const FACING_E_2_SyncCell<i32> as *mut FACING_E_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_SE_3_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_SE_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_SE_3_SyncCell<T> {}
unsafe impl<T> Send for FACING_SE_3_SyncCell<T> {}

unsafe fn __static_init_FACING_SE_3() -> FACING_SE_3_SyncCell<i32> {
    FACING_SE_3_SyncCell(unsafe {  3 
    })
}

/// The static, initialised exactly once.
pub static FACING_SE_3: std::sync::OnceLock<FACING_SE_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_SE_3_get() -> &'static i32 {
    &FACING_SE_3.get_or_init(|| unsafe { __static_init_FACING_SE_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_SE_3_get_mut() -> &'static mut i32 {
    let cell = FACING_SE_3.get_or_init(|| unsafe { __static_init_FACING_SE_3() });
    &mut (*(cell as *const FACING_SE_3_SyncCell<i32> as *mut FACING_SE_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_S_4_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_S_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_S_4_SyncCell<T> {}
unsafe impl<T> Send for FACING_S_4_SyncCell<T> {}

unsafe fn __static_init_FACING_S_4() -> FACING_S_4_SyncCell<i32> {
    FACING_S_4_SyncCell(unsafe {  4 
    })
}

/// The static, initialised exactly once.
pub static FACING_S_4: std::sync::OnceLock<FACING_S_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_S_4_get() -> &'static i32 {
    &FACING_S_4.get_or_init(|| unsafe { __static_init_FACING_S_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_S_4_get_mut() -> &'static mut i32 {
    let cell = FACING_S_4.get_or_init(|| unsafe { __static_init_FACING_S_4() });
    &mut (*(cell as *const FACING_S_4_SyncCell<i32> as *mut FACING_S_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_SW_5_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_SW_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_SW_5_SyncCell<T> {}
unsafe impl<T> Send for FACING_SW_5_SyncCell<T> {}

unsafe fn __static_init_FACING_SW_5() -> FACING_SW_5_SyncCell<i32> {
    FACING_SW_5_SyncCell(unsafe {  5 
    })
}

/// The static, initialised exactly once.
pub static FACING_SW_5: std::sync::OnceLock<FACING_SW_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_SW_5_get() -> &'static i32 {
    &FACING_SW_5.get_or_init(|| unsafe { __static_init_FACING_SW_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_SW_5_get_mut() -> &'static mut i32 {
    let cell = FACING_SW_5.get_or_init(|| unsafe { __static_init_FACING_SW_5() });
    &mut (*(cell as *const FACING_SW_5_SyncCell<i32> as *mut FACING_SW_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_W_6_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_W_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_W_6_SyncCell<T> {}
unsafe impl<T> Send for FACING_W_6_SyncCell<T> {}

unsafe fn __static_init_FACING_W_6() -> FACING_W_6_SyncCell<i32> {
    FACING_W_6_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static FACING_W_6: std::sync::OnceLock<FACING_W_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_W_6_get() -> &'static i32 {
    &FACING_W_6.get_or_init(|| unsafe { __static_init_FACING_W_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_W_6_get_mut() -> &'static mut i32 {
    let cell = FACING_W_6.get_or_init(|| unsafe { __static_init_FACING_W_6() });
    &mut (*(cell as *const FACING_W_6_SyncCell<i32> as *mut FACING_W_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_NW_7_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_NW_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_NW_7_SyncCell<T> {}
unsafe impl<T> Send for FACING_NW_7_SyncCell<T> {}

unsafe fn __static_init_FACING_NW_7() -> FACING_NW_7_SyncCell<i32> {
    FACING_NW_7_SyncCell(unsafe {  7 
    })
}

/// The static, initialised exactly once.
pub static FACING_NW_7: std::sync::OnceLock<FACING_NW_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_NW_7_get() -> &'static i32 {
    &FACING_NW_7.get_or_init(|| unsafe { __static_init_FACING_NW_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_NW_7_get_mut() -> &'static mut i32 {
    let cell = FACING_NW_7.get_or_init(|| unsafe { __static_init_FACING_NW_7() });
    &mut (*(cell as *const FACING_NW_7_SyncCell<i32> as *mut FACING_NW_7_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_COUNT_8_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_COUNT_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_COUNT_8_SyncCell<T> {}
unsafe impl<T> Send for FACING_COUNT_8_SyncCell<T> {}

unsafe fn __static_init_FACING_COUNT_8() -> FACING_COUNT_8_SyncCell<i32> {
    FACING_COUNT_8_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static FACING_COUNT_8: std::sync::OnceLock<FACING_COUNT_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_COUNT_8_get() -> &'static i32 {
    &FACING_COUNT_8.get_or_init(|| unsafe { __static_init_FACING_COUNT_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_COUNT_8_get_mut() -> &'static mut i32 {
    let cell = FACING_COUNT_8.get_or_init(|| unsafe { __static_init_FACING_COUNT_8() });
    &mut (*(cell as *const FACING_COUNT_8_SyncCell<i32> as *mut FACING_COUNT_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FACING_NONE_9_SyncCell<T>(T);
impl<T> std::ops::Deref for FACING_NONE_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FACING_NONE_9_SyncCell<T> {}
unsafe impl<T> Send for FACING_NONE_9_SyncCell<T> {}

unsafe fn __static_init_FACING_NONE_9() -> FACING_NONE_9_SyncCell<i32> {
    FACING_NONE_9_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static FACING_NONE_9: std::sync::OnceLock<FACING_NONE_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FACING_NONE_9_get() -> &'static i32 {
    &FACING_NONE_9.get_or_init(|| unsafe { __static_init_FACING_NONE_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FACING_NONE_9_get_mut() -> &'static mut i32 {
    let cell = FACING_NONE_9.get_or_init(|| unsafe { __static_init_FACING_NONE_9() });
    &mut (*(cell as *const FACING_NONE_9_SyncCell<i32> as *mut FACING_NONE_9_SyncCell<i32>)).0
}
pub unsafe fn Pixel_To_Lepton_10(mut pixel: i32) -> i32 {
    return ((pixel) * (2));
}
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type TemplateType = u8;
pub const TemplateType_TEMPLATE_CLEAR1: TemplateType = 0;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 170;
pub const TemplateType_TEMPLATE_BRIDGE1D: TemplateType = 171;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 172;
pub const TemplateType_TEMPLATE_BRIDGE2D: TemplateType = 173;
pub const TemplateType_TEMPLATE_BRIDGE3: TemplateType = 174;
pub const TemplateType_TEMPLATE_BRIDGE3D: TemplateType = 175;
pub const TemplateType_TEMPLATE_BRIDGE4: TemplateType = 176;
pub const TemplateType_TEMPLATE_BRIDGE4D: TemplateType = 177;
pub const TemplateType_TEMPLATE_COUNT: TemplateType = 227;
pub const TemplateType_TEMPLATE_NONE: TemplateType = 255;
pub const TemplateType_TEMPLATE_FIRST: TemplateType = 0;
pub unsafe fn Cell_X_11(mut cell: i16) -> i32 {
    return ((cell as i32) & (63));
}
pub unsafe fn Cell_Y_12(mut cell: i16) -> i32 {
    return (((cell as i32) >> (6)) & (63));
}
pub unsafe fn XY_Cell_13(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (63)) | (((y) & (63)) << (6))) as i16);
}
pub unsafe fn XY_Coord_14(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn Coord_X_15(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_16(mut coord: u32) -> u16 {
    return ((((coord) >> (16)) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Cell_17(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = ((((coord) >> (8)) & (255_u32)) as i32);
        let _y: i32 = ((((coord) >> (24)) & (255_u32)) as i32);
        XY_Cell_13(_x, _y)
    });
}
pub unsafe fn Cell_Coord_18(mut cell: i16) -> u32 {
    let mut xraw: u32 = ((((unsafe { Cell_X_11(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    let mut yraw: u32 = ((((unsafe { Cell_Y_12(cell) }) as u32) << (8)) | (((256) / (2)) as u32));
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Coord_Add_19(mut c1: u32, mut c2: u32) -> u32 {
    let mut xraw: u32 = ((((((unsafe { Coord_X_15(c1) }) as i16) as i32)
        + (((unsafe { Coord_X_15(c2) }) as i16) as i32)) as u16) as u32);
    let mut yraw: u32 = ((((((unsafe { Coord_Y_16(c1) }) as i16) as i32)
        + (((unsafe { Coord_Y_16(c2) }) as i16) as i32)) as u16) as u32);
    return (((xraw) | ((yraw) << (16))) as u32);
}
pub unsafe fn Distance_20(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 =
        (((unsafe { Coord_Y_16(coord1) }) as i32) - ((unsafe { Coord_Y_16(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 =
        (((unsafe { Coord_X_15(coord1) }) as i32) - ((unsafe { Coord_X_15(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Distance_21(mut cell1: i16, mut cell2: i16) -> i32 {
    let mut diff1: i32 = ((unsafe { Cell_Y_12(cell1) }) - (unsafe { Cell_Y_12(cell2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    let mut diff2: i32 = ((unsafe { Cell_X_11(cell1) }) - (unsafe { Cell_X_11(cell2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub unsafe fn List_Copy_22(mut source: *const i16, mut len: i32, mut dest: *mut i16) {
    if (dest).is_null() {
        return;
    }
    'loop_: while ((len) > (0)) {
        (*dest) = (*source);
        if (((*dest) as i32) == (32767)) {
            break;
        }
        dest.postfix_inc();
        source.postfix_inc();
        len.postfix_dec();
    }
}
pub unsafe fn Mem_Copy_23(
    mut dest: *mut c_void,
    mut source: *const c_void,
    mut size: usize,
) {
    {
        if size != 0 {
            ::std::ptr::copy_nonoverlapping(source, dest, size)
        }
        dest
    };
}
pub unsafe fn operator_inc_24(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_25(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return old;
}
pub unsafe fn operator_inc_26(n: *mut TemplateType) -> TemplateType {
    (*n) = ((((*n) as i32) + (1)) as TemplateType);
    return (*n);
}
pub unsafe fn operator_post_inc_27(n: *mut TemplateType, mut _a1: i32) -> TemplateType {
    let mut old: TemplateType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TemplateType);
    return old;
}
pub unsafe fn itoa_28(
    mut value: i32,
    mut str: *mut c_char,
    mut radix: i32,
) -> *mut c_char {
    let mut tmp: [c_char; 32] = [(0 as c_char); 32];
    let mut i: i32 = 0;
    let mut neg: i32 = (((value) < (0)) as i32);
    let mut v: u32 = if (neg != 0) {
        ((-((value) + (1))) as u32).wrapping_add((1_u32 as u32))
    } else {
        (value as u32)
    };
    if ((v) == (0_u32)) {
        tmp[(i.postfix_inc()) as usize] = ('0' as c_char);
    }
    'loop_: while ((v) > (0_u32)) {
        tmp[(i.postfix_inc()) as usize] = (((('0' as c_char) as u32)
            .wrapping_add(((v).wrapping_rem(10_u32))))
            as c_char);
        v = (v).wrapping_div(10_u32);
    }
    let mut j: i32 = 0;
    if (neg != 0) {
        (*str.offset((j.postfix_inc()) as isize)) = ('-' as c_char);
    }
    'loop_: while ((i) > (0)) {
        (*str.offset((j.postfix_inc()) as isize)) = tmp[((i.prefix_dec_deref())) as usize];
    }
    (*str.offset((j) as isize)) = (0 as c_char);
    return str;
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            Pipe {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            Straw {
                Buffer: [0_u8; 65536],
                Length: 0_i32,
                Pos: 0_i32,
            }
        }
    }
}
pub type anon_29 = u32;
pub const anon_29_COMPRESS: anon_29 = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LCWPipe {
    pub Target: *mut Pipe,
    pub Mode: i32,
}
pub type anon_30 = u32;
pub const anon_30_DECOMPRESS: anon_30 = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LCWStraw {
    pub Source: *mut Straw,
    pub Mode: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Id: i32,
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
pub struct ObjectTypeClass {
    pub IsFootprint: bool,
    pub IniName: [c_char; 32],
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
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: u16,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: u16,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
    pub House: *mut HouseClass,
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
pub struct AircraftClass {
    pub Next: *mut ObjectClass,
    pub IsInLimbo: bool,
    pub Coord: u32,
    pub Strength: i32,
    pub Height: i32,
    pub Id: i32,
    pub IsTechnoFlag: bool,
    pub Rtti: RTTIType,
    pub CenterCoord: u32,
    pub Layer: LayerType,
    pub TargetValue: u16,
    pub IsActive: bool,
    pub DamageTaken: i32,
    pub TakeDamageCount: i32,
    pub LookCount: i32,
    pub TypeObj: ObjectTypeClass,
    pub OccupyList: [i16; 32],
    pub OverlapList: [i16; 32],
    pub CloakedFlag: bool,
    pub House: *mut HouseClass,
    pub Altitude: i32,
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
pub struct TemplateTypeClass {
    pub Width: i32,
    pub Height: i32,
    pub IsCrate: bool,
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
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub IsCrate: bool,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeList {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AnimClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseRegion {
    pub Threat: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsPlayerControl: bool,
    pub IsActive: bool,
    pub IsDefeated: bool,
    pub Center: u32,
    pub Id: i32,
    pub IsHuman: bool,
    pub ZoneResult: ZoneType,
    pub Regions: [HouseRegion; 324],
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            HouseClass {
                IsPlayerControl: false,
                IsActive: false,
                IsDefeated: false,
                Center: 0_u32,
                Id: 0_i32,
                IsHuman: false,
                ZoneResult: (0 as c_char),
                Regions: [<HouseRegion>::default(); 324],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodePlayerRec {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodeNameType {
    pub Player: NodePlayerRec,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerList {
    pub Items: [*mut NodeNameType; 16],
    pub ActiveCount: i32,
}
impl PlayerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut NodeNameType {
        return (*this).Items[(index) as usize];
    }
}
impl Default for PlayerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsType {
    pub Tiberium: i32,
    pub Goodies: i32,
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
    pub Options: GameOptionsType,
    pub Players: PlayerList,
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
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub GapShroudRadius: i32,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub GrowthRate: i32,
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
pub struct ScenarioClass {
    pub Theater: TheaterType,
    pub BridgeCount: i32,
    pub IsBridgeChanged: bool,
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
pub struct SpecialClass {
    pub IsCaptureTheFlag: bool,
    pub IsTGrowth: bool,
    pub IsTSpread: bool,
    pub IsTFast: bool,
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
pub struct CrateClass {
    pub Cell: i16,
    pub ExpiredFlag: bool,
    pub CreateResult: bool,
    pub RemoveResult: bool,
    pub InitCount: i32,
    pub CreateCount: i32,
    pub RemoveCount: i32,
    pub LastCreateCell: i32,
}
impl Default for CrateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrateClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    pub IsTiberiumSpawn: bool,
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
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractClass {
    pub VtableWord: u32,
}
impl Default for AbstractClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub ID: i16,
    pub Zones: [u8; 4],
    pub Jammed: u16,
    pub Trigger: *mut TriggerClass,
    pub TType: TemplateType,
    pub TIcon: u8,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: SmudgeType,
    pub SmudgeData: u8,
    pub Owner: HousesType,
    pub InfType: HousesType,
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 6],
    pub IsMappedByPlayerMask: u32,
    pub IsVisibleByPlayerMask: u32,
    pub Land: LandType,
    pub OverrideLand: LandType,
    pub CTFFlag: *mut AnimClass,
    pub IsFlagged: bool,
    pub ClearToMove: i32,
    pub CanGrowFlag: i32,
    pub CanSpreadFlag: i32,
    pub TiberiumValue: i32,
    pub RecalcCount: i32,
    pub RedrawCount: i32,
    pub GrowCount: i32,
    pub SpreadCount: i32,
    pub OccupyDownCount: i32,
    pub OccupyUpCount: i32,
    pub OverlapDownCount: i32,
    pub OverlapUpCount: i32,
    pub TemplateName: [c_char; 64],
    pub TemplateNameSet: i32,
    pub TemplateImageData: *mut c_void,
    pub HasTerrain: bool,
    pub TerrainObj: TerrainClass,
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            CellClass {
                ID: 0_i16,
                Zones: [0_u8; 4],
                Jammed: 0_u16,
                Trigger: std::ptr::null_mut(),
                TType: 0_u8,
                TIcon: 0_u8,
                Overlay: (0 as c_char),
                OverlayData: 0_u8,
                Smudge: (0 as c_char),
                SmudgeData: 0_u8,
                Owner: 0_u32,
                InfType: 0_u32,
                OccupierPtr: std::ptr::null_mut(),
                Overlapper: [std::ptr::null_mut(); 6],
                IsMappedByPlayerMask: 0_u32,
                IsVisibleByPlayerMask: 0_u32,
                Land: (0 as c_char),
                OverrideLand: (0 as c_char),
                CTFFlag: std::ptr::null_mut(),
                IsFlagged: false,
                ClearToMove: 0_i32,
                CanGrowFlag: 0_i32,
                CanSpreadFlag: 0_i32,
                TiberiumValue: 0_i32,
                RecalcCount: 0_i32,
                RedrawCount: 0_i32,
                GrowCount: 0_i32,
                SpreadCount: 0_i32,
                OccupyDownCount: 0_i32,
                OccupyUpCount: 0_i32,
                OverlapDownCount: 0_i32,
                OverlapUpCount: 0_i32,
                TemplateName: [(0 as c_char); 64],
                TemplateNameSet: 0_i32,
                TemplateImageData: std::ptr::null_mut(),
                HasTerrain: false,
                TerrainObj: <TerrainClass>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VectorClass_CellClass_ {
    pub Vector: *mut CellClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
}
impl VectorClass_CellClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Vector).write(std::ptr::null_mut());
        (&raw mut (*this).VectorMax).write(0);
        (&raw mut (*this).IsAllocated).write(0);
    }
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Vector).is_null() {
            free_unsafe(((*this).Vector as *mut c_void));
        }
        (*this).Vector = ((malloc_unsafe(
            (::std::mem::size_of::<CellClass>() as usize)
                .wrapping_mul(((if ((count) > (0)) { count } else { 1 }) as usize)),
        )) as *mut CellClass);
        (*this).VectorMax = count;
        (*this).IsAllocated = 1;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    {
                        CellClass::construct(&raw mut (*((*this).Vector.offset(i as isize))));
                    }
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn Clear(this: *mut Self) {
        free_unsafe(((*this).Vector as *mut c_void));
        (*this).Vector = std::ptr::null_mut();
        (*this).VectorMax = 0;
        (*this).IsAllocated = 0;
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, VectorMax) for valid cell access.
        if index < 0 || index >= (*this).VectorMax {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &mut ZERO_CELL;
        }
        return &mut (*(*this).Vector.offset((index) as isize));
    }
    pub unsafe fn operator_index_7(this: *const Self, mut index: i32) -> *const CellClass {
        // Bounds check: return static zeroed element on OOB to avoid UB.
        // Precondition: index in [0, VectorMax) for valid cell access.
        if index < 0 || index >= (*this).VectorMax {
            static mut ZERO_CELL: CellClass = unsafe { std::mem::zeroed() };
            return &ZERO_CELL;
        }
        return &(*(*this).Vector.offset((index) as isize));
    }
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VectorClass_TriggerClass_ptr_ {
    pub Vector: *mut *mut TriggerClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
}
impl VectorClass_TriggerClass_ptr_ {
    pub unsafe fn Resize(this: *mut Self, mut count: i32) {
        if !((*this).Vector).is_null() {
            free_unsafe(((*this).Vector as *mut c_void));
        }
        (*this).Vector = ((malloc_unsafe(
            (::std::mem::size_of::<*mut TriggerClass>() as usize)
                .wrapping_mul(((if ((count) > (0)) { count } else { 1 }) as usize)),
        )) as *mut *mut TriggerClass);
        (*this).VectorMax = count;
        (*this).IsAllocated = 1;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    (Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut TriggerClass);
                }
                i.postfix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerList {
    pub Items: [*mut TriggerClass; 64],
    pub ActiveCount: i32,
}
impl TriggerList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut TriggerClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) {
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).ActiveCount)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        if (((*this).ActiveCount) > (0)) {
            (*this).ActiveCount.postfix_dec();
        }
    }
    pub unsafe fn Add(this: *mut Self, mut trigger: *mut TriggerClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = trigger;
        return (*this).ActiveCount.postfix_inc();
    }
}
impl Default for TriggerList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftList {
    pub Items: [*mut AircraftClass; 64],
    pub ActiveCount: i32,
}
impl AircraftList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut aircraft: *mut AircraftClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = aircraft;
        return (*this).ActiveCount.postfix_inc();
    }
}
impl Default for AircraftList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftList = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ActiveCount: i32,
}
impl LayerClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn operator_index(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut object: *mut ObjectClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return -1_i32;
        }
        (*this).Items[((*this).ActiveCount) as usize] = object;
        return (*this).ActiveCount.postfix_inc();
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GScreenClass {}
impl GScreenClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type FileMode = u32;
pub const FileMode_READ: FileMode = 0;
pub const FileMode_WRITE: FileMode = 1;
pub const FileMode_APPEND: FileMode = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
    pub Pos: i32,
    pub Mode: i32,
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            CCFileClass {
                Name: [(0 as c_char); 64],
                Pos: 0_i32,
                Mode: 0_i32,
            }
        }
    }
}
pub type MapClass_MapEnum = u32;
pub const MapClass_MapEnum_SCAN_AMOUNT: MapClass_MapEnum = 4096;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Vector: *mut CellClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub TiberiumGrowth: [i16; 50],
    pub TiberiumGrowthCount: i32,
    pub TiberiumSpread: [i16; 50],
    pub TiberiumSpreadCount: i32,
    pub TiberiumScan: i16,
    pub IsForwardScan: u32,
    pub SaveLoadPadding: [u8; 1024],
}
impl MapClass {
pub unsafe fn Detach(this: *mut Self, mut _a0: *mut ObjectClass) {}
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { GScreenClass::One_Time(this as *mut GScreenClass) });
        (*this).XSize = 64;
        (*this).YSize = 64;
        (*this).Size = (((*this).XSize) * ((*this).YSize));
        (unsafe { MapClass::Alloc_Cells(this) });
        (unsafe {
            VectorClass_TriggerClass_ptr_::Resize(
                &raw mut (*CellTriggers_get_mut()),
                ((64) * (64)),
            )
        });
    }
pub unsafe fn One_Time_Editor(this: *mut Self) {
        (*this).XSize = 64;
        (*this).YSize = 64;
        (*this).Size = (((*this).XSize) * ((*this).YSize));
        (unsafe { MapClass::Alloc_Cells(this) });
        (unsafe {
            VectorClass_TriggerClass_ptr_::Resize(
                &raw mut (*CellTriggers_get_mut()),
                ((64) * (64)),
            )
        });
    }
pub unsafe fn Init_Clear(this: *mut Self) {
        (unsafe { GScreenClass::Init_Clear(this as *mut GScreenClass) });
        (unsafe { MapClass::Init_Cells(this) });
        (*this).TiberiumScan = 0_i16;
        (*this).IsForwardScan = (true as u32);
        (*this).TiberiumGrowthCount = 0;
        (*this).TiberiumSpreadCount = 0;
    }
pub unsafe fn Alloc_Cells(this: *mut Self) {
        (*this).Vector = std::ptr::null_mut();
        (*this).VectorMax = 0;
        (*this).IsAllocated = 0;
        (unsafe {
            let _count: i32 = (*this).Size;
            VectorClass_CellClass_::Resize((this as *mut VectorClass_CellClass_), _count)
        });
    }
pub unsafe fn Free_Cells(this: *mut Self) {
        (unsafe { VectorClass_CellClass_::Clear((this as *mut VectorClass_CellClass_)) });
    }
pub unsafe fn Init_Cells(this: *mut Self) {
        (*this).TotalValue = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((64) * (64))) {
                'for_body: {
                    (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(
                            (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                            index,
                        )
                    })) = {
                        let mut __v: CellClass = std::mem::zeroed();
                        CellClass::construct(&raw mut __v);
                        __v
                    };
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Map_Dimensions(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).MapCellX = x;
        (*this).MapCellY = y;
        (*this).MapCellWidth = w;
        (*this).MapCellHeight = h;
    }
pub unsafe fn Sight_From(
        this: *mut Self,
        mut house: *mut HouseClass,
        mut cell: i16,
        mut sightrange: i32,
        mut incremental: bool,
    ) {
        let mut xx: i32 = 0_i32;
        let mut ptr: *const i32 = std::ptr::null();
        let mut count: i32 = 0_i32;
        if (((house).is_null()) || (((*house).IsHuman as i32) == (false as i32)))
            && (!(*ShareAllyVisibility_get_mut()))
        {
            return;
        }
        if !(unsafe { MapClass::In_Radar((this).cast_const(), cell) }) {
            return;
        }
        if (!(sightrange != 0)) || ((sightrange) > (10)) {
            return;
        }
        xx = (unsafe { Cell_X_11(cell) });
        count =
            (*RadiusCount_49_get_mut())[(sightrange) as usize];
        ptr = (&(*RadiusOffset_50_get_mut())[(0) as usize]
            as *const i32);
        if incremental {
            if ((sightrange) > (1)) {
                ptr = (ptr).wrapping_add(
                    (*RadiusCount_49_get_mut())
                        [((sightrange) - (2)) as usize] as usize,
                );
                count -= (*RadiusCount_49_get_mut())
                    [((sightrange) - (2)) as usize];
            }
        }
        'loop_: while (count.postfix_dec() != 0) {
            let mut newcell: i16 = 0_i16;
            let mut xdiff: i32 = 0_i32;
            newcell = (((cell as i32) + (*ptr.postfix_inc())) as i16);
            if ((newcell as u32) >= (((64) * (64)) as u32)) {
                continue 'loop_;
            }
            xdiff = ((unsafe { Cell_X_11(newcell) }) - (xx));
            xdiff = (if ((xdiff) < (0)) { -(xdiff) } else { (xdiff) });
            if ((xdiff) > (sightrange)) {
                continue 'loop_;
            }
            if ((unsafe { Distance_21(newcell, cell) }) > (sightrange)) {
                continue 'loop_;
            }
            (unsafe {
                DisplayClass::Map_Cell(
                    (&raw mut (*Map_get_mut()) as *mut DisplayClass),
                    newcell,
                    house,
                    true,
                    true,
                )
            });
        }
    }
pub unsafe fn Cell_Distance(this: *mut Self, mut cell1: i16, mut cell2: i16) -> i32 {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        x = ((unsafe { Cell_X_11(cell1) }) - (unsafe { Cell_X_11(cell2) }));
        y = ((unsafe { Cell_Y_12(cell1) }) - (unsafe { Cell_Y_12(cell2) }));
        if ((x) < (0)) {
            x = -x;
        }
        if ((y) < (0)) {
            y = -y;
        }
        if ((x) > (y)) {
            return ((x) + ((y) >> (1)));
        }
        return ((y) + ((x) >> (1)));
    }
pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if (((cell as i32) & (61440)) != 0) {
            return (false);
        }
        return (((((unsafe { Cell_X_11(cell) }) - ((*this).MapCellX)) as u32)
            < ((*this).MapCellWidth as u32))
            && ((((unsafe { Cell_Y_12(cell) }) - ((*this).MapCellY)) as u32)
                < ((*this).MapCellHeight as u32)));
    }
pub unsafe fn Place_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Occupy_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Occupy_Down(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Recalc_Attributes(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
        list = (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Down(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
pub unsafe fn Pick_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Occupy_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Occupy_Up(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Recalc_Attributes(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
        list = (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Up(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Down(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut object: *mut ObjectClass) {
        if !(!(object).is_null()) {
            return;
        }
        let mut list: *const i16 =
            (unsafe { ObjectClass::Overlap_List(&raw const (*(object).cast_const())) });
        'loop_: while (((*list) as i32) != (32767)) {
            let mut newcell: i16 = (((cell as i32) + ((*list.postfix_inc()) as i32)) as i16);
            if ((newcell as u32) < (((64) * (64)) as u32)) {
                (unsafe {
                    CellClass::Overlap_Up(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                        object,
                    )
                });
                (unsafe {
                    CellClass::Redraw_Objects(
                        &raw mut (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (newcell as i32),
                            )
                        })),
                    )
                });
            }
        }
    }
pub unsafe fn Overpass(this: *mut Self) -> i32 {
        let mut value: i32 = 0;
        {
            let mut y: i32 = 0;
            'loop_: while ((y) < (((*this).MapCellHeight) - (1))) {
                'for_body: {
                    {
                        let mut x: i32 = 0;
                        'loop__2: while ((x) < ((*this).MapCellWidth)) {
                            'for_body_2: {
                                value += (unsafe {
                                    CellClass::Tiberium_Adjust(
                                        &raw mut (*(unsafe {
                                            let _index: i32 = (((((*this).MapCellY) + (y)) * (64))
                                                + (((*this).MapCellX) + (x)));
                                            VectorClass_CellClass_::operator_index_6(
                                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                                _index,
                                            )
                                        })),
                                        true,
                                    )
                                });
                            }
                            x.postfix_inc();
                        }
                    }
                }
                y.postfix_inc();
            }
        }
        return (value);
    }
pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *const c_char,
        mut crc: *mut u32,
    ) -> bool {
        let mut file: CCFileClass = std::mem::zeroed();
        let mut fname: [c_char; 17] = [(0 as c_char); 17];
        let mut i: i32 = 0_i32;
        let mut map: *mut c_char = std::ptr::null_mut();
        let mut rawmap: *mut c_void = std::ptr::null_mut();
        let mut shape: *const c_void = std::ptr::null();
        (unsafe {
            cnc_sprintf(
                fname.as_mut_ptr(),
                c"%s.BIN".as_ptr(),
                Box::new([CrtArg::Str(root)]),
            )
        });
        (unsafe { CCFileClass::Set_Name(&raw mut file, (fname.as_mut_ptr()).cast_const()) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            return (false);
        }
        (unsafe { CCFileClass::Open(&raw mut file, FileMode_READ) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(
                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                0,
            )
        })) as *mut CellClass);
        i = 0;
        'loop_: while ((i) < ((64) * (64))) {
            'for_body: {
                let mut temp: anon_55 = <anon_55>::default();
                if (((unsafe {
                    let _buffer: *mut c_void =
                        ((&mut temp as *mut anon_55) as *mut c_void);
                    let _size: i32 = (::std::mem::size_of::<anon_55>() as i32);
                    CCFileClass::Read(&raw mut file, _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<anon_55>()))
                {
                    break 'loop_;
                }
                if ((temp.TType as i32) == (((255) as TemplateType) as i32)) {
                    temp.TType = TemplateType_TEMPLATE_NONE;
                }
                if ((temp.TType as i32) != (TemplateType_TEMPLATE_CLEAR1 as i32))
                    && ((temp.TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    let mut ttype: *const TemplateTypeClass =
                        (unsafe { TemplateTypeClass::As_Reference(temp.TType) });
                    shape = (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*ttype)) });
                    if !(shape).is_null() {
                        rawmap = ((unsafe { Get_Icon_Set_Map(shape) }) as *mut c_void);
                        if !(rawmap).is_null() {
                            map = (rawmap as *mut c_char);
                            if ((temp.TIcon as i32) >= (((*ttype).Width) * ((*ttype).Height)))
                                || (((*map.offset((temp.TIcon) as isize)) as i32) == (-1_i32))
                            {
                                temp.TIcon = 0_u8;
                                temp.TType = TemplateType_TEMPLATE_NONE;
                            }
                        }
                    }
                }
                (*cellptr).TType = temp.TType;
                (*cellptr).TIcon = temp.TIcon;
                (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                (unsafe { Add_CRC(crc, ((*cellptr).TType as u32)) });
                (unsafe { Add_CRC(crc, ((*cellptr).TIcon as u32)) });
                cellptr.postfix_inc();
            }
            i.postfix_inc();
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        return ((i) == ((64) * (64)));
    }
pub unsafe fn Read_Binary_File(
        this: *mut Self,
        mut fname: *const c_char,
        mut crc: *mut u32,
    ) -> bool {
        let mut file: CCFileClass = std::mem::zeroed();
        let mut i: i32 = 0_i32;
        let mut map: *mut c_char = std::ptr::null_mut();
        let mut rawmap: *mut c_void = std::ptr::null_mut();
        let mut shape: *const c_void = std::ptr::null();
        (unsafe { CCFileClass::Set_Name(&raw mut file, fname) });
        if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
            return (false);
        }
        (unsafe { CCFileClass::Open(&raw mut file, FileMode_READ) });
        let mut cellptr: *mut CellClass = (&mut (*(unsafe {
            VectorClass_CellClass_::operator_index_6(
                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                0,
            )
        })) as *mut CellClass);
        i = 0;
        'loop_: while ((i) < ((64) * (64))) {
            'for_body: {
                let mut temp: anon_58 = <anon_58>::default();
                if (((unsafe {
                    let _buffer: *mut c_void =
                        ((&mut temp as *mut anon_58) as *mut c_void);
                    let _size: i32 = (::std::mem::size_of::<anon_58>() as i32);
                    CCFileClass::Read(&raw mut file, _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<anon_58>()))
                {
                    break 'loop_;
                }
                if ((temp.TType as i32) == (((255) as TemplateType) as i32)) {
                    temp.TType = TemplateType_TEMPLATE_NONE;
                }
                if ((temp.TType as i32) != (TemplateType_TEMPLATE_CLEAR1 as i32))
                    && ((temp.TType as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    shape = (unsafe {
                        TemplateTypeClass::Get_Image_Data(
                            &raw const (*(unsafe { TemplateTypeClass::As_Reference(temp.TType) })),
                        )
                    });
                    if !(shape).is_null() {
                        rawmap = ((unsafe { Get_Icon_Set_Map(shape) }) as *mut c_void);
                        if !(rawmap).is_null() {
                            map = (rawmap as *mut c_char);
                            if (((*map.offset((temp.TIcon) as isize)) as i32) == (-1_i32)) {
                                temp.TIcon = 0_u8;
                                temp.TType = TemplateType_TEMPLATE_NONE;
                            }
                        }
                    }
                }
                (*cellptr).TType = temp.TType;
                (*cellptr).TIcon = temp.TIcon;
                (unsafe { CellClass::Recalc_Attributes(&raw mut (*cellptr)) });
                (unsafe { Add_CRC(crc, ((*cellptr).TType as u32)) });
                (unsafe { Add_CRC(crc, ((*cellptr).TIcon as u32)) });
                cellptr.postfix_inc();
            }
            i.postfix_inc();
        }
        (unsafe { CCFileClass::Close(&raw mut file) });
        return ((i) == ((64) * (64)));
    }
pub unsafe fn Write_Binary(this: *mut Self, mut root: *const c_char) -> bool {
        let mut file: *mut CCFileClass = std::ptr::null_mut();
        let mut fname: [c_char; 17] = [(0 as c_char); 17];
        let mut i: i32 = 0_i32;
        (unsafe {
            cnc_sprintf(
                fname.as_mut_ptr(),
                c"%s.BIN".as_ptr(),
                Box::new([CrtArg::Str(root)]),
            )
        });
        file = {
            let mut __p: *mut CCFileClass = Box::leak(Box::new(std::mem::zeroed()));
            CCFileClass::construct_1(__p, (fname.as_mut_ptr()).cast_const());
            __p
        };
        (unsafe { CCFileClass::Open(&raw mut (*file), FileMode_WRITE) });
        i = 0;
        'loop_: while ((i) < ((64) * (64))) {
            'for_body: {
                if (((unsafe {
                    CCFileClass::Write(
                        &raw mut (*file),
                        ((&mut ((*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                i,
                            )
                        }))
                        .TType) as *mut TemplateType)
                            as *const c_void),
                        (::std::mem::size_of::<TemplateType>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<TemplateType>()))
                {
                    (unsafe { CCFileClass::Close(&raw mut (*file)) });
                    {
                        let mut __p = file;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return (false);
                }
                if (((unsafe {
                    CCFileClass::Write(
                        &raw mut (*file),
                        ((&mut ((*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                i,
                            )
                        }))
                        .TIcon) as *mut u8) as *const c_void),
                        (::std::mem::size_of::<u8>() as i32),
                    )
                }) as usize)
                    != (::std::mem::size_of::<u8>()))
                {
                    (unsafe { CCFileClass::Close(&raw mut (*file)) });
                    {
                        let mut __p = file;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return (false);
                }
            }
            i.postfix_inc();
        }
        (unsafe { CCFileClass::Close(&raw mut (*file)) });
        {
            let mut __p = file;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (true);
    }
pub unsafe fn Logic(this: *mut Self) {
        if *Debug_Force_Crash_get_mut() {
            unreachable!()
        }
        if (!((*Special_get_mut()).IsTGrowth))
            && (!((*Special_get_mut()).IsTSpread))
        {
            return;
        }
        let mut subcount: i32 = 30;
        let mut index: i32 = 0_i32;
        index = ((*this).TiberiumScan as i32);
        'loop_: while ((index) < ((64) * (64))) {
            'for_body: {
                let mut cell: i16 = (index as i16);
                if !((*this).IsForwardScan != 0) {
                    cell = (((((64) * (64)) - (1)) - (index)) as i16);
                }
                let mut ptr: *mut CellClass = (&mut (*(unsafe {
                    VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), (cell as i32))
                })) as *mut CellClass);
                if (((*Special_get_mut()).IsTGrowth)
                    && (((unsafe { CellClass::Land_Type(&raw const (*(ptr).cast_const())) })
                        as i32)
                        == (LandType_LAND_TIBERIUM as i32)))
                    && (((*ptr).OverlayData as i32) < (11))
                {
                    if (((*this).TiberiumGrowthCount as usize)
                        < ((::std::mem::size_of::<[i16; 50]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                    {
                        (*this).TiberiumGrowth
                            [((*this).TiberiumGrowthCount.postfix_inc()) as usize] = cell;
                    } else {
                        (*this).TiberiumGrowth[(unsafe {
                            Random_Pick(0, (((*this).TiberiumGrowthCount) - (1)))
                        }) as usize] = cell;
                    }
                }
                let mut terrain: *mut TerrainClass =
                    (unsafe { CellClass::Cell_Terrain(&raw const (*(ptr).cast_const())) });
                if (((*Special_get_mut()).IsTSpread)
                    && ((((unsafe { CellClass::Land_Type(&raw const (*(ptr).cast_const())) })
                        as i32)
                        == (LandType_LAND_TIBERIUM as i32))
                        && (((*ptr).OverlayData as i32) > (6))))
                    || ((!(terrain).is_null()) && ((*(*terrain).Class).IsTiberiumSpawn))
                {
                    let mut tries: i32 = 1;
                    if !(terrain).is_null() {
                        tries = 3;
                    }
                    {
                        let mut i: i32 = 0;
                        'loop__3: while ((i) < (tries)) {
                            'for_body_3: {
                                if (((*this).TiberiumSpreadCount as usize)
                                    < ((::std::mem::size_of::<[i16; 50]>() as usize)
                                        .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                {
                                    (*this).TiberiumSpread
                                        [((*this).TiberiumSpreadCount.postfix_inc()) as usize] =
                                        cell;
                                } else {
                                    (*this).TiberiumSpread[(unsafe {
                                        Random_Pick(0, (((*this).TiberiumSpreadCount) - (1)))
                                    })
                                        as usize] = cell;
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                }
                subcount.postfix_dec();
                if !(subcount != 0) {
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        (*this).TiberiumScan = (index as i16);
        if (((*this).TiberiumScan as i32) >= ((64) * (64))) {
            let mut tries: i32 = 1;
            if ((*Special_get_mut()).IsTFast)
                || (((*GameToPlay_get_mut()) as i32)
                    != (GameType_GAME_NORMAL as i32))
            {
                tries = 2;
            }
            if (((*GameToPlay_get_mut()) as i32)
                == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
            {
                if ((*MPlayerTiberium_get_mut()) > (1)) {
                    tries +=
                        (((*MPlayerTiberium_get_mut())
                            - (1))
                            << (1));
                }
            }
            (*this).TiberiumScan = 0_i16;
            (*this).IsForwardScan = ((((*this).IsForwardScan as i32) == (false as i32)) as u32);
            if ((*this).TiberiumGrowthCount != 0) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (tries)) {
                        'for_body: {
                            let mut pick: i32 = (unsafe {
                                Random_Pick(0, (((*this).TiberiumGrowthCount) - (1)))
                            });
                            let mut cell: i16 = (*this).TiberiumGrowth[(pick) as usize];
                            let mut newcell: *mut CellClass = (&mut (*(unsafe {
                                VectorClass_CellClass_::operator_index_6(
                                    (&raw mut (*this) as *mut VectorClass_CellClass_),
                                    (cell as i32),
                                )
                            }))
                                as *mut CellClass);
                            if (((unsafe {
                                CellClass::Land_Type(&raw const (*(newcell).cast_const()))
                            }) as i32)
                                == (LandType_LAND_TIBERIUM as i32))
                                && (((*newcell).OverlayData as i32) < ((12) - (1)))
                            {
                                (*newcell).OverlayData.postfix_inc();
                            }
                            (*this).TiberiumGrowth[(pick) as usize] = (*this).TiberiumGrowth
                                [(((*this).TiberiumGrowthCount) - (1)) as usize];
                            (*this).TiberiumGrowthCount.postfix_dec();
                            if (((*this).TiberiumGrowthCount) <= (0)) {
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
            (*this).TiberiumGrowthCount = 0;
            if ((*this).TiberiumSpreadCount != 0) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (tries)) {
                        'for_body: {
                            let mut pick: i32 = (unsafe {
                                Random_Pick(0, (((*this).TiberiumSpreadCount) - (1)))
                            });
                            let mut cell: i16 = (*this).TiberiumSpread[(pick) as usize];
                            if (unsafe {
                                MapClass::In_Radar(
                                    (&raw const (*Map_get_mut()) as *const MapClass),
                                    cell,
                                )
                            }) {
                                let mut offset: i32 = (unsafe {
                                    Random_Pick(
                                        (*FACING_N_0_get_mut()),
                                        (*FACING_NW_7_get_mut()),
                                    )
                                });
                                {
                                    let mut index: i32 = (*FACING_N_0_get_mut());
                                    'loop__4: while ((index)
                                        < (*FACING_COUNT_8_get_mut()))
                                    {
                                        'for_body_4: {
                                            let mut newcell: *mut CellClass = (unsafe {
                                                CellClass::Adjacent_Cell(
                                                    &raw const (*(unsafe {
                                                        VectorClass_CellClass_::operator_index_6(
                                                            (&raw mut (*this) as *mut VectorClass_CellClass_),
                                                            (cell as i32),
                                                        )
                                                    })),
                                                    ((index) + (offset)),
                                                )
                                            });
                                            if (((!(newcell).is_null())
                                                && ((unsafe {
                                                    CellClass::Cell_Object(
                                                        &raw const (*(newcell).cast_const()),
                                                    )
                                                })
                                                .is_null()))
                                                && (((unsafe {
                                                    CellClass::Land_Type(
                                                        &raw const (*(newcell).cast_const()),
                                                    )
                                                })
                                                    as i32)
                                                    == (LandType_LAND_CLEAR as i32)))
                                                && (((*newcell).Overlay as i32)
                                                    == (OverlayType_OVERLAY_NONE as i32))
                                            {
                                                let mut found: bool = false;
                                                'switch: {
                                                    match { ((*newcell).TType as i32) } {
                                                        __v if __v
                                                            == (TemplateType_TEMPLATE_BRIDGE1
                                                                as i32)
                                                            || __v
                                                                == (TemplateType_TEMPLATE_BRIDGE2
                                                                    as i32)
                                                            || __v
                                                                == (TemplateType_TEMPLATE_BRIDGE3
                                                                    as i32)
                                                            || __v
                                                                == (TemplateType_TEMPLATE_BRIDGE4
                                                                    as i32) =>
                                                        {
                                                            break 'switch;
                                                        }
                                                        _ => {
                                                            found = true;
                                                            {
                                                                let mut __p: *mut OverlayClass =
                                                                    Box::leak(Box::new(
                                                                        std::mem::zeroed(),
                                                                    ));
                                                                OverlayClass::construct(
                                                                    __p,
                                                                    (unsafe {
                                                                        Random_Pick ( ( OverlayType_OVERLAY_TIBERIUM1 as i32 ) , ( OverlayType_OVERLAY_TIBERIUM12 as i32 ) , )
                                                                    }),
                                                                    (unsafe {
                                                                        CellClass::Cell_Number(
                                                                            &raw const (*(newcell)
                                                                                .cast_const()),
                                                                        )
                                                                    }),
                                                                );
                                                                __p
                                                            };
                                                            (*newcell).OverlayData = 1_u8;
                                                            break 'switch;
                                                        }
                                                    }
                                                };
                                                if found {
                                                    break 'loop__4;
                                                }
                                            }
                                        }
                                        index.postfix_inc();
                                    }
                                }
                            }
                            (*this).TiberiumSpread[(pick) as usize] = (*this).TiberiumSpread
                                [(((*this).TiberiumSpreadCount) - (1)) as usize];
                            (*this).TiberiumSpreadCount.postfix_dec();
                            if (((*this).TiberiumSpreadCount) <= (0)) {
                                break 'loop_;
                            }
                        }
                        i.postfix_inc();
                    }
                }
            }
            (*this).TiberiumSpreadCount = 0;
        }
    }
pub unsafe fn Cell_Region(this: *mut Self, mut cell: i16) -> i32 {
        return ((((unsafe { Cell_X_11(cell) }) / (4)) + (1))
            + ((((unsafe { Cell_Y_12(cell) }) / (4)) + (1))
                * ((((64) + ((4) - (1))) / (4)) + (2))));
    }
pub unsafe fn Cell_Threat(this: *mut Self, mut cell: i16, mut house: HousesType) -> i32 {
        let mut threat: i32 = (unsafe {
            HouseRegion::Threat_Value(
                &raw const (*(unsafe { HouseClass::As_Pointer(house) })).Regions[(unsafe {
                    let _cell: i16 = (unsafe {
                        CellClass::Cell_Number(
                            &raw const (*(unsafe {
                                VectorClass_CellClass_::operator_index_6(
                                    (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                    (cell as i32),
                                )
                            })),
                        )
                    });
                    MapClass::Cell_Region(
                        (&raw mut (*Map_get_mut()) as *mut MapClass),
                        _cell,
                    )
                })
                    as usize],
            )
        });
        if (!(threat != 0))
            && (unsafe {
                CellClass::Is_Visible_20(
                    &raw const (*(unsafe {
                        VectorClass_CellClass_::operator_index_6(
                            (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                            (cell as i32),
                        )
                    })),
                    house,
                )
            })
        {
            threat = 1;
        }
        return (threat);
    }
pub unsafe fn Place_Random_Crate(this: *mut Self) -> bool {
        let mut old: i32 = (*ScenarioInit_get_mut());
        (*ScenarioInit_get_mut()) = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (100)) {
                'for_body: {
                    let mut x: i32 = (unsafe { Random_Pick(0, (((*this).MapCellWidth) - (1))) });
                    let mut y: i32 =
                        (unsafe { Random_Pick(0, (((*this).MapCellHeight) - (1))) });
                    let mut cell: i16 = (unsafe {
                        let _x: i32 = (((*this).MapCellX) + (x));
                        let _y: i32 = (((*this).MapCellY) + (y));
                        XY_Cell_13(_x, _y)
                    });
                    let mut ptr: *mut CellClass = (&mut (*(unsafe {
                        VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), (cell as i32))
                    })) as *mut CellClass);
                    if (unsafe { CellClass::Is_Generally_Clear(&raw const (*(ptr).cast_const())) })
                        && (((*ptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32))
                    {
                        (*ptr).Overlay = OverlayType_OVERLAY_WOOD_CRATE;
                        (*ptr).OverlayData = 0_u8;
                        (unsafe { CellClass::Redraw_Objects(&raw mut (*ptr)) });
                        (*ScenarioInit_get_mut()) = old;
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        (*ScenarioInit_get_mut()) = old;
        return (false);
    }
pub unsafe fn Validate(this: *mut Self) -> i32 {
        let mut cell: i16 = 0_i16;
        let mut ttype: TemplateType = 0_u8;
        let mut ticon: u8 = 0_u8;
        let mut overlay: OverlayType = (0 as c_char);
        let mut smudge: SmudgeType = (0 as c_char);
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut land: LandType = (0 as c_char);
        let mut i: i32 = 0_i32;
        (*BlubCell_53_get_mut()) =
            (&mut (*(unsafe { VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), 797) }))
                as *mut CellClass);
        if !((*(*BlubCell_53_get_mut())).Overlapper
            [(1) as usize])
            .is_null()
        {
            obj = (*(*BlubCell_53_get_mut())).Overlapper
                [(1) as usize];
            if !(obj).is_null() {
                if (*obj).IsInLimbo {
                    obj = obj;
                }
            }
        }
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                ttype = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), (cell as i32))
                }))
                .TType;
                ticon = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), (cell as i32))
                }))
                .TIcon;
                if ((ttype as i32) >= (TemplateType_TEMPLATE_COUNT as i32))
                    && ((ttype as i32) != (TemplateType_TEMPLATE_NONE as i32))
                {
                    return ((false) as i32);
                }
                overlay = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), (cell as i32))
                }))
                .Overlay;
                if ((overlay as i32) < (OverlayType_OVERLAY_NONE as i32))
                    || ((overlay as i32) >= (OverlayType_OVERLAY_COUNT as i32))
                {
                    return ((false) as i32);
                }
                smudge = (*(unsafe {
                    VectorClass_CellClass_::operator_index_6((&raw mut (*this) as *mut VectorClass_CellClass_), (cell as i32))
                }))
                .Smudge;
                if ((smudge as i32) < (SmudgeType_SMUDGE_NONE as i32))
                    || ((smudge as i32) >= (SmudgeType_SMUDGE_COUNT as i32))
                {
                    return ((false) as i32);
                }
                land = (unsafe {
                    CellClass::Land_Type(
                        &raw const (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (cell as i32),
                            )
                        })),
                    )
                });
                if ((land as i32) < (LandType_LAND_CLEAR as i32))
                    || ((land as i32) >= (LandType_LAND_COUNT as i32))
                {
                    return ((false) as i32);
                }
                obj = (unsafe {
                    CellClass::Cell_Occupier(
                        &raw const (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (cell as i32),
                            )
                        })),
                    )
                });
                if !(obj).is_null() {
                    let mut target: u16 =
                        (unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) });
                    if !((*obj).IsActive) {
                        return (false as i32);
                    }
                    if (*obj).IsInLimbo {
                        return (false as i32);
                    }
                    if (((unsafe { Coord_Cell_17((*obj).Coord) }) as u32) > (4095_u32)) {
                        return ((false) as i32);
                    }
                }
                i = 0;
                'loop__5: while ((i) < (3)) {
                    'for_body_5: {
                        obj = (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (cell as i32),
                            )
                        }))
                        .Overlapper[(i) as usize];
                        if !(obj).is_null() {
                            let mut target: u16 = (unsafe {
                                ObjectClass::As_Target(&raw const (*(obj).cast_const()))
                            });
                            if !((*obj).IsActive) {
                                return (false as i32);
                            }
                            if (*obj).IsInLimbo {
                                return (false as i32);
                            }
                            if (((unsafe { Coord_Cell_17((*obj).Coord) }) as u32) > (4095_u32)) {
                                return ((false) as i32);
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            cell.postfix_inc();
        }
        return ((true) as i32);
    }
pub unsafe fn Clean(this: *mut Self) {
        let mut cell: i16 = 0_i16;
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut debug_message: [c_char; 256] = [(0 as c_char); 256];
        let mut active_fail: bool = false;
        let mut limbo_fail: bool = false;
        let mut type_text: *const c_char = std::ptr::null();
        let mut ini_name: *const c_char = std::ptr::null();
        let mut abstract_object: AbstractClass = std::mem::zeroed();
        let mut abstract_vtable: u32 = abstract_object.VtableWord;
        cell = 0_i16;
        'loop_: while ((cell as i32) < ((64) * (64))) {
            'for_body: {
                (unsafe {
                    CellClass::Cell_Occupier(
                        &raw const (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (cell as i32),
                            )
                        })),
                    )
                });
                i = 0;
                'loop__6: while ((i) < (3)) {
                    'for_body_6: {
                        obj = (*(unsafe {
                            VectorClass_CellClass_::operator_index_6(
                                (&raw mut (*this) as *mut VectorClass_CellClass_),
                                (cell as i32),
                            )
                        }))
                        .Overlapper[(i) as usize];
                        if !(obj).is_null() {
                            if !((*obj).IsActive) {
                                (*(unsafe {
                                    VectorClass_CellClass_::operator_index_6(
                                        (&raw mut (*this) as *mut VectorClass_CellClass_),
                                        (cell as i32),
                                    )
                                }))
                                .Overlapper[(i) as usize] = std::ptr::null_mut();
                                active_fail = true;
                            }
                            if (!(active_fail)) && ((*obj).IsInLimbo) {
                                (*(unsafe {
                                    VectorClass_CellClass_::operator_index_6(
                                        (&raw mut (*this) as *mut VectorClass_CellClass_),
                                        (cell as i32),
                                    )
                                }))
                                .Overlapper[(i) as usize] = std::ptr::null_mut();
                                limbo_fail = true;
                            }
                            if (active_fail) || (limbo_fail) {
                                if ((abstract_vtable) == (*(obj as *mut u32))) {
                                    type_text = c"Abstract".as_ptr();
                                    ini_name = c"UNKNOWN".as_ptr();
                                } else {
                                    let mut type_: RTTIType = (unsafe {
                                        ObjectClass::What_Am_I(&raw const (*(obj).cast_const()))
                                    });
                                    'switch: {
                                        match { (type_ as i32) } {
                                            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                                type_text = c"Infantry".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                                                type_text = c"Unit".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                                                type_text = c"Aircraft".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                type_text = c"Building".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                                                type_text = c"Bullet".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                                                type_text = c"Anim".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                                                type_text = c"Smudge".as_ptr();
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                                                type_text = c"Terrain".as_ptr();
                                                break 'switch;
                                            }
                                            _ => {
                                                type_text = c"Unknown".as_ptr();
                                                break 'switch;
                                            }
                                        }
                                    };
                                    ini_name = (*(unsafe {
                                        ObjectClass::Class_Of(&raw const (*(obj).cast_const()))
                                    }))
                                    .IniName
                                    .as_ptr();
                                }
                                (unsafe {
                                    let _dest: *mut c_char = debug_message.as_mut_ptr();
                                    let _size: usize =
                                        (::std::mem::size_of::<[c_char; 256]>() as usize)
                                            .wrapping_sub(1_usize);
                                    cnc_sprintf(_dest,
                                        c"Cleaned %s overlapper in cell %08X. Type=%s, IniName=%s"
                                            .as_ptr(),
                                        Box::new([
                                            CrtArg::Str(if active_fail { c"inactive".as_ptr() } else { c"limbo".as_ptr() }),
                                            (cell as i32).into(),
                                            CrtArg::Str(type_text),
                                            CrtArg::Str(ini_name),
                                        ]),
                                    )
                                });
                                (unsafe {
                                    GlyphX_Debug_Print((debug_message.as_mut_ptr()).cast_const())
                                });
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            cell.postfix_inc();
        }
    }
pub unsafe fn Close_Object(this: *const Self, mut coord: u32) -> *mut ObjectClass {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut distance: i32 = 0;
        let mut cell: i16 = (unsafe { Coord_Cell_17(coord) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[i32; 9]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i32>() as usize))))
            {
                'for_body: {
                    let mut newcell: i16 = (((cell as i32)
                        + ((*_offsets_62_get_mut())
                            [(index) as usize]))
                        as i16);
                    if (unsafe { MapClass::In_Radar(this, newcell) }) {
                        let mut o: *mut ObjectClass = (unsafe {
                            CellClass::Cell_Occupier(
                                &raw const (*(unsafe {
                                    VectorClass_CellClass_::operator_index_7(
                                        (&raw const (*this) as *const VectorClass_CellClass_),
                                        (newcell as i32),
                                    )
                                })),
                            )
                        });
                        'loop__7: while !(o).is_null() {
                            if (!(unsafe {
                                ObjectClass::Is_Techno(&raw const (*(o).cast_const()))
                            })) || (!(unsafe {
                                TechnoClass::Is_Cloaked(
                                    &raw const (*(o as *mut TechnoClass).cast_const()),
                                    (*PlayerPtr_get_mut()),
                                )
                            })) {
                                let mut d: i32 = -1_i32;
                                if (((unsafe {
                                    ObjectClass::What_Am_I(&raw const (*(o).cast_const()))
                                }) as i32)
                                    == (RTTIType_RTTI_BUILDING as i32))
                                {
                                    d = (unsafe {
                                        Distance_20(coord, (unsafe { Cell_Coord_18(newcell) }))
                                    });
                                    if ((d) > (192)) {
                                        d = -1_i32;
                                    }
                                } else {
                                    d = (unsafe {
                                        Distance_20(
                                            coord,
                                            (unsafe {
                                                ObjectClass::Center_Coord(
                                                    &raw const (*(o).cast_const()),
                                                )
                                            }),
                                        )
                                    });
                                }
                                if ((d) >= (0)) && ((!(!(object).is_null())) || ((d) < (distance)))
                                {
                                    distance = d;
                                    object = o;
                                }
                            }
                            o = (*o).Next;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AircraftList::Count(
                        &raw const (*Aircraft_get_mut()),
                    )
                }))
            {
                'for_body: {
                    let mut aircraft: *mut AircraftClass = (unsafe {
                        AircraftList::Ptr(
                            &raw const (*Aircraft_get_mut()),
                            index,
                        )
                    });
                    if (((unsafe { ObjectClass::In_Which_Layer((&raw const (*aircraft) as *const ObjectClass)) }) as i32)
                        != (LayerType_LAYER_GROUND as i32))
                    {
                        if !(unsafe {
                            TechnoClass::Is_Cloaked(
                                (&raw const (*aircraft) as *const TechnoClass),
                                (*PlayerPtr_get_mut()),
                            )
                        }) {
                            let mut d: i32 = (unsafe {
                                Distance_20(
                                    coord,
                                    (unsafe {
                                        let _c1: u32 = (unsafe {
                                            ObjectClass::Center_Coord((&raw const (*aircraft) as *const ObjectClass))
                                        });
                                        let _c2: u32 = (unsafe {
                                            XY_Coord_14(
                                                0_u16,
                                                (-(unsafe {
                                                    Pixel_To_Lepton_10((*aircraft).Altitude)
                                                })
                                                    as u16),
                                            )
                                        });
                                        Coord_Add_19(_c1, _c2)
                                    }),
                                )
                            });
                            if ((d) >= (0)) && ((!(!(object).is_null())) || ((d) < (distance))) {
                                distance = d;
                                object = aircraft as *mut ObjectClass;
                            }
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if (!(object).is_null()) && ((distance) > (192)) {
            object = std::ptr::null_mut();
        }
        return (object);
    }
pub unsafe fn Nearby_Location(this: *const Self, mut cell: i16) -> i16 {
        let mut topten: [i16; 10] = [0_i16; 10];
        let mut count: i32 = 0;
        let mut xx: i32 = (unsafe { Cell_X_11(cell) });
        let mut yy: i32 = (unsafe { Cell_Y_12(cell) });
        let mut left: i32 = (*this).MapCellX;
        let mut right: i32 = ((((*this).MapCellX) + ((*this).MapCellWidth)) - (1));
        let mut top: i32 = (*this).MapCellY;
        let mut bottom: i32 = ((((*this).MapCellY) + ((*this).MapCellHeight)) - (1));
        {
            let mut radius: i32 = 0;
            'loop_: while ((radius) < (64)) {
                'for_body: {
                    let mut newcell: i16 = 0_i16;
                    let mut cellptr: *const CellClass = std::ptr::null();
                    {
                        let mut x: i32 = ((xx) - (radius));
                        'loop__8: while ((x) <= ((xx) + (radius))) {
                            'for_body_7: {
                                if ((x) >= (left)) && ((x) <= (right)) {
                                    let mut y: i32 = ((yy) - (radius));
                                    if ((y) >= (top)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__8;
                                    }
                                    y = ((yy) + (radius));
                                    if ((y) <= (bottom)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__8;
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                    if ((count as usize)
                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                    {
                        break 'loop_;
                    }
                    {
                        let mut y: i32 = ((yy) - (radius));
                        'loop__9: while ((y) <= ((yy) + (radius))) {
                            'for_body_8: {
                                if ((y) >= (top)) && ((y) <= (bottom)) {
                                    let mut x: i32 = ((xx) - (radius));
                                    if ((x) >= (left)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__9;
                                    }
                                    x = ((xx) + (radius));
                                    if ((x) <= (right)) {
                                        newcell = (unsafe { XY_Cell_13(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            VectorClass_CellClass_::operator_index_6(
                                                (&raw mut (*Map_get_mut()) as *mut VectorClass_CellClass_),
                                                (newcell as i32),
                                            )
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if (unsafe {
                                            MapClass::In_Radar(
                                                (&raw const (*Map_get_mut()) as *const MapClass),
                                                newcell,
                                            )
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move_26(
                                                &raw const (*cellptr),
                                                false,
                                                false,
                                            )
                                        }) {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count as usize)
                                        == ((::std::mem::size_of::<[i16; 10]>() as usize)
                                            .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                    {
                                        break 'loop__9;
                                    }
                                }
                            }
                            y.postfix_inc();
                        }
                    }
                    if ((count) > (0)) {
                        break 'loop_;
                    }
                }
                radius.postfix_inc();
            }
        }
        if ((count) > (0)) {
            return (topten
                [(((*Frame_get_mut()) as i32) % (count)) as usize]);
        }
        return ((0) as i16);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                Vector: std::ptr::null_mut(),
                VectorMax: 0,
                IsAllocated: 0,
                MapCellX: 0_i32,
                MapCellY: 0_i32,
                MapCellWidth: 0_i32,
                MapCellHeight: 0_i32,
                TotalValue: 0_i32,
                XSize: 0_i32,
                YSize: 0_i32,
                Size: 0_i32,
                TiberiumGrowth: [0_i16; 50],
                TiberiumGrowthCount: 0_i32,
                TiberiumSpread: [0_i16; 50],
                TiberiumSpreadCount: 0_i32,
                TiberiumScan: 0_i16,
                IsForwardScan: 0_u32,
                SaveLoadPadding: [0_u8; 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayClass {
    pub Vector: *mut CellClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub TiberiumGrowth: [i16; 50],
    pub TiberiumGrowthCount: i32,
    pub TiberiumSpread: [i16; 50],
    pub TiberiumSpreadCount: i32,
    pub TiberiumScan: i16,
    pub IsForwardScan: u32,
    pub SaveLoadPadding: [u8; 1024],
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
    pub ProximityCheck: bool,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
}
impl DisplayClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        MapClass::construct_1(this as *mut MapClass, x);
        (&raw mut (*this).TacticalCoord).write(0_u32);
        (&raw mut (*this).TacLeptonWidth).write(0_u16);
        (&raw mut (*this).TacLeptonHeight).write(0_u16);
        (&raw mut (*this).ZoneCell).write(0_i16);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).CursorSize).write(std::ptr::null());
        (&raw mut (*this).CursorShapeSave).write([0_i16; 256]);
        (&raw mut (*this).ProximityCheck).write(false);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write(0_u32);
    }
}
impl Default for DisplayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub Vector: *mut CellClass,
    pub VectorMax: i32,
    pub IsAllocated: i32,
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TotalValue: i32,
    pub XSize: i32,
    pub YSize: i32,
    pub Size: i32,
    pub TiberiumGrowth: [i16; 50],
    pub TiberiumGrowthCount: i32,
    pub TiberiumSpread: [i16; 50],
    pub TiberiumSpreadCount: i32,
    pub TiberiumScan: i16,
    pub IsForwardScan: u32,
    pub SaveLoadPadding: [u8; 1024],
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
    pub ZoneCell: i16,
    pub ZoneOffset: i16,
    pub CursorSize: *const i16,
    pub CursorShapeSave: [i16; 256],
    pub ProximityCheck: bool,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
}
impl MouseClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        DisplayClass::construct_1(this as *mut DisplayClass, x);
    }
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RadiusOffset_50_SyncCell<T>(T);
impl<T> std::ops::Deref for RadiusOffset_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RadiusOffset_50_SyncCell<T> {}
unsafe impl<T> Send for RadiusOffset_50_SyncCell<T> {}

unsafe fn __static_init_RadiusOffset_50() -> RadiusOffset_50_SyncCell<[i32; 309]> {
    RadiusOffset_50_SyncCell(unsafe { 
    [
        0,
        (((-64_i32) * (1)) - (1)),
        (((-64_i32) * (1)) + (0)),
        (((-64_i32) * (1)) + (1)),
        -1_i32,
        1,
        (((64) * (1)) - (1)),
        (((64) * (1)) + (0)),
        (((64) * (1)) + (1)),
        (((-64_i32) * (2)) - (1)),
        (((-64_i32) * (2)) + (0)),
        (((-64_i32) * (2)) + (1)),
        (((-64_i32) * (1)) - (2)),
        (((-64_i32) * (1)) + (2)),
        -2_i32,
        2,
        (((64) * (1)) - (2)),
        (((64) * (1)) + (2)),
        (((64) * (2)) - (1)),
        (((64) * (2)) + (0)),
        (((64) * (2)) + (1)),
        (((-64_i32) * (3)) - (1)),
        (((-64_i32) * (3)) + (0)),
        (((-64_i32) * (3)) + (1)),
        (((-64_i32) * (2)) - (2)),
        (((-64_i32) * (2)) + (2)),
        (((-64_i32) * (1)) - (3)),
        (((-64_i32) * (1)) + (3)),
        -3_i32,
        3,
        (((64) * (1)) - (3)),
        (((64) * (1)) + (3)),
        (((64) * (2)) - (2)),
        (((64) * (2)) + (2)),
        (((64) * (3)) - (1)),
        (((64) * (3)) + (0)),
        (((64) * (3)) + (1)),
        (((-64_i32) * (4)) - (1)),
        (((-64_i32) * (4)) + (0)),
        (((-64_i32) * (4)) + (1)),
        (((-64_i32) * (3)) - (3)),
        (((-64_i32) * (3)) - (2)),
        (((-64_i32) * (3)) + (2)),
        (((-64_i32) * (3)) + (3)),
        (((-64_i32) * (2)) - (3)),
        (((-64_i32) * (2)) + (3)),
        (((-64_i32) * (1)) - (4)),
        (((-64_i32) * (1)) + (4)),
        -4_i32,
        4,
        (((64) * (1)) - (4)),
        (((64) * (1)) + (4)),
        (((64) * (2)) - (3)),
        (((64) * (2)) + (3)),
        (((64) * (3)) - (3)),
        (((64) * (3)) - (2)),
        (((64) * (3)) + (2)),
        (((64) * (3)) + (3)),
        (((64) * (4)) - (1)),
        (((64) * (4)) + (0)),
        (((64) * (4)) + (1)),
        (((-64_i32) * (5)) - (1)),
        (((-64_i32) * (5)) + (0)),
        (((-64_i32) * (5)) + (1)),
        (((-64_i32) * (4)) - (3)),
        (((-64_i32) * (4)) - (2)),
        (((-64_i32) * (4)) + (2)),
        (((-64_i32) * (4)) + (3)),
        (((-64_i32) * (3)) - (4)),
        (((-64_i32) * (3)) + (4)),
        (((-64_i32) * (2)) - (4)),
        (((-64_i32) * (2)) + (4)),
        (((-64_i32) * (1)) - (5)),
        (((-64_i32) * (1)) + (5)),
        -5_i32,
        5,
        (((64) * (1)) - (5)),
        (((64) * (1)) + (5)),
        (((64) * (2)) - (4)),
        (((64) * (2)) + (4)),
        (((64) * (3)) - (4)),
        (((64) * (3)) + (4)),
        (((64) * (4)) - (3)),
        (((64) * (4)) - (2)),
        (((64) * (4)) + (2)),
        (((64) * (4)) + (3)),
        (((64) * (5)) - (1)),
        (((64) * (5)) + (0)),
        (((64) * (5)) + (1)),
        (((-64_i32) * (6)) - (1)),
        (((-64_i32) * (6)) + (0)),
        (((-64_i32) * (6)) + (1)),
        (((-64_i32) * (5)) - (3)),
        (((-64_i32) * (5)) - (2)),
        (((-64_i32) * (5)) + (2)),
        (((-64_i32) * (5)) + (3)),
        (((-64_i32) * (4)) - (4)),
        (((-64_i32) * (4)) + (4)),
        (((-64_i32) * (3)) - (5)),
        (((-64_i32) * (3)) + (5)),
        (((-64_i32) * (2)) - (5)),
        (((-64_i32) * (2)) + (5)),
        (((-64_i32) * (1)) - (6)),
        (((-64_i32) * (1)) + (6)),
        -6_i32,
        6,
        (((64) * (1)) - (6)),
        (((64) * (1)) + (6)),
        (((64) * (2)) - (5)),
        (((64) * (2)) + (5)),
        (((64) * (3)) - (5)),
        (((64) * (3)) + (5)),
        (((64) * (4)) - (4)),
        (((64) * (4)) + (4)),
        (((64) * (5)) - (3)),
        (((64) * (5)) - (2)),
        (((64) * (5)) + (2)),
        (((64) * (5)) + (3)),
        (((64) * (6)) - (1)),
        (((64) * (6)) + (0)),
        (((64) * (6)) + (1)),
        (((-64_i32) * (7)) - (1)),
        (((-64_i32) * (7)) + (0)),
        (((-64_i32) * (7)) + (1)),
        (((-64_i32) * (6)) - (3)),
        (((-64_i32) * (6)) - (2)),
        (((-64_i32) * (6)) + (2)),
        (((-64_i32) * (6)) + (3)),
        (((-64_i32) * (5)) - (5)),
        (((-64_i32) * (5)) - (4)),
        (((-64_i32) * (5)) + (4)),
        (((-64_i32) * (5)) + (5)),
        (((-64_i32) * (4)) - (5)),
        (((-64_i32) * (4)) + (5)),
        (((-64_i32) * (3)) - (6)),
        (((-64_i32) * (3)) + (6)),
        (((-64_i32) * (2)) - (6)),
        (((-64_i32) * (2)) + (6)),
        (((-64_i32) * (1)) - (7)),
        (((-64_i32) * (1)) + (7)),
        -7_i32,
        7,
        (((64) * (1)) - (7)),
        (((64) * (1)) + (7)),
        (((64) * (2)) - (6)),
        (((64) * (2)) + (6)),
        (((64) * (3)) - (6)),
        (((64) * (3)) + (6)),
        (((64) * (4)) - (5)),
        (((64) * (4)) + (5)),
        (((64) * (5)) - (5)),
        (((64) * (5)) - (4)),
        (((64) * (5)) + (4)),
        (((64) * (5)) + (5)),
        (((64) * (6)) - (3)),
        (((64) * (6)) - (2)),
        (((64) * (6)) + (2)),
        (((64) * (6)) + (3)),
        (((64) * (7)) - (1)),
        (((64) * (7)) + (0)),
        (((64) * (7)) + (1)),
        (((-64_i32) * (8)) - (1)),
        (((-64_i32) * (8)) + (0)),
        (((-64_i32) * (8)) + (1)),
        (((-64_i32) * (7)) - (3)),
        (((-64_i32) * (7)) - (2)),
        (((-64_i32) * (7)) + (2)),
        (((-64_i32) * (7)) + (3)),
        (((-64_i32) * (6)) - (5)),
        (((-64_i32) * (6)) - (4)),
        (((-64_i32) * (6)) + (4)),
        (((-64_i32) * (6)) + (5)),
        (((-64_i32) * (5)) - (6)),
        (((-64_i32) * (5)) + (6)),
        (((-64_i32) * (4)) - (6)),
        (((-64_i32) * (4)) + (6)),
        (((-64_i32) * (3)) - (7)),
        (((-64_i32) * (3)) + (7)),
        (((-64_i32) * (2)) - (7)),
        (((-64_i32) * (2)) + (7)),
        (((-64_i32) * (1)) - (8)),
        (((-64_i32) * (1)) + (8)),
        -8_i32,
        8,
        (((64) * (1)) - (8)),
        (((64) * (1)) + (8)),
        (((64) * (2)) - (7)),
        (((64) * (2)) + (7)),
        (((64) * (3)) - (7)),
        (((64) * (3)) + (7)),
        (((64) * (4)) - (6)),
        (((64) * (4)) + (6)),
        (((64) * (5)) - (6)),
        (((64) * (5)) + (6)),
        (((64) * (6)) - (5)),
        (((64) * (6)) - (4)),
        (((64) * (6)) + (4)),
        (((64) * (6)) + (5)),
        (((64) * (7)) - (3)),
        (((64) * (7)) - (2)),
        (((64) * (7)) + (2)),
        (((64) * (7)) + (3)),
        (((64) * (8)) - (1)),
        (((64) * (8)) + (0)),
        (((64) * (8)) + (1)),
        (((-64_i32) * (9)) - (1)),
        (((-64_i32) * (9)) + (0)),
        (((-64_i32) * (9)) + (1)),
        (((-64_i32) * (8)) - (3)),
        (((-64_i32) * (8)) - (2)),
        (((-64_i32) * (8)) + (2)),
        (((-64_i32) * (8)) + (3)),
        (((-64_i32) * (7)) - (5)),
        (((-64_i32) * (7)) - (4)),
        (((-64_i32) * (7)) + (4)),
        (((-64_i32) * (7)) + (5)),
        (((-64_i32) * (6)) - (6)),
        (((-64_i32) * (6)) + (6)),
        (((-64_i32) * (5)) - (7)),
        (((-64_i32) * (5)) + (7)),
        (((-64_i32) * (4)) - (7)),
        (((-64_i32) * (4)) + (7)),
        (((-64_i32) * (3)) - (8)),
        (((-64_i32) * (3)) + (8)),
        (((-64_i32) * (2)) - (8)),
        (((-64_i32) * (2)) + (8)),
        (((-64_i32) * (1)) - (9)),
        (((-64_i32) * (1)) + (9)),
        -9_i32,
        9,
        (((64) * (1)) - (9)),
        (((64) * (1)) + (9)),
        (((64) * (2)) - (8)),
        (((64) * (2)) + (8)),
        (((64) * (3)) - (8)),
        (((64) * (3)) + (8)),
        (((64) * (4)) - (7)),
        (((64) * (4)) + (7)),
        (((64) * (5)) - (7)),
        (((64) * (5)) + (7)),
        (((64) * (6)) - (6)),
        (((64) * (6)) + (6)),
        (((64) * (7)) - (5)),
        (((64) * (7)) - (4)),
        (((64) * (7)) + (4)),
        (((64) * (7)) + (5)),
        (((64) * (8)) - (3)),
        (((64) * (8)) - (2)),
        (((64) * (8)) + (2)),
        (((64) * (8)) + (3)),
        (((64) * (9)) - (1)),
        (((64) * (9)) + (0)),
        (((64) * (9)) + (1)),
        (((-64_i32) * (10)) - (1)),
        (((-64_i32) * (10)) + (0)),
        (((-64_i32) * (10)) + (1)),
        (((-64_i32) * (9)) - (3)),
        (((-64_i32) * (9)) - (2)),
        (((-64_i32) * (9)) + (2)),
        (((-64_i32) * (9)) + (3)),
        (((-64_i32) * (8)) - (5)),
        (((-64_i32) * (8)) - (4)),
        (((-64_i32) * (8)) + (4)),
        (((-64_i32) * (8)) + (5)),
        (((-64_i32) * (7)) - (7)),
        (((-64_i32) * (7)) - (6)),
        (((-64_i32) * (7)) + (6)),
        (((-64_i32) * (7)) + (7)),
        (((-64_i32) * (6)) - (7)),
        (((-64_i32) * (6)) + (7)),
        (((-64_i32) * (5)) - (8)),
        (((-64_i32) * (5)) + (8)),
        (((-64_i32) * (4)) - (8)),
        (((-64_i32) * (4)) + (8)),
        (((-64_i32) * (3)) - (9)),
        (((-64_i32) * (3)) + (9)),
        (((-64_i32) * (2)) - (9)),
        (((-64_i32) * (2)) + (9)),
        (((-64_i32) * (1)) - (10)),
        (((-64_i32) * (1)) + (10)),
        -10_i32,
        10,
        (((64) * (1)) - (10)),
        (((64) * (1)) + (10)),
        (((64) * (2)) - (9)),
        (((64) * (2)) + (9)),
        (((64) * (3)) - (9)),
        (((64) * (3)) + (9)),
        (((64) * (4)) - (8)),
        (((64) * (4)) + (8)),
        (((64) * (5)) - (8)),
        (((64) * (5)) + (8)),
        (((64) * (6)) - (7)),
        (((64) * (6)) + (7)),
        (((64) * (7)) - (7)),
        (((64) * (7)) - (6)),
        (((64) * (7)) + (6)),
        (((64) * (7)) + (7)),
        (((64) * (8)) - (5)),
        (((64) * (8)) - (4)),
        (((64) * (8)) + (4)),
        (((64) * (8)) + (5)),
        (((64) * (9)) - (3)),
        (((64) * (9)) - (2)),
        (((64) * (9)) + (2)),
        (((64) * (9)) + (3)),
        (((64) * (10)) - (1)),
        (((64) * (10)) + (0)),
        (((64) * (10)) + (1)),
    ]

    })
}

/// The static, initialised exactly once.
pub static RadiusOffset_50: std::sync::OnceLock<RadiusOffset_50_SyncCell<[i32; 309]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RadiusOffset_50_get() -> &'static [i32; 309] {
    &RadiusOffset_50.get_or_init(|| unsafe { __static_init_RadiusOffset_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RadiusOffset_50_get_mut() -> &'static mut [i32; 309] {
    let cell = RadiusOffset_50.get_or_init(|| unsafe { __static_init_RadiusOffset_50() });
    &mut (*(cell as *const RadiusOffset_50_SyncCell<[i32; 309]> as *mut RadiusOffset_50_SyncCell<[i32; 309]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RadiusCount_49_SyncCell<T>(T);
impl<T> std::ops::Deref for RadiusCount_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RadiusCount_49_SyncCell<T> {}
unsafe impl<T> Send for RadiusCount_49_SyncCell<T> {}

unsafe fn __static_init_RadiusCount_49() -> RadiusCount_49_SyncCell<[i32; 11]> {
    RadiusCount_49_SyncCell(unsafe {  [1, 9, 21, 37, 61, 89, 121, 161, 205, 253, 309] 
    })
}

/// The static, initialised exactly once.
pub static RadiusCount_49: std::sync::OnceLock<RadiusCount_49_SyncCell<[i32; 11]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RadiusCount_49_get() -> &'static [i32; 11] {
    &RadiusCount_49.get_or_init(|| unsafe { __static_init_RadiusCount_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RadiusCount_49_get_mut() -> &'static mut [i32; 11] {
    let cell = RadiusCount_49.get_or_init(|| unsafe { __static_init_RadiusCount_49() });
    &mut (*(cell as *const RadiusCount_49_SyncCell<[i32; 11]> as *mut RadiusCount_49_SyncCell<[i32; 11]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlubCell_53_SyncCell<T>(T);
impl<T> std::ops::Deref for BlubCell_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlubCell_53_SyncCell<T> {}
unsafe impl<T> Send for BlubCell_53_SyncCell<T> {}

unsafe fn __static_init_BlubCell_53() -> BlubCell_53_SyncCell<*mut CellClass> {
    BlubCell_53_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static BlubCell_53: std::sync::OnceLock<BlubCell_53_SyncCell<*mut CellClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlubCell_53_get() -> &'static *mut CellClass {
    &BlubCell_53.get_or_init(|| unsafe { __static_init_BlubCell_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlubCell_53_get_mut() -> &'static mut *mut CellClass {
    let cell = BlubCell_53.get_or_init(|| unsafe { __static_init_BlubCell_53() });
    &mut (*(cell as *const BlubCell_53_SyncCell<*mut CellClass> as *mut BlubCell_53_SyncCell<*mut CellClass>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_55 {
    pub TType: TemplateType,
    pub TIcon: u8,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_58 {
    pub TType: TemplateType,
    pub TIcon: u8,
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _offsets_62_SyncCell<T>(T);
impl<T> std::ops::Deref for _offsets_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _offsets_62_SyncCell<T> {}
unsafe impl<T> Send for _offsets_62_SyncCell<T> {}

unsafe fn __static_init__offsets_62() -> _offsets_62_SyncCell<[i32; 9]> {
    _offsets_62_SyncCell(unsafe { 
    [
        0,
        -1_i32,
        1,
        -64_i32,
        64,
        ((64) - (1)),
        ((64) + (1)),
        -((64) - (1)),
        -((64) + (1)),
    ]

    })
}

/// The static, initialised exactly once.
pub static _offsets_62: std::sync::OnceLock<_offsets_62_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _offsets_62_get() -> &'static [i32; 9] {
    &_offsets_62.get_or_init(|| unsafe { __static_init__offsets_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _offsets_62_get_mut() -> &'static mut [i32; 9] {
    let cell = _offsets_62.get_or_init(|| unsafe { __static_init__offsets_62() });
    &mut (*(cell as *const _offsets_62_SyncCell<[i32; 9]> as *mut _offsets_62_SyncCell<[i32; 9]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *FACING_N_0_get();
    *FACING_NE_1_get();
    *FACING_E_2_get();
    *FACING_SE_3_get();
    *FACING_S_4_get();
    *FACING_SW_5_get();
    *FACING_W_6_get();
    *FACING_NW_7_get();
    *FACING_COUNT_8_get();
    *FACING_NONE_9_get();
    *RadiusOffset_50_get();
    *RadiusCount_49_get();
    *BlubCell_53_get();
}

// Stable globals (patch_map_td_output).
pub static mut Map: MouseClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Map_get_mut() -> &'static mut MouseClass { &mut *&raw mut Map }
pub static mut Special: SpecialClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Special_get_mut() -> &'static mut SpecialClass { &mut *&raw mut Special }
pub static mut PlayerPtr: *mut HouseClass = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_get_mut() -> &'static mut *mut HouseClass { &mut *&raw mut PlayerPtr }
pub static mut Frame: i64 = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Frame_get_mut() -> &'static mut i64 { &mut *&raw mut Frame }
pub static mut Debug_Force_Crash: bool = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Debug_Force_Crash_get_mut() -> &'static mut bool { &mut *&raw mut Debug_Force_Crash }
pub static mut ShareAllyVisibility: bool = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn ShareAllyVisibility_get_mut() -> &'static mut bool { &mut *&raw mut ShareAllyVisibility }
pub static mut MPlayerTiberium: i32 = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_get_mut() -> &'static mut i32 { &mut *&raw mut MPlayerTiberium }
pub static mut ScenarioInit: i32 = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_get_mut() -> &'static mut i32 { &mut *&raw mut ScenarioInit }
pub static mut GameToPlay: GameType = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_get_mut() -> &'static mut GameType { &mut *&raw mut GameToPlay }
pub static mut Aircraft: AircraftList = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn Aircraft_get_mut() -> &'static mut AircraftList { &mut *&raw mut Aircraft }
pub static mut CellTriggers: VectorClass_TriggerClass_ptr_ = unsafe { std::mem::zeroed() };
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_get_mut() -> &'static mut VectorClass_TriggerClass_ptr_ { &mut *&raw mut CellTriggers }

// Patch-defined MapClass::construct_1: TD MAP.H declares no MapClass
// ctor, so cpp2rust emits none; the DisplayClass NoInit rebase above
// needs the zeroing of the VectorClass prefix + own fields.
impl MapClass {
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        VectorClass_CellClass_::construct_1(this as *mut VectorClass_CellClass_, x);
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TotalValue).write(0);
        (&raw mut (*this).XSize).write(0);
        (&raw mut (*this).YSize).write(0);
        (&raw mut (*this).Size).write(0);
        (&raw mut (*this).TiberiumGrowth).write([0; 50]);
        (&raw mut (*this).TiberiumGrowthCount).write(0);
        (&raw mut (*this).TiberiumSpread).write([0; 50]);
        (&raw mut (*this).TiberiumSpreadCount).write(0);
        (&raw mut (*this).TiberiumScan).write(0);
        (&raw mut (*this).IsForwardScan).write(0);
        (&raw mut (*this).SaveLoadPadding).write([0; 1024]);
    }
}
