/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PacketTransport_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PacketTransport_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PacketTransport_0_SyncCell<T> {}
unsafe impl<T> Send for PacketTransport_0_SyncCell<T> {}

unsafe fn __static_init_PacketTransport_0() -> PacketTransport_0_SyncCell<*mut WinsockInterfaceClass> {
    PacketTransport_0_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PacketTransport_0: std::sync::OnceLock<PacketTransport_0_SyncCell<*mut WinsockInterfaceClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PacketTransport_0_get() -> &'static *mut WinsockInterfaceClass {
    &PacketTransport_0.get_or_init(|| unsafe { __static_init_PacketTransport_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PacketTransport_0_get_mut() -> &'static mut *mut WinsockInterfaceClass {
    let cell = PacketTransport_0.get_or_init(|| unsafe { __static_init_PacketTransport_0() });
    &mut (*(cell as *const PacketTransport_0_SyncCell<*mut WinsockInterfaceClass> as *mut PacketTransport_0_SyncCell<*mut WinsockInterfaceClass>)).0
}
#[derive(Clone, Copy, Default)]
pub struct WinsockInterfaceClass;
pub unsafe fn __cpp2rust_init_globals() {
    *PacketTransport_0_get();
}
