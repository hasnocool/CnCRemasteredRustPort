use std::ffi::c_char;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CommHeaderType {
    pub MagicNumber: u16,
    pub Code: u8,
    pub PacketID: u32,
}
pub type ConnectionClass_ConnectionEnum = u32;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_ACK: ConnectionClass_ConnectionEnum = 0;
pub const ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK: ConnectionClass_ConnectionEnum = 1;
pub const ConnectionClass_ConnectionEnum_PACKET_ACK: ConnectionClass_ConnectionEnum = 2;
pub const ConnectionClass_ConnectionEnum_PACKET_COUNT: ConnectionClass_ConnectionEnum = 3;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConnectionClass {
    pub MaxPacketLen: i32,
    pub PacketBuf: *mut c_char,
    pub MagicNum: u16,
    pub RetryDelta: u32,
    pub MaxRetries: u32,
    pub Timeout: u32,
    // The pure virtual queue services, lowered to result slots so the shipped
    // `Service` branch and its `&&` short-circuit stay verbatim. The counters
    // make the dispatch observable to the differential harness.
    pub Service_Send_Queue_Result: i32,
    pub Service_Receive_Queue_Result: i32,
    pub Service_Send_Queue_Calls: u32,
    pub Service_Receive_Queue_Calls: u32,
}

impl ConnectionClass {
    /// The shipped `new char[MaxPacketLen]`; the size is the pinned Win32
    /// `sizeof(CommHeaderType)` (8) plus `maxlen`.
    pub unsafe fn destructor(&mut self) {
        if !self.PacketBuf.is_null() {
            let __len = self.MaxPacketLen as usize;
            std::alloc::dealloc(
                self.PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(__len, 1),
            );
            self.PacketBuf = std::ptr::null_mut();
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        mut maxlen: i32,
        mut magicnum: u16,
        mut retry_delta: u32,
        mut max_retries: u32,
        mut timeout: u32,
    ) {
        (&raw mut (*this).MaxPacketLen).write(0_i32);
        (&raw mut (*this).PacketBuf).write(std::ptr::null_mut());
        (&raw mut (*this).MagicNum).write(0_u16);
        (&raw mut (*this).RetryDelta).write(0_u32);
        (&raw mut (*this).MaxRetries).write(0_u32);
        (&raw mut (*this).Timeout).write(0_u32);
        (&raw mut (*this).Service_Send_Queue_Result).write(0_i32);
        (&raw mut (*this).Service_Receive_Queue_Result).write(0_i32);
        (&raw mut (*this).Service_Send_Queue_Calls).write(0_u32);
        (&raw mut (*this).Service_Receive_Queue_Calls).write(0_u32);
        (*this).MaxPacketLen = (((maxlen as usize)
            .wrapping_add((::std::mem::size_of::<CommHeaderType>() as usize)))
            as i32);
        (*this).MagicNum = magicnum;
        (*this).RetryDelta = retry_delta;
        (*this).MaxRetries = max_retries;
        (*this).Timeout = timeout;
        let __len = (*this).MaxPacketLen as usize;
        (*this).PacketBuf = if __len == 0 {
            std::ptr::null_mut()
        } else {
            std::alloc::alloc(std::alloc::Layout::from_size_align_unchecked(__len, 1))
                as *mut c_char
        };
    }
    unsafe fn Init(&mut self) {}
    pub unsafe fn Service(&mut self) -> i32 {
        if ((unsafe { self.Service_Send_Queue() }) != 0)
            && ((unsafe { self.Service_Receive_Queue() }) != 0)
        {
            return (1);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn Time() -> u32 {
        return (unsafe {
            crate::tick_count_time()
        });
    }
    unsafe fn Magic_Num(this: *mut Self) -> u16 {
        return ((*this).MagicNum);
    }
    unsafe fn Retry_Delta(this: *mut Self) -> u32 {
        return ((*this).RetryDelta);
    }
    unsafe fn Set_Retry_Delta(this: *mut Self, mut delta: u32) {
        (*this).RetryDelta = delta;
    }
    unsafe fn Max_Retries(this: *mut Self) -> u32 {
        return ((*this).MaxRetries);
    }
    unsafe fn Set_Max_Retries(this: *mut Self, mut retries: u32) {
        (*this).MaxRetries = retries;
    }
    unsafe fn Time_Out(this: *mut Self) -> u32 {
        return ((*this).Timeout);
    }
    unsafe fn Set_TimeOut(this: *mut Self, mut t: u32) {
        (*this).Timeout = t;
    }
    unsafe fn Max_Packet_Len(this: *mut Self) -> u32 {
        return (((*this).MaxPacketLen) as u32);
    }
    pub unsafe fn Command_Name(mut command: i32) -> *mut c_char {
        if ((command) >= (0)) && ((command) < (ConnectionClass_ConnectionEnum_PACKET_COUNT as i32))
        {
            return ((*Commands_1_get_mut())
                [(command) as usize]);
        } else {
            return std::ptr::null_mut();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn Service_Send_Queue(&mut self) -> i32 {
        self.Service_Send_Queue_Calls += 1;
        self.Service_Send_Queue_Result
    }
    unsafe fn Service_Receive_Queue(&mut self) -> i32 {
        self.Service_Receive_Queue_Calls += 1;
        self.Service_Receive_Queue_Result
    }
    unsafe fn Send(&mut self, _buf: *mut c_char, _buflen: i32) -> i32 { 0 }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Commands_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Commands_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Commands_1_SyncCell<T> {}
unsafe impl<T> Send for Commands_1_SyncCell<T> {}

unsafe fn __static_init_Commands_1() -> Commands_1_SyncCell<[*mut c_char; 3]> {
    Commands_1_SyncCell(unsafe { 
        [
            (c"ADATA".as_ptr()).cast_mut(),
            (c"NDATA".as_ptr()).cast_mut(),
            (c"ACK".as_ptr()).cast_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Commands_1: std::sync::OnceLock<Commands_1_SyncCell<[*mut c_char; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Commands_1_get() -> &'static [*mut c_char; 3] {
    &Commands_1.get_or_init(|| unsafe { __static_init_Commands_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Commands_1_get_mut() -> &'static mut [*mut c_char; 3] {
    let cell = Commands_1.get_or_init(|| unsafe { __static_init_Commands_1() });
    &mut (*(cell as *const Commands_1_SyncCell<[*mut c_char; 3]> as *mut Commands_1_SyncCell<[*mut c_char; 3]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    let _ = Commands_1_get();
}
