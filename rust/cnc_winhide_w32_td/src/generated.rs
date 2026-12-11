pub type WindowIndexType = i32;
pub const WINDOWX: WindowIndexType = 0;
pub const WINDOWY: WindowIndexType = 1;
pub const WINDOWWIDTH: WindowIndexType = 2;
pub const WINDOWHEIGHT: WindowIndexType = 3;
pub const WINDOWFCOL: WindowIndexType = 4;
pub const WINDOWBCOL: WindowIndexType = 5;
pub const WINDOWCURSORX: WindowIndexType = 6;
pub const WINDOWCURSORY: WindowIndexType = 7;
pub const WINDOWPADDING: WindowIndexType = 4096;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_0_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_0_SyncCell<T> {}
unsafe impl<T> Send for WindowList_0_SyncCell<T> {}

unsafe fn __static_init_WindowList_0() -> WindowList_0_SyncCell<[[i32; 9]; 16]> {
    WindowList_0_SyncCell(unsafe {  [[0_i32; 9]; 16] 
    })
}

/// The static, initialised exactly once.
pub static WindowList_0: std::sync::OnceLock<WindowList_0_SyncCell<[[i32; 9]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_0_get() -> &'static [[i32; 9]; 16] {
    &WindowList_0.get_or_init(|| unsafe { __static_init_WindowList_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_0_get_mut() -> &'static mut [[i32; 9]; 16] {
    let cell = WindowList_0.get_or_init(|| unsafe { __static_init_WindowList_0() });
    &mut (*(cell as *const WindowList_0_SyncCell<[[i32; 9]; 16]> as *mut WindowList_0_SyncCell<[[i32; 9]; 16]>)).0
}
pub unsafe fn CNC_WINHIDE_W32_TD_Reset() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    i = 0;
    'loop_: while ((i) < (16)) {
        'for_body: {
            j = 0;
            'loop__2: while ((j) < (9)) {
                'for_body_2: {
                    (*WindowList_0_get_mut())[(i) as usize]
                        [(j) as usize] = 0;
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
}
pub unsafe fn CNC_WINHIDE_W32_TD_SetCell(mut window: i32, mut index: i32, mut value: i32) {
    if ((((window) >= (0)) && ((window) < (16))) && ((index) >= (0))) && ((index) < (9)) {
        (*WindowList_0_get_mut())[(window) as usize]
            [(index) as usize] = value;
    }
}
pub unsafe fn CNC_WINHIDE_W32_TD_GetCell(mut window: i32, mut index: i32) -> i32 {
    if ((((window) >= (0)) && ((window) < (16))) && ((index) >= (0))) && ((index) < (9)) {
        return ((*WindowList_0_get_mut())[(window) as usize]
            [(index) as usize]);
    }
    return (0);
}
pub unsafe fn Window_Hide_Mouse(mut window: i32) {
    // Original indexes WindowList[window] unchecked (UB out of range);
    // the guard only covers that UB case, in-range reads are verbatim.
    if ((window) < (0)) || ((window) >= (16)) {
        return;
    }
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    let mut w: i32 = 0_i32;
    let mut h: i32 = 0_i32;
    x = (((*WindowList_0_get_mut())[(window) as usize]
        [(WINDOWX) as usize])
        << (3));
    y = (*WindowList_0_get_mut())[(window) as usize]
        [(WINDOWY) as usize];
    w = (((*WindowList_0_get_mut())[(window) as usize]
        [(WINDOWWIDTH) as usize])
        << (3));
    h = (*WindowList_0_get_mut())[(window) as usize]
        [(WINDOWHEIGHT) as usize];
}
pub unsafe fn Window_Show_Mouse() {}
pub unsafe fn __cpp2rust_init_globals() {
    *WindowList_0_get();
}
