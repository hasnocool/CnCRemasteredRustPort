use std::ffi::{c_char, c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RTQ_NODE {
    pub rtqDatum: *mut c_void,
    pub rtqUpCtr: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TGAMEDEF {
    pub numPlayers: i32,
}
pub type ConnManClass_IPXConnTag = i32;
pub const ConnManClass_IPXConnTag_CONNECTION_NONE: ConnManClass_IPXConnTag = -1;
#[repr(C)]
#[derive(Clone)]
pub struct ConnManClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MPlayerManClass {
    pub _myAddr: i32,
    pub _Connections: [i32; 7],
    pub _ID: [i32; 7],
    pub _Names: [[c_char; 128]; 7],
    pub _nConnections: i32,
}
impl MPlayerManClass {
    /// `MPlayerManClass::MPlayerManClass` (`MPMGRD.CPP:60-76`): the VxD node
    /// size check, the LPC address, and the `CONNECT_MAX` clear loop.
    pub unsafe fn construct(this: *mut Self) {
        let mut size: u32 = 0;
        crate::MGenGetMasterNode(&raw mut size);
        if (size as usize) != ::std::mem::size_of::<RTQ_NODE>() {
            std::process::exit(-234);
        }
        (*this)._myAddr = crate::LPCGetMPAddr();
        (*this)._nConnections = 0;
        for i in 0..7 {
            (*this)._Connections[i as usize] = 0;
            cnc_strcpy((*this)._Names[i as usize].as_mut_ptr(), c"".as_ptr());
        }
    }
}

impl Default for MPlayerManClass {
    fn default() -> Self {
        unsafe {
            let mut __v: MPlayerManClass = std::mem::zeroed();
            MPlayerManClass::construct(&raw mut __v);
            __v
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct packet {
    pub address: u32,
    pub Data: [c_char; 1],
}
impl MPlayerManClass {
pub unsafe fn Send_Private_Message(
        this: *mut Self,
        mut buf: *mut c_void,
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
            n = (unsafe { crate::MGenMoveTo(0, 1) });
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
            let mut __tmp_0 = { ((*p).Data.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { (buf).cast_const() };
            let mut __tmp_2 = { (buflen as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
            }
            __tmp_0
        };
        (*n).rtqUpCtr =
            (((buflen as usize).wrapping_add((::std::mem::size_of::<u32>() as usize))) as u16);
        (unsafe { crate::MGenMoveTo(1, 3) });
        (unsafe { crate::PostWindowsMessage() });
        (unsafe { crate::Yield() });
        return 1;
    }
pub unsafe fn Get_Private_Message(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
        mut conn_id: *mut i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        if ({
            n = (unsafe { crate::MGenMoveTo(4, 1) });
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
            let mut __tmp_3 = { ((*p).Data.as_mut_ptr() as *const c_void) };
            let mut __tmp_4 = { (lentocpy as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, buf, __tmp_4)
            }
            buf
        };
        (*buflen) = lentocpy;
        (unsafe { crate::MGenMoveTo(1, 0) });
        return 1;
    }
pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
        mut _a2: i32,
        mut address: i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        'loop_: while ({
            n = (unsafe { crate::MGenMoveTo(0, 1) });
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
            let mut __tmp_5 = { ((*p).Data.as_mut_ptr() as *mut c_void) };
            let mut __tmp_6 = { (buf).cast_const() };
            let mut __tmp_7 = { (buflen as usize) };
            if __tmp_7 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
            }
            __tmp_5
        };
        (*n).rtqUpCtr =
            (((buflen as usize).wrapping_add((::std::mem::size_of::<u32>() as usize))) as u16);
        (unsafe { crate::MGenMoveTo(1, 16) });
        (unsafe { crate::PostWindowsMessage() });
        (unsafe { crate::Yield() });
        return 1;
    }
pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
        mut address: *mut i32,
    ) -> i32 {
        let mut n: *mut RTQ_NODE = std::ptr::null_mut();
        if ({
            n = (unsafe { crate::MGenMoveTo(17, 1) });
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
            let mut __tmp_8 = { ((*p).Data.as_mut_ptr() as *const c_void) };
            let mut __tmp_9 = { (lentocpy as usize) };
            if __tmp_9 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_8, buf, __tmp_9)
            }
            buf
        };
        (*buflen) = lentocpy;
        (unsafe { crate::MGenMoveTo(1, 0) });
        return 1;
    }
pub unsafe fn Service(this: *mut Self) -> i32 {
        return 1;
    }
pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut c_char,
        mut address: i32,
    ) -> i32 {
        (*this)._Connections[((*this)._nConnections) as usize] = address;
        (*this)._ID[((*this)._nConnections) as usize] = id;
        (unsafe {
            cnc_strcpy(
                (*this)._Names[((*this)._nConnections) as usize].as_mut_ptr(),
                (name).cast_const(),
            )
        });
        (*this)._nConnections.postfix_inc();
        return 1;
    }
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
                    let ___dest: *mut c_char = (*this)._Names[(i) as usize].as_mut_ptr();
                    let ___src: *const c_char =
                        ((*this)._Names[((i) + (1)) as usize].as_mut_ptr()).cast_const();
                    cnc_strcpy(___dest, ___src)
                });
            }
            i.postfix_inc();
        }
        (*this)._nConnections.postfix_dec();
        return 1;
    }
pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut c_char {
        let mut idx: i32 = (unsafe { MPlayerManClass::Connection_Index(this, id) });
        if ((idx) == (-1_i32)) {
            return std::ptr::null_mut();
        }
        return (*this)._Names[(idx) as usize].as_mut_ptr();
    }
pub unsafe fn Connection_Address(this: *mut Self, mut id: i32) -> i32 {
        let mut idx: i32 = (unsafe { MPlayerManClass::Connection_Index(this, id) });
        if ((idx) == (-1_i32)) {
            return (0);
        }
        return (*this)._Connections[(idx) as usize];
    }
pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return (*this)._nConnections;
    }
pub unsafe fn Connection_ID(this: *mut Self, mut index: i32) -> i32 {
        return (*this)._ID[(index) as usize];
    }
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
pub unsafe fn Global_Num_Send(this: *mut Self) -> i32 {
        return 0;
    }
pub unsafe fn Global_Num_Receive(this: *mut Self) -> i32 {
        return (unsafe { crate::MGenGetQueueCtr(17) });
    }
pub unsafe fn Private_Num_Send(this: *mut Self, mut _a0: i32) -> i32 {
        return 0;
    }
pub unsafe fn Private_Num_Receive(this: *mut Self, mut _a0: i32) -> i32 {
        return (unsafe { crate::MGenGetQueueCtr(4) });
    }
pub unsafe fn Reset_Response_Time(this: *mut Self) {}
pub unsafe fn Response_Time(this: *mut Self) -> u32 {
        return ((((160) * (60)) / (1000)) as u32);
    }
pub unsafe fn Set_Timing(this: *mut Self, mut _a0: u32, mut _a1: u32, mut _a2: u32) {}
pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: *mut *mut c_char,
        mut _a4: i32,
        mut _a5: i32,
    ) {
    }
pub unsafe fn Mono_Debug_Print(this: *mut Self, mut _a0: i32, mut _a1: i32) {}
pub unsafe fn Init(this: *mut Self) -> i32 {
        return 1;
    }
pub unsafe fn Find_Num_Connections(this: *mut Self) -> i32 {
        let mut game_def: TGAMEDEF = <TGAMEDEF>::default();
        let mut sz: i32 = (::std::mem::size_of::<TGAMEDEF>() as i32);
        (unsafe { crate::GetGameDef((&mut game_def as *mut TGAMEDEF), (&mut sz as *mut i32)) });
        return ((game_def.numPlayers) - (1));
    }
pub unsafe fn Flush_All(this: *mut Self) {
        (unsafe { crate::MGenFlushNodes(4, 0) });
        (unsafe { crate::MGenFlushNodes(17, 0) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
