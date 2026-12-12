use std::ffi::{c_char, c_void};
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
pub type tProtocolEnum = u32;
pub const tProtocolEnum_PROTOCOL_NONE: tProtocolEnum = 0;
pub const tProtocolEnum_PROTOCOL_IPX: tProtocolEnum = 1;
pub const tProtocolEnum_PROTOCOL_UDP: tProtocolEnum = 2;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct in_addr {
    pub s_addr: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [c_char; 14],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: in_addr,
    pub sin_zero: [c_char; 8],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct hostent {
    pub h_name: *mut c_char,
    pub h_aliases: *mut *mut c_char,
    pub h_addrtype: i16,
    pub h_length: i16,
    pub h_addr_list: *mut *mut c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct linger {
    pub l_onoff: u16,
    pub l_linger: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tWinsockBufferType {
    pub Address: [u8; 64],
    pub BufferLen: i32,
    pub IsBroadcast: bool,
    pub Buffer: [u8; 1024],
}
impl Default for tWinsockBufferType {
    fn default() -> Self {
        unsafe {
            tWinsockBufferType {
                Address: [0_u8; 64],
                BufferLen: 0_i32,
                IsBroadcast: false,
                Buffer: [0_u8; 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AddressList {
    Items: [*mut u8; 64],
    ActiveCount: i32,
}
impl AddressList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut u8) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return 0;
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return 1;
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return 0;
        }
        {
            let mut i: i32 = index;
            'loop_: while ((i) < (((*this).ActiveCount) - (1))) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount.postfix_dec();
        return 1;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut u8 {
        return &mut (*this).Items[(index) as usize];
    }
}
impl Default for AddressList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AddressList = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PacketList {
    Items: [*mut tWinsockBufferType; 64],
    ActiveCount: i32,
}
impl PacketList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Add(this: *mut Self, object: *const *mut tWinsockBufferType) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return 0;
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return 1;
    }
    pub unsafe fn Delete(this: *mut Self, mut index: i32) -> i32 {
        if ((index) < (0)) || ((index) >= ((*this).ActiveCount)) {
            return 0;
        }
        {
            let mut i: i32 = index;
            'loop_: while ((i) < (((*this).ActiveCount) - (1))) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).ActiveCount.postfix_dec();
        return 1;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut tWinsockBufferType {
        return &mut (*this).Items[(index) as usize];
    }
}
impl Default for PacketList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PacketList = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Clone)]
pub struct UDPInterfaceClass {
    BroadcastAddresses: AddressList,
    LocalAddresses: AddressList,
    InBuffers: PacketList,
    OutBuffers: PacketList,
    WinsockInitialised: bool,
    Socket: u32,
    ReceiveBuffer: [u8; 1024],
}
impl UDPInterfaceClass {
pub unsafe fn Get_Protocol(this: *mut Self) -> tProtocolEnum {
        return tProtocolEnum_PROTOCOL_UDP;
    }
pub unsafe fn Protocol_Event_Message(this: *mut Self) -> i32 {
        return ((1024) + (116));
    }
pub unsafe fn Set_Broadcast_Address(this: *mut Self, mut address: *mut c_void) {
        let mut ip_addr: *mut c_char = (address as *mut c_char);
        ();
        let mut baddr: *mut u8 =
            (cnc_malloc(4) as *mut u8);
        (unsafe {
            let _a: *mut u8 = (&mut (*baddr.offset((0) as isize)) as *mut u8);
            let _b: *mut u8 = (&mut (*baddr.offset((1) as isize)) as *mut u8);
            let _c: *mut u8 = (&mut (*baddr.offset((2) as isize)) as *mut u8);
            let _d: *mut u8 = (&mut (*baddr.offset((3) as isize)) as *mut u8);
            cnc_wspudp_scan_ip(
                (ip_addr).cast_const(),
                c"%hhu.%hhu.%hhu.%hhu".as_ptr(),
                _a,
                _b,
                _c,
                _d,
            )
        });
        (unsafe { AddressList::Add(&raw mut (*this).BroadcastAddresses, &baddr) });
    }
pub unsafe fn Open_Socket(this: *mut Self, mut _a0: u32) -> bool {
        let mut ling: linger = <linger>::default();
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        if !((*this).WinsockInitialised) {
            if !(unsafe { UDPInterfaceClass::Init(this) }) {
                return (false);
            };
        }
        (*this).Socket = (unsafe { cnc_wspudp_socket(2, 2, 0) });
        if (((*this).Socket) == (4294967295_u32 as u32)) {
            return (false);
        }
        addr.sin_family = 2_u16;
        addr.sin_port = ((unsafe {
            cnc_wspudp_htons(
                (PlanetWestwoodPortNumber_2
                    as u16),
            )
        }) as u16);
        addr.sin_addr.s_addr = (unsafe { cnc_wspudp_htonl(0_u32) });
        if ((unsafe {
            let _name: *const c_void =
                (((&mut addr as *mut sockaddr_in) as *mut sockaddr) as *const c_void);
            let _namelen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
            cnc_wspudp_bind((*this).Socket, _name, _namelen)
        }) == (-1_i32))
        {
            (unsafe { UDPInterfaceClass::Close_Socket(this) });
            return (false);
        }
        let mut hostname: [c_char; 128] = [(0 as c_char); 128];
        (unsafe { cnc_wspudp_gethostname(hostname.as_mut_ptr(), 128) });
        (unsafe { WWDebugString(hostname.as_mut_ptr()) });
        let mut host_info: *mut hostent =
            (unsafe { cnc_wspudp_gethostbyname((hostname.as_mut_ptr()).cast_const()) });
        'loop_: while ((unsafe { AddressList::Count(&raw const (*this).LocalAddresses) }) != 0) {
            {
                let mut __p =
                    (*(unsafe { AddressList::operator_index(&raw mut (*this).LocalAddresses, 0) }));
                if !__p.is_null() {
                    cnc_free(__p as *mut c_void)
                }
            };
            (unsafe { AddressList::Delete(&raw mut (*this).LocalAddresses, 0) });
        }
        let mut addresses: *mut *mut u32 = (((*host_info).h_addr_list) as *mut *mut u32);
        'loop_: while true {
            if !(!(*addresses).is_null()) {
                break;
            }
            let mut address: u32 = (*(*addresses.postfix_inc()));
            let mut temp: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    temp.as_mut_ptr(),
                    c"RA95: Found local address: %d.%d.%d.%d\n".as_ptr(),
                    Box::new([
                        ((address) & (255_u32)).into(),
                        (((address) & (65280_u32)) >> (8)).into(),
                        (((address) & (16711680_u32)) >> (16)).into(),
                        (((address) & (4278190080_u32)) >> (24)).into(),
                    ]),
                )
            });
            (unsafe { OutputDebugString(temp.as_mut_ptr()) });
            let mut a: *mut u8 =
                (cnc_malloc(4) as *mut u8);
            (*(a as *mut u32)) = address;
            (unsafe { AddressList::Add(&raw mut (*this).LocalAddresses, &a) });
        }
        ling.l_onoff = 0_u16;
        ling.l_linger = 0_u16;
        (unsafe {
            let _optval: *const c_void =
                (((&mut ling as *mut linger) as *mut c_char) as *const c_void);
            let _optlen: i32 = (::std::mem::size_of::<linger>() as i32);
            cnc_wspudp_setsockopt((*this).Socket, 0xFFFF, 128, _optval, _optlen)
        });
        (unsafe { UDPInterfaceClass::Set_Socket_Options(this) });
        return (true);
    }
pub unsafe fn Broadcast(this: *mut Self, mut buffer: *mut c_void, mut buffer_len: i32) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { AddressList::Count(&raw const (*this).BroadcastAddresses) }))
            {
                'for_body: {
                    let mut packet: *mut tWinsockBufferType =
                        (Box::leak(Box::new(<tWinsockBufferType>::default()))
                            as *mut tWinsockBufferType);
                    {
                        let mut __tmp_0 =
                            { ((*packet).Buffer.as_mut_ptr() as *mut c_void) };
                        let mut __tmp_1 = { (buffer).cast_const() };
                        let mut __tmp_2 = { (buffer_len as usize) };
                        if __tmp_2 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                        }
                        __tmp_0
                    };
                    (*packet).BufferLen = buffer_len;
                    (*packet).IsBroadcast = true;
                    {
                        let mut __tmp_3 =
                            { ((*packet).Address.as_mut_ptr() as *mut c_void) };
                        let mut byte_0 = __tmp_3 as *mut u8;
                        for offset in 0..::std::mem::size_of::<[u8; 64]>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_3
                    };
                    {
                        let mut __tmp_4 = {
                            ((*packet).Address.as_mut_ptr().offset((4) as isize)
                                as *mut c_void)
                        };
                        let mut __tmp_5 = {
                            ((*(unsafe {
                                AddressList::operator_index(&raw mut (*this).BroadcastAddresses, i)
                            })) as *const c_void)
                        };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, 4_usize)
                        }
                        __tmp_4
                    };
                    (unsafe { PacketList::Add(&raw mut (*this).OutBuffers, &packet) });
                    (unsafe {
                        SendMessage(
                            MainWindow_1,
                            ((unsafe { UDPInterfaceClass::Protocol_Event_Message(this) }) as u32),
                            0_u32,
                            (2 as i32),
                        )
                    });
                    (unsafe {
                        KeyboardClass::Check(
                            &raw mut (*Keyboard_0),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Message_Handler(
        this: *mut Self,
        mut _a0: *mut c_void,
        mut message: u32,
        mut _a2: u32,
        mut lParam: i32,
    ) -> i32 {
        let mut addr: sockaddr_in = <sockaddr_in>::default();
        let mut rc: i32 = 0_i32;
        let mut addr_len: i32 = 0_i32;
        let mut packet: *mut tWinsockBufferType = std::ptr::null_mut();
        if ((message) != (((1024) + (116)) as u32)) {
            return (1);
        }
        'switch: {
            match { (((((lParam) as u32) & (65535_u32)) as u16) as i32) } {
                __v if __v == 1 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _cnc_wspudp_socket: u32 = (*this).Socket;
                            UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                        });
                        return (0);
                    }
                    addr_len = (::std::mem::size_of::<sockaddr_in>() as i32);
                    rc = (unsafe {
                        let _socket: u32 = (*this).Socket;
                        let _buf: *mut c_char =
                            ((*this).ReceiveBuffer.as_mut_ptr() as *mut c_char);
                        let _len: i32 = (::std::mem::size_of::<[u8; 1024]>() as i32);
                        cnc_wspudp_recvfrom(
                            _socket,
                            _buf,
                            _len,
                            0,
                            (((&mut addr as *mut sockaddr_in) as *mut sockaddr)
                                as *mut c_void),
                            (&mut addr_len as *mut i32),
                        )
                    });
                    if ((rc) == (-1_i32)) {
                        (unsafe {
                            let _cnc_wspudp_socket: u32 = (*this).Socket;
                            UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                        });
                        return (0);
                    }
                    if (rc != 0) {
                        {
                            let mut i: i32 = 0;
                            'loop_: while ((i)
                                < (unsafe {
                                    AddressList::Count(&raw const (*this).LocalAddresses)
                                }))
                            {
                                'for_body: {
                                    if !((unsafe {
                                        cnc_wspudp_memcmp(
                                            ((*(unsafe {
                                                AddressList::operator_index(
                                                    &raw mut (*this).LocalAddresses,
                                                    i,
                                                )
                                            }))
                                                as *const c_void),
                                            ((&mut addr.sin_addr.s_addr as *mut u32)
                                                as *const c_void),
                                            4_usize,
                                        )
                                    }) != 0)
                                    {
                                        return (0);
                                    }
                                }
                                i.postfix_inc();
                            }
                        }
                        packet = (Box::leak(Box::new(<tWinsockBufferType>::default()))
                            as *mut tWinsockBufferType);
                        (*packet).BufferLen = rc;
                        {
                            let mut __tmp_6 =
                                { ((*packet).Buffer.as_mut_ptr() as *mut c_void) };
                            let mut __tmp_7 =
                                { ((*this).ReceiveBuffer.as_mut_ptr() as *const c_void) };
                            let mut __tmp_8 = { (rc as usize) };
                            if __tmp_8 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
                            }
                            __tmp_6
                        };
                        {
                            let mut __tmp_9 =
                                { ((*packet).Address.as_mut_ptr() as *mut c_void) };
                            let mut byte_0 = __tmp_9 as *mut u8;
                            for offset in 0..::std::mem::size_of::<[u8; 64]>() {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            __tmp_9
                        };
                        {
                            let mut __tmp_10 = {
                                ((*packet).Address.as_mut_ptr().offset((4) as isize)
                                    as *mut c_void)
                            };
                            let mut __tmp_11 = {
                                ((&mut addr.sin_addr.s_addr as *mut u32) as *const c_void)
                            };
                            if 4_usize != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, 4_usize)
                            }
                            __tmp_10
                        };
                        (unsafe { PacketList::Add(&raw mut (*this).InBuffers, &packet) });
                    }
                    return (0);
                }
                __v if __v == 2 => {
                    rc = ((((((lParam) as u32) >> (16)) & (65535_u32)) as u16) as i32);
                    if ((rc) != (0)) {
                        (unsafe {
                            let _cnc_wspudp_socket: u32 = (*this).Socket;
                            UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                        });
                        return (0);
                    }
                    if ((unsafe { PacketList::Count(&raw const (*this).OutBuffers) }) == (0)) {
                        return (0);
                    }
                    let mut packetnum: i32 = 0;
                    packet = (*(unsafe {
                        PacketList::operator_index(&raw mut (*this).OutBuffers, packetnum)
                    }));
                    addr.sin_family = 2_u16;
                    addr.sin_port = ((unsafe {
                        cnc_wspudp_htons(
                            (PlanetWestwoodPortNumber_2 as u16),
                        )
                    }) as u16);
                    {
                        let mut __tmp_12 =
                            { ((&mut addr.sin_addr.s_addr as *mut u32) as *mut c_void) };
                        let mut __tmp_13 = {
                            ((*packet).Address.as_mut_ptr().offset((4) as isize)
                                as *const c_void)
                        };
                        if 4_usize != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, 4_usize)
                        }
                        __tmp_12
                    };
                    rc = (unsafe {
                        let _buf: *const c_char =
                            ((*packet).Buffer.as_mut_ptr() as *const c_char);
                        let _len: i32 = (*packet).BufferLen;
                        let _to: *const c_void = (((&mut addr as *mut sockaddr_in)
                            as *mut sockaddr)
                            as *const c_void);
                        let _tolen: i32 = (::std::mem::size_of::<sockaddr_in>() as i32);
                        cnc_wspudp_sendto((*this).Socket, _buf, _len, 0, _to, _tolen)
                    });
                    if ((rc) == (-1_i32)) {
                        if ((unsafe { cnc_wspudp_last_error() }) != (10035)) {
                            (unsafe {
                                let _cnc_wspudp_socket: u32 = (*this).Socket;
                                UDPInterfaceClass::Clear_Socket_Error(this, _cnc_wspudp_socket)
                            });
                            return (0);
                        }
                    }
                    (unsafe { PacketList::Delete(&raw mut (*this).OutBuffers, packetnum) });
                    {
                        let mut __p = packet;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    return (0);
                }
                _ => {}
            }
        };
        return (0);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}


// ---------------------------------------------------------------------------
// The flattened base members, the stripped constructor/destructor, and the
// shared Winsock stub. Everything below is re-emitted or stub closure; it is
// not shipped arithmetic.
// ---------------------------------------------------------------------------

/// The `WSPUDP.CPP` globals, at their Win32 widths.
static mut PlanetWestwoodPortNumber_2: i32 = 1234;
static mut MainWindow_1: *mut c_void = std::ptr::null_mut();

/// `KeyboardClass` is an empty translated record; the wrapper's `Check` is the
/// only member and it is a side effect.
static mut KEYBOARD_STORAGE: KeyboardClass = KeyboardClass {};
static mut Keyboard_0: *mut KeyboardClass = &raw mut KEYBOARD_STORAGE;

impl KeyboardClass {
    /// `WWKeyboardClass::Check` (`KEY.CPP`): not this unit's arithmetic, only
    /// the per-packet message-pump call `Broadcast` makes.
    pub unsafe fn Check(_this: *mut Self) -> u16 {
        WSPUDP_STUB.keyboard_checks += 1;
        0
    }
}

pub unsafe fn WWDebugString(_string: *mut c_char) {}

pub unsafe fn OutputDebugString(_string: *mut c_char) {}

/// `SendMessage(MainWindow, WM_UDPASYNCEVENT, 0, FD_WRITE)` -- the self-post
/// `Broadcast` makes so the write pump runs. Counted, not dispatched.
pub unsafe fn SendMessage(_window: *mut c_void, _message: u32, _wparam: u32,
                          lparam: i32) -> i32 {
    WSPUDP_STUB.send_message_count += 1;
    lparam
}

impl UDPInterfaceClass {
    /// The shipped constructor: list storage zeroed and `Socket` invalid.
    pub unsafe fn construct(this: *mut Self) {
        (*this).BroadcastAddresses = <AddressList>::default();
        (*this).LocalAddresses = <AddressList>::default();
        (*this).InBuffers = <PacketList>::default();
        (*this).OutBuffers = <PacketList>::default();
        (*this).WinsockInitialised = false;
        (*this).Socket = 0xFFFF_FFFFu32;
        (*this).ReceiveBuffer = [0u8; 1024];
    }

    /// `~UDPInterfaceClass`: drain both address lists, then `Close()`.
    pub unsafe fn destructor(this: *mut Self) {
        while AddressList::Count(&raw const (*this).BroadcastAddresses) != 0 {
            let __p = *(AddressList::operator_index(&raw mut (*this).BroadcastAddresses, 0));
            if !__p.is_null() {
                cnc_free(__p as *mut c_void);
            }
            AddressList::Delete(&raw mut (*this).BroadcastAddresses, 0);
        }
        while AddressList::Count(&raw const (*this).LocalAddresses) != 0 {
            let __p = *(AddressList::operator_index(&raw mut (*this).LocalAddresses, 0));
            if !__p.is_null() {
                cnc_free(__p as *mut c_void);
            }
            AddressList::Delete(&raw mut (*this).LocalAddresses, 0);
        }
        UDPInterfaceClass::Close(this);
    }

    /// `WinsockInterfaceClass::Init` (`WSPROTO.CPP:289`): the WSAStartup gate.
    pub unsafe fn Init(this: *mut Self) -> bool {
        if (*this).WinsockInitialised {
            return true;
        }
        if cnc_wspudp_wsa_startup(0x0101, std::ptr::null_mut()) != 0 {
            return false;
        }
        (*this).WinsockInitialised = true;
        true
    }

    /// `WinsockInterfaceClass::Close` (`WSPROTO.CPP:117`).
    pub unsafe fn Close(this: *mut Self) {
        if !(*this).WinsockInitialised {
            return;
        }
        UDPInterfaceClass::Close_Socket(this);
        cnc_wspudp_wsa_cleanup();
        (*this).WinsockInitialised = false;
    }

    /// `WinsockInterfaceClass::Close_Socket` (`WSPROTO.CPP:158`).
    pub unsafe fn Close_Socket(this: *mut Self) {
        if (*this).Socket != 0xFFFF_FFFFu32 {
            cnc_wspudp_closesocket((*this).Socket);
            (*this).Socket = 0xFFFF_FFFFu32;
        }
    }

    /// `WinsockInterfaceClass::Set_Socket_Options` (`WSPROTO.CPP:561`).
    pub unsafe fn Set_Socket_Options(this: *mut Self) -> bool {
        let enabled: i32 = 1;
        cnc_wspudp_setsockopt(
            (*this).Socket,
            0xFFFF,
            0x0020,
            &enabled as *const i32 as *const c_void,
            4,
        );
        true
    }

    /// `WinsockInterfaceClass::Clear_Socket_Error` (`WSPROTO.CPP:531`).
    pub unsafe fn Clear_Socket_Error(_this: *mut Self, socket: u32) {
        let mut error: i32 = 0;
        let mut size: i32 = 4;
        cnc_wspudp_getsockopt(
            socket,
            0xFFFF,
            0x1007,
            &mut error as *mut i32 as *mut c_void,
            &mut size as *mut i32,
        );
    }
}

// --- the unit-test / harness view of the object ---------------------------

impl UDPInterfaceClass {
    pub unsafe fn stub_broadcast_count(this: *mut Self) -> i32 {
        AddressList::Count(&raw const (*this).BroadcastAddresses)
    }

    pub unsafe fn stub_local_count(this: *mut Self) -> i32 {
        AddressList::Count(&raw const (*this).LocalAddresses)
    }

    pub unsafe fn stub_in_count(this: *mut Self) -> i32 {
        PacketList::Count(&raw const (*this).InBuffers)
    }

    pub unsafe fn stub_out_count(this: *mut Self) -> i32 {
        PacketList::Count(&raw const (*this).OutBuffers)
    }

    pub unsafe fn stub_broadcast_byte(this: *mut Self, index: i32, offset: i32) -> u8 {
        let pointer = *(AddressList::operator_index(
            &raw mut (*this).BroadcastAddresses,
            index,
        ));
        *pointer.offset(offset as isize)
    }

    pub unsafe fn stub_local_byte(this: *mut Self, index: i32, offset: i32) -> u8 {
        let pointer = *(AddressList::operator_index(
            &raw mut (*this).LocalAddresses,
            index,
        ));
        *pointer.offset(offset as isize)
    }

    pub unsafe fn stub_packet_len(this: *mut Self, incoming: bool, index: i32) -> i32 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index(list, index));
        (*packet).BufferLen
    }

    pub unsafe fn stub_packet_byte(this: *mut Self, incoming: bool, index: i32,
                                   offset: i32) -> u8 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index(list, index));
        (*packet).Buffer[offset as usize]
    }

    pub unsafe fn stub_packet_address_byte(this: *mut Self, incoming: bool,
                                           index: i32, offset: i32) -> u8 {
        let list = if incoming {
            &raw mut (*this).InBuffers
        } else {
            &raw mut (*this).OutBuffers
        };
        let packet = *(PacketList::operator_index(list, index));
        (*packet).Address[offset as usize]
    }

    pub unsafe fn stub_packet_broadcast(this: *mut Self, index: i32) -> bool {
        let packet = *(PacketList::operator_index(&raw mut (*this).OutBuffers, index));
        (*packet).IsBroadcast
    }

    pub unsafe fn stub_socket(this: *mut Self) -> u32 {
        (*this).Socket
    }

    pub unsafe fn stub_initialised(this: *mut Self) -> bool {
        (*this).WinsockInitialised
    }
}

// --- the shared Winsock stub ----------------------------------------------

struct WspudpStubState {
    next_socket: u32,
    socket_created: i32,
    socket_fail: i32,
    bound_port: u16,
    bind_count: i32,
    bind_error: i32,
    linger_onoff: u16,
    linger_linger: u16,
    broadcast_option: i32,
    last_error: i32,
    recv_ready: bool,
    recv_len: i32,
    recv_addr: u32,
    recv_data: [u8; 1024],
    recv_error: i32,
    send_error: i32,
    sent_count: i32,
    sent_len: i32,
    sent_addr: u32,
    sent_data: [u8; 1024],
    send_message_count: i32,
    keyboard_checks: i32,
    error_clears: i32,
}

impl WspudpStubState {
    const fn fresh() -> Self {
        WspudpStubState {
            next_socket: 0x51,
            socket_created: 0,
            socket_fail: 0,
            bound_port: 0,
            bind_count: 0,
            bind_error: 0,
            linger_onoff: 0,
            linger_linger: 0,
            broadcast_option: 0,
            last_error: 0,
            recv_ready: false,
            recv_len: 0,
            recv_addr: 0,
            recv_data: [0u8; 1024],
            recv_error: 0,
            send_error: 0,
            sent_count: 0,
            sent_len: 0,
            sent_addr: 0,
            sent_data: [0u8; 1024],
            send_message_count: 0,
            keyboard_checks: 0,
            error_clears: 0,
        }
    }
}

static mut WSPUDP_STUB: WspudpStubState = WspudpStubState::fresh();

/// The host's local-address list `Open_Socket` walks. Two addresses, in the
/// shipped byte order (network order, read back as the code's `%d.%d...`).
static mut WSPUDP_HOST_ADDRESSES: [u32; 3] =
    [0x0302_010Au32, 0x0700_A8C0u32, 0];
static mut WSPUDP_HOST_POINTERS: [*mut c_char; 3] = [
    std::ptr::null_mut(),
    std::ptr::null_mut(),
    std::ptr::null_mut(),
];
static mut WSPUDP_HOSTENT: hostent = hostent {
    h_name: std::ptr::null_mut(),
    h_aliases: std::ptr::null_mut(),
    h_addrtype: 2,
    h_length: 4,
    h_addr_list: std::ptr::null_mut(),
};
static mut WSPUDP_HOSTNAME: [u8; 12] = *b"cnc-udp-host";

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_socket(_domain: i32, _type: i32,
                                           _protocol: i32) -> u32 {
    WSPUDP_STUB.socket_created += 1;
    if WSPUDP_STUB.socket_fail != 0 {
        return 0xFFFF_FFFFu32;
    }
    WSPUDP_STUB.next_socket
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_closesocket(_socket: u32) -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_bind(_socket: u32, name: *const c_void,
                                         _namelen: i32) -> i32 {
    WSPUDP_STUB.bind_count += 1;
    if !name.is_null() {
        let family = *(name as *const u16);
        let port = *((name as *const u8).add(2) as *const u16);
        if family == 2 {
            WSPUDP_STUB.bound_port = port;
        }
    }
    if WSPUDP_STUB.bind_error != 0 {
        -1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_setsockopt(
    _socket: u32,
    _level: i32,
    optname: i32,
    optval: *const c_void,
    _optlen: i32,
) -> i32 {
    if !optval.is_null() {
        if optname == 0x0080 {
            WSPUDP_STUB.linger_onoff = *(optval as *const u16);
            WSPUDP_STUB.linger_linger = *((optval as *const u8).add(2) as *const u16);
        } else if optname == 0x0020 {
            WSPUDP_STUB.broadcast_option = *(optval as *const i32);
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_getsockopt(
    _socket: u32,
    _level: i32,
    _optname: i32,
    optval: *mut c_void,
    optlen: *mut i32,
) -> i32 {
    WSPUDP_STUB.error_clears += 1;
    if !optval.is_null() {
        *(optval as *mut i32) = 0;
    }
    if !optlen.is_null() {
        *optlen = 4;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_gethostname(name: *mut c_char, namelen: i32) -> i32 {
    if name.is_null() || namelen <= 0 {
        return 0;
    }
    let mut copied = 0usize;
    while copied < (namelen as usize - 1)
        && copied < WSPUDP_HOSTNAME.len()
        && WSPUDP_HOSTNAME[copied] != 0
    {
        *name.add(copied) = WSPUDP_HOSTNAME[copied] as c_char;
        copied += 1;
    }
    *name.add(copied) = 0;
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_gethostbyname(_name: *const c_char) -> *mut hostent {
    WSPUDP_HOST_POINTERS[0] =
        std::ptr::addr_of_mut!(WSPUDP_HOST_ADDRESSES[0]) as *mut c_char;
    WSPUDP_HOST_POINTERS[1] =
        std::ptr::addr_of_mut!(WSPUDP_HOST_ADDRESSES[1]) as *mut c_char;
    WSPUDP_HOST_POINTERS[2] = std::ptr::null_mut();
    WSPUDP_HOSTENT = hostent {
        h_name: WSPUDP_HOSTNAME.as_mut_ptr() as *mut c_char,
        h_aliases: std::ptr::null_mut(),
        h_addrtype: 2,
        h_length: 4,
        h_addr_list: WSPUDP_HOST_POINTERS.as_mut_ptr(),
    };
    &raw mut WSPUDP_HOSTENT
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_recvfrom(
    _socket: u32,
    buf: *mut c_char,
    len: i32,
    _flags: i32,
    from: *mut c_void,
    fromlen: *mut i32,
) -> i32 {
    if WSPUDP_STUB.recv_error != 0 {
        return -1;
    }
    if !WSPUDP_STUB.recv_ready {
        return 0;
    }
    let count = WSPUDP_STUB.recv_len.min(len).max(0);
    if !buf.is_null() {
        std::ptr::copy_nonoverlapping(WSPUDP_STUB.recv_data.as_ptr(), buf as *mut u8,
                                      count as usize);
    }
    if !from.is_null() {
        let base = from as *mut u8;
        *(base as *mut u16) = 2;
        *(base.add(2) as *mut u16) = 0;
        *(base.add(4) as *mut u32) = WSPUDP_STUB.recv_addr;
        for offset in 8..16 {
            *base.add(offset) = 0;
        }
    }
    if !fromlen.is_null() {
        *fromlen = 16;
    }
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_sendto(
    _socket: u32,
    buf: *const c_char,
    len: i32,
    _flags: i32,
    to: *const c_void,
    _tolen: i32,
) -> i32 {
    if WSPUDP_STUB.send_error != 0 {
        WSPUDP_STUB.last_error = WSPUDP_STUB.send_error;
        return -1;
    }
    let count = len.clamp(0, 1024);
    if !buf.is_null() {
        std::ptr::copy_nonoverlapping(buf as *const u8, WSPUDP_STUB.sent_data.as_mut_ptr(),
                                      count as usize);
    }
    WSPUDP_STUB.sent_len = count;
    if !to.is_null() {
        WSPUDP_STUB.sent_addr = *((to as *const u8).add(4) as *const u32);
    }
    WSPUDP_STUB.sent_count += 1;
    count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_last_error() -> i32 {
    WSPUDP_STUB.last_error
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_wsa_startup(_version: u16, _data: *mut c_void) -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_wsa_cleanup() -> i32 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_htons(value: u16) -> u16 {
    if cfg!(target_endian = "big") { value } else { value.swap_bytes() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_htonl(value: u32) -> u32 {
    if cfg!(target_endian = "big") { value } else { value.swap_bytes() }
}

/// The fixed-arity spelling of the shipped
/// `sscanf(ip_addr, "%hhu.%hhu.%hhu.%hhu", ...)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_scan_ip(
    source: *const c_char,
    _format: *const c_char,
    a: *mut u8,
    b: *mut u8,
    c: *mut u8,
    d: *mut u8,
) -> i32 {
    if source.is_null() || a.is_null() || b.is_null() || c.is_null() || d.is_null() {
        return 0;
    }
    let mut index = 0usize;
    let out = [a, b, c, d];
    let mut parsed = 0;
    for slot in out.iter() {
        while *source.add(index) == ' ' as c_char || *source.add(index) == '\t' as c_char {
            index += 1;
        }
        let mut value: u32 = 0;
        let mut digits = 0;
        loop {
            let byte = *source.add(index);
            if byte < '0' as c_char || byte > '9' as c_char {
                break;
            }
            value = value.wrapping_mul(10).wrapping_add((byte - '0' as c_char) as u32);
            index += 1;
            digits += 1;
        }
        if digits == 0 {
            break;
        }
        **slot = value as u8;
        parsed += 1;
        if *source.add(index) == '.' as c_char {
            index += 1;
        } else {
            break;
        }
    }
    parsed
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_memcmp(a: *const c_void, b: *const c_void,
                                           n: usize) -> i32 {
    let left = a as *const u8;
    let right = b as *const u8;
    for index in 0..n {
        let difference = *left.add(index) as i32 - *right.add(index) as i32;
        if difference != 0 {
            return difference;
        }
    }
    0
}

// --- harness / unit-test controls -----------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_reset() {
    WSPUDP_STUB = WspudpStubState::fresh();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_socket_fail(fail: i32) {
    WSPUDP_STUB.socket_fail = fail;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_bind_error(error: i32) {
    WSPUDP_STUB.bind_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_recv_error(error: i32) {
    WSPUDP_STUB.recv_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_recv(data: *const u8, len: i32,
                                                  address: u32) {
    let count = len.clamp(0, 1024) as usize;
    if !data.is_null() {
        std::ptr::copy_nonoverlapping(data, WSPUDP_STUB.recv_data.as_mut_ptr(), count);
    }
    WSPUDP_STUB.recv_len = count as i32;
    WSPUDP_STUB.recv_addr = address;
    WSPUDP_STUB.recv_ready = true;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_clear_recv() {
    WSPUDP_STUB.recv_ready = false;
    WSPUDP_STUB.recv_len = 0;
    WSPUDP_STUB.recv_addr = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_set_send_error(error: i32) {
    WSPUDP_STUB.send_error = error;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_bind_count() -> i32 {
    WSPUDP_STUB.bind_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_bound_port() -> u16 {
    WSPUDP_STUB.bound_port
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_linger_onoff() -> u16 {
    WSPUDP_STUB.linger_onoff
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_linger_linger() -> u16 {
    WSPUDP_STUB.linger_linger
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_broadcast_option() -> i32 {
    WSPUDP_STUB.broadcast_option
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_count() -> i32 {
    WSPUDP_STUB.sent_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_len() -> i32 {
    WSPUDP_STUB.sent_len
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_byte(index: i32) -> u8 {
    WSPUDP_STUB.sent_data[index as usize]
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_sent_addr() -> u32 {
    WSPUDP_STUB.sent_addr
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_send_message_count() -> i32 {
    WSPUDP_STUB.send_message_count
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_keyboard_checks() -> i32 {
    WSPUDP_STUB.keyboard_checks
}

/// The C++ stub's `KeyboardClass::Check` reports the same side effect into the
/// one shared counter.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_note_keyboard_check() {
    WSPUDP_STUB.keyboard_checks += 1;
}

/// The C++ stub's `SendMessage` reports the same self-post into the one shared
/// counter.
#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_note_send_message() {
    WSPUDP_STUB.send_message_count += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_error_clears() -> i32 {
    WSPUDP_STUB.error_clears
}

#[no_mangle]
pub unsafe extern "C" fn cnc_wspudp_stub_last_error() -> i32 {
    WSPUDP_STUB.last_error
}
