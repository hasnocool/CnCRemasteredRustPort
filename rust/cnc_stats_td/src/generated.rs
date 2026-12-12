use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(Clone)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
pub type anon_3 = u32;
pub const anon_3_COMPLETION_CONNECTION_LOST: anon_3 = 0;
pub const anon_3_COMPLETION_PLAYER_1_WON: anon_3 = 1;
pub const anon_3_COMPLETION_PLAYER_1_WON_BY_RESIGNATION: anon_3 = 2;
pub const anon_3_COMPLETION_PLAYER_1_WON_BY_DISCONNECTION: anon_3 = 3;
pub const anon_3_COMPLETION_PLAYER_2_WON: anon_3 = 4;
pub const anon_3_COMPLETION_PLAYER_2_WON_BY_RESIGNATION: anon_3 = 5;
pub const anon_3_COMPLETION_PLAYER_2_WON_BY_DISCONNECTION: anon_3 = 6;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameTimerInUse_8_SyncCell<T>(T);
impl<T> std::ops::Deref for GameTimerInUse_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameTimerInUse_8_SyncCell<T> {}
unsafe impl<T> Send for GameTimerInUse_8_SyncCell<T> {}

unsafe fn __static_init_GameTimerInUse_8() -> GameTimerInUse_8_SyncCell<bool> {
    GameTimerInUse_8_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameTimerInUse_8: std::sync::OnceLock<GameTimerInUse_8_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameTimerInUse_8_get() -> &'static bool {
    &GameTimerInUse_8.get_or_init(|| unsafe { __static_init_GameTimerInUse_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameTimerInUse_8_get_mut() -> &'static mut bool {
    let cell = GameTimerInUse_8.get_or_init(|| unsafe { __static_init_GameTimerInUse_8() });
    &mut (*(cell as *const GameTimerInUse_8_SyncCell<bool> as *mut GameTimerInUse_8_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameTimer_9_SyncCell<T>(T);
impl<T> std::ops::Deref for GameTimer_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameTimer_9_SyncCell<T> {}
unsafe impl<T> Send for GameTimer_9_SyncCell<T> {}

unsafe fn __static_init_GameTimer_9() -> GameTimer_9_SyncCell<TimerClass> {
    GameTimer_9_SyncCell(unsafe {
    {
        let mut __static = {
            let mut __v: TimerClass = std::mem::zeroed();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        };
        __static
    }

    })
}

/// The static, initialised exactly once.
pub static GameTimer_9: std::sync::OnceLock<GameTimer_9_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameTimer_9_get() -> &'static TimerClass {
    &GameTimer_9.get_or_init(|| unsafe { __static_init_GameTimer_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameTimer_9_get_mut() -> &'static mut TimerClass {
    let cell = GameTimer_9.get_or_init(|| unsafe { __static_init_GameTimer_9() });
    &mut (*(cell as *const GameTimer_9_SyncCell<TimerClass> as *mut GameTimer_9_SyncCell<TimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameEndTime_10_SyncCell<T>(T);
impl<T> std::ops::Deref for GameEndTime_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameEndTime_10_SyncCell<T> {}
unsafe impl<T> Send for GameEndTime_10_SyncCell<T> {}

unsafe fn __static_init_GameEndTime_10() -> GameEndTime_10_SyncCell<i32> {
    GameEndTime_10_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static GameEndTime_10: std::sync::OnceLock<GameEndTime_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameEndTime_10_get() -> &'static i32 {
    &GameEndTime_10.get_or_init(|| unsafe { __static_init_GameEndTime_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameEndTime_10_get_mut() -> &'static mut i32 {
    let cell = GameEndTime_10.get_or_init(|| unsafe { __static_init_GameEndTime_10() });
    &mut (*(cell as *const GameEndTime_10_SyncCell<i32> as *mut GameEndTime_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PacketLater_11_SyncCell<T>(T);
impl<T> std::ops::Deref for PacketLater_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PacketLater_11_SyncCell<T> {}
unsafe impl<T> Send for PacketLater_11_SyncCell<T> {}

unsafe fn __static_init_PacketLater_11() -> PacketLater_11_SyncCell<*mut c_void> {
    PacketLater_11_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PacketLater_11: std::sync::OnceLock<PacketLater_11_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PacketLater_11_get() -> &'static *mut c_void {
    &PacketLater_11.get_or_init(|| unsafe { __static_init_PacketLater_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PacketLater_11_get_mut() -> &'static mut *mut c_void {
    let cell = PacketLater_11.get_or_init(|| unsafe { __static_init_PacketLater_11() });
    &mut (*(cell as *const PacketLater_11_SyncCell<*mut c_void> as *mut PacketLater_11_SyncCell<*mut c_void>)).0
}
pub unsafe fn Send_Statistics_Packet_12() {}
pub unsafe fn Register_Game_Start_Time_13() {
    (unsafe {
        TimerClass::Set(
            &raw mut (*GameTimer_9_get_mut()),
            0,
            (true as i32),
        )
    });
    (*GameTimerInUse_8_get_mut()) = true;
}
pub unsafe fn Register_Game_End_Time_14() {
    (*GameEndTime_10_get_mut()) = (unsafe {
        TimerClass::Time(&raw mut (*GameTimer_9_get_mut()))
    });
    (*GameTimerInUse_8_get_mut()) = false;
}
impl TimerClass {
pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut start: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (start != 0) && ((*TimerSystemOn_0_get_mut()) != 0)
        {
            (unsafe { TimerClass::Start(this) });
        }
    }
unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        'switch: {
            match { ((*this).TickType as i32) } {
                __v if __v == (BaseTimerEnum_BT_SYSTEM as i32) => {
                    return (*StatsStubSystemTicks_1_get_mut());
                }
                __v if __v == (BaseTimerEnum_BT_USER as i32) => {
                    return (*StatsStubUserTicks_2_get_mut());
                }
                _ => {}
            }
        };
        return 0;
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return (*this).Accumulated;
    }
pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1));
        }
        return (unsafe { TimerClass::Time(this) });
    }
pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Started = 0;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this) });
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TimerSystemOn_0_SyncCell<T>(T);
impl<T> std::ops::Deref for TimerSystemOn_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TimerSystemOn_0_SyncCell<T> {}
unsafe impl<T> Send for TimerSystemOn_0_SyncCell<T> {}

unsafe fn __static_init_TimerSystemOn_0() -> TimerSystemOn_0_SyncCell<i32> {
    TimerSystemOn_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TimerSystemOn_0: std::sync::OnceLock<TimerSystemOn_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TimerSystemOn_0_get() -> &'static i32 {
    &TimerSystemOn_0.get_or_init(|| unsafe { __static_init_TimerSystemOn_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TimerSystemOn_0_get_mut() -> &'static mut i32 {
    let cell = TimerSystemOn_0.get_or_init(|| unsafe { __static_init_TimerSystemOn_0() });
    &mut (*(cell as *const TimerSystemOn_0_SyncCell<i32> as *mut TimerSystemOn_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StatsStubSystemTicks_1_SyncCell<T>(T);
impl<T> std::ops::Deref for StatsStubSystemTicks_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StatsStubSystemTicks_1_SyncCell<T> {}
unsafe impl<T> Send for StatsStubSystemTicks_1_SyncCell<T> {}

unsafe fn __static_init_StatsStubSystemTicks_1() -> StatsStubSystemTicks_1_SyncCell<i32> {
    StatsStubSystemTicks_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StatsStubSystemTicks_1: std::sync::OnceLock<StatsStubSystemTicks_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StatsStubSystemTicks_1_get() -> &'static i32 {
    &StatsStubSystemTicks_1.get_or_init(|| unsafe { __static_init_StatsStubSystemTicks_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StatsStubSystemTicks_1_get_mut() -> &'static mut i32 {
    let cell = StatsStubSystemTicks_1.get_or_init(|| unsafe { __static_init_StatsStubSystemTicks_1() });
    &mut (*(cell as *const StatsStubSystemTicks_1_SyncCell<i32> as *mut StatsStubSystemTicks_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StatsStubUserTicks_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StatsStubUserTicks_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StatsStubUserTicks_2_SyncCell<T> {}
unsafe impl<T> Send for StatsStubUserTicks_2_SyncCell<T> {}

unsafe fn __static_init_StatsStubUserTicks_2() -> StatsStubUserTicks_2_SyncCell<i32> {
    StatsStubUserTicks_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StatsStubUserTicks_2: std::sync::OnceLock<StatsStubUserTicks_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StatsStubUserTicks_2_get() -> &'static i32 {
    &StatsStubUserTicks_2.get_or_init(|| unsafe { __static_init_StatsStubUserTicks_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StatsStubUserTicks_2_get_mut() -> &'static mut i32 {
    let cell = StatsStubUserTicks_2.get_or_init(|| unsafe { __static_init_StatsStubUserTicks_2() });
    &mut (*(cell as *const StatsStubUserTicks_2_SyncCell<i32> as *mut StatsStubUserTicks_2_SyncCell<i32>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *GameTimerInUse_8_get();
    GameTimer_9_get();
    *GameEndTime_10_get();
    *PacketLater_11_get();
    *TimerSystemOn_0_get();
    *StatsStubSystemTicks_1_get();
    *StatsStubUserTicks_2_get();
}
