use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone)]
pub struct CNC_DDE_Record {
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_4_SyncCell<T> {}
unsafe impl<T> Send for Record_4_SyncCell<T> {}

unsafe fn __static_init_Record_4() -> Record_4_SyncCell<CNC_DDE_Record> {
    Record_4_SyncCell(unsafe {  <CNC_DDE_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static Record_4: std::sync::OnceLock<Record_4_SyncCell<CNC_DDE_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_4_get() -> &'static CNC_DDE_Record {
    &Record_4.get_or_init(|| unsafe { __static_init_Record_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_4_get_mut() -> &'static mut CNC_DDE_Record {
    let cell = Record_4.get_or_init(|| unsafe { __static_init_Record_4() });
    &mut (*(cell as *const Record_4_SyncCell<CNC_DDE_Record> as *mut Record_4_SyncCell<CNC_DDE_Record>)).0
}
pub unsafe fn CNC_DDE_Record_Get_5() -> *mut CNC_DDE_Record {
    return (&raw mut (*Record_4_get_mut())
        as *mut CNC_DDE_Record);
}
pub unsafe fn CNC_DDE_Record_Reset_6() {
    {
        let mut byte_0 = ((&raw mut (*Record_4_get_mut())
            as *mut CNC_DDE_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_DDE_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_4_get_mut())
            as *mut CNC_DDE_Record) as *mut c_void)
    };
}
pub unsafe fn CNC_DDE_Connect_Result_Set_7(mut handle: *mut c_void) {
    (*Record_4_get_mut()).ConnectResult = handle;
}
pub unsafe fn CNC_DDE_Transact_Result_Set_8(mut result: *mut c_void) {
    (*Record_4_get_mut()).TransactResult = result;
}
pub unsafe fn CNC_DDE_Disconnect_Result_Set_9(mut result: i32) {
    (*Record_4_get_mut()).DisconnectResult = result;
}
pub unsafe fn CNC_DDE_Uninit_Result_Set_10(mut result: i32) {
    (*Record_4_get_mut()).UninitResult = result;
}
pub unsafe fn DdeUninitialize_11(mut idInst: u64) -> i32 {
    (*Record_4_get_mut())
        .UninitCalls
        .postfix_inc();
    (*Record_4_get_mut()).UninitId = (idInst as u32);
    return (*Record_4_get_mut()).UninitResult;
}
pub unsafe fn DdeConnect_12(
    mut idInst: u64,
    mut hszService: *mut c_void,
    mut hszTopic: *mut c_void,
    mut pcc: *mut c_void,
) -> *mut c_void {
    (*Record_4_get_mut())
        .ConnectCalls
        .postfix_inc();
    (*Record_4_get_mut()).ConnectId = (idInst as u32);
    (*Record_4_get_mut()).ConnectName = hszService;
    (*Record_4_get_mut()).ConnectTopic = hszTopic;
    (*Record_4_get_mut()).ConnectContext = pcc;
    return (*Record_4_get_mut()).ConnectResult;
}
pub unsafe fn DdeDisconnect_13(mut hConv: *mut c_void) -> i32 {
    (*Record_4_get_mut())
        .DisconnectCalls
        .postfix_inc();
    (*Record_4_get_mut()).DisconnectHandle = hConv;
    return (*Record_4_get_mut()).DisconnectResult;
}
pub unsafe fn DdeClientTransaction_14(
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
    (*Record_4_get_mut())
        .TransactCalls
        .postfix_inc();
    (*Record_4_get_mut()).TransactLen = (cbDataSize as u32);
    (*Record_4_get_mut()).TransactConv = hConv;
    (*Record_4_get_mut()).TransactTopic = hszItem;
    (*Record_4_get_mut()).TransactFormat = wFmt;
    (*Record_4_get_mut()).TransactType = wType;
    (*Record_4_get_mut()).TransactTimeout = (dwTimeout as u32);
    (*Record_4_get_mut()).TransactDataLen =
        if ((n as usize) > (::std::mem::size_of::<[u8; 64]>())) {
            (::std::mem::size_of::<[u8; 64]>() as i32)
        } else {
            (n as i32)
        };
    if (!(pData).is_null())
        && (((*Record_4_get_mut()).TransactDataLen) > (0))
    {
        {
            let mut __tmp_0 = { (pData as *const c_void) };
            let mut __tmp_1 = {
                ((*Record_4_get_mut()).TransactDataLen
                    as usize)
            };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((*Record_4_get_mut())
                        .TransactData
                        .as_mut_ptr() as *mut c_void),
                    __tmp_1,
                )
            }
            ((*Record_4_get_mut())
                .TransactData
                .as_mut_ptr() as *mut c_void)
        };
    };
    return (*Record_4_get_mut()).TransactResult;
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
        name1;
        name2;
        return;
    }
pub unsafe fn destruct(this: *mut Self) {
        (unsafe {
            DdeUninitialize_11((*id_inst_1_get_mut()))
        });
    }
pub unsafe fn Enable_Callback(this: *mut Self, mut flag: i32) -> i32 {
        return ({
            (*process_pokes_2_get_mut()) = flag;
            (*process_pokes_2_get_mut())
        });
    }
pub unsafe fn Test_Server_Running(this: *mut Self, mut name: *mut c_void) -> i32 {
        if ((unsafe { Instance_Class::Open_Poke_Connection(this, name) }) == (1)) {
            (unsafe { Instance_Class::Close_Poke_Connection(this) });
            return (1);
        } else {
            return (0);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Open_Poke_Connection(this: *mut Self, mut name: *mut c_void) -> i32 {
        (*this).conv_handle = (unsafe {
            DdeConnect_12(
                (*id_inst_1_get_mut()),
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
            return (unsafe { DdeDisconnect_13(temp_handle) });
        } else {
            return (1);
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
pub unsafe fn dde_callback(
        mut dde_event: u32,
        mut uFmt: u32,
        mut _a2: *mut c_void,
        mut hsz1: *mut c_void,
        mut hsz2: *mut c_void,
        mut hdata: *mut c_void,
        mut _a6: u64,
        mut _a7: u64,
    ) -> *mut c_void {
        dde_event;
        uFmt;
        hsz1;
        hsz2;
        hdata;
        return std::ptr::null_mut();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct id_inst_1_SyncCell<T>(T);
impl<T> std::ops::Deref for id_inst_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for id_inst_1_SyncCell<T> {}
unsafe impl<T> Send for id_inst_1_SyncCell<T> {}

unsafe fn __static_init_id_inst_1() -> id_inst_1_SyncCell<u64> {
    id_inst_1_SyncCell(unsafe {  0_u64
    })
}

/// The static, initialised exactly once.
pub static id_inst_1: std::sync::OnceLock<id_inst_1_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn id_inst_1_get() -> &'static u64 {
    &id_inst_1.get_or_init(|| unsafe { __static_init_id_inst_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn id_inst_1_get_mut() -> &'static mut u64 {
    let cell = id_inst_1.get_or_init(|| unsafe { __static_init_id_inst_1() });
    &mut (*(cell as *const id_inst_1_SyncCell<u64> as *mut id_inst_1_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct process_pokes_2_SyncCell<T>(T);
impl<T> std::ops::Deref for process_pokes_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for process_pokes_2_SyncCell<T> {}
unsafe impl<T> Send for process_pokes_2_SyncCell<T> {}

unsafe fn __static_init_process_pokes_2() -> process_pokes_2_SyncCell<i32> {
    process_pokes_2_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static process_pokes_2: std::sync::OnceLock<process_pokes_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn process_pokes_2_get() -> &'static i32 {
    &process_pokes_2.get_or_init(|| unsafe { __static_init_process_pokes_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn process_pokes_2_get_mut() -> &'static mut i32 {
    let cell = process_pokes_2.get_or_init(|| unsafe { __static_init_process_pokes_2() });
    &mut (*(cell as *const process_pokes_2_SyncCell<i32> as *mut process_pokes_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ascii_name_3_SyncCell<T>(T);
impl<T> std::ops::Deref for ascii_name_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ascii_name_3_SyncCell<T> {}
unsafe impl<T> Send for ascii_name_3_SyncCell<T> {}

unsafe fn __static_init_ascii_name_3() -> ascii_name_3_SyncCell<[c_char; 32]> {
    ascii_name_3_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static ascii_name_3: std::sync::OnceLock<ascii_name_3_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ascii_name_3_get() -> &'static [c_char; 32] {
    &ascii_name_3.get_or_init(|| unsafe { __static_init_ascii_name_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ascii_name_3_get_mut() -> &'static mut [c_char; 32] {
    let cell = ascii_name_3.get_or_init(|| unsafe { __static_init_ascii_name_3() });
    &mut (*(cell as *const ascii_name_3_SyncCell<[c_char; 32]> as *mut ascii_name_3_SyncCell<[c_char; 32]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *Record_4_get();
    *id_inst_1_get();
    *process_pokes_2_get();
    *ascii_name_3_get();
}
