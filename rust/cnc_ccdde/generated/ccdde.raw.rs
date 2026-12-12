extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut TimerSystemOn_0)) != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
}
impl DestructibleUnsafe for TimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TimerClass::construct(this, BaseTimerEnum_BT_SYSTEM, 0);
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct CNC_CCDDE_Record {
    pub DebugCalls: i32,
    pub DebugMsgs: [[libc::c_char; 128]; 8],
    pub UninitCalls: i32,
    pub UninitId: u32,
    pub UninitResult: i32,
    pub ConnectCalls: i32,
    pub ConnectId: u32,
    pub ConnectName: *mut ::libc::c_void,
    pub ConnectTopic: *mut ::libc::c_void,
    pub ConnectContext: *mut ::libc::c_void,
    pub ConnectResult: *mut ::libc::c_void,
    pub DisconnectCalls: i32,
    pub DisconnectHandle: *mut ::libc::c_void,
    pub DisconnectResult: i32,
    pub TransactCalls: i32,
    pub TransactLen: u32,
    pub TransactConv: *mut ::libc::c_void,
    pub TransactTopic: *mut ::libc::c_void,
    pub TransactFormat: u32,
    pub TransactType: u32,
    pub TransactTimeout: u32,
    pub TransactResult: *mut ::libc::c_void,
    pub TransactData: [u8; 64],
    pub TransactDataLen: i32,
    pub InstCtorCalls: i32,
    pub InstCtorName1: [libc::c_char; 32],
    pub InstCtorName2: [libc::c_char; 32],
    pub EnableCbCalls: i32,
    pub EnableCbLast: i32,
    pub TimerTicks: i32,
}
impl Default for CNC_CCDDE_Record {
    fn default() -> Self {
        unsafe {
            CNC_CCDDE_Record {
                DebugCalls: 0_i32,
                DebugMsgs: [[(0 as libc::c_char); 128]; 8],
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
                InstCtorName1: [(0 as libc::c_char); 32],
                InstCtorName2: [(0 as libc::c_char); 32],
                EnableCbCalls: 0_i32,
                EnableCbLast: 0_i32,
                TimerTicks: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct Instance_Class {
    pub instance: *mut ::libc::c_void,
    pub hwnd: *mut ::libc::c_void,
    pub remote_name: *mut ::libc::c_void,
    pub local_name: *mut ::libc::c_void,
    pub system_topic: *mut ::libc::c_void,
    pub poke_topic: *mut ::libc::c_void,
    pub poke_item: *mut ::libc::c_void,
    pub conv_handle: *mut ::libc::c_void,
    pub dde_error: i32,
}
impl Instance_Class {
    pub unsafe fn construct(
        this: *mut Self,
        mut name1: *mut libc::c_char,
        mut name2: *mut libc::c_char,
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
            .InstCtorCalls
            .postfix_inc();
        if !(name1).is_null() {
            let mut i: u32 = 0_u32;
            'loop_: while ((*name1.offset((i) as isize)) != 0)
                && ((i as usize)
                    < ((::std::mem::size_of::<[libc::c_char; 32]>() as usize)
                        .wrapping_sub(1_usize)))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).InstCtorName1
                    [(i) as usize] = (*name1.offset((i) as isize));
                i.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).InstCtorName1
                [(i) as usize] = (0 as libc::c_char);
        }
        if !(name2).is_null() {
            let mut i: u32 = 0_u32;
            'loop_: while ((*name2.offset((i) as isize)) != 0)
                && ((i as usize)
                    < ((::std::mem::size_of::<[libc::c_char; 32]>() as usize)
                        .wrapping_sub(1_usize)))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).InstCtorName2
                    [(i) as usize] = (*name2.offset((i) as isize));
                i.postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).InstCtorName2
                [(i) as usize] = (0 as libc::c_char);
        }
        name1;
        name2;
        return;
    }
}
pub type anon_9 = u32;
pub const anon_9_DDE_PACKET_START_MPLAYER_GAME: anon_9 = 0;
pub const anon_9_DDE_PACKET_GAME_RESULTS: anon_9 = 1;
pub const anon_9_DDE_PACKET_HEART_BEAT: anon_9 = 2;
pub const anon_9_DDE_TICKLE: anon_9 = 3;
pub const anon_9_DDE_CONNECTION_FAILED: anon_9 = 4;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct DDEServerClass {
    MPlayerGameInfo: *mut libc::c_char,
    MPlayerGameInfoLength: i32,
    IsEnabled: i32,
    LastHeartbeat: i32,
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info_Length(this: *mut Self) -> i32 {
        return ((*this).MPlayerGameInfoLength);
    }
}
pub static mut Record_8: std::cell::LazyCell<CNC_CCDDE_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_CCDDE_Record>::default() });
pub static mut MainWindow_1: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameTimer_2: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut GameTimer_2))
        });
        __static
    }
});
pub static mut GameTimerInUse_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TimerSystemOn_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn CNC_CCDDE_Record_Get_11() -> *mut CNC_CCDDE_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
        as *mut CNC_CCDDE_Record);
}
pub unsafe fn CNC_CCDDE_Record_Reset_12() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
            as *mut CNC_CCDDE_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_CCDDE_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
            as *mut CNC_CCDDE_Record) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_CCDDE_Connect_Result_Set_13(mut handle: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).ConnectResult = handle;
}
pub unsafe fn CNC_CCDDE_Transact_Result_Set_14(mut result: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactResult = result;
}
pub unsafe fn CNC_CCDDE_Disconnect_Result_Set_15(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).DisconnectResult = result;
}
pub unsafe fn CNC_CCDDE_Uninit_Result_Set_16(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).UninitResult = result;
}
pub unsafe fn CNC_CCDDE_Timer_Ticks_Set_17(mut ticks: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TimerTicks = ticks;
}
pub unsafe fn CNC_CCDDE_GameTimerInUse_Set_18(mut in_use: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimerInUse_3)) = ((in_use) != (0));
}
pub unsafe fn WWDebugString_19(mut string: *mut libc::c_char) {
    let mut slot: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).DebugCalls;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
        .DebugCalls
        .postfix_inc();
    if ((slot) < (8)) && (!(string).is_null()) {
        let mut i: u32 = 0_u32;
        'loop_: while ((*string.offset((i) as isize)) != 0)
            && ((i as usize)
                < ((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).DebugMsgs[(slot) as usize]
                [(i) as usize] = (*string.offset((i) as isize));
            i.postfix_inc();
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).DebugMsgs[(slot) as usize]
            [(i) as usize] = (0 as libc::c_char);
    }
}
pub unsafe fn ntohl_20(mut value: u32) -> u32 {
    return (unsafe { __builtin_bswap32_21(value) });
}
pub unsafe fn htonl_22(mut value: u32) -> u32 {
    return (unsafe { __builtin_bswap32_21(value) });
}
pub unsafe fn DdeUninitialize_23(mut idInst: u64) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
        .UninitCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).UninitId = (idInst as u32);
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).UninitResult;
}
pub unsafe fn DdeConnect_24(
    mut idInst: u64,
    mut hszService: *mut ::libc::c_void,
    mut hszTopic: *mut ::libc::c_void,
    mut pcc: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
        .ConnectCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).ConnectId = (idInst as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).ConnectName = hszService;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).ConnectTopic = hszTopic;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).ConnectContext = pcc;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).ConnectResult;
}
pub unsafe fn DdeDisconnect_25(mut hConv: *mut ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
        .DisconnectCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).DisconnectHandle = hConv;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).DisconnectResult;
}
pub unsafe fn DdeClientTransaction_26(
    mut pData: *mut u8,
    mut cbDataSize: u64,
    mut hConv: *mut ::libc::c_void,
    mut hszItem: *mut ::libc::c_void,
    mut wFmt: u32,
    mut wType: u32,
    mut dwTimeout: u64,
    mut pdwResult: *mut u64,
) -> *mut ::libc::c_void {
    let mut n: u32 = (cbDataSize as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
        .TransactCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactLen = (cbDataSize as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactConv = hConv;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactTopic = hszItem;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactFormat = wFmt;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactType = wType;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactTimeout = (dwTimeout as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactDataLen =
        if ((n as usize) > (::std::mem::size_of::<[u8; 64]>())) {
            (::std::mem::size_of::<[u8; 64]>() as i32)
        } else {
            (n as i32)
        };
    if (!(pData).is_null())
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactDataLen) > (0))
    {
        {
            let mut __tmp_0 = { (pData as *const ::libc::c_void) };
            let mut __tmp_1 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactDataLen
                    as usize)
            };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
                        .TransactData
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_1,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
                .TransactData
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    };
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TransactResult;
}
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).TimerTicks;
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return (*this).Accumulated;
    }
}
impl TimerClass {
    pub unsafe fn Stop(this: *mut Self) -> i32 {
        let mut time: i32 = (unsafe { TimerClass::Time(this) });
        (*this).Started = 0;
        return time;
    }
}
impl TimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1));
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
impl TimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Started = 0;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this) });
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
pub static mut id_inst_5: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 0_u64 });
pub static mut process_pokes_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ascii_name_7: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
impl Instance_Class {}
impl DestructibleUnsafe for Instance_Class {
    unsafe fn destroy(this: *mut Self) {
        (unsafe {
            DdeUninitialize_23((*std::cell::LazyCell::force_mut(&mut *&raw mut id_inst_5)))
        });
    }
}
impl Instance_Class {
    pub unsafe fn Enable_Callback(this: *mut Self, mut flag: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8))
            .EnableCbCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_8)).EnableCbLast = flag;
        return ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut process_pokes_6)) = flag;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut process_pokes_6))
        });
    }
}
impl Instance_Class {
    pub unsafe fn Test_Server_Running(this: *mut Self, mut name: *mut ::libc::c_void) -> i32 {
        if ((unsafe { Instance_Class::Open_Poke_Connection(this, name) }) == (1)) {
            (unsafe { Instance_Class::Close_Poke_Connection(this) });
            return 1;
        } else {
            return 0;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Instance_Class {
    pub unsafe fn Open_Poke_Connection(this: *mut Self, mut name: *mut ::libc::c_void) -> i32 {
        (*this).conv_handle = (unsafe {
            DdeConnect_24(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut id_inst_5)),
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
}
impl Instance_Class {
    pub unsafe fn Close_Poke_Connection(this: *mut Self) -> i32 {
        if !((*this).conv_handle).is_null() {
            let mut temp_handle: *mut ::libc::c_void = (*this).conv_handle;
            (*this).conv_handle = std::ptr::null_mut();
            return (unsafe { DdeDisconnect_25(temp_handle) });
        } else {
            return 1;
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Instance_Class {
    pub unsafe fn Poke_Server(
        this: *mut Self,
        mut poke_data: *mut u8,
        mut poke_length: u64,
    ) -> i32 {
        if (unsafe {
            let _hConv: *mut ::libc::c_void = (*this).conv_handle;
            let _hszItem: *mut ::libc::c_void = (*this).poke_topic;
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
impl DefaultConstructibleUnsafe for DDEServerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MPlayerGameInfo).write(std::ptr::null_mut());
        (&raw mut (*this).MPlayerGameInfoLength).write(0_i32);
        (&raw mut (*this).IsEnabled).write(0_i32);
        (&raw mut (*this).LastHeartbeat).write(0_i32);
        (*this).MPlayerGameInfo = std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27)) = {
            let __p: *mut Instance_Class = Box::leak(Box::new(<Instance_Class>::zero_init()));
            Instance_Class::construct(
                __p,
                (c"REDALERT".as_ptr()).cast_mut(),
                (c"WCHAT".as_ptr()).cast_mut(),
            );
            __p
        };
        (unsafe {
            Instance_Class::Enable_Callback(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
                1,
            )
        });
        (*this).IsEnabled = 1;
        if ((unsafe {
            let _arg0: *mut ::libc::c_void =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))).local_name;
            Instance_Class::Test_Server_Running(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
                _arg0,
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RA95AlreadyRunning_28)) = 1;
        } else {
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut DDEServer_10: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut DDEServer_10,
                ))
            });
            __static
        }
    });
pub static mut DDE_Class_27: std::cell::LazyCell<*mut Instance_Class> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut RA95AlreadyRunning_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn DDE_Callback_29(mut data: *mut u8, mut length: i32) -> i32 {
    return (unsafe {
        DDEServerClass::Callback(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_10)),
            data,
            length,
        )
    });
}
impl DDEServerClass {
    pub unsafe fn Enable(this: *mut Self) {
        if !((*this).IsEnabled != 0) {
            (unsafe {
                Instance_Class::Enable_Callback(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
                    1,
                )
            });
            (*this).IsEnabled = 1;
        }
    }
}
impl DDEServerClass {
    pub unsafe fn Disable(this: *mut Self) {
        if ((*this).IsEnabled != 0) {
            (unsafe {
                Instance_Class::Enable_Callback(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
                    0,
                )
            });
            (*this).IsEnabled = 0;
        }
    }
}
impl DestructibleUnsafe for DDEServerClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { DDEServerClass::Delete_MPlayer_Game_Info(this) });
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27));
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl DDEServerClass {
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
                        (*this).MPlayerGameInfo = Box::leak(
                            (0..(((actual_length) + (1)) as usize))
                                .map(|_| (0 as libc::c_char))
                                .collect::<Box<[libc::c_char]>>(),
                        );
                        {
                            let mut __tmp_0 = { ((*this).MPlayerGameInfo as *mut ::libc::c_void) };
                            let mut __tmp_1 = { (data as *const ::libc::c_void) };
                            let mut __tmp_2 = { (actual_length as usize) };
                            if __tmp_2 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                            }
                            __tmp_0
                        };
                        (*((*this).MPlayerGameInfo.offset((actual_length) as isize))) =
                            (0 as libc::c_char);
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
                        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimerInUse_3)) {
                            (*this).LastHeartbeat = (unsafe {
                                TimerClass::Time(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GameTimer_2,
                                    )),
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
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut libc::c_char {
        return ((*this).MPlayerGameInfo);
    }
}
impl DDEServerClass {
    pub unsafe fn Delete_MPlayer_Game_Info(this: *mut Self) {
        if !((*this).MPlayerGameInfo).is_null() {
            {
                let __p = (*this).MPlayerGameInfo;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            (*this).MPlayerGameInfo = std::ptr::null_mut();
        }
    }
}
impl DDEServerClass {
    pub unsafe fn Time_Since_Heartbeat(this: *mut Self) -> i32 {
        return ((unsafe {
            TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GameTimer_2)))
        }) - ((*this).LastHeartbeat));
    }
}
pub unsafe fn Send_Data_To_DDE_Server_30(
    mut data: *mut libc::c_char,
    mut length: i32,
    mut packet_type: i32,
) -> i32 {
    if ((unsafe {
        let _arg0: *mut ::libc::c_void =
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))).remote_name;
        Instance_Class::Open_Poke_Connection(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
            _arg0,
        )
    }) == (0))
    {
        (unsafe { WWDebugString_19((c"RA95 - Failed to connect for POKE!".as_ptr()).cast_mut()) });
        return (0);
    }
    let mut poke_data: *mut libc::c_char = Box::leak(
        (0..(length as usize).wrapping_add(
            ((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as usize),
        ))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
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
        let mut __tmp_3 = { (poke_data.offset((8) as isize) as *mut ::libc::c_void) };
        let mut __tmp_4 = { (data as *const ::libc::c_void) };
        let mut __tmp_5 = { (length as usize) };
        if __tmp_5 != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
        }
        __tmp_3
    };
    if ((unsafe {
        Instance_Class::Poke_Server(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
            (poke_data as *mut u8),
            ((unsafe { ntohl_20(((*poke_data_int) as u32)) }) as u64),
        )
    }) == (0))
    {
        (unsafe { WWDebugString_19((c"RA95 - POKE failed!\n".as_ptr()).cast_mut()) });
        (unsafe {
            Instance_Class::Close_Poke_Connection(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
            )
        });
        {
            let __p = poke_data;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return (0);
    }
    (unsafe {
        Instance_Class::Close_Poke_Connection(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DDE_Class_27))),
        )
    });
    {
        let __p = poke_data;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return (1);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_8);
    std::cell::LazyCell::force(&*&raw const MainWindow_1);
    std::cell::LazyCell::force(&*&raw const GameTimer_2);
    std::cell::LazyCell::force(&*&raw const GameTimerInUse_3);
    std::cell::LazyCell::force(&*&raw const TimerSystemOn_0);
    std::cell::LazyCell::force(&*&raw const id_inst_5);
    std::cell::LazyCell::force(&*&raw const process_pokes_6);
    std::cell::LazyCell::force(&*&raw const ascii_name_7);
    std::cell::LazyCell::force(&*&raw const DDEServer_10);
    std::cell::LazyCell::force(&*&raw const DDE_Class_27);
    std::cell::LazyCell::force(&*&raw const RA95AlreadyRunning_28);
}
