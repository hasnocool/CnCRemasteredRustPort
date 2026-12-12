extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct CNC_DDE_Record {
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
}
impl Default for CNC_DDE_Record {
    fn default() -> Self {
        unsafe {
            CNC_DDE_Record {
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
impl Instance_Class {}
pub static mut Record_4: std::cell::LazyCell<CNC_DDE_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_DDE_Record>::default() });
pub unsafe fn CNC_DDE_Record_Get_5() -> *mut CNC_DDE_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
        as *mut CNC_DDE_Record);
}
pub unsafe fn CNC_DDE_Record_Reset_6() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
            as *mut CNC_DDE_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_DDE_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
            as *mut CNC_DDE_Record) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_DDE_Connect_Result_Set_7(mut handle: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).ConnectResult = handle;
}
pub unsafe fn CNC_DDE_Transact_Result_Set_8(mut result: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactResult = result;
}
pub unsafe fn CNC_DDE_Disconnect_Result_Set_9(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).DisconnectResult = result;
}
pub unsafe fn CNC_DDE_Uninit_Result_Set_10(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).UninitResult = result;
}
pub unsafe fn DdeUninitialize_11(mut idInst: u64) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
        .UninitCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).UninitId = (idInst as u32);
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).UninitResult;
}
pub unsafe fn DdeConnect_12(
    mut idInst: u64,
    mut hszService: *mut ::libc::c_void,
    mut hszTopic: *mut ::libc::c_void,
    mut pcc: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
        .ConnectCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).ConnectId = (idInst as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).ConnectName = hszService;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).ConnectTopic = hszTopic;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).ConnectContext = pcc;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).ConnectResult;
}
pub unsafe fn DdeDisconnect_13(mut hConv: *mut ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
        .DisconnectCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).DisconnectHandle = hConv;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).DisconnectResult;
}
pub unsafe fn DdeClientTransaction_14(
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
        .TransactCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactLen = (cbDataSize as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactConv = hConv;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactTopic = hszItem;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactFormat = wFmt;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactType = wType;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactTimeout = (dwTimeout as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactDataLen =
        if ((n as usize) > (::std::mem::size_of::<[u8; 64]>())) {
            (::std::mem::size_of::<[u8; 64]>() as i32)
        } else {
            (n as i32)
        };
    if (!(pData).is_null())
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactDataLen) > (0))
    {
        {
            let mut __tmp_0 = { (pData as *const ::libc::c_void) };
            let mut __tmp_1 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactDataLen
                    as usize)
            };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
                        .TransactData
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_1,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4))
                .TransactData
                .as_mut_ptr() as *mut ::libc::c_void)
        };
    };
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_4)).TransactResult;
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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
        name1;
        name2;
        return;
    }
}
pub static mut id_inst_1: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| unsafe { 0_u64 });
pub static mut process_pokes_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ascii_name_3: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
impl Instance_Class {}
impl DestructibleUnsafe for Instance_Class {
    unsafe fn destroy(this: *mut Self) {
        (unsafe {
            DdeUninitialize_11((*std::cell::LazyCell::force_mut(&mut *&raw mut id_inst_1)))
        });
    }
}
impl Instance_Class {
    pub unsafe fn Enable_Callback(this: *mut Self, mut flag: i32) -> i32 {
        return ({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut process_pokes_2)) = flag;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut process_pokes_2))
        });
    }
}
impl Instance_Class {
    pub unsafe fn Test_Server_Running(this: *mut Self, mut name: *mut ::libc::c_void) -> i32 {
        if ((unsafe { Instance_Class::Open_Poke_Connection(this, name) }) == (1)) {
            (unsafe { Instance_Class::Close_Poke_Connection(this) });
            return (1);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Instance_Class {
    pub unsafe fn Open_Poke_Connection(this: *mut Self, mut name: *mut ::libc::c_void) -> i32 {
        (*this).conv_handle = (unsafe {
            DdeConnect_12(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut id_inst_1)),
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
            return (unsafe { DdeDisconnect_13(temp_handle) });
        } else {
            return (1);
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
            DdeClientTransaction_14(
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
            return (0);
        } else {
            return (1);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Instance_Class {
    pub unsafe fn dde_callback(
        mut dde_event: u32,
        mut uFmt: u32,
        mut _a2: *mut ::libc::c_void,
        mut hsz1: *mut ::libc::c_void,
        mut hsz2: *mut ::libc::c_void,
        mut hdata: *mut ::libc::c_void,
        mut _a6: u64,
        mut _a7: u64,
    ) -> *mut ::libc::c_void {
        dde_event;
        uFmt;
        hsz1;
        hsz2;
        hdata;
        return std::ptr::null_mut();
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_4);
    std::cell::LazyCell::force(&*&raw const id_inst_1);
    std::cell::LazyCell::force(&*&raw const process_pokes_2);
    std::cell::LazyCell::force(&*&raw const ascii_name_3);
}
