use std::ffi::{c_char};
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
pub type ScenarioPlayerEnum = c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NOD: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub unsafe fn Choose_Side_2() {
    (*Whom_0_get_mut()) = HousesType_HOUSE_GOOD;
    (*ScenPlayer_1_get_mut()) =
        ScenarioPlayerEnum_SCEN_PLAYER_GDI;
    return;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Whom_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Whom_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Whom_0_SyncCell<T> {}
unsafe impl<T> Send for Whom_0_SyncCell<T> {}

unsafe fn __static_init_Whom_0() -> Whom_0_SyncCell<HousesType> {
    Whom_0_SyncCell(unsafe {  HousesType_HOUSE_NONE 
    })
}

/// The static, initialised exactly once.
pub static Whom_0: std::sync::OnceLock<Whom_0_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Whom_0_get() -> &'static HousesType {
    &Whom_0.get_or_init(|| unsafe { __static_init_Whom_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Whom_0_get_mut() -> &'static mut HousesType {
    let cell = Whom_0.get_or_init(|| unsafe { __static_init_Whom_0() });
    &mut (*(cell as *const Whom_0_SyncCell<HousesType> as *mut Whom_0_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_1_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_1_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_1_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_1() -> ScenPlayer_1_SyncCell<ScenarioPlayerEnum> {
    ScenPlayer_1_SyncCell(unsafe {  ScenarioPlayerEnum_SCEN_PLAYER_NONE 
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_1: std::sync::OnceLock<ScenPlayer_1_SyncCell<ScenarioPlayerEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_1_get() -> &'static ScenarioPlayerEnum {
    &ScenPlayer_1.get_or_init(|| unsafe { __static_init_ScenPlayer_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_1_get_mut() -> &'static mut ScenarioPlayerEnum {
    let cell = ScenPlayer_1.get_or_init(|| unsafe { __static_init_ScenPlayer_1() });
    &mut (*(cell as *const ScenPlayer_1_SyncCell<ScenarioPlayerEnum> as *mut ScenPlayer_1_SyncCell<ScenarioPlayerEnum>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Whom_0_get();
    *ScenPlayer_1_get();
}
