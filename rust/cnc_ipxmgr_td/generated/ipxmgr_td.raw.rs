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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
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
    Default,
)]
pub struct IPXHEADER {
    pub CheckSum: u16,
    pub Length: u16,
    pub TransportControl: u8,
    pub PacketType: u8,
    pub DestNetworkNumber: [u8; 4],
    pub DestNetworkNode: [u8; 6],
    pub DestNetworkSocket: u16,
    pub SourceNetworkNumber: [u8; 4],
    pub SourceNetworkNode: [u8; 6],
    pub SourceNetworkSocket: u16,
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
pub struct anon_0 {
    pub Buffer: [u8; 4],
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
pub struct ECB {
    pub Link_Address: *mut ::libc::c_void,
    pub Event_Service_Routine: Option<unsafe fn()>,
    pub InUse: u8,
    pub CompletionCode: u8,
    pub SocketNumber: u16,
    pub ConnectionID: u16,
    pub RestOfWorkspace: u16,
    pub DriverWorkspace: [u8; 12],
    pub ImmediateAddress: [u8; 6],
    pub PacketCount: u16,
    pub Frags: [anon_0; 1],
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
pub struct CommHeaderType {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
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
pub struct SendQueueType {
    pub IsActive: u32,
    pub IsACK: u32,
    pub FirstTime: u32,
    pub LastTime: u32,
    pub SendCount: u32,
    pub BufLen: i32,
    pub Buffer: *mut libc::c_char,
    pub ExtraLen: i32,
    pub ExtraBuffer: *mut libc::c_char,
}
pub unsafe fn IPX_SPX_Installed_1() -> i32 {
    return (unsafe { cnc_ipxmgr_td_ipx_spx_installed_2() });
}
pub unsafe fn IPX_Get_Connection_Number_3() -> i32 {
    return (unsafe { cnc_ipxmgr_td_ipx_get_connection_number_4() });
}
pub unsafe fn IPX_Get_Outstanding_Buffer95_5(mut buf: *mut u8) -> i32 {
    return (unsafe { cnc_ipxmgr_td_ipx_get_outstanding_buffer95_6(buf) });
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    NetworkNumber: [u8; 4],
    NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn Set_Address_2(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 4_usize)
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 6_usize)
            }
            __tmp_2
        };
    }
    pub unsafe fn Set_Address_3(this: *mut Self, mut header: *mut IPXHEADER) {
        if !(header).is_null() {
            {
                let mut __tmp_4 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_5 =
                    { ((*header).SourceNetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
                if 4_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, 4_usize)
                }
                __tmp_4
            };
            {
                let mut __tmp_6 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_7 =
                    { ((*header).SourceNetworkNode.as_mut_ptr() as *const ::libc::c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, 6_usize)
                }
                __tmp_6
            };
        } else {
            {
                let mut __tmp_8 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_8 as *mut u8;
                for offset in 0..4_usize {
                    *byte_0.offset(offset as isize) = 1 as u8;
                }
                __tmp_8
            };
            {
                let mut __tmp_9 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_9 as *mut u8;
                for offset in 0..6_usize {
                    *byte_0.offset(offset as isize) = 1 as u8;
                }
                __tmp_9
            };
        }
    }
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_10 = { (net as *mut ::libc::c_void) };
            let mut __tmp_11 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, 4_usize)
            }
            __tmp_10
        };
        {
            let mut __tmp_12 = { (node as *mut ::libc::c_void) };
            let mut __tmp_13 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, 6_usize)
            }
            __tmp_12
        };
    }
    pub unsafe fn Is_Broadcast(this: *mut Self) -> i32 {
        return (((((((((((((*this).NetworkNumber[(0) as usize] as i32) == (255))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (255)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (255)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(0) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(1) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(2) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(3) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(4) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(5) as usize] as i32) == (255))) as i32);
    }
    pub unsafe fn operator_eq(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        if ((((((*this).NetworkNumber[(0) as usize] as i32) == (0))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (0)))
            || ((((((*addr).NetworkNumber[(0) as usize] as i32) == (0))
                && (((*addr).NetworkNumber[(1) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(2) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(3) as usize] as i32) == (0)))
        {
            return if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
            {
                1
            } else {
                0
            };
        } else {
            return if ((({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
                && (({
                    let sa = core::slice::from_raw_parts(
                        ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let sb = core::slice::from_raw_parts(
                        ((*addr).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) == (0)))
            {
                1
            } else {
                0
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NetworkNumber).write(<[u8; 4]>::default());
        (&raw mut (*this).NodeAddress).write(<[u8; 6]>::default());
        (*this).NetworkNumber[(0) as usize] = 255_u8;
        (*this).NetworkNumber[(1) as usize] = 255_u8;
        (*this).NetworkNumber[(2) as usize] = 255_u8;
        (*this).NetworkNumber[(3) as usize] = 255_u8;
        (*this).NodeAddress[(0) as usize] = 255_u8;
        (*this).NodeAddress[(1) as usize] = 255_u8;
        (*this).NodeAddress[(2) as usize] = 255_u8;
        (*this).NodeAddress[(3) as usize] = 255_u8;
        (*this).NodeAddress[(4) as usize] = 255_u8;
        (*this).NodeAddress[(5) as usize] = 255_u8;
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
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
pub struct CommBufferClass {
    pub ScriptSlot: i32,
}
impl CommBufferClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut extralen: i32,
    ) {
        (&raw mut (*this).ScriptSlot).write(0_i32);
        (*this).ScriptSlot = (unsafe { cnc_ipxmgr_td_queue_slot_create_7() });
    }
    pub unsafe fn Num_Send(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxmgr_td_queue_num_send_8((*this).ScriptSlot) });
    }
    pub unsafe fn Max_Send(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxmgr_td_queue_max_send_9((*this).ScriptSlot) });
    }
    pub unsafe fn Num_Receive(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxmgr_td_queue_num_receive_10((*this).ScriptSlot) });
    }
    pub unsafe fn Avg_Response_Time(this: *mut Self) -> u32 {
        return (unsafe { cnc_ipxmgr_td_queue_avg_response_time_11((*this).ScriptSlot) });
    }
    pub unsafe fn Reset_Response_Time(this: *mut Self) {
        (unsafe { cnc_ipxmgr_td_queue_reset_response_time_12((*this).ScriptSlot) });
    }
    pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut type_offset: i32,
        mut type_size: i32,
        mut names: *mut *mut libc::c_char,
        mut maxnames: i32,
    ) {
        (unsafe {
            cnc_ipxmgr_td_queue_configure_debug_13(
                (*this).ScriptSlot,
                type_offset,
                type_size,
                if !(names).is_null() {
                    (*names.offset((0) as isize)).cast_const()
                } else {
                    std::ptr::null()
                },
                maxnames,
            )
        });
    }
    pub unsafe fn Mono_Debug_Print(this: *mut Self, mut refresh: i32) {
        (unsafe { cnc_ipxmgr_td_queue_mono_debug_print_14((*this).ScriptSlot, refresh) });
    }
    pub unsafe fn UnQueue_Send(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut index: i32,
    ) {
        (unsafe { cnc_ipxmgr_td_queue_unqueue_send_15((*this).ScriptSlot) });
    }
    pub unsafe fn Get_Send(this: *mut Self, mut index: i32) -> *mut SendQueueType {
        return ((unsafe { cnc_ipxmgr_td_queue_get_send_16((*this).ScriptSlot, index) })
            as *mut SendQueueType);
    }
}
impl DestructibleUnsafe for CommBufferClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub type ConnectionClass_ConnectionEnum = u32;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_ACK: ConnectionClass_ConnectionEnum = 0;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK: ConnectionClass_ConnectionEnum = 1;
pub const ConnectionClass_ConnectionEnum_PACKET_ACK: ConnectionClass_ConnectionEnum = 2;
pub const ConnectionClass_ConnectionEnum_PACKET_COUNT: ConnectionClass_ConnectionEnum = 3;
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
pub struct ConnectionClass {}
pub type IPXConnClass_IPXConnTag = i32;
pub const IPXConnClass_IPXConnTag_CONN_NAME_MAX: IPXConnClass_IPXConnTag = 40;
pub const IPXConnClass_IPXConnTag_CONNECTION_NONE: IPXConnClass_IPXConnTag = -1;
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
pub struct IPXConnClass {
    pub Queue: *mut CommBufferClass,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    pub Address: IPXAddressClass,
    pub ImmediateAddress: [u8; 6],
    pub Immed_Set: i32,
    pub ID: i32,
    pub Name: [libc::c_char; 40],
    pub ConnSlot: i32,
}
impl IPXConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut magicnum: u16,
        mut address: *mut IPXAddressClass,
        mut id: i32,
        mut name: *mut libc::c_char,
        mut extralen: i32,
    ) {
        (&raw mut (*this).Queue).write(std::ptr::null_mut());
        (&raw mut (*this).MagicNum).write(0_u16);
        (&raw mut (*this).RetryDelta).write(0_u32);
        (&raw mut (*this).MaxRetries).write(0_u32);
        (&raw mut (*this).Timeout).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Address);
        (&raw mut (*this).ImmediateAddress).write(<[u8; 6]>::default());
        (&raw mut (*this).Immed_Set).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 40]);
        (&raw mut (*this).ConnSlot).write(0_i32);
        (*this).MagicNum = magicnum;
        (*this).RetryDelta = 2_u32;
        (*this).MaxRetries = (-1_i32 as u32);
        (*this).Timeout = 60_u32;
        (*this).Queue = {
            let __p: *mut CommBufferClass = Box::leak(Box::new(<CommBufferClass>::zero_init()));
            CommBufferClass::construct(__p, numrecieve, numsend, maxlen, extralen);
            __p
        };
        if !(address).is_null() {
            (*this).Address = (*address);
        }
        (*this).ID = id;
        (unsafe { strcpy_17((*this).Name.as_mut_ptr(), (name).cast_const()) });
        (*this).ConnSlot = (*(*this).Queue).ScriptSlot;
        (unsafe {
            let _slot: i32 = (*this).ConnSlot;
            let _id: i32 = (*this).ID;
            let _name: *const libc::c_char = ((*this).Name.as_mut_ptr()).cast_const();
            let _is_broadcast: i32 =
                (unsafe { IPXAddressClass::Is_Broadcast(&raw mut (*this).Address) });
            let _magic: u16 = (*this).MagicNum;
            cnc_ipxmgr_td_conn_create_record_18(
                _slot,
                _id,
                _name,
                if !(address).is_null() { 1 } else { 0 },
                _is_broadcast,
                _magic,
                maxlen,
            )
        });
    }
    pub unsafe fn Init(this: *mut Self) {
        (unsafe { cnc_ipxmgr_td_conn_init_record_19((*this).ConnSlot) });
    }
    pub unsafe fn Send_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut ack_req: i32,
    ) -> i32 {
        return (unsafe {
            cnc_ipxmgr_td_conn_send_packet_20((*this).ConnSlot, buf, buflen, ack_req)
        });
    }
    pub unsafe fn Get_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
    ) -> i32 {
        return (unsafe { cnc_ipxmgr_td_conn_get_packet_21((*this).ConnSlot, buf, buflen) });
    }
    pub unsafe fn Receive_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
    ) -> i32 {
        return (unsafe { cnc_ipxmgr_td_conn_receive_packet_22((*this).ConnSlot, buf, buflen) });
    }
    pub unsafe fn Service(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxmgr_td_conn_service_23((*this).ConnSlot) });
    }
    pub unsafe fn Magic_Num(this: *mut Self) -> u16 {
        return ((*this).MagicNum);
    }
    pub unsafe fn Set_Retry_Delta(this: *mut Self, mut delta: u32) {
        (*this).RetryDelta = delta;
    }
    pub unsafe fn Set_Max_Retries(this: *mut Self, mut retries: u32) {
        (*this).MaxRetries = retries;
    }
    pub unsafe fn Set_TimeOut(this: *mut Self, mut t: u32) {
        (*this).Timeout = t;
    }
    pub unsafe fn Configure(
        mut socket: u16,
        mut conn_num: i32,
        mut listen_ecb: *mut ECB,
        mut send_ecb: *mut ECB,
        mut listen_header: *mut IPXHEADER,
        mut send_header: *mut IPXHEADER,
        mut listen_buf: *mut libc::c_char,
        mut send_buf: *mut libc::c_char,
        mut handler_rm_ptr: i32,
        mut maxpacketlen: i32,
    ) {
        let mut mask: i32 = 0;
        if !(listen_ecb).is_null() {
            mask |= 1;
        }
        if !(send_ecb).is_null() {
            mask |= 2;
        }
        if !(listen_header).is_null() {
            mask |= 4;
        }
        if !(send_header).is_null() {
            mask |= 8;
        }
        if !(listen_buf).is_null() {
            mask |= 16;
        }
        if !(send_buf).is_null() {
            mask |= 32;
        }
        (unsafe {
            cnc_ipxmgr_td_conn_configure_record_24(
                socket,
                conn_num,
                (handler_rm_ptr as i32),
                maxpacketlen,
                mask,
            )
        });
    }
    pub unsafe fn Start_Listening() -> i32 {
        return (unsafe { cnc_ipxmgr_td_conn_start_listening_25() });
    }
    pub unsafe fn Stop_Listening() -> i32 {
        return (unsafe { cnc_ipxmgr_td_conn_stop_listening_26() });
    }
}
impl DestructibleUnsafe for IPXConnClass {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).Queue;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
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
pub struct GlobalHeaderType {
    pub Header: CommHeaderType,
    pub ProductID: u16,
}
pub type IPXGlobalConnClass_GlobalConnectionEnum = u32;
pub const IPXGlobalConnClass_GlobalConnectionEnum_GLOBAL_MAGICNUM:
    IPXGlobalConnClass_GlobalConnectionEnum = 4661;
pub const IPXGlobalConnClass_GlobalConnectionEnum_COMMAND_AND_CONQUER:
    IPXGlobalConnClass_GlobalConnectionEnum = 43521;
pub const IPXGlobalConnClass_GlobalConnectionEnum_COMMAND_AND_CONQUER0:
    IPXGlobalConnClass_GlobalConnectionEnum = 43520;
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
pub struct IPXGlobalConnClass {
    pub Queue: *mut CommBufferClass,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    pub Address: IPXAddressClass,
    pub ImmediateAddress: [u8; 6],
    pub Immed_Set: i32,
    pub ID: i32,
    pub Name: [libc::c_char; 40],
    pub ConnSlot: i32,
    pub ProductID: u16,
    pub BridgeNet: [u8; 4],
    pub BridgeNode: [u8; 6],
    pub IsBridge: i32,
}
impl IPXGlobalConnClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut numsend: i32,
        mut numrecieve: i32,
        mut maxlen: i32,
        mut product_id: u16,
    ) {
        (&raw mut (*this).Queue).write(std::ptr::null_mut());
        (&raw mut (*this).MagicNum).write(0_u16);
        (&raw mut (*this).RetryDelta).write(0_u32);
        (&raw mut (*this).MaxRetries).write(0_u32);
        (&raw mut (*this).Timeout).write(0_u32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Address);
        (&raw mut (*this).ImmediateAddress).write(<[u8; 6]>::default());
        (&raw mut (*this).Immed_Set).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 40]);
        (&raw mut (*this).ConnSlot).write(0_i32);
        (&raw mut (*this).ProductID).write(0_u16);
        (&raw mut (*this).BridgeNet).write(<[u8; 4]>::default());
        (&raw mut (*this).BridgeNode).write(<[u8; 6]>::default());
        (&raw mut (*this).IsBridge).write(0_i32);
        (*this).MagicNum = (IPXGlobalConnClass_GlobalConnectionEnum_GLOBAL_MAGICNUM as u16);
        (*this).RetryDelta = 2_u32;
        (*this).MaxRetries = (-1_i32 as u32);
        (*this).Timeout = 60_u32;
        (*this).Queue = {
            let __p: *mut CommBufferClass = Box::leak(Box::new(<CommBufferClass>::zero_init()));
            CommBufferClass::construct(
                __p,
                numrecieve,
                numsend,
                (((maxlen) + (::std::mem::size_of::<GlobalHeaderType>() as i32))
                    - (::std::mem::size_of::<CommHeaderType>() as i32)),
                (::std::mem::size_of::<IPXAddressClass>() as i32),
            );
            __p
        };
        (*this).ID = 0;
        (unsafe { strcpy_17((*this).Name.as_mut_ptr(), c"".as_ptr()) });
        (*this).ConnSlot = (*(*this).Queue).ScriptSlot;
        (unsafe {
            let _slot: i32 = (*this).ConnSlot;
            let _id: i32 = (*this).ID;
            let _name: *const libc::c_char = ((*this).Name.as_mut_ptr()).cast_const();
            let _is_broadcast: i32 =
                (unsafe { IPXAddressClass::Is_Broadcast(&raw mut (*this).Address) });
            let _magic: u16 = (*this).MagicNum;
            cnc_ipxmgr_td_conn_create_record_18(
                _slot,
                _id,
                _name,
                0,
                _is_broadcast,
                _magic,
                (((maxlen) + (::std::mem::size_of::<GlobalHeaderType>() as i32))
                    - (::std::mem::size_of::<CommHeaderType>() as i32)),
            )
        });
        (*this).ProductID = product_id;
        (*this).IsBridge = 0;
    }
    pub unsafe fn Send_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut address: *mut IPXAddressClass,
        mut ack_req: i32,
    ) -> i32 {
        return (unsafe {
            cnc_ipxmgr_td_global_send_packet_27(
                (*this).ConnSlot,
                buf,
                buflen,
                (address as *mut ::libc::c_void),
                ack_req,
            )
        });
    }
    pub unsafe fn Receive_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut address: *mut IPXAddressClass,
    ) -> i32 {
        return (unsafe {
            cnc_ipxmgr_td_global_receive_packet_28(
                (*this).ConnSlot,
                buf,
                buflen,
                (address as *mut ::libc::c_void),
            )
        });
    }
    pub unsafe fn Get_Packet(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut address: *mut IPXAddressClass,
        mut product_id: *mut u16,
    ) -> i32 {
        return (unsafe {
            cnc_ipxmgr_td_global_get_packet_29(
                (*this).ConnSlot,
                buf,
                buflen,
                (address as *mut ::libc::c_void),
                product_id,
            )
        });
    }
    pub unsafe fn Set_Bridge(this: *mut Self, mut bridge: *mut u8) {
        {
            let mut __tmp_14 = { ((*this).BridgeNet.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_15 = { (bridge as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_15, __tmp_14, 4_usize)
            }
            __tmp_14
        };
        {
            let mut __tmp_16 = { ((*this).BridgeNode.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_16 as *mut u8;
            for offset in 0..6_usize {
                *byte_0.offset(offset as isize) = 255 as u8;
            }
            __tmp_16
        };
        (*this).IsBridge = 1;
        (unsafe {
            let _slot: i32 = (*this).ConnSlot;
            let _bridge: *mut u8 = (*this).BridgeNet.as_mut_ptr();
            cnc_ipxmgr_td_global_set_bridge_record_30(_slot, _bridge)
        });
    }
    pub unsafe fn Magic_Num(this: *mut Self) -> u16 {
        return ((*this).MagicNum);
    }
    pub unsafe fn Set_Retry_Delta(this: *mut Self, mut delta: u32) {
        (*this).RetryDelta = delta;
    }
    pub unsafe fn Set_Max_Retries(this: *mut Self, mut retries: u32) {
        (*this).MaxRetries = retries;
    }
    pub unsafe fn Set_TimeOut(this: *mut Self, mut t: u32) {
        (*this).Timeout = t;
    }
    pub unsafe fn Init(this: *mut Self) {
        (unsafe { cnc_ipxmgr_td_conn_init_record_19((*this).ConnSlot) });
    }
    pub unsafe fn Service(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxmgr_td_conn_service_23((*this).ConnSlot) });
    }
}
impl DestructibleUnsafe for IPXGlobalConnClass {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).Queue;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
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
pub struct TcpipManagerClass {}
impl TcpipManagerClass {
    pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return (unsafe { cnc_ipxmgr_td_winsock_connected_31() });
    }
    pub unsafe fn Read(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut buffer_len: i32,
    ) -> i32 {
        return (unsafe { cnc_ipxmgr_td_winsock_read_32(buffer, buffer_len) });
    }
}
pub unsafe fn cnc_ipxmgr_td_game_to_play_obj_34() -> *mut i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut game_to_play_35)) =
        (unsafe { cnc_ipxmgr_td_game_to_play_abi_36() });
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut game_to_play_35));
}
static mut game_to_play_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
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
pub struct SpecialStub {
    pub IsFromWChat: i32,
}
pub unsafe fn cnc_ipxmgr_td_special_obj_37() -> *mut SpecialStub {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut special_38)).IsFromWChat =
        (unsafe { cnc_ipxmgr_td_special_from_wchat_abi_39() });
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut special_38));
}
static mut special_38: std::cell::LazyCell<SpecialStub> =
    std::cell::LazyCell::new(|| unsafe { <SpecialStub>::default() });
pub unsafe fn Mono_Set_Cursor_40(mut x: i32, mut y: i32) {
    (unsafe { cnc_ipxmgr_td_mono_set_cursor_41(x, y) });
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
struct IPXManagerClass_RealModeDataType {
    pub Marker1: i16,
    pub ListenECB: ECB,
    pub NumBufs: i16,
    pub BufferFlags: *mut libc::c_char,
    pub PacketSize: i16,
    pub FirstPacketBuf: *mut IPXHEADER,
    pub CurIndex: i16,
    pub CurPacketBuf: *mut IPXHEADER,
    pub FuncOffset: i16,
    pub Semaphore: libc::c_char,
    pub ReEntrantCount: i16,
    pub StackPtr: i16,
    pub StackSeg: i16,
    pub StackPtr_int: i16,
    pub StackSeg_int: i16,
    pub StackCheck: i16,
    pub Stack: [i16; 256],
    pub StackSpace: i16,
    pub Marker2: i16,
}
impl Default for IPXManagerClass_RealModeDataType {
    fn default() -> Self {
        unsafe {
            IPXManagerClass_RealModeDataType {
                Marker1: 0_i16,
                ListenECB: <ECB>::default(),
                NumBufs: 0_i16,
                BufferFlags: std::ptr::null_mut(),
                PacketSize: 0_i16,
                FirstPacketBuf: std::ptr::null_mut(),
                CurIndex: 0_i16,
                CurPacketBuf: std::ptr::null_mut(),
                FuncOffset: 0_i16,
                Semaphore: (0 as libc::c_char),
                ReEntrantCount: 0_i16,
                StackPtr: 0_i16,
                StackSeg: 0_i16,
                StackPtr_int: 0_i16,
                StackSeg_int: 0_i16,
                StackCheck: 0_i16,
                Stack: [0_i16; 256],
                StackSpace: 0_i16,
                Marker2: 0_i16,
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct IPXManagerClass {
    IPXStatus: u32,
    Listening: u32,
    RealMemAllocd: u32,
    Glb_MaxPacketLen: i32,
    Glb_NumPackets: i32,
    Pvt_MaxPacketLen: i32,
    Pvt_NumPackets: i32,
    ProductID: u16,
    Socket: u16,
    ConnectionNum: i32,
    Connection: [*mut IPXConnClass; 6],
    NumConnections: i32,
    GlobalChannel: *mut IPXGlobalConnClass,
    CurConnection: i32,
    RetryDelta: u32,
    MaxRetries: u32,
    Timeout: u32,
    NumBufs: i32,
    PacketLen: i32,
    FullPacketLen: i32,
    Selector: u16,
    Segment: u16,
    RealMemSize: i32,
    RealModeData: *mut IPXManagerClass_RealModeDataType,
    Handler: i32,
    ListenECB: *mut ECB,
    FirstHeaderBuf: *mut IPXHEADER,
    FirstDataBuf: *mut libc::c_char,
    CurIndex: i32,
    CurHeaderBuf: *mut IPXHEADER,
    CurDataBuf: *mut libc::c_char,
    SendECB: *mut ECB,
    SendHeader: *mut IPXHEADER,
    SendBuf: *mut libc::c_char,
    BufferFlags: *mut libc::c_char,
    SendOverflows: i32,
    ReceiveOverflows: i32,
    BadConnection: i32,
}
impl IPXManagerClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut glb_maxlen: i32,
        mut pvt_maxlen: i32,
        mut glb_num_packets: i32,
        mut pvt_num_packets: i32,
        mut socket: u16,
        mut product_id: u16,
    ) {
        (&raw mut (*this).IPXStatus).write(0_u32);
        (&raw mut (*this).Listening).write(0_u32);
        (&raw mut (*this).RealMemAllocd).write(0_u32);
        (&raw mut (*this).Glb_MaxPacketLen).write(0_i32);
        (&raw mut (*this).Glb_NumPackets).write(0_i32);
        (&raw mut (*this).Pvt_MaxPacketLen).write(0_i32);
        (&raw mut (*this).Pvt_NumPackets).write(0_i32);
        (&raw mut (*this).ProductID).write(0_u16);
        (&raw mut (*this).Socket).write(0_u16);
        (&raw mut (*this).ConnectionNum).write(0_i32);
        (&raw mut (*this).Connection).write([std::ptr::null_mut(); 6]);
        (&raw mut (*this).NumConnections).write(0_i32);
        (&raw mut (*this).GlobalChannel).write(std::ptr::null_mut());
        (&raw mut (*this).CurConnection).write(0_i32);
        (&raw mut (*this).RetryDelta).write(0_u32);
        (&raw mut (*this).MaxRetries).write(0_u32);
        (&raw mut (*this).Timeout).write(0_u32);
        (&raw mut (*this).NumBufs).write(0_i32);
        (&raw mut (*this).PacketLen).write(0_i32);
        (&raw mut (*this).FullPacketLen).write(0_i32);
        (&raw mut (*this).Selector).write(0_u16);
        (&raw mut (*this).Segment).write(0_u16);
        (&raw mut (*this).RealMemSize).write(0_i32);
        (&raw mut (*this).RealModeData).write(std::ptr::null_mut());
        (&raw mut (*this).Handler).write(0_i32);
        (&raw mut (*this).ListenECB).write(std::ptr::null_mut());
        (&raw mut (*this).FirstHeaderBuf).write(std::ptr::null_mut());
        (&raw mut (*this).FirstDataBuf).write(std::ptr::null_mut());
        (&raw mut (*this).CurIndex).write(0_i32);
        (&raw mut (*this).CurHeaderBuf).write(std::ptr::null_mut());
        (&raw mut (*this).CurDataBuf).write(std::ptr::null_mut());
        (&raw mut (*this).SendECB).write(std::ptr::null_mut());
        (&raw mut (*this).SendHeader).write(std::ptr::null_mut());
        (&raw mut (*this).SendBuf).write(std::ptr::null_mut());
        (&raw mut (*this).BufferFlags).write(std::ptr::null_mut());
        (&raw mut (*this).SendOverflows).write(0_i32);
        (&raw mut (*this).ReceiveOverflows).write(0_i32);
        (&raw mut (*this).BadConnection).write(0_i32);
        let mut i: i32 = 0_i32;
        if ((unsafe { IPX_SPX_Installed_1() }) == (0)) {
            (*this).IPXStatus = 0_u32;
        } else {
            (*this).IPXStatus = 1_u32;
        }
        (*this).Listening = 0_u32;
        (*this).RealMemAllocd = 0_u32;
        (*this).Glb_MaxPacketLen = glb_maxlen;
        (*this).Glb_NumPackets = glb_num_packets;
        (*this).Pvt_MaxPacketLen = pvt_maxlen;
        (*this).Pvt_NumPackets = pvt_num_packets;
        (*this).ProductID = product_id;
        (*this).Socket = (((((socket as u32) & (255_u32)) << (8))
            | (((socket as u32) & (65280_u32)) >> (8))) as u16);
        if ((*this).IPXStatus != 0) {
            (*this).ConnectionNum = (unsafe { IPX_Get_Connection_Number_3() });
        } else {
            (*this).ConnectionNum = 0;
        }
        (*this).NumConnections = 0;
        (*this).CurConnection = 0;
        i = 0;
        'loop_: while ((i) < (6)) {
            'for_body: {
                (*this).Connection[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
        (*this).GlobalChannel = std::ptr::null_mut();
        (*this).SendOverflows = 0;
        (*this).ReceiveOverflows = 0;
        (*this).BadConnection = (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32);
        (*this).RetryDelta = 2_u32;
        (*this).MaxRetries = (-1_i32 as u32);
        (*this).Timeout = 60_u32;
    }
}
impl IPXManagerClass {}
impl DestructibleUnsafe for IPXManagerClass {
    unsafe fn destroy(this: *mut Self) {
        let mut i: i32 = 0_i32;
        if ((*this).Listening != 0) {
            (unsafe { IPXConnClass::Stop_Listening() });
            (*this).Listening = 0_u32;
        }
        if !((*this).GlobalChannel).is_null() {
            {
                let __p = (*this).GlobalChannel;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).GlobalChannel = std::ptr::null_mut();
        }
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                {
                    let __p = (*this).Connection[(i) as usize];
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*this).Connection[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
        (*this).NumConnections = 0;
        if ((*this).RealMemAllocd != 0) {
            (unsafe { IPXManagerClass::Free_RealMode_Mem(this) });
            (*this).RealMemAllocd = 0_u32;
        }
    }
}
impl IPXManagerClass {
    pub unsafe fn Init(this: *mut Self) -> i32 {
        let mut i: i32 = 0_i32;
        if !((*(unsafe { cnc_ipxmgr_td_game_to_play_obj_34() })) == (4)) {
            if !((*this).IPXStatus != 0) {
                return ((false) as i32);
            }
            if ((*this).Listening != 0) {
                (unsafe { IPXConnClass::Stop_Listening() });
                (*this).Listening = 0_u32;
            }
            if ((*this).RealMemAllocd != 0) {
                (unsafe { IPXManagerClass::Free_RealMode_Mem(this) });
                (*this).RealMemAllocd = 0_u32;
            }
        } else {
            (*this).IPXStatus = 1_u32;
        }
        if !((*this).GlobalChannel).is_null() {
            {
                let __p = (*this).GlobalChannel;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).GlobalChannel = std::ptr::null_mut();
        }
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                {
                    let __p = (*this).Connection[(i) as usize];
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*this).Connection[(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
        (*this).NumConnections = 0;
        if !((*(unsafe { cnc_ipxmgr_td_game_to_play_obj_34() })) == (4)) {
            if !((unsafe { IPXManagerClass::Alloc_RealMode_Mem(this) }) != 0) {
                return ((false) as i32);
            }
            (*this).RealMemAllocd = 1_u32;
        }
        (*this).GlobalChannel = {
            let __p: *mut IPXGlobalConnClass =
                Box::leak(Box::new(<IPXGlobalConnClass>::zero_init()));
            IPXGlobalConnClass::construct(
                __p,
                (*this).Glb_NumPackets,
                (*this).Glb_NumPackets,
                (*this).Glb_MaxPacketLen,
                (*this).ProductID,
            );
            __p
        };
        if !(!((*this).GlobalChannel).is_null()) {
            return ((false) as i32);
        }
        (unsafe { IPXGlobalConnClass::Init(&raw mut (*(*this).GlobalChannel)) });
        (unsafe {
            let _delta: u32 = (*this).RetryDelta;
            IPXGlobalConnClass::Set_Retry_Delta(&raw mut (*(*this).GlobalChannel), _delta)
        });
        (unsafe {
            let _retries: u32 = (*this).MaxRetries;
            IPXGlobalConnClass::Set_Max_Retries(&raw mut (*(*this).GlobalChannel), _retries)
        });
        (unsafe {
            let _t: u32 = (*this).Timeout;
            IPXGlobalConnClass::Set_TimeOut(&raw mut (*(*this).GlobalChannel), _t)
        });
        (unsafe {
            let _socket: u16 = (*this).Socket;
            let _conn_num: i32 = (*this).ConnectionNum;
            let _listen_ecb: *mut ECB = (*this).ListenECB;
            let _send_ecb: *mut ECB = (*this).SendECB;
            let _listen_header: *mut IPXHEADER = (*this).FirstHeaderBuf;
            let _send_header: *mut IPXHEADER = (*this).SendHeader;
            let _listen_buf: *mut libc::c_char = (*this).FirstDataBuf;
            let _send_buf: *mut libc::c_char = (*this).SendBuf;
            let _handler_rm_ptr: i32 = (*this).Handler;
            let _maxpacketlen: i32 = (*this).PacketLen;
            IPXConnClass::Configure(
                _socket,
                _conn_num,
                _listen_ecb,
                _send_ecb,
                _listen_header,
                _send_header,
                _listen_buf,
                _send_buf,
                _handler_rm_ptr,
                _maxpacketlen,
            )
        });
        if !((*(unsafe { cnc_ipxmgr_td_game_to_play_obj_34() })) == (4)) {
            if !((unsafe { IPXConnClass::Start_Listening() }) != 0) {
                return ((false) as i32);
            }
        }
        (*this).Listening = 1_u32;
        return ((true) as i32);
    }
}
impl IPXManagerClass {
    pub unsafe fn Is_IPX(this: *mut Self) -> i32 {
        return (((*this).IPXStatus) as i32);
    }
}
impl IPXManagerClass {
    pub unsafe fn Set_Timing(
        this: *mut Self,
        mut retrydelta: u32,
        mut maxretries: u32,
        mut timeout: u32,
    ) {
        let mut i: i32 = 0_i32;
        (*this).RetryDelta = retrydelta;
        (*this).MaxRetries = maxretries;
        (*this).Timeout = timeout;
        if !((*this).GlobalChannel).is_null() {
            (unsafe {
                let _delta: u32 = (*this).RetryDelta;
                IPXGlobalConnClass::Set_Retry_Delta(&raw mut (*(*this).GlobalChannel), _delta)
            });
            (unsafe {
                let _retries: u32 = (*this).MaxRetries;
                IPXGlobalConnClass::Set_Max_Retries(&raw mut (*(*this).GlobalChannel), _retries)
            });
            (unsafe {
                let _t: u32 = (*this).Timeout;
                IPXGlobalConnClass::Set_TimeOut(&raw mut (*(*this).GlobalChannel), _t)
            });
        }
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                (unsafe {
                    let _delta: u32 = (*this).RetryDelta;
                    IPXConnClass::Set_Retry_Delta(
                        &raw mut (*(*this).Connection[(i) as usize]),
                        _delta,
                    )
                });
                (unsafe {
                    let _retries: u32 = (*this).MaxRetries;
                    IPXConnClass::Set_Max_Retries(
                        &raw mut (*(*this).Connection[(i) as usize]),
                        _retries,
                    )
                });
                (unsafe {
                    let _t: u32 = (*this).Timeout;
                    IPXConnClass::Set_TimeOut(&raw mut (*(*this).Connection[(i) as usize]), _t)
                });
            }
            i.postfix_inc();
        }
    }
}
impl IPXManagerClass {
    pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut libc::c_char,
        mut address: *mut IPXAddressClass,
    ) -> bool {
        if !((*this).IPXStatus != 0) {
            return (false);
        }
        if (((*this).NumConnections) == (6)) {
            return (false);
        }
        (*this).Connection[((*this).NumConnections) as usize] = {
            let __p: *mut IPXConnClass = Box::leak(Box::new(<IPXConnClass>::zero_init()));
            IPXConnClass::construct(
                __p,
                (*this).Pvt_NumPackets,
                (*this).Pvt_NumPackets,
                (*this).Pvt_MaxPacketLen,
                (*this).ProductID,
                address,
                id,
                name,
                0,
            );
            __p
        };
        if !(!((*this).Connection[((*this).NumConnections) as usize]).is_null()) {
            return (false);
        }
        (unsafe {
            IPXConnClass::Init(&raw mut (*(*this).Connection[((*this).NumConnections) as usize]))
        });
        (unsafe {
            let _delta: u32 = (*this).RetryDelta;
            IPXConnClass::Set_Retry_Delta(
                &raw mut (*(*this).Connection[((*this).NumConnections) as usize]),
                _delta,
            )
        });
        (unsafe {
            let _retries: u32 = (*this).MaxRetries;
            IPXConnClass::Set_Max_Retries(
                &raw mut (*(*this).Connection[((*this).NumConnections) as usize]),
                _retries,
            )
        });
        (unsafe {
            let _t: u32 = (*this).Timeout;
            IPXConnClass::Set_TimeOut(
                &raw mut (*(*this).Connection[((*this).NumConnections) as usize]),
                _t,
            )
        });
        (*this).NumConnections.postfix_inc();
        return (true);
    }
}
impl IPXManagerClass {
    pub unsafe fn Delete_Connection(this: *mut Self, mut id: i32) -> bool {
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        if !((*this).IPXStatus != 0) {
            return (false);
        }
        if (((*this).NumConnections) == (0)) {
            return (false);
        }
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if (((*(*this).Connection[(i) as usize]).ID) == (id)) {
                    {
                        let __p = (*this).Connection[(i) as usize];
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    j = i;
                    'loop_: while ((j) < (((*this).NumConnections) - (1))) {
                        'for_body: {
                            (*this).Connection[(j) as usize] =
                                (*this).Connection[((j) + (1)) as usize];
                        }
                        j.postfix_inc();
                    }
                    (*this).NumConnections.postfix_dec();
                    if (((*this).CurConnection) >= ((*this).NumConnections)) {
                        (*this).CurConnection = 0;
                    }
                    return (true);
                }
            }
            i.postfix_inc();
        }
        return (false);
    }
}
impl IPXManagerClass {
    pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return ((*this).NumConnections);
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_ID(this: *mut Self, mut index: i32) -> i32 {
        if ((index) >= (0)) && ((index) < ((*this).NumConnections)) {
            return ((*(*this).Connection[(index) as usize]).ID);
        } else {
            return ((IPXConnClass_IPXConnTag_CONNECTION_NONE) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut libc::c_char {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if (((*(*this).Connection[(i) as usize]).ID) == (id)) {
                    return ((*(*this).Connection[(i) as usize]).Name).as_mut_ptr();
                }
            }
            i.postfix_inc();
        }
        return std::ptr::null_mut();
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_Address(this: *mut Self, mut id: i32) -> *mut IPXAddressClass {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if (((*(*this).Connection[(i) as usize]).ID) == (id)) {
                    return (&mut (*(*this).Connection[(i) as usize]).Address
                        as *mut IPXAddressClass);
                }
            }
            i.postfix_inc();
        }
        return std::ptr::null_mut();
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_Index(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if (((*(*this).Connection[(i) as usize]).ID) == (id)) {
                    return (i);
                }
            }
            i.postfix_inc();
        }
        return ((IPXConnClass_IPXConnTag_CONNECTION_NONE) as i32);
    }
}
impl IPXManagerClass {
    pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut ack_req: i32,
        mut address: *mut IPXAddressClass,
    ) -> i32 {
        let mut rc: i32 = 0_i32;
        if (!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)) {
            return ((false) as i32);
        }
        rc = (unsafe {
            IPXGlobalConnClass::Send_Packet(
                &raw mut (*(*this).GlobalChannel),
                buf,
                buflen,
                address,
                ack_req,
            )
        });
        if !(rc != 0) {
            (*this).SendOverflows.postfix_inc();
        }
        return (rc);
    }
}
impl IPXManagerClass {
    pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut address: *mut IPXAddressClass,
        mut product_id: *mut u16,
    ) -> i32 {
        if (!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)) {
            return ((false) as i32);
        }
        return (unsafe {
            IPXGlobalConnClass::Get_Packet(
                &raw mut (*(*this).GlobalChannel),
                buf,
                buflen,
                address,
                product_id,
            )
        });
    }
}
impl IPXManagerClass {
    pub unsafe fn Send_Private_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut ack_req: i32,
        mut conn_id: i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        let mut connect_idx: i32 = 0_i32;
        if ((!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)))
            || (((*this).NumConnections) == (0))
        {
            return ((false) as i32);
        }
        if ((conn_id) == (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32)) {
            i = 0;
            'loop_: while ((i) < ((*this).NumConnections)) {
                'for_body: {
                    if ((unsafe {
                        CommBufferClass::Num_Send(
                            &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                        )
                    }) == (unsafe {
                        CommBufferClass::Max_Send(
                            &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                        )
                    })) {
                        (*this).SendOverflows.postfix_inc();
                        return ((false) as i32);
                    }
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < ((*this).NumConnections)) {
                'for_body: {
                    (unsafe {
                        IPXConnClass::Send_Packet(
                            &raw mut (*(*this).Connection[(i) as usize]),
                            buf,
                            buflen,
                            ack_req,
                        )
                    });
                }
                i.postfix_inc();
            }
            return ((true) as i32);
        } else {
            connect_idx = (unsafe { IPXManagerClass::Connection_Index(this, conn_id) });
            if ((connect_idx) == (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32)) {
                (*this).SendOverflows.postfix_inc();
                return ((false) as i32);
            }
            if ((unsafe {
                CommBufferClass::Num_Send(
                    &raw mut (*(*(*this).Connection[(connect_idx) as usize]).Queue),
                )
            }) == (unsafe {
                CommBufferClass::Max_Send(
                    &raw mut (*(*(*this).Connection[(connect_idx) as usize]).Queue),
                )
            })) {
                (*this).SendOverflows.postfix_inc();
                return ((false) as i32);
            }
            (unsafe {
                IPXConnClass::Send_Packet(
                    &raw mut (*(*this).Connection[(connect_idx) as usize]),
                    buf,
                    buflen,
                    ack_req,
                )
            });
            return ((true) as i32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXManagerClass {
    pub unsafe fn Get_Private_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut conn_id: *mut i32,
    ) -> i32 {
        let mut i: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        let mut c_id: i32 = 0_i32;
        if ((!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)))
            || (((*this).NumConnections) == (0))
        {
            return ((false) as i32);
        }
        if (((*this).CurConnection) >= ((*this).NumConnections)) {
            (*this).CurConnection = 0;
        }
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                rc = (unsafe {
                    IPXConnClass::Get_Packet(
                        &raw mut (*(*this).Connection[((*this).CurConnection) as usize]),
                        buf,
                        buflen,
                    )
                });
                c_id = (*(*this).Connection[((*this).CurConnection) as usize]).ID;
                (*this).CurConnection.postfix_inc();
                if (((*this).CurConnection) >= ((*this).NumConnections)) {
                    (*this).CurConnection = 0;
                }
                if (rc != 0) {
                    (*conn_id) = c_id;
                    return ((true) as i32);
                }
            }
            i.postfix_inc();
        }
        return ((false) as i32);
    }
}
impl IPXManagerClass {
    pub unsafe fn Service(this: *mut Self) -> i32 {
        let mut rc: i32 = 1;
        let mut i: i32 = 0_i32;
        let mut packet: *mut CommHeaderType = std::ptr::null_mut();
        let mut packetlen: i32 = 0_i32;
        object_unsafe!(address, IPXAddressClass);
        let mut temp_receive_buffer: [u8; 1024] = [0_u8; 1024];
        let mut recv_length: i32 = 0_i32;
        if ((unsafe {
            TcpipManagerClass::Get_Connected(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_33)),
            )
        }) != 0)
        {
            'loop_: while (({
                recv_length = (unsafe {
                    TcpipManagerClass::Read(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_33)),
                        (temp_receive_buffer.as_mut_ptr() as *mut ::libc::c_void),
                        1024,
                    )
                });
                recv_length
            }) != (0))
            {
                (*this).CurHeaderBuf = std::ptr::null_mut();
                (*this).CurDataBuf = ((&mut temp_receive_buffer[(0) as usize] as *mut u8) as *mut u8
                    as *mut libc::c_char);
                packetlen = recv_length;
                (unsafe { IPXAddressClass::Set_Address_3(&raw mut address, (*this).CurHeaderBuf) });
                packet = ((*this).CurDataBuf as *mut CommHeaderType);
                if (((*packet).MagicNumber as i32)
                    == ((unsafe {
                        IPXGlobalConnClass::Magic_Num(&raw mut (*(*this).GlobalChannel))
                    }) as i32))
                {
                    if !((unsafe {
                        IPXGlobalConnClass::Receive_Packet(
                            &raw mut (*(*this).GlobalChannel),
                            (packet as *mut ::libc::c_void),
                            packetlen,
                            (&mut address as *mut IPXAddressClass),
                        )
                    }) != 0)
                    {
                        (*this).ReceiveOverflows.postfix_inc();
                    }
                } else {
                    if (((*packet).MagicNumber as i32) == ((*this).ProductID as i32)) {
                        i = 0;
                        'loop_: while ((i) < ((*this).NumConnections)) {
                            'for_body: {
                                if ((unsafe {
                                    IPXAddressClass::operator_eq(
                                        &raw mut (*(*this).Connection[(i) as usize]).Address,
                                        &mut address,
                                    )
                                }) != 0)
                                {
                                    if !((unsafe {
                                        IPXConnClass::Receive_Packet(
                                            &raw mut (*(*this).Connection[(i) as usize]),
                                            (packet as *mut ::libc::c_void),
                                            packetlen,
                                        )
                                    }) != 0)
                                    {
                                        (*this).ReceiveOverflows.postfix_inc();
                                    }
                                    break 'loop_;
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                }
            }
        } else {
            'loop_: while ((unsafe {
                IPX_Get_Outstanding_Buffer95_5((&mut temp_receive_buffer[(0) as usize] as *mut u8))
            }) != 0)
            {
                (*this).CurHeaderBuf = ((&mut temp_receive_buffer[(0) as usize] as *mut u8)
                    as *mut u8 as *mut IPXHEADER);
                (*this).CurDataBuf =
                    ((&mut temp_receive_buffer[(::std::mem::size_of::<IPXHEADER>())] as *mut u8)
                        as *mut u8 as *mut libc::c_char);
                packetlen = (((((*(*this).CurHeaderBuf).Length as i32) & (255)) << (8))
                    | (((*(*this).CurHeaderBuf).Length as i32) >> (8)));
                packetlen = ((packetlen as usize)
                    .wrapping_sub((::std::mem::size_of::<IPXHEADER>() as usize)))
                    as i32;
                (unsafe { IPXAddressClass::Set_Address_3(&raw mut address, (*this).CurHeaderBuf) });
                packet = ((*this).CurDataBuf as *mut CommHeaderType);
                if (((*packet).MagicNumber as i32)
                    == ((unsafe {
                        IPXGlobalConnClass::Magic_Num(&raw mut (*(*this).GlobalChannel))
                    }) as i32))
                {
                    if !((unsafe {
                        IPXGlobalConnClass::Receive_Packet(
                            &raw mut (*(*this).GlobalChannel),
                            (packet as *mut ::libc::c_void),
                            packetlen,
                            (&mut address as *mut IPXAddressClass),
                        )
                    }) != 0)
                    {
                        (*this).ReceiveOverflows.postfix_inc();
                    }
                } else {
                    if (((*packet).MagicNumber as i32) == ((*this).ProductID as i32)) {
                        i = 0;
                        'loop_: while ((i) < ((*this).NumConnections)) {
                            'for_body: {
                                if ((unsafe {
                                    IPXAddressClass::operator_eq(
                                        &raw mut (*(*this).Connection[(i) as usize]).Address,
                                        &mut address,
                                    )
                                }) != 0)
                                {
                                    if !((unsafe {
                                        IPXConnClass::Receive_Packet(
                                            &raw mut (*(*this).Connection[(i) as usize]),
                                            (packet as *mut ::libc::c_void),
                                            packetlen,
                                        )
                                    }) != 0)
                                    {
                                        (*this).ReceiveOverflows.postfix_inc();
                                    }
                                    break 'loop_;
                                }
                            }
                            i.postfix_inc();
                        }
                    }
                }
            }
        }
        if !((*this).GlobalChannel).is_null() {
            if !((unsafe { IPXGlobalConnClass::Service(&raw mut (*(*this).GlobalChannel)) }) != 0) {
                (unsafe {
                    CommBufferClass::UnQueue_Send(
                        &raw mut (*(*(*this).GlobalChannel).Queue),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        0,
                    )
                });
                rc = 0;
            }
        }
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if !((unsafe {
                    IPXConnClass::Service(&raw mut (*(*this).Connection[(i) as usize]))
                }) != 0)
                {
                    rc = 0;
                    (*this).BadConnection = (*(*this).Connection[(i) as usize]).ID;
                }
            }
            i.postfix_inc();
        }
        if (rc != 0) {
            (*this).BadConnection = (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32);
        }
        return (rc);
    }
}
impl IPXManagerClass {
    pub unsafe fn Get_Bad_Connection(this: *mut Self) -> i32 {
        return ((*this).BadConnection);
    }
}
impl IPXManagerClass {
    pub unsafe fn Global_Num_Send(this: *mut Self) -> i32 {
        if (!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)) {
            return (0);
        }
        return (unsafe { CommBufferClass::Num_Send(&raw mut (*(*(*this).GlobalChannel).Queue)) });
    }
}
impl IPXManagerClass {
    pub unsafe fn Global_Num_Receive(this: *mut Self) -> i32 {
        if (!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)) {
            return (0);
        }
        return (unsafe {
            CommBufferClass::Num_Receive(&raw mut (*(*(*this).GlobalChannel).Queue))
        });
    }
}
impl IPXManagerClass {
    pub unsafe fn Private_Num_Send(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        let mut maxnum: i32 = 0_i32;
        if ((!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)))
            || (((*this).NumConnections) == (0))
        {
            return ((false) as i32);
        }
        if ((id) != (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32)) {
            i = (unsafe { IPXManagerClass::Connection_Index(this, id) });
            if ((i) != (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32)) {
                return (unsafe {
                    CommBufferClass::Num_Send(&raw mut (*(*(*this).Connection[(i) as usize]).Queue))
                });
            } else {
                return ((false) as i32);
            }
        } else {
            maxnum = 0;
            i = 0;
            'loop_: while ((i) < ((*this).NumConnections)) {
                'for_body: {
                    if ((unsafe {
                        CommBufferClass::Num_Send(
                            &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                        )
                    }) > (maxnum))
                    {
                        maxnum = (unsafe {
                            CommBufferClass::Num_Send(
                                &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                            )
                        });
                    }
                }
                i.postfix_inc();
            }
            return (maxnum);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXManagerClass {
    pub unsafe fn Private_Num_Receive(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        let mut maxnum: i32 = 0_i32;
        if ((!((*this).IPXStatus != 0)) || (!((*this).Listening != 0)))
            || (((*this).NumConnections) == (0))
        {
            return (0);
        }
        if ((id) != (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32)) {
            i = (unsafe { IPXManagerClass::Connection_Index(this, id) });
            if ((i) != (IPXConnClass_IPXConnTag_CONNECTION_NONE as i32)) {
                return (unsafe {
                    CommBufferClass::Num_Receive(
                        &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                    )
                });
            } else {
                return (0);
            }
        } else {
            maxnum = 0;
            i = 0;
            'loop_: while ((i) < ((*this).NumConnections)) {
                'for_body: {
                    if ((unsafe {
                        CommBufferClass::Num_Receive(
                            &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                        )
                    }) > (maxnum))
                    {
                        maxnum = (unsafe {
                            CommBufferClass::Num_Receive(
                                &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                            )
                        });
                    }
                }
                i.postfix_inc();
            }
            return (maxnum);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXManagerClass {
    pub unsafe fn Set_Socket(this: *mut Self, mut socket: u16) {
        (*this).Socket = (((((socket as u32) & (255_u32)) << (8))
            | (((socket as u32) & (65280_u32)) >> (8))) as u16);
    }
}
impl IPXManagerClass {
    pub unsafe fn Response_Time(this: *mut Self) -> u32 {
        let mut resp: u32 = 0_u32;
        let mut maxresp: u32 = 0_u32;
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                resp = (unsafe {
                    CommBufferClass::Avg_Response_Time(
                        &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                    )
                });
                if ((resp) > (maxresp)) {
                    maxresp = resp;
                }
            }
            i.postfix_inc();
        }
        return (maxresp);
    }
}
impl IPXManagerClass {
    pub unsafe fn Global_Response_Time(this: *mut Self) -> u32 {
        if !((*this).GlobalChannel).is_null() {
            return (unsafe {
                CommBufferClass::Avg_Response_Time(&raw mut (*(*(*this).GlobalChannel).Queue))
            });
        } else {
            return ((0) as u32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXManagerClass {
    pub unsafe fn Reset_Response_Time(this: *mut Self) {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                (unsafe {
                    CommBufferClass::Reset_Response_Time(
                        &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                    )
                });
            }
            i.postfix_inc();
        }
        if !((*this).GlobalChannel).is_null() {
            (unsafe {
                CommBufferClass::Reset_Response_Time(&raw mut (*(*(*this).GlobalChannel).Queue))
            });
        }
    }
}
impl IPXManagerClass {
    pub unsafe fn Oldest_Send(this: *mut Self) -> *mut ::libc::c_void {
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut time: u32 = 0_u32;
        let mut mintime: u32 = 4294967295_u32;
        let mut send_entry: *mut SendQueueType = std::ptr::null_mut();
        let mut packet: *mut CommHeaderType = std::ptr::null_mut();
        let mut buf: *mut ::libc::c_void = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                send_entry = std::ptr::null_mut();
                j = 0;
                'loop_: while ((j)
                    < (unsafe {
                        CommBufferClass::Num_Send(
                            &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                        )
                    }))
                {
                    'for_body: {
                        send_entry = (unsafe {
                            CommBufferClass::Get_Send(
                                &raw mut (*(*(*this).Connection[(i) as usize]).Queue),
                                j,
                            )
                        });
                        if !(send_entry).is_null() {
                            packet = ((*send_entry).Buffer as *mut CommHeaderType);
                            if (((*packet).Code as i32)
                                == (ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as i32))
                                && (((*send_entry).IsACK) == (0_u32))
                            {
                                break 'loop_;
                            } else {
                                send_entry = std::ptr::null_mut();
                            }
                        }
                    }
                    j.postfix_inc();
                }
                if !((send_entry).is_null()) {
                    time = (*send_entry).FirstTime;
                    if ((time) < (mintime)) {
                        mintime = time;
                        buf = ((*send_entry).Buffer as *mut ::libc::c_void);
                    }
                }
            }
            i.postfix_inc();
        }
        return (buf);
    }
}
impl IPXManagerClass {
    pub unsafe fn Set_Bridge(this: *mut Self, mut bridge: *mut u8) {
        if !((*this).GlobalChannel).is_null() {
            (unsafe { IPXGlobalConnClass::Set_Bridge(&raw mut (*(*this).GlobalChannel), bridge) });
        }
    }
}
impl IPXManagerClass {
    pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut index: i32,
        mut offset: i32,
        mut size: i32,
        mut names: *mut *mut libc::c_char,
        mut maxnames: i32,
    ) {
        if ((index) == (-1_i32)) {
            (unsafe {
                CommBufferClass::Configure_Debug(
                    &raw mut (*(*(*this).GlobalChannel).Queue),
                    offset,
                    size,
                    names,
                    maxnames,
                )
            });
        } else {
            if !((*this).Connection[(index) as usize]).is_null() {
                (unsafe {
                    CommBufferClass::Configure_Debug(
                        &raw mut (*(*(*this).Connection[(index) as usize]).Queue),
                        offset,
                        size,
                        names,
                        maxnames,
                    )
                });
            }
        }
    }
}
impl IPXManagerClass {
    pub unsafe fn Mono_Debug_Print(this: *mut Self, mut index: i32, mut refresh: i32) {
        let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
        let mut i: i32 = 0_i32;
        if ((index) == (-1_i32)) {
            (unsafe {
                CommBufferClass::Mono_Debug_Print(
                    &raw mut (*(*(*this).GlobalChannel).Queue),
                    refresh,
                )
            });
        } else if !((*this).Connection[(index) as usize]).is_null() {
            (unsafe {
                CommBufferClass::Mono_Debug_Print(
                    &raw mut (*(*(*this).Connection[(index) as usize]).Queue),
                    refresh,
                )
            });
        }
        if (refresh != 0) {
            (unsafe { Mono_Set_Cursor_40(20, 1) });
            (unsafe { Mono_Printf_42(c"IPX Queue:".as_ptr(), Box::new([])) });
            (unsafe { Mono_Set_Cursor_40(9, 2) });
            (unsafe { Mono_Printf_42(c"Average Response Time:".as_ptr(), Box::new([])) });
            (unsafe { Mono_Set_Cursor_40(43, 1) });
            (unsafe { Mono_Printf_42(c"Send Overflows:".as_ptr(), Box::new([])) });
            (unsafe { Mono_Set_Cursor_40(40, 2) });
            (unsafe { Mono_Printf_42(c"Receive Overflows:".as_ptr(), Box::new([])) });
        }
        (unsafe { Mono_Set_Cursor_40(32, 1) });
        (unsafe { Mono_Printf_42(c"%d".as_ptr(), Box::new([(index).into()])) });
        (unsafe { Mono_Set_Cursor_40(32, 2) });
        if ((index) == (-1_i32)) {
            (unsafe {
                Mono_Printf_42(
                    c"%d  ".as_ptr(),
                    Box::new([(unsafe {
                        CommBufferClass::Avg_Response_Time(
                            &raw mut (*(*(*this).GlobalChannel).Queue),
                        )
                    })
                    .into()]),
                )
            });
        } else {
            (unsafe {
                Mono_Printf_42(
                    c"%d  ".as_ptr(),
                    Box::new([(unsafe {
                        CommBufferClass::Avg_Response_Time(
                            &raw mut (*(*(*this).Connection[(index) as usize]).Queue),
                        )
                    })
                    .into()]),
                )
            });
        }
        (unsafe { Mono_Set_Cursor_40(59, 1) });
        (unsafe { Mono_Printf_42(c"%d  ".as_ptr(), Box::new([((*this).SendOverflows).into()])) });
        (unsafe { Mono_Set_Cursor_40(59, 2) });
        (unsafe {
            Mono_Printf_42(
                c"%d  ".as_ptr(),
                Box::new([((*this).ReceiveOverflows).into()]),
            )
        });
        i = 0;
        'loop_: while ((i) < ((*this).NumBufs)) {
            'for_body: {
                if ((*(*this).BufferFlags.offset((i) as isize)) != 0) {
                    txt[(i) as usize] = ('X' as libc::c_char);
                } else {
                    txt[(i) as usize] = ('_' as libc::c_char);
                }
            }
            i.postfix_inc();
        }
        txt[(i) as usize] = (0 as libc::c_char);
        (unsafe { Mono_Set_Cursor_40((((80) - ((*this).NumBufs)) / (2)), 3) });
        (unsafe { Mono_Printf_42(c"%s".as_ptr(), Box::new([(txt.as_mut_ptr()).into()])) });
    }
}
impl IPXManagerClass {
    unsafe fn Alloc_RealMode_Mem(this: *mut Self) -> i32 {
        return (1);
    }
}
impl IPXManagerClass {
    unsafe fn Free_RealMode_Mem(this: *mut Self) -> i32 {
        return (1);
    }
}
impl WeaklyEqualityComparableWithUnsafe for IPXAddressClass {
    unsafe fn equal(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_eq(this.cast_mut(), addr.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
