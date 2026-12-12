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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
    pub Started: i32,
    pub Accumulated: i32,
    pub TickType: BaseTimerEnum,
}
impl TimerClass {
pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) && ((*TimerSystemOn_0_get_mut()) != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return (*Record_8_get_mut()).TimerTicks;
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return (*this).Accumulated;
    }
pub unsafe fn Stop(this: *mut Self) -> i32 {
        let mut time: i32 = (unsafe { TimerClass::Time(this) });
        (*this).Started = 0;
        return time;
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_CCDDE_Record {
    pub DebugCalls: i32,
    pub DebugMsgs: [[c_char; 128]; 8],
    pub UninitCalls: i32,
    pub UninitId: u32,
    pub UninitResult: i32,
    pub ConnectCalls: i32,
    pub ConnectId: u32,
    pub ConnectName: *mut c_void,
    pub ConnectTopic: *mut c_void,
    pub ConnectContext: *mut c_void,
    pub ConnectResult: *mut c_void,
    pub DisconnectCalls: i32,
    pub DisconnectHandle: *mut c_void,
    pub DisconnectResult: i32,
    pub TransactCalls: i32,
    pub TransactLen: u32,
    pub TransactConv: *mut c_void,
    pub TransactTopic: *mut c_void,
    pub TransactFormat: u32,
    pub TransactType: u32,
    pub TransactTimeout: u32,
    pub TransactResult: *mut c_void,
    pub TransactData: [u8; 64],
    pub TransactDataLen: i32,
    pub InstCtorCalls: i32,
    pub InstCtorName1: [c_char; 32],
    pub InstCtorName2: [c_char; 32],
    pub EnableCbCalls: i32,
    pub EnableCbLast: i32,
    pub TimerTicks: i32,
}
impl Default for CNC_CCDDE_Record {
    fn default() -> Self {
        unsafe {
            CNC_CCDDE_Record {
                DebugCalls: 0_i32,
                DebugMsgs: [[(0 as c_char); 128]; 8],
                UninitCalls: 0_i32,
                UninitId: 0_u32,
                UninitResult: 0_i32,
                ConnectCalls: 0_i32,
                ConnectId: 0_u32,
                ConnectName: std::ptr::null_mut(),
                ConnectTopic: std::ptr::null_mut(),
                ConnectContext: std::ptr::null_mut(),
                ConnectResult: std::ptr::null_mut(),
                DisconnectCalls: 0_i32,
                DisconnectHandle: std::ptr::null_mut(),
                DisconnectResult: 0_i32,
                TransactCalls: 0_i32,
                TransactLen: 0_u32,
                TransactConv: std::ptr::null_mut(),
                TransactTopic: std::ptr::null_mut(),
                TransactFormat: 0_u32,
                TransactType: 0_u32,
                TransactTimeout: 0_u32,
                TransactResult: std::ptr::null_mut(),
                TransactData: [0_u8; 64],
                TransactDataLen: 0_i32,
                InstCtorCalls: 0_i32,
                InstCtorName1: [(0 as c_char); 32],
                InstCtorName2: [(0 as c_char); 32],
                EnableCbCalls: 0_i32,
                EnableCbLast: 0_i32,
                TimerTicks: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct Instance_Class {
    pub instance: *mut c_void,
    pub hwnd: *mut c_void,
    pub remote_name: *mut c_void,
    pub local_name: *mut c_void,
    pub system_topic: *mut c_void,
    pub poke_topic: *mut c_void,
    pub poke_item: *mut c_void,
    pub conv_handle: *mut c_void,
    pub dde_error: i32,
}
impl Instance_Class {
pub unsafe fn construct(
        this: *mut Self,
        mut name1: *mut c_char,
        mut name2: *mut c_char,
    ) {
        (&raw mut (*this).instance).write(std::ptr::null_mut());
        (&raw mut (*this).hwnd).write(std::ptr::null_mut());
        (&raw mut (*this).remote_name).write(std::ptr::null_mut());
        (&raw mut (*this).local_name).write(std::ptr::null_mut());
        (&raw mut (*this).system_topic).write(std::ptr::null_mut());
        (&raw mut (*this).poke_topic).write(std::ptr::null_mut());
        (&raw mut (*this).poke_item).write(std::ptr::null_mut());
        (&raw mut (*this).conv_handle).write(std::ptr::null_mut());
        (&raw mut (*this).dde_error).write(0_i32);
        (*Record_8_get_mut())
            .InstCtorCalls
            .postfix_inc();
        if !(name1).is_null() {
            let mut i: u32 = 0_u32;
            'loop_: while ((*name1.offset((i) as isize)) != 0)
                && ((i as usize)
                    < ((::std::mem::size_of::<[c_char; 32]>() as usize)
                        .wrapping_sub(1_usize)))
            {
                (*Record_8_get_mut()).InstCtorName1
                    [(i) as usize] = (*name1.offset((i) as isize));
                i.postfix_inc();
            }
            (*Record_8_get_mut()).InstCtorName1
                [(i) as usize] = (0 as c_char);
        }
        if !(name2).is_null() {
            let mut i: u32 = 0_u32;
            'loop_: while ((*name2.offset((i) as isize)) != 0)
                && ((i as usize)
                    < ((::std::mem::size_of::<[c_char; 32]>() as usize)
                        .wrapping_sub(1_usize)))
            {
                (*Record_8_get_mut()).InstCtorName2
                    [(i) as usize] = (*name2.offset((i) as isize));
                i.postfix_inc();
            }
            (*Record_8_get_mut()).InstCtorName2
                [(i) as usize] = (0 as c_char);
        }
        name1;
        name2;
        return;
    }
pub unsafe fn destruct(this: *mut Self) {
        (unsafe {
            DdeUninitialize_23((*id_inst_5_get_mut()))
        });
    }
pub unsafe fn Enable_Callback(this: *mut Self, mut flag: i32) -> i32 {
        (*Record_8_get_mut())
            .EnableCbCalls
            .postfix_inc();
        (*Record_8_get_mut()).EnableCbLast = flag;
        return ({
            (*process_pokes_6_get_mut()) = flag;
            (*process_pokes_6_get_mut())
        });
    }
pub unsafe fn Test_Server_Running(this: *mut Self, mut name: *mut c_void) -> i32 {
        if ((unsafe { Instance_Class::Open_Poke_Connection(this, name) }) == (1)) {
            (unsafe { Instance_Class::Close_Poke_Connection(this) });
            return 1;
        } else {
            return 0;
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Open_Poke_Connection(this: *mut Self, mut name: *mut c_void) -> i32 {
        (*this).conv_handle = (unsafe {
            DdeConnect_24(
                (*id_inst_5_get_mut()),
                name,
                (*this).poke_topic,
                std::ptr::null_mut(),
            )
        });
        if ((*this).conv_handle).is_null() {
            return 0;
        } else {
            return 1;
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Close_Poke_Connection(this: *mut Self) -> i32 {
        if !((*this).conv_handle).is_null() {
            let mut temp_handle: *mut c_void = (*this).conv_handle;
            (*this).conv_handle = std::ptr::null_mut();
            return (unsafe { DdeDisconnect_25(temp_handle) });
        } else {
            return 1;
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Poke_Server(
        this: *mut Self,
        mut poke_data: *mut u8,
        mut poke_length: u64,
    ) -> i32 {
        if (unsafe {
            let _hConv: *mut c_void = (*this).conv_handle;
            let _hszItem: *mut c_void = (*this).poke_topic;
            DdeClientTransaction_26(
                poke_data,
                poke_length,
                _hConv,
                _hszItem,
                1_u32,
                400_u32,
                (((60) * (1000)) as u64),
                std::ptr::null_mut(),
            )
        })
        .is_null()
        {
            return 0;
        } else {
            return 1;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub type anon_9 = u32;
pub const anon_9_DDE_PACKET_START_MPLAYER_GAME: anon_9 = 0;
pub const anon_9_DDE_PACKET_GAME_RESULTS: anon_9 = 1;
pub const anon_9_DDE_PACKET_HEART_BEAT: anon_9 = 2;
pub const anon_9_DDE_TICKLE: anon_9 = 3;
pub const anon_9_DDE_CONNECTION_FAILED: anon_9 = 4;
#[repr(C)]
#[derive(Clone)]
pub struct DDEServerClass {
    pub MPlayerGameInfo: *mut c_char,
    pub MPlayerGameInfoLength: i32,
    pub IsEnabled: i32,
    pub LastHeartbeat: i32,
}
impl DDEServerClass {
pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).MPlayerGameInfo).write(std::ptr::null_mut());
        (&raw mut (*this).MPlayerGameInfoLength).write(0_i32);
        (&raw mut (*this).IsEnabled).write(0_i32);
        (&raw mut (*this).LastHeartbeat).write(0_i32);
        (*this).MPlayerGameInfo = std::ptr::null_mut();
        (*DDE_Class_27_get_mut()) = {
            let mut __boxed: Box<Instance_Class> = Box::new(std::mem::zeroed());
            let __p: *mut Instance_Class = Box::into_raw(__boxed);
            Instance_Class::construct(
                __p,
                (c"REDALERT".as_ptr()).cast_mut(),
                (c"WCHAT".as_ptr()).cast_mut(),
            );
            __p
        };
        (unsafe {
            Instance_Class::Enable_Callback(
                &raw mut (*(*DDE_Class_27_get_mut())),
                1,
            )
        });
        (*this).IsEnabled = 1;
        if ((unsafe {
            let _arg0: *mut c_void =
                (*(*DDE_Class_27_get_mut())).local_name;
            Instance_Class::Test_Server_Running(
                &raw mut (*(*DDE_Class_27_get_mut())),
                _arg0,
            )
        }) != 0)
        {
            (*RA95AlreadyRunning_28_get_mut()) = 1;
        } else {
        }
    }
pub unsafe fn destruct(this: *mut Self) {
        (unsafe { DDEServerClass::Delete_MPlayer_Game_Info(this) });
        {
            let __p = (*DDE_Class_27_get_mut());
            if !__p.is_null() {
                (unsafe { Instance_Class::destruct(__p) });
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
pub unsafe fn Get_MPlayer_Game_Info_Length(this: *mut Self) -> i32 {
        return ((*this).MPlayerGameInfoLength);
    }
pub unsafe fn Enable(this: *mut Self) {
        if !((*this).IsEnabled != 0) {
            (unsafe {
                Instance_Class::Enable_Callback(
                    &raw mut (*(*DDE_Class_27_get_mut())),
                    1,
                )
            });
            (*this).IsEnabled = 1;
        }
    }
pub unsafe fn Disable(this: *mut Self) {
        if ((*this).IsEnabled != 0) {
            (unsafe {
                Instance_Class::Enable_Callback(
                    &raw mut (*(*DDE_Class_27_get_mut())),
                    0,
                )
            });
            (*this).IsEnabled = 0;
        }
    }
pub unsafe fn Callback(this: *mut Self, mut data: *mut u8, mut length: i32) -> i32 {
        if ((length) < (0)) {
            'switch: {
                match { length } {
                    __v if __v == -1_i32 => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - DDE advisory: client connect detected.".as_ptr())
                                    .cast_mut(),
                            )
                        });
                        return 1;
                    }
                    __v if __v == -2_i32 => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - DDE advisory: client disconnect detected.".as_ptr())
                                    .cast_mut(),
                            )
                        });
                        return 1;
                    }
                    _ => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - DDE advisory: Unknown DDE advise type.".as_ptr())
                                    .cast_mut(),
                            )
                        });
                        return 0;
                    }
                }
            };
        } else {
            if ((length as usize)
                < ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))))
            {
                (unsafe {
                    WWDebugString_19((c"RA95 - Received invalid packet.".as_ptr()).cast_mut())
                });
                return (0);
            }
            let mut packet_pointer: *mut i32 = (data as *mut i32);
            let mut actual_length: i32 =
                ((unsafe { ntohl_20(((*packet_pointer.postfix_inc()) as u32)) }) as i32);
            let mut packet_type: i32 =
                ((unsafe { ntohl_20(((*packet_pointer.postfix_inc()) as u32)) }) as i32);
            data = (data).wrapping_add(
                ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize) as usize,
            );
            length = ((length as usize).wrapping_sub(
                ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
            )) as i32;
            actual_length = ((actual_length as usize).wrapping_sub(
                ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
            )) as i32;
            'switch: {
                match { packet_type } {
                    __v if __v == (anon_9_DDE_PACKET_START_MPLAYER_GAME as i32) => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - Received start game packet.".as_ptr()).cast_mut(),
                            )
                        });
                        (unsafe { DDEServerClass::Delete_MPlayer_Game_Info(this) });
                        (*this).MPlayerGameInfo = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((actual_length) + (1)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                        {
                            let mut __tmp_0 = { ((*this).MPlayerGameInfo as *mut c_void) };
                            let mut __tmp_1 = { (data as *const c_void) };
                            let mut __tmp_2 = { (actual_length as usize) };
                            if __tmp_2 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                            }
                            __tmp_0
                        };
                        (*((*this).MPlayerGameInfo.offset((actual_length) as isize))) =
                            (0 as c_char);
                        (*this).MPlayerGameInfoLength = actual_length;
                        (*this).LastHeartbeat = 0;
                        break 'switch;
                    }
                    __v if __v == (anon_9_DDE_TICKLE as i32) => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - Received \'tickle\' packet.".as_ptr()).cast_mut(),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (anon_9_DDE_PACKET_HEART_BEAT as i32) => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - Received heart beat packet.".as_ptr()).cast_mut(),
                            )
                        });
                        if (*GameTimerInUse_3_get_mut()) {
                            (*this).LastHeartbeat = (unsafe {
                                TimerClass::Time(
                                    &raw mut (*GameTimer_2_get_mut()),
                                )
                            });
                        } else {
                            (*this).LastHeartbeat = 0;
                        }
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            WWDebugString_19(
                                (c"RA95 - Received unrecognised packet.".as_ptr()).cast_mut(),
                            )
                        });
                        break 'switch;
                    }
                }
            };
        }
        return (1);
    }
pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut c_char {
        return ((*this).MPlayerGameInfo);
    }
pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {
        if !((*this).MPlayerGameInfo).is_null() {
            {
                let mut __p = (*this).MPlayerGameInfo;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            (*this).MPlayerGameInfo = std::ptr::null_mut();
        }
    }
pub unsafe fn Time_Since_Heartbeat(this: *mut Self) -> i32 {
        return ((unsafe {
            TimerClass::Time(&raw mut (*GameTimer_2_get_mut()))
        }) - ((*this).LastHeartbeat));
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_8_SyncCell<T> {}
unsafe impl<T> Send for Record_8_SyncCell<T> {}

unsafe fn __static_init_Record_8() -> Record_8_SyncCell<CNC_CCDDE_Record> {
    Record_8_SyncCell(unsafe {  <CNC_CCDDE_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static Record_8: std::sync::OnceLock<Record_8_SyncCell<CNC_CCDDE_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_8_get() -> &'static CNC_CCDDE_Record {
    &Record_8.get_or_init(|| unsafe { __static_init_Record_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_8_get_mut() -> &'static mut CNC_CCDDE_Record {
    let cell = Record_8.get_or_init(|| unsafe { __static_init_Record_8() });
    &mut (*(cell as *const Record_8_SyncCell<CNC_CCDDE_Record> as *mut Record_8_SyncCell<CNC_CCDDE_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_1_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_1_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_1_SyncCell<T> {}

unsafe fn __static_init_MainWindow_1() -> MainWindow_1_SyncCell<*mut c_void> {
    MainWindow_1_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static MainWindow_1: std::sync::OnceLock<MainWindow_1_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_1_get() -> &'static *mut c_void {
    &MainWindow_1.get_or_init(|| unsafe { __static_init_MainWindow_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_1_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_1.get_or_init(|| unsafe { __static_init_MainWindow_1() });
    &mut (*(cell as *const MainWindow_1_SyncCell<*mut c_void> as *mut MainWindow_1_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameTimer_2_SyncCell<T>(T);
impl<T> std::ops::Deref for GameTimer_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameTimer_2_SyncCell<T> {}
unsafe impl<T> Send for GameTimer_2_SyncCell<T> {}

unsafe fn __static_init_GameTimer_2() -> GameTimer_2_SyncCell<TimerClass> {
    GameTimer_2_SyncCell(unsafe {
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
pub static GameTimer_2: std::sync::OnceLock<GameTimer_2_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameTimer_2_get() -> &'static TimerClass {
    &GameTimer_2.get_or_init(|| unsafe { __static_init_GameTimer_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameTimer_2_get_mut() -> &'static mut TimerClass {
    let cell = GameTimer_2.get_or_init(|| unsafe { __static_init_GameTimer_2() });
    &mut (*(cell as *const GameTimer_2_SyncCell<TimerClass> as *mut GameTimer_2_SyncCell<TimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameTimerInUse_3_SyncCell<T>(T);
impl<T> std::ops::Deref for GameTimerInUse_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameTimerInUse_3_SyncCell<T> {}
unsafe impl<T> Send for GameTimerInUse_3_SyncCell<T> {}

unsafe fn __static_init_GameTimerInUse_3() -> GameTimerInUse_3_SyncCell<bool> {
    GameTimerInUse_3_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameTimerInUse_3: std::sync::OnceLock<GameTimerInUse_3_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameTimerInUse_3_get() -> &'static bool {
    &GameTimerInUse_3.get_or_init(|| unsafe { __static_init_GameTimerInUse_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameTimerInUse_3_get_mut() -> &'static mut bool {
    let cell = GameTimerInUse_3.get_or_init(|| unsafe { __static_init_GameTimerInUse_3() });
    &mut (*(cell as *const GameTimerInUse_3_SyncCell<bool> as *mut GameTimerInUse_3_SyncCell<bool>)).0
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
pub unsafe fn CNC_CCDDE_Record_Get_11() -> *mut CNC_CCDDE_Record {
    return (&raw mut (*Record_8_get_mut())
        as *mut CNC_CCDDE_Record);
}
pub unsafe fn CNC_CCDDE_Record_Reset_12() {
    {
        let mut byte_0 = ((&raw mut (*Record_8_get_mut())
            as *mut CNC_CCDDE_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_CCDDE_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_8_get_mut())
            as *mut CNC_CCDDE_Record) as *mut c_void)
    };
}
pub unsafe fn CNC_CCDDE_Connect_Result_Set_13(mut handle: *mut c_void) {
    (*Record_8_get_mut()).ConnectResult = handle;
}
pub unsafe fn CNC_CCDDE_Transact_Result_Set_14(mut result: *mut c_void) {
    (*Record_8_get_mut()).TransactResult = result;
}
pub unsafe fn CNC_CCDDE_Disconnect_Result_Set_15(mut result: i32) {
    (*Record_8_get_mut()).DisconnectResult = result;
}
pub unsafe fn CNC_CCDDE_Uninit_Result_Set_16(mut result: i32) {
    (*Record_8_get_mut()).UninitResult = result;
}
pub unsafe fn CNC_CCDDE_Timer_Ticks_Set_17(mut ticks: i32) {
    (*Record_8_get_mut()).TimerTicks = ticks;
}
pub unsafe fn CNC_CCDDE_GameTimerInUse_Set_18(mut in_use: i32) {
    (*GameTimerInUse_3_get_mut()) = ((in_use) != (0));
}
pub unsafe fn WWDebugString_19(mut string: *mut c_char) {
    let mut slot: i32 = (*Record_8_get_mut()).DebugCalls;
    (*Record_8_get_mut())
        .DebugCalls
        .postfix_inc();
    if ((slot) < (8)) && (!(string).is_null()) {
        let mut i: u32 = 0_u32;
        'loop_: while ((*string.offset((i) as isize)) != 0)
            && ((i as usize)
                < ((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize)))
        {
            (*Record_8_get_mut()).DebugMsgs[(slot) as usize]
                [(i) as usize] = (*string.offset((i) as isize));
            i.postfix_inc();
        }
        (*Record_8_get_mut()).DebugMsgs[(slot) as usize]
            [(i) as usize] = (0 as c_char);
    }
}
pub unsafe fn ntohl_20(mut value: u32) -> u32 {
    return (unsafe { value.swap_bytes() });
}
pub unsafe fn htonl_22(mut value: u32) -> u32 {
    return (unsafe { value.swap_bytes() });
}
pub unsafe fn DdeUninitialize_23(mut idInst: u64) -> i32 {
    (*Record_8_get_mut())
        .UninitCalls
        .postfix_inc();
    (*Record_8_get_mut()).UninitId = (idInst as u32);
    return (*Record_8_get_mut()).UninitResult;
}
pub unsafe fn DdeConnect_24(
    mut idInst: u64,
    mut hszService: *mut c_void,
    mut hszTopic: *mut c_void,
    mut pcc: *mut c_void,
) -> *mut c_void {
    (*Record_8_get_mut())
        .ConnectCalls
        .postfix_inc();
    (*Record_8_get_mut()).ConnectId = (idInst as u32);
    (*Record_8_get_mut()).ConnectName = hszService;
    (*Record_8_get_mut()).ConnectTopic = hszTopic;
    (*Record_8_get_mut()).ConnectContext = pcc;
    return (*Record_8_get_mut()).ConnectResult;
}
pub unsafe fn DdeDisconnect_25(mut hConv: *mut c_void) -> i32 {
    (*Record_8_get_mut())
        .DisconnectCalls
        .postfix_inc();
    (*Record_8_get_mut()).DisconnectHandle = hConv;
    return (*Record_8_get_mut()).DisconnectResult;
}
pub unsafe fn DdeClientTransaction_26(
    mut pData: *mut u8,
    mut cbDataSize: u64,
    mut hConv: *mut c_void,
    mut hszItem: *mut c_void,
    mut wFmt: u32,
    mut wType: u32,
    mut dwTimeout: u64,
    mut pdwResult: *mut u64,
) -> *mut c_void {
    let mut n: u32 = (cbDataSize as u32);
    (*Record_8_get_mut())
        .TransactCalls
        .postfix_inc();
    (*Record_8_get_mut()).TransactLen = (cbDataSize as u32);
    (*Record_8_get_mut()).TransactConv = hConv;
    (*Record_8_get_mut()).TransactTopic = hszItem;
    (*Record_8_get_mut()).TransactFormat = wFmt;
    (*Record_8_get_mut()).TransactType = wType;
    (*Record_8_get_mut()).TransactTimeout = (dwTimeout as u32);
    (*Record_8_get_mut()).TransactDataLen =
        if ((n as usize) > (::std::mem::size_of::<[u8; 64]>())) {
            (::std::mem::size_of::<[u8; 64]>() as i32)
        } else {
            (n as i32)
        };
    if (!(pData).is_null())
        && (((*Record_8_get_mut()).TransactDataLen) > (0))
    {
        {
            let mut __tmp_0 = { (pData as *const c_void) };
            let mut __tmp_1 = {
                ((*Record_8_get_mut()).TransactDataLen
                    as usize)
            };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((*Record_8_get_mut())
                        .TransactData
                        .as_mut_ptr() as *mut c_void),
                    __tmp_1,
                )
            }
            ((*Record_8_get_mut())
                .TransactData
                .as_mut_ptr() as *mut c_void)
        };
    };
    return (*Record_8_get_mut()).TransactResult;
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct id_inst_5_SyncCell<T>(T);
impl<T> std::ops::Deref for id_inst_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for id_inst_5_SyncCell<T> {}
unsafe impl<T> Send for id_inst_5_SyncCell<T> {}

unsafe fn __static_init_id_inst_5() -> id_inst_5_SyncCell<u64> {
    id_inst_5_SyncCell(unsafe {  0_u64
    })
}

/// The static, initialised exactly once.
pub static id_inst_5: std::sync::OnceLock<id_inst_5_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn id_inst_5_get() -> &'static u64 {
    &id_inst_5.get_or_init(|| unsafe { __static_init_id_inst_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn id_inst_5_get_mut() -> &'static mut u64 {
    let cell = id_inst_5.get_or_init(|| unsafe { __static_init_id_inst_5() });
    &mut (*(cell as *const id_inst_5_SyncCell<u64> as *mut id_inst_5_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct process_pokes_6_SyncCell<T>(T);
impl<T> std::ops::Deref for process_pokes_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for process_pokes_6_SyncCell<T> {}
unsafe impl<T> Send for process_pokes_6_SyncCell<T> {}

unsafe fn __static_init_process_pokes_6() -> process_pokes_6_SyncCell<i32> {
    process_pokes_6_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static process_pokes_6: std::sync::OnceLock<process_pokes_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn process_pokes_6_get() -> &'static i32 {
    &process_pokes_6.get_or_init(|| unsafe { __static_init_process_pokes_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn process_pokes_6_get_mut() -> &'static mut i32 {
    let cell = process_pokes_6.get_or_init(|| unsafe { __static_init_process_pokes_6() });
    &mut (*(cell as *const process_pokes_6_SyncCell<i32> as *mut process_pokes_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ascii_name_7_SyncCell<T>(T);
impl<T> std::ops::Deref for ascii_name_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ascii_name_7_SyncCell<T> {}
unsafe impl<T> Send for ascii_name_7_SyncCell<T> {}

unsafe fn __static_init_ascii_name_7() -> ascii_name_7_SyncCell<[c_char; 32]> {
    ascii_name_7_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static ascii_name_7: std::sync::OnceLock<ascii_name_7_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ascii_name_7_get() -> &'static [c_char; 32] {
    &ascii_name_7.get_or_init(|| unsafe { __static_init_ascii_name_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ascii_name_7_get_mut() -> &'static mut [c_char; 32] {
    let cell = ascii_name_7.get_or_init(|| unsafe { __static_init_ascii_name_7() });
    &mut (*(cell as *const ascii_name_7_SyncCell<[c_char; 32]> as *mut ascii_name_7_SyncCell<[c_char; 32]>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_10_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_10_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_10_SyncCell<T> {}

unsafe fn __static_init_DDEServer_10() -> DDEServer_10_SyncCell<DDEServerClass> {
    DDEServer_10_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: DDEServerClass = std::mem::zeroed();

                __v
            };
                        __static
        }

    })
}

/// The static, initialised exactly once.
pub static DDEServer_10: std::sync::OnceLock<DDEServer_10_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_10_get() -> &'static DDEServerClass {
    &DDEServer_10.get_or_init(|| unsafe { __static_init_DDEServer_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_10_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_10.get_or_init(|| unsafe { __static_init_DDEServer_10() });
    &mut (*(cell as *const DDEServer_10_SyncCell<DDEServerClass> as *mut DDEServer_10_SyncCell<DDEServerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDE_Class_27_SyncCell<T>(T);
impl<T> std::ops::Deref for DDE_Class_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDE_Class_27_SyncCell<T> {}
unsafe impl<T> Send for DDE_Class_27_SyncCell<T> {}

unsafe fn __static_init_DDE_Class_27() -> DDE_Class_27_SyncCell<*mut Instance_Class> {
    DDE_Class_27_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static DDE_Class_27: std::sync::OnceLock<DDE_Class_27_SyncCell<*mut Instance_Class>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDE_Class_27_get() -> &'static *mut Instance_Class {
    &DDE_Class_27.get_or_init(|| unsafe { __static_init_DDE_Class_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDE_Class_27_get_mut() -> &'static mut *mut Instance_Class {
    let cell = DDE_Class_27.get_or_init(|| unsafe { __static_init_DDE_Class_27() });
    &mut (*(cell as *const DDE_Class_27_SyncCell<*mut Instance_Class> as *mut DDE_Class_27_SyncCell<*mut Instance_Class>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RA95AlreadyRunning_28_SyncCell<T>(T);
impl<T> std::ops::Deref for RA95AlreadyRunning_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RA95AlreadyRunning_28_SyncCell<T> {}
unsafe impl<T> Send for RA95AlreadyRunning_28_SyncCell<T> {}

unsafe fn __static_init_RA95AlreadyRunning_28() -> RA95AlreadyRunning_28_SyncCell<i32> {
    RA95AlreadyRunning_28_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RA95AlreadyRunning_28: std::sync::OnceLock<RA95AlreadyRunning_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RA95AlreadyRunning_28_get() -> &'static i32 {
    &RA95AlreadyRunning_28.get_or_init(|| unsafe { __static_init_RA95AlreadyRunning_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RA95AlreadyRunning_28_get_mut() -> &'static mut i32 {
    let cell = RA95AlreadyRunning_28.get_or_init(|| unsafe { __static_init_RA95AlreadyRunning_28() });
    &mut (*(cell as *const RA95AlreadyRunning_28_SyncCell<i32> as *mut RA95AlreadyRunning_28_SyncCell<i32>)).0
}
pub unsafe fn DDE_Callback_29(mut data: *mut u8, mut length: i32) -> i32 {
    return (unsafe {
        DDEServerClass::Callback(
            &raw mut (*DDEServer_10_get_mut()),
            data,
            length,
        )
    });
}

pub unsafe fn Send_Data_To_DDE_Server_30(
    mut data: *mut c_char,
    mut length: i32,
    mut packet_type: i32,
) -> i32 {
    if ((unsafe {
        let _arg0: *mut c_void =
            (*(*DDE_Class_27_get_mut())).remote_name;
        Instance_Class::Open_Poke_Connection(
            &raw mut (*(*DDE_Class_27_get_mut())),
            _arg0,
        )
    }) == (0))
    {
        (unsafe { WWDebugString_19((c"RA95 - Failed to connect for POKE!".as_ptr()).cast_mut()) });
        return (0);
    }
    let mut poke_data: *mut c_char = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(length as usize).wrapping_add(
            ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
        )).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    let mut poke_data_int: *mut i32 = (poke_data as *mut i32);
    (*poke_data_int) = ((unsafe {
        htonl_22(
            (((length as usize).wrapping_add(
                ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
            )) as u32),
        )
    }) as i32);
    (*(poke_data_int.offset((1) as isize))) = ((unsafe { htonl_22((packet_type as u32)) }) as i32);
    {
        let mut __tmp_3 = { (poke_data.offset((8) as isize) as *mut c_void) };
        let mut __tmp_4 = { (data as *const c_void) };
        let mut __tmp_5 = { (length as usize) };
        if __tmp_5 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
        }
        __tmp_3
    };
    if ((unsafe {
        Instance_Class::Poke_Server(
            &raw mut (*(*DDE_Class_27_get_mut())),
            (poke_data as *mut u8),
            ((unsafe { ntohl_20(((*poke_data_int) as u32)) }) as u64),
        )
    }) == (0))
    {
        (unsafe { WWDebugString_19((c"RA95 - POKE failed!\n".as_ptr()).cast_mut()) });
        (unsafe {
            Instance_Class::Close_Poke_Connection(
                &raw mut (*(*DDE_Class_27_get_mut())),
            )
        });
        {
            let mut __p = poke_data;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (0);
    }
    (unsafe {
        Instance_Class::Close_Poke_Connection(
            &raw mut (*(*DDE_Class_27_get_mut())),
        )
    });
    {
        let mut __p = poke_data;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return (1);
}
pub unsafe fn __cpp2rust_init_globals() {
    *Record_8_get();
    *MainWindow_1_get();
    let _ = GameTimer_2_get();
    *GameTimerInUse_3_get();
    *TimerSystemOn_0_get();
    *id_inst_5_get();
    *process_pokes_6_get();
    *ascii_name_7_get();
    let _ = DDEServer_10_get();
    *DDE_Class_27_get();
    *RA95AlreadyRunning_28_get();
}
