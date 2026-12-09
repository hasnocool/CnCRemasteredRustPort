extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RTQ_NODE {
    pub rtqDatum: *mut ::libc::c_void,
    pub rtqUpCtr: u16,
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
    Default,
)]
pub struct TGAMEDEF {
    pub numPlayers: i32,
}
pub type ConnManClass_IPXConnTag = i32;
pub const ConnManClass_IPXConnTag_CONNECTION_NONE: ConnManClass_IPXConnTag = -1;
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
pub struct ConnManClass {}
impl DefaultConstructibleUnsafe for ConnManClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for ConnManClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct MPlayerManClass {
    _myAddr: i32,
    _Connections: [i32; 7],
    _ID: [i32; 7],
    _Names: [[libc::c_char; 128]; 7],
    _nConnections: i32,
}
impl DefaultConstructibleUnsafe for MPlayerManClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this)._myAddr).write(0_i32);
        (&raw mut (*this)._Connections).write([0_i32; 7]);
        (&raw mut (*this)._ID).write([0_i32; 7]);
        (&raw mut (*this)._Names).write([[(0 as libc::c_char); 128]; 7]);
        (&raw mut (*this)._nConnections).write(0_i32);
        let mut size: u32 = 0_u32;
        (unsafe { MGenGetMasterNode_0((&mut size as *mut u32)) });
        if ((size as usize) != (::std::mem::size_of::<RTQ_NODE>())) {
            libcc2rs::cpp2rust_exit(-234_i32);
        }
        (*this)._myAddr = (unsafe { LPCGetMPAddr_1() });
        (*this)._nConnections = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (7)) {
                'for_body: {
                    (*this)._Connections[(i) as usize] = 0;
                    (unsafe { strcpy_2((*this)._Names[(i) as usize].as_mut_ptr(), c"".as_ptr()) });
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for MPlayerManClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MPlayerManClass = <MPlayerManClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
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
    Default,
)]
pub struct packet {
    pub address: u32,
    pub Data: [libc::c_char; 1],
}
impl MPlayerManClass {
    pub unsafe fn Send_Private_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut _a2: i32,
        mut conn_id: i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        let mut idx: i32 = (unsafe { MPlayerManClass::Connection_Index(this, conn_id) });
        if (((*this)._nConnections) == (0)) {
            return (1);
        }
        'loop_: while ({
            n = (unsafe { MGenMoveTo_3(0, 1) });
            n
        })
        .is_null()
        {}
        let mut p: *mut packet = ((*n).rtqDatum as *mut packet);
        if ((conn_id) == (ConnManClass_IPXConnTag_CONNECTION_NONE as i32)) {
            (*p).address = 0_u32;
        } else {
            (*p).address = ((*this)._Connections[(idx) as usize] as u32);
        }
        {
            let mut __tmp_0 = { ((*p).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (buf).cast_const() };
            let mut __tmp_2 = { (buflen as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        (*n).rtqUpCtr =
            (((buflen as usize).wrapping_add((::std::mem::size_of::<u32>() as usize))) as u16);
        (unsafe { MGenMoveTo_3(1, 3) });
        (unsafe { PostWindowsMessage_4() });
        (unsafe { Yield_5() });
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Get_Private_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut conn_id: *mut i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        if ({
            n = (unsafe { MGenMoveTo_3(4, 1) });
            n
        })
        .is_null()
        {
            (*buflen) = 0;
            return 0;
        }
        let mut p: *mut packet = ((*n).rtqDatum as *mut packet);
        let mut lentocpy: i32 = ((((*n).rtqUpCtr as usize)
            .wrapping_sub((::std::mem::size_of::<u32>() as usize)))
            as i32);
        (*conn_id) = (ConnManClass_IPXConnTag_CONNECTION_NONE as i32);
        i = 0;
        'loop_: while ((i) < ((*this)._nConnections)) {
            'for_body: {
                if (((*p).address) == ((*this)._Connections[(i) as usize] as u32)) {
                    (*conn_id) = (*this)._ID[(i) as usize];
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        {
            let mut __tmp_3 = { ((*p).Data.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_4 = { (lentocpy as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, buf, __tmp_4)
            }
            buf
        };
        (*buflen) = lentocpy;
        (unsafe { MGenMoveTo_3(1, 0) });
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut _a2: i32,
        mut address: i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        'loop_: while ({
            n = (unsafe { MGenMoveTo_3(0, 1) });
            n
        })
        .is_null()
        {}
        let mut p: *mut packet = ((*n).rtqDatum as *mut packet);
        if ((address) == (0)) {
            (*p).address = 0_u32;
        } else {
            (*p).address = (address as u32);
        }
        {
            let mut __tmp_5 = { ((*p).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_6 = { (buf).cast_const() };
            let mut __tmp_7 = { (buflen as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
        (*n).rtqUpCtr =
            (((buflen as usize).wrapping_add((::std::mem::size_of::<u32>() as usize))) as u16);
        (unsafe { MGenMoveTo_3(1, 16) });
        (unsafe { PostWindowsMessage_4() });
        (unsafe { Yield_5() });
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut address: *mut i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        if ({
            n = (unsafe { MGenMoveTo_3(17, 1) });
            n
        })
        .is_null()
        {
            (*buflen) = 0;
            return 0;
        }
        let mut p: *mut packet = ((*n).rtqDatum as *mut packet);
        let mut lentocpy: i32 = ((((*n).rtqUpCtr as usize)
            .wrapping_sub((::std::mem::size_of::<u32>() as usize)))
            as i32);
        if !(address).is_null() {
            if (((*p).address) == (0_u32)) {
                (*address) = 0;
            } else {
                (*address) = ((*p).address as i32);
            }
        }
        {
            let mut __tmp_8 = { ((*p).Data.as_mut_ptr() as *const ::libc::c_void) };
            let mut __tmp_9 = { (lentocpy as usize) };
            if __tmp_9 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, buf, __tmp_9)
            }
            buf
        };
        (*buflen) = lentocpy;
        (unsafe { MGenMoveTo_3(1, 0) });
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Service(this: *mut Self) -> i32 {
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut libc::c_char,
        mut address: i32,
    ) -> i32 {
        (*this)._Connections[((*this)._nConnections) as usize] = address;
        (*this)._ID[((*this)._nConnections) as usize] = id;
        (unsafe {
            strcpy_2(
                (*this)._Names[((*this)._nConnections) as usize].as_mut_ptr(),
                (name).cast_const(),
            )
        });
        (*this)._nConnections.postfix_inc();
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Delete_Connection(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        let mut idx: i32 = (unsafe { MPlayerManClass::Connection_Index(this, id) });
        if ((idx) == (-1_i32)) {
            return 0;
        }
        i = idx;
        'loop_: while ((i) < (((*this)._nConnections) - (1))) {
            'for_body: {
                (*this)._Connections[(i) as usize] = (*this)._Connections[((i) + (1)) as usize];
                (*this)._ID[(i) as usize] = (*this)._ID[((i) + (1)) as usize];
                (unsafe {
                    let ___dest: *mut libc::c_char = (*this)._Names[(i) as usize].as_mut_ptr();
                    let ___src: *const libc::c_char =
                        ((*this)._Names[((i) + (1)) as usize].as_mut_ptr()).cast_const();
                    strcpy_2(___dest, ___src)
                });
            }
            i.postfix_inc();
        }
        (*this)._nConnections.postfix_dec();
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut libc::c_char {
        let mut idx: i32 = (unsafe { MPlayerManClass::Connection_Index(this, id) });
        if ((idx) == (-1_i32)) {
            return std::ptr::null_mut();
        }
        return (*this)._Names[(idx) as usize].as_mut_ptr();
    }
}
impl MPlayerManClass {
    pub unsafe fn Connection_Address(this: *mut Self, mut id: i32) -> i32 {
        let mut idx: i32 = (unsafe { MPlayerManClass::Connection_Index(this, id) });
        if ((idx) == (-1_i32)) {
            return (0);
        }
        return (*this)._Connections[(idx) as usize];
    }
}
impl MPlayerManClass {
    pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return (*this)._nConnections;
    }
}
impl MPlayerManClass {
    pub unsafe fn Connection_ID(this: *mut Self, mut index: i32) -> i32 {
        return (*this)._ID[(index) as usize];
    }
}
impl MPlayerManClass {
    pub unsafe fn Connection_Index(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this)._nConnections)) {
            'for_body: {
                if (((*this)._ID[(i) as usize]) == (id)) {
                    return i;
                }
            }
            i.postfix_inc();
        }
        return -1_i32;
    }
}
impl MPlayerManClass {
    pub unsafe fn Global_Num_Send(this: *mut Self) -> i32 {
        return 0;
    }
}
impl MPlayerManClass {
    pub unsafe fn Global_Num_Receive(this: *mut Self) -> i32 {
        return (unsafe { MGenGetQueueCtr_6(17) });
    }
}
impl MPlayerManClass {
    pub unsafe fn Private_Num_Send(this: *mut Self, mut _a0: i32) -> i32 {
        return 0;
    }
}
impl MPlayerManClass {
    pub unsafe fn Private_Num_Receive(this: *mut Self, mut _a0: i32) -> i32 {
        return (unsafe { MGenGetQueueCtr_6(4) });
    }
}
impl MPlayerManClass {
    pub unsafe fn Reset_Response_Time(this: *mut Self) {}
}
impl MPlayerManClass {
    pub unsafe fn Response_Time(this: *mut Self) -> u32 {
        return ((((160) * (60)) / (1000)) as u32);
    }
}
impl MPlayerManClass {
    pub unsafe fn Set_Timing(this: *mut Self, mut _a0: u32, mut _a1: u32, mut _a2: u32) {}
}
impl MPlayerManClass {
    pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: *mut *mut libc::c_char,
        mut _a4: i32,
        mut _a5: i32,
    ) {
    }
}
impl MPlayerManClass {
    pub unsafe fn Mono_Debug_Print(this: *mut Self, mut _a0: i32, mut _a1: i32) {}
}
impl MPlayerManClass {
    pub unsafe fn Init(this: *mut Self) -> i32 {
        return 1;
    }
}
impl MPlayerManClass {
    pub unsafe fn Find_Num_Connections(this: *mut Self) -> i32 {
        let mut game_def: TGAMEDEF = <TGAMEDEF>::default();
        let mut sz: i32 = (::std::mem::size_of::<TGAMEDEF>() as i32);
        (unsafe { GetGameDef_7((&mut game_def as *mut TGAMEDEF), (&mut sz as *mut i32)) });
        return ((game_def.numPlayers) - (1));
    }
}
impl MPlayerManClass {
    pub unsafe fn Flush_All(this: *mut Self) {
        (unsafe { MGenFlushNodes_8(4, 0) });
        (unsafe { MGenFlushNodes_8(17, 0) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
