use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
pub struct anon_0 {
    pub Address: *mut c_void,
    pub Length: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ECB {
    pub Link_Address: *mut c_void,
    pub Event_Service_Routine: Option<unsafe fn()>,
    pub InUse: u8,
    pub CompletionCode: u8,
    pub SocketNumber: u16,
    pub ConnectionID: u16,
    pub RestOfWorkspace: u16,
    pub DriverWorkspace: [u8; 12],
    pub ImmediateAddress: [u8; 6],
    pub PacketCount: u16,
    pub Packet: [anon_0; 2],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RMIType {
    pub edi: i32,
    pub esi: i32,
    pub ebp: i32,
    pub Reserved: i32,
    pub ebx: i32,
    pub edx: i32,
    pub ecx: i32,
    pub eax: i32,
    pub Flags: i16,
    pub es: i16,
    pub ds: i16,
    pub fs: i16,
    pub gs: i16,
    pub ip: i16,
    pub cs: i16,
    pub sp: i16,
    pub ss: i16,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct initialise_result_1_SyncCell<T>(T);
impl<T> std::ops::Deref for initialise_result_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for initialise_result_1_SyncCell<T> {}
unsafe impl<T> Send for initialise_result_1_SyncCell<T> {}

unsafe fn __static_init_initialise_result_1() -> initialise_result_1_SyncCell<i32> {
    initialise_result_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static initialise_result_1: std::sync::OnceLock<initialise_result_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn initialise_result_1_get() -> &'static i32 {
    &initialise_result_1.get_or_init(|| unsafe { __static_init_initialise_result_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn initialise_result_1_get_mut() -> &'static mut i32 {
    let cell = initialise_result_1.get_or_init(|| unsafe { __static_init_initialise_result_1() });
    &mut (*(cell as *const initialise_result_1_SyncCell<i32> as *mut initialise_result_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct initialise_calls_2_SyncCell<T>(T);
impl<T> std::ops::Deref for initialise_calls_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for initialise_calls_2_SyncCell<T> {}
unsafe impl<T> Send for initialise_calls_2_SyncCell<T> {}

unsafe fn __static_init_initialise_calls_2() -> initialise_calls_2_SyncCell<i32> {
    initialise_calls_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static initialise_calls_2: std::sync::OnceLock<initialise_calls_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn initialise_calls_2_get() -> &'static i32 {
    &initialise_calls_2.get_or_init(|| unsafe { __static_init_initialise_calls_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn initialise_calls_2_get_mut() -> &'static mut i32 {
    let cell = initialise_calls_2.get_or_init(|| unsafe { __static_init_initialise_calls_2() });
    &mut (*(cell as *const initialise_calls_2_SyncCell<i32> as *mut initialise_calls_2_SyncCell<i32>)).0
}
pub unsafe fn IPX_Initialise_3() -> i32 {
    (*initialise_calls_2_get_mut()).postfix_inc();
    return (*initialise_result_1_get_mut());
}
pub unsafe fn CNC_IPX_Initialise_Set_4(mut result: i32) {
    (*initialise_result_1_get_mut()) = result;
}
pub unsafe fn CNC_IPX_Initialise_Calls_5() -> i32 {
    return (*initialise_calls_2_get_mut());
}
pub unsafe fn CNC_IPX_Initialise_Reset_6() {
    (*initialise_result_1_get_mut()) = 0;
    (*initialise_calls_2_get_mut()) = 0;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn IPX_SPX_Installed_7() -> i32 {
    return (unsafe { IPX_Initialise_3() });
}
pub unsafe fn __cpp2rust_init_globals() {
    *initialise_result_1_get();
    *initialise_calls_2_get();
}
