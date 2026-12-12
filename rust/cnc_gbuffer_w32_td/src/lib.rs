//! `TIBERIANDAWN/WIN32LIB/GBUFFER.CPP` -- GraphicBufferClass/GraphicViewPortClass,
//! translated (portable subset + DirectDraw recorders). The patch restores
//! the flattened multiple-inheritance layout and the default constructors /
//! destructors the normaliser drops.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
pub use cnc_support::postfix;
#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");
}
pub use generated::*;
use std::ffi::c_void;

pub const GBC_NONE: u32 = 0;
pub const GBC_VIDEOMEM: u32 = 1;
pub const GBC_VISIBLE: u32 = 2;

fn alloc_gb() -> *mut GraphicBufferClass {
    Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicBufferClass>()
    }))
}
pub fn new_graphic_buffer_user(
    w: i32,
    h: i32,
    buffer: *mut c_void,
    size: i64,
) -> *mut GraphicBufferClass {
    let p = alloc_gb();
    unsafe {
        GraphicBufferClass::construct_2(p, w, h, buffer, size as i32);
    }
    p
}
pub fn new_graphic_buffer(w: i32, h: i32, buffer: *mut c_void) -> *mut GraphicBufferClass {
    let p = alloc_gb();
    unsafe {
        GraphicBufferClass::construct_3(p, w, h, buffer);
    }
    p
}
pub fn new_graphic_buffer_flags(w: i32, h: i32, flags: u32) -> *mut GraphicBufferClass {
    let p = alloc_gb();
    unsafe {
        GraphicBufferClass::construct_1(p, w, h, flags);
    }
    p
}
pub fn new_graphic_buffer_default() -> *mut GraphicBufferClass {
    let p = alloc_gb();
    unsafe {
        GraphicBufferClass::construct_0(p);
    }
    p
}
pub fn destroy_graphic_buffer(this: *mut GraphicBufferClass) {
    unsafe {
        GraphicBufferClass::destroy_gb(this);
    }
}
pub fn new_viewport(
    gbuf: *mut GraphicBufferClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut GraphicViewPortClass {
    let p = Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicViewPortClass>()
    }));
    unsafe {
        GraphicViewPortClass::construct_1(p, gbuf, x, y, w, h);
    }
    p
}
pub fn new_viewport_default() -> *mut GraphicViewPortClass {
    let p = Box::leak(Box::new(unsafe {
        std::mem::zeroed::<GraphicViewPortClass>()
    }));
    unsafe {
        GraphicViewPortClass::construct_0(p);
    }
    p
}
pub fn destroy_viewport(this: *mut GraphicViewPortClass) {
    unsafe {
        GraphicViewPortClass::destroy_vp(this);
    }
}
pub fn viewport_attach(
    vp: *mut GraphicViewPortClass,
    gbuf: *mut GraphicBufferClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    unsafe {
        GraphicViewPortClass::Attach(vp, gbuf, x, y, w, h);
    }
}
pub fn viewport_change(vp: *mut GraphicViewPortClass, x: i32, y: i32, w: i32, h: i32) -> i32 {
    unsafe { GraphicViewPortClass::Change(vp, x, y, w, h) }
}
pub fn gb_lock(this: *mut GraphicBufferClass) -> i32 {
    unsafe { GraphicBufferClass::Lock(this) }
}
pub fn gb_unlock(this: *mut GraphicBufferClass) -> i32 {
    unsafe { GraphicBufferClass::Unlock(this) }
}
pub fn vp_lock(this: *mut GraphicViewPortClass) -> i32 {
    unsafe { GraphicViewPortClass::Lock(this) }
}
pub fn vp_unlock(this: *mut GraphicViewPortClass) -> i32 {
    unsafe { GraphicViewPortClass::Unlock(this) }
}
pub fn gb_uninit(this: *mut GraphicBufferClass) {
    unsafe {
        GraphicBufferClass::Un_Init(this);
    }
}
pub fn gb_attach_dd_surface(this: *mut GraphicBufferClass, other: *mut GraphicBufferClass) {
    unsafe {
        GraphicBufferClass::Attach_DD_Surface(this, other);
    }
}
pub fn dd_linear_blit(
    src: *mut GraphicViewPortClass,
    dest: *mut GraphicViewPortClass,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    w: i32,
    h: i32,
    mask: i32,
) -> i64 {
    unsafe {
        GraphicViewPortClass::DD_Linear_Blit_To_Linear(src, dest, sx, sy, dx, dy, w, h, mask) as i64
    }
}
pub fn set_logic_page_ptr(ptr: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    unsafe { generated::Set_Logic_Page_Ptr(ptr) }
}
pub fn set_logic_page_ref(ptr: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    unsafe { generated::Set_Logic_Page_Ref(ptr) }
}
pub fn logic_page() -> *mut GraphicViewPortClass {
    unsafe { *generated::LogicPage_5_get() }
}
pub fn total_locks() -> i32 {
    unsafe { *generated::TotalLocks_67_get() }
}
pub fn allow_hardware_blit_fills() -> i32 {
    unsafe { *generated::AllowHardwareBlitFills_68_get() }
}
pub fn palette_surface() -> *mut DirectDrawSurfaceStub {
    unsafe { *generated::PaletteSurface_1_get() }
}
pub fn focus_loss_function() -> Option<unsafe fn()> {
    unsafe { *generated::Gbuffer_Focus_Loss_Function_3_get() }
}
pub fn set_focus_loss_function(f: Option<unsafe fn()>) {
    unsafe {
        *generated::Gbuffer_Focus_Loss_Function_3_get_mut() = f;
    }
}
pub fn recorder_reset() {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_Reset();
    }
}
pub fn recorder_set_game_in_focus(v: i32) {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_SetGameInFocus(v);
    }
}
pub fn recorder_set_lock_result(v: i64) {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_SetLockResult(v as i32);
    }
}
pub fn recorder_set_unlock_result(v: i64) {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_SetUnlockResult(v as i32);
    }
}
pub fn recorder_set_blt_result(v: i64) {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_SetBltResult(v as i32);
    }
}
pub fn recorder_set_surface_ptr(p: *mut c_void) {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_SetSurfacePtr(p);
    }
}
pub fn recorder_set_pitch(v: i64) {
    unsafe {
        generated::CNC_GBUFFER_W32_TD_SetPitch(v as i32);
    }
}
pub fn recorder_create_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_CreateCalls() }
}
pub fn recorder_add_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_AddCalls() }
}
pub fn recorder_remove_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_RemoveCalls() }
}
pub fn recorder_restore_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_RestoreCalls() }
}
pub fn recorder_surface_lock_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_SurfaceLockCalls() }
}
pub fn recorder_surface_unlock_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_SurfaceUnlockCalls() }
}
pub fn recorder_blt_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_BltCalls() }
}
pub fn recorder_blt_flags() -> u64 {
    unsafe { generated::CNC_GBUFFER_W32_TD_BltFlags() as u64 }
}
pub fn recorder_blt_dest_rect() -> (i64, i64, i64, i64) {
    (
        unsafe { generated::CNC_GBUFFER_W32_TD_BltDestLeft() as i64 },
        unsafe { generated::CNC_GBUFFER_W32_TD_BltDestTop() as i64 },
        unsafe { generated::CNC_GBUFFER_W32_TD_BltDestRight() as i64 },
        unsafe { generated::CNC_GBUFFER_W32_TD_BltDestBottom() as i64 },
    )
}
pub fn recorder_blt_src_rect() -> (i64, i64, i64, i64) {
    (
        unsafe { generated::CNC_GBUFFER_W32_TD_BltSrcLeft() as i64 },
        unsafe { generated::CNC_GBUFFER_W32_TD_BltSrcTop() as i64 },
        unsafe { generated::CNC_GBUFFER_W32_TD_BltSrcRight() as i64 },
        unsafe { generated::CNC_GBUFFER_W32_TD_BltSrcBottom() as i64 },
    )
}
pub fn recorder_release_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_ReleaseCalls() }
}
pub fn recorder_attach_surface_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_AttachSurfaceCalls() }
}
pub fn recorder_block_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_BlockCalls() }
}
pub fn recorder_unblock_calls() -> i32 {
    unsafe { generated::CNC_GBUFFER_W32_TD_UnblockCalls() }
}

fn fn_to_void<T>(f: Option<T>) -> *mut c_void {
    match f {
        Some(v) => unsafe { std::mem::transmute_copy(&v) },
        None => std::ptr::null_mut(),
    }
}
fn void_to_fn<T>(p: *mut c_void) -> Option<T> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&p) })
    }
}

#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_new_user(
    w: i32,
    h: i32,
    buffer: *mut c_void,
    size: i64,
) -> *mut GraphicBufferClass {
    new_graphic_buffer_user(w, h, buffer, size)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_new_buffer(
    w: i32,
    h: i32,
    buffer: *mut c_void,
) -> *mut GraphicBufferClass {
    new_graphic_buffer(w, h, buffer)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_new_flags(
    w: i32,
    h: i32,
    flags: u32,
) -> *mut GraphicBufferClass {
    new_graphic_buffer_flags(w, h, flags)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_new_default() -> *mut GraphicBufferClass {
    new_graphic_buffer_default()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_destroy(this: *mut GraphicBufferClass) {
    if this.is_null() {
        return;
    }
    destroy_graphic_buffer(this);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_new_viewport(
    gbuf: *mut GraphicBufferClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut GraphicViewPortClass {
    if gbuf.is_null() {
        return std::ptr::null_mut();
    }
    new_viewport(gbuf, x, y, w, h)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_new_viewport_default() -> *mut GraphicViewPortClass {
    new_viewport_default()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_destroy_viewport(this: *mut GraphicViewPortClass) {
    if this.is_null() {
        return;
    }
    destroy_viewport(this);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_vp_attach(
    vp: *mut GraphicViewPortClass,
    gbuf: *mut GraphicBufferClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    if vp.is_null() {
        return;
    }
    if gbuf.is_null() {
        return;
    }
    viewport_attach(vp, gbuf, x, y, w, h);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_vp_change(
    vp: *mut GraphicViewPortClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> i32 {
    if vp.is_null() {
        return 0;
    }
    viewport_change(vp, x, y, w, h)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_gb_lock(this: *mut GraphicBufferClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    gb_lock(this)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_gb_unlock(this: *mut GraphicBufferClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    gb_unlock(this)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_vp_lock(this: *mut GraphicViewPortClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    vp_lock(this)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_vp_unlock(this: *mut GraphicViewPortClass) -> i32 {
    if this.is_null() {
        return 0;
    }
    vp_unlock(this)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_gb_uninit(this: *mut GraphicBufferClass) {
    if this.is_null() {
        return;
    }
    gb_uninit(this);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_attach_dd_surface(
    this: *mut GraphicBufferClass,
    other: *mut GraphicBufferClass,
) {
    if this.is_null() {
        return;
    }
    if other.is_null() {
        return;
    }
    gb_attach_dd_surface(this, other);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_dd_blit(
    src: *mut GraphicViewPortClass,
    dest: *mut GraphicViewPortClass,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    w: i32,
    h: i32,
    mask: i32,
) -> i64 {
    if src.is_null() {
        return 0;
    }
    if dest.is_null() {
        return 0;
    }
    dd_linear_blit(src, dest, sx, sy, dx, dy, w, h, mask)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_logic_page_ptr(
    ptr: *mut GraphicViewPortClass,
) -> *mut GraphicViewPortClass {
    set_logic_page_ptr(ptr)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_logic_page_ref(
    ptr: *mut GraphicViewPortClass,
) -> *mut GraphicViewPortClass {
    set_logic_page_ref(ptr)
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_logic_page() -> *mut GraphicViewPortClass {
    logic_page()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_total_locks() -> i32 {
    total_locks()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_allow_hardware_blit_fills() -> i32 {
    allow_hardware_blit_fills()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_palette_surface() -> *mut c_void {
    palette_surface() as *mut c_void
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_focus_loss_function() -> *mut c_void {
    fn_to_void(focus_loss_function())
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_focus_loss_function(p: *mut c_void) {
    set_focus_loss_function(void_to_fn(p));
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_game_in_focus(v: i32) {
    recorder_set_game_in_focus(v);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_lock_result(v: i64) {
    recorder_set_lock_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_unlock_result(v: i64) {
    recorder_set_unlock_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_blt_result(v: i64) {
    recorder_set_blt_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_surface_ptr(p: *mut c_void) {
    recorder_set_surface_ptr(p);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_set_pitch(v: i64) {
    recorder_set_pitch(v);
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_create_calls() -> i32 {
    recorder_create_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_add_calls() -> i32 {
    recorder_add_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_remove_calls() -> i32 {
    recorder_remove_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_restore_calls() -> i32 {
    recorder_restore_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_surface_lock_calls() -> i32 {
    recorder_surface_lock_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_surface_unlock_calls() -> i32 {
    recorder_surface_unlock_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_blt_calls() -> i32 {
    recorder_blt_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_blt_flags() -> u64 {
    recorder_blt_flags()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_release_calls() -> i32 {
    recorder_release_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_attach_surface_calls() -> i32 {
    recorder_attach_surface_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_block_calls() -> i32 {
    recorder_block_calls()
}
#[no_mangle]
pub extern "C" fn cnc_gbuffer_w32_td_unblock_calls() -> i32 {
    recorder_unblock_calls()
}
