const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn IPX_Initialise_1() -> i32 {
    return 0;
}
pub unsafe fn IPX_Get_Outstanding_Buffer95_2(mut buffer: *mut u8) -> i32 {
    return 0;
}
pub unsafe fn IPX_Shut_Down95_3() {}
pub unsafe fn IPX_Send_Packet95_4(
    mut _a0: *mut u8,
    mut _a1: *mut u8,
    mut _a2: i32,
    mut _a3: *mut u8,
    mut _a4: *mut u8,
) -> i32 {
    return 0;
}
pub unsafe fn IPX_Broadcast_Packet95_5(mut _a0: *mut u8, mut _a1: i32) -> i32 {
    return 0;
}
pub unsafe fn IPX_Start_Listening95_6() -> i32 {
    return 0;
}
pub unsafe fn IPX_Open_Socket95_7(mut socket: i32) -> i32 {
    return 0;
}
pub unsafe fn IPX_Close_Socket95_8(mut socket: i32) {}
pub unsafe fn IPX_Get_Connection_Number95_9() -> i32 {
    return 0;
}
pub unsafe fn IPX_Get_Local_Target95_10(
    mut _a0: *mut u8,
    mut _a1: *mut u8,
    mut _a2: u16,
    mut _a3: *mut u8,
) -> i32 {
    return 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowsNT_0_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowsNT_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowsNT_0_SyncCell<T> {}
unsafe impl<T> Send for WindowsNT_0_SyncCell<T> {}

unsafe fn __static_init_WindowsNT_0() -> WindowsNT_0_SyncCell<bool> {
    WindowsNT_0_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static WindowsNT_0: std::sync::OnceLock<WindowsNT_0_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowsNT_0_get() -> &'static bool {
    &WindowsNT_0.get_or_init(|| unsafe { __static_init_WindowsNT_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowsNT_0_get_mut() -> &'static mut bool {
    let cell = WindowsNT_0.get_or_init(|| unsafe { __static_init_WindowsNT_0() });
    &mut (*(cell as *const WindowsNT_0_SyncCell<bool> as *mut WindowsNT_0_SyncCell<bool>)).0
}
pub unsafe fn Load_IPX_Dll_11() -> bool {
    return false;
}
pub unsafe fn Unload_IPX_Dll_12() {}
pub unsafe fn IPX_Open_Socket_13(mut socket: u16) -> i32 {
    return -1_i32;
}
pub unsafe fn IPX_Close_Socket_14(mut socket: u16) -> i32 {
    return (0);
}
pub unsafe fn IPX_Get_Connection_Number_15() -> i32 {
    return -1_i32;
}
pub unsafe fn IPX_Broadcast_Packet_16(mut buf: *mut u8, mut buflen: i32) -> i32 {
    return 0;
}
pub unsafe fn IPX_Get_Local_Target_17(
    mut dest_network: *mut u8,
    mut dest_node: *mut u8,
    mut dest_socket: u16,
    mut bridge_address: *mut u8,
) -> i32 {
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    *WindowsNT_0_get();
}
