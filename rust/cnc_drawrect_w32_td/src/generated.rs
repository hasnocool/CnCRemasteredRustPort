#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LockCount_0_SyncCell<T>(T);
impl<T> std::ops::Deref for LockCount_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LockCount_0_SyncCell<T> {}
unsafe impl<T> Send for LockCount_0_SyncCell<T> {}

unsafe fn __static_init_LockCount_0() -> LockCount_0_SyncCell<i32> {
    LockCount_0_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static LockCount_0: std::sync::OnceLock<LockCount_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LockCount_0_get() -> &'static i32 {
    &LockCount_0.get_or_init(|| unsafe { __static_init_LockCount_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LockCount_0_get_mut() -> &'static mut i32 {
    let cell = LockCount_0.get_or_init(|| unsafe { __static_init_LockCount_0() });
    &mut (*(cell as *const LockCount_0_SyncCell<i32> as *mut LockCount_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnlockCount_1_SyncCell<T>(T);
impl<T> std::ops::Deref for UnlockCount_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnlockCount_1_SyncCell<T> {}
unsafe impl<T> Send for UnlockCount_1_SyncCell<T> {}

unsafe fn __static_init_UnlockCount_1() -> UnlockCount_1_SyncCell<i32> {
    UnlockCount_1_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UnlockCount_1: std::sync::OnceLock<UnlockCount_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnlockCount_1_get() -> &'static i32 {
    &UnlockCount_1.get_or_init(|| unsafe { __static_init_UnlockCount_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnlockCount_1_get_mut() -> &'static mut i32 {
    let cell = UnlockCount_1.get_or_init(|| unsafe { __static_init_UnlockCount_1() });
    &mut (*(cell as *const UnlockCount_1_SyncCell<i32> as *mut UnlockCount_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LineCount_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LineCount_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LineCount_2_SyncCell<T> {}
unsafe impl<T> Send for LineCount_2_SyncCell<T> {}

unsafe fn __static_init_LineCount_2() -> LineCount_2_SyncCell<i32> {
    LineCount_2_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static LineCount_2: std::sync::OnceLock<LineCount_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LineCount_2_get() -> &'static i32 {
    &LineCount_2.get_or_init(|| unsafe { __static_init_LineCount_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LineCount_2_get_mut() -> &'static mut i32 {
    let cell = LineCount_2.get_or_init(|| unsafe { __static_init_LineCount_2() });
    &mut (*(cell as *const LineCount_2_SyncCell<i32> as *mut LineCount_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LineSX_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LineSX_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LineSX_3_SyncCell<T> {}
unsafe impl<T> Send for LineSX_3_SyncCell<T> {}

unsafe fn __static_init_LineSX_3() -> LineSX_3_SyncCell<[i32; 16]> {
    LineSX_3_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static LineSX_3: std::sync::OnceLock<LineSX_3_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LineSX_3_get() -> &'static [i32; 16] {
    &LineSX_3.get_or_init(|| unsafe { __static_init_LineSX_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LineSX_3_get_mut() -> &'static mut [i32; 16] {
    let cell = LineSX_3.get_or_init(|| unsafe { __static_init_LineSX_3() });
    &mut (*(cell as *const LineSX_3_SyncCell<[i32; 16]> as *mut LineSX_3_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LineSY_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LineSY_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LineSY_4_SyncCell<T> {}
unsafe impl<T> Send for LineSY_4_SyncCell<T> {}

unsafe fn __static_init_LineSY_4() -> LineSY_4_SyncCell<[i32; 16]> {
    LineSY_4_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static LineSY_4: std::sync::OnceLock<LineSY_4_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LineSY_4_get() -> &'static [i32; 16] {
    &LineSY_4.get_or_init(|| unsafe { __static_init_LineSY_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LineSY_4_get_mut() -> &'static mut [i32; 16] {
    let cell = LineSY_4.get_or_init(|| unsafe { __static_init_LineSY_4() });
    &mut (*(cell as *const LineSY_4_SyncCell<[i32; 16]> as *mut LineSY_4_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LineDX_5_SyncCell<T>(T);
impl<T> std::ops::Deref for LineDX_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LineDX_5_SyncCell<T> {}
unsafe impl<T> Send for LineDX_5_SyncCell<T> {}

unsafe fn __static_init_LineDX_5() -> LineDX_5_SyncCell<[i32; 16]> {
    LineDX_5_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static LineDX_5: std::sync::OnceLock<LineDX_5_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LineDX_5_get() -> &'static [i32; 16] {
    &LineDX_5.get_or_init(|| unsafe { __static_init_LineDX_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LineDX_5_get_mut() -> &'static mut [i32; 16] {
    let cell = LineDX_5.get_or_init(|| unsafe { __static_init_LineDX_5() });
    &mut (*(cell as *const LineDX_5_SyncCell<[i32; 16]> as *mut LineDX_5_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LineDY_6_SyncCell<T>(T);
impl<T> std::ops::Deref for LineDY_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LineDY_6_SyncCell<T> {}
unsafe impl<T> Send for LineDY_6_SyncCell<T> {}

unsafe fn __static_init_LineDY_6() -> LineDY_6_SyncCell<[i32; 16]> {
    LineDY_6_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static LineDY_6: std::sync::OnceLock<LineDY_6_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LineDY_6_get() -> &'static [i32; 16] {
    &LineDY_6.get_or_init(|| unsafe { __static_init_LineDY_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LineDY_6_get_mut() -> &'static mut [i32; 16] {
    let cell = LineDY_6.get_or_init(|| unsafe { __static_init_LineDY_6() });
    &mut (*(cell as *const LineDY_6_SyncCell<[i32; 16]> as *mut LineDY_6_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LineColor_7_SyncCell<T>(T);
impl<T> std::ops::Deref for LineColor_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LineColor_7_SyncCell<T> {}
unsafe impl<T> Send for LineColor_7_SyncCell<T> {}

unsafe fn __static_init_LineColor_7() -> LineColor_7_SyncCell<[i32; 16]> {
    LineColor_7_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static LineColor_7: std::sync::OnceLock<LineColor_7_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LineColor_7_get() -> &'static [i32; 16] {
    &LineColor_7.get_or_init(|| unsafe { __static_init_LineColor_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LineColor_7_get_mut() -> &'static mut [i32; 16] {
    let cell = LineColor_7.get_or_init(|| unsafe { __static_init_LineColor_7() });
    &mut (*(cell as *const LineColor_7_SyncCell<[i32; 16]> as *mut LineColor_7_SyncCell<[i32; 16]>)).0
}
impl GraphicViewPortClass {
pub unsafe fn Lock(this: *mut Self) -> i32 {
        (*LockCount_0_get_mut()).postfix_inc();
        return (1);
    }
pub unsafe fn Unlock(this: *mut Self) -> i32 {
        (*UnlockCount_1_get_mut()).postfix_inc();
        return (1);
    }
pub unsafe fn Draw_Line(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        if ((*LineCount_2_get_mut()) < (16)) {
            (*LineSX_3_get_mut())
                [(*LineCount_2_get_mut()) as usize] = sx;
            (*LineSY_4_get_mut())
                [(*LineCount_2_get_mut()) as usize] = sy;
            (*LineDX_5_get_mut())
                [(*LineCount_2_get_mut()) as usize] = dx;
            (*LineDY_6_get_mut())
                [(*LineCount_2_get_mut()) as usize] = dy;
            (*LineColor_7_get_mut())
                [(*LineCount_2_get_mut()) as usize] =
                (color as i32);
        }
        (*LineCount_2_get_mut()).postfix_inc();
    }
pub unsafe fn Draw_Rect(
        this: *mut Self,
        mut x1_pixel: i32,
        mut y1_pixel: i32,
        mut x2_pixel: i32,
        mut y2_pixel: i32,
        mut color: u8,
    ) {
        (unsafe { GraphicViewPortClass::Lock(this) });
        (unsafe {
            let _sy: i32 = y1_pixel;
            let _dy: i32 = y1_pixel;
            GraphicViewPortClass::Draw_Line(this, x1_pixel, _sy, x2_pixel, _dy, color)
        });
        (unsafe {
            let _sy: i32 = y2_pixel;
            let _dy: i32 = y2_pixel;
            GraphicViewPortClass::Draw_Line(this, x1_pixel, _sy, x2_pixel, _dy, color)
        });
        (unsafe {
            let _sx: i32 = x1_pixel;
            let _dx: i32 = x1_pixel;
            GraphicViewPortClass::Draw_Line(this, _sx, y1_pixel, _dx, y2_pixel, color)
        });
        (unsafe {
            let _sx: i32 = x2_pixel;
            let _dx: i32 = x2_pixel;
            GraphicViewPortClass::Draw_Line(this, _sx, y1_pixel, _dx, y2_pixel, color)
        });
        (unsafe { GraphicViewPortClass::Unlock(this) });
    }
}

pub unsafe fn CNC_DRAWRECT_W32_TD_Reset() {
    (*LockCount_0_get_mut()) = 0;
    (*UnlockCount_1_get_mut()) = 0;
    (*LineCount_2_get_mut()) = 0;
}
pub unsafe fn CNC_DRAWRECT_W32_TD_LockCount() -> i32 {
    return (*LockCount_0_get_mut());
}
pub unsafe fn CNC_DRAWRECT_W32_TD_UnlockCount() -> i32 {
    return (*UnlockCount_1_get_mut());
}
pub unsafe fn CNC_DRAWRECT_W32_TD_LineCount() -> i32 {
    return (*LineCount_2_get_mut());
}
pub unsafe fn CNC_DRAWRECT_W32_TD_LineGet(
    mut index: i32,
    mut sx: *mut i32,
    mut sy: *mut i32,
    mut dx: *mut i32,
    mut dy: *mut i32,
    mut color: *mut i32,
) {
    (*sx) = (*LineSX_3_get_mut())[(index) as usize];
    (*sy) = (*LineSY_4_get_mut())[(index) as usize];
    (*dx) = (*LineDX_5_get_mut())[(index) as usize];
    (*dy) = (*LineDY_6_get_mut())[(index) as usize];
    (*color) = (*LineColor_7_get_mut())[(index) as usize];
}

pub unsafe fn __cpp2rust_init_globals() {
    *LockCount_0_get();
    *UnlockCount_1_get();
    *LineCount_2_get();
    *LineSX_3_get();
    *LineSY_4_get();
    *LineDX_5_get();
    *LineDY_6_get();
    *LineColor_7_get();
}
