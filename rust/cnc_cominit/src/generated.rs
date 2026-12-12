/// `winerror.h`'s `typedef long HRESULT;`, narrowed to the 32-bit
/// `long` the game's Windows target has (this host's is 64).
pub type HRESULT = i32;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Clone)]
pub struct ComInit {}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Global_COM_Initializer_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Global_COM_Initializer_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Global_COM_Initializer_4_SyncCell<T> {}
unsafe impl<T> Send for Global_COM_Initializer_4_SyncCell<T> {}

unsafe fn __static_init_Global_COM_Initializer_4() -> Global_COM_Initializer_4_SyncCell<ComInit> {
    Global_COM_Initializer_4_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: ComInit = ComInit::construct();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static Global_COM_Initializer_4: std::sync::OnceLock<Global_COM_Initializer_4_SyncCell<ComInit>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Global_COM_Initializer_4_get() -> &'static ComInit {
    &Global_COM_Initializer_4.get_or_init(|| unsafe { __static_init_Global_COM_Initializer_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Global_COM_Initializer_4_get_mut() -> &'static mut ComInit {
    let cell = Global_COM_Initializer_4.get_or_init(|| unsafe { __static_init_Global_COM_Initializer_4() });
    &mut (*(cell as *const Global_COM_Initializer_4_SyncCell<ComInit> as *mut Global_COM_Initializer_4_SyncCell<ComInit>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    let _ = Global_COM_Initializer_4_get();
}

// The closure's two entry points, as `cominitstub.h` defines them.
//
// The stub counts each call (`s_ole_initialize_calls`, `s_ole_uninitialize_calls`)
// so the harness can prove the constructor and destructor paths reached them;
// the C++ side calls the same two symbols.
unsafe extern "C" {
    #[link_name = "OleInitialize"]
    fn ole_initialize(pv_reserved: *mut c_void) -> i32;
    #[link_name = "OleUninitialize"]
    fn ole_uninitialize();
}

use std::ffi::c_void;

impl ComInit {
    /// `ComInit::ComInit` -- the shipped constructor, which calls
    /// `OleInitialize(NULL)` and ignores the `HRESULT`, exactly as the shipped
    /// body does. The file-scope instance below is what calls it, once.
    pub unsafe fn construct() -> ComInit {
        let hres: HRESULT = ole_initialize(std::ptr::null_mut());
        let _ = hres;
        ComInit {}
    }

    /// `ComInit::~ComInit` -- the shipped destructor, which calls
    /// `OleUninitialize()`.
    pub unsafe fn destroy(&mut self) {
        ole_uninitialize();
    }
}
