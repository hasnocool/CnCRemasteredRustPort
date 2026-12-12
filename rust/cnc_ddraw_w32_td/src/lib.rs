//! `TIBERIANDAWN/WIN32LIB/DDRAW.CPP` -- DirectDraw result reporting, video
//! mode/caps queries, palette setting, vertical-blank/blit waits and the
//! surface monitor list, translated. DirectDraw objects/surfaces/palettes
//! and MessageBox are recorder stubs (ddrawstub.cpp / generated stub TU);
//! CNC_DDRAW_W32_TD_* controls drive both sides identically.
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
use std::ffi::{c_char, c_void};

pub type HResult = i64;
pub const fn make_ddhr(code: i64) -> i64 {
    ((1_i64 << 31) | (0x876_i64 << 16) | code) as i64
}
pub const DD_OK: i64 = 0;
pub const E_NOTIMPL: i64 = 0x8000_4001;
pub const E_FAIL: i64 = 0x8000_4005;
pub const DDERR_GENERIC: i64 = E_FAIL;
pub const DDERR_SURFACELOST: i64 = make_ddhr(450);
pub const DDERR_WASSTILLDRAWING: i64 = make_ddhr(540);

pub fn process_dd_result(result: i64, display_ok_msg: i32) {
    unsafe {
        generated::Process_DD_Result_67(result as i32, display_ok_msg);
    }
}
pub fn check_overlapped_blit_capability() {
    unsafe {
        generated::Check_Overlapped_Blit_Capability_69();
    }
}
pub fn set_video_mode(hwnd: *mut c_void, w: i32, h: i32, bits_per_pixel: i32) -> i32 {
    unsafe { generated::Set_Video_Mode_70(hwnd, w, h, bits_per_pixel) }
}
pub fn reset_video_mode() {
    unsafe {
        generated::Reset_Video_Mode_71();
    }
}
pub fn get_free_video_memory() -> u32 {
    unsafe { generated::Get_Free_Video_Memory_72() }
}
pub fn get_video_hardware_capabilities() -> u32 {
    unsafe { generated::Get_Video_Hardware_Capabilities_73() }
}
pub fn wait_vert_blank() {
    unsafe {
        generated::Wait_Vert_Blank_74();
    }
}
pub fn set_dd_palette(palette: *mut c_void) {
    unsafe {
        generated::Set_DD_Palette_75(palette);
    }
}
pub fn wait_blit() {
    unsafe {
        generated::Wait_Blit_76();
    }
}

pub fn direct_draw_object() -> *mut DirectDrawStub {
    unsafe { *generated::DirectDrawObject_52_get() }
}
pub fn set_direct_draw_object(p: *mut DirectDrawStub) {
    unsafe {
        *generated::DirectDrawObject_52_get_mut() = p;
    }
}
pub fn palette_surface() -> *mut DirectDrawSurfaceStub {
    unsafe { *generated::PaletteSurface_58_get() }
}
pub fn set_palette_surface(p: *mut DirectDrawSurfaceStub) {
    unsafe {
        *generated::PaletteSurface_58_get_mut() = p;
    }
}
pub fn palette_ptr() -> *mut DirectDrawPaletteStub {
    unsafe { *generated::PalettePtr_56_get() }
}
pub fn set_palette_ptr(p: *mut DirectDrawPaletteStub) {
    unsafe {
        *generated::PalettePtr_56_get_mut() = p;
    }
}
pub fn first_palette_set() -> i32 {
    unsafe { *generated::FirstPaletteSet_57_get() }
}
pub fn can_vblank_sync() -> i32 {
    unsafe { *generated::CanVblankSync_60_get() }
}
pub fn overlapped_video_blits() -> i32 {
    unsafe { *generated::OverlappedVideoBlits_64_get() }
}
pub fn all_surfaces() -> *mut SurfaceMonitorClass {
    unsafe { generated::AllSurfaces_59_get_mut() }
}
pub fn reset_all_surfaces() {
    unsafe {
        let m = generated::AllSurfaces_59_get_mut();
        (*m).Surface = [std::ptr::null_mut(); 20];
        (*m).InFocus = 0;
        (*m).SurfacesRestored = 0;
    }
}
pub fn reset_state() {
    unsafe {
        generated::CNC_DDRAW_W32_TD_Reset_29();
        *generated::DirectDrawObject_52_get_mut() = std::ptr::null_mut();
        *generated::DirectDraw2Interface_53_get_mut() = std::ptr::null_mut();
        *generated::PalettePtr_56_get_mut() = std::ptr::null_mut();
        *generated::PaletteSurface_58_get_mut() = std::ptr::null_mut();
        *generated::FirstPaletteSet_57_get_mut() = 0;
        *generated::CanVblankSync_60_get_mut() = 1;
        *generated::SystemToVideoBlits_61_get_mut() = 0;
        *generated::VideoToSystemBlits_62_get_mut() = 0;
        *generated::SystemToSystemBlits_63_get_mut() = 0;
        *generated::OverlappedVideoBlits_64_get_mut() = 1;
        *generated::Misc_Focus_Loss_Function_65_get_mut() = None;
        *generated::Misc_Focus_Restore_Function_66_get_mut() = None;
        let cp = generated::CurrentPalette_0_get_mut();
        cp.iter_mut().for_each(|b| *b = 0);
        let pe = generated::PaletteEntries_55_get_mut();
        pe.iter_mut().for_each(|e| *e = PALETTEENTRY::default());
    }
    reset_all_surfaces();
}
pub fn set_focus_loss_fn(f: Option<unsafe fn()>) {
    unsafe {
        *generated::Misc_Focus_Loss_Function_65_get_mut() = f;
    }
}
pub fn set_focus_restore_fn(f: Option<unsafe fn()>) {
    unsafe {
        *generated::Misc_Focus_Restore_Function_66_get_mut() = f;
    }
}
pub fn palette_entries() -> [PALETTEENTRY; 256] {
    unsafe { *generated::PaletteEntries_55_get() }
}
pub fn current_palette_set(bytes: [u8; 768]) {
    unsafe {
        *generated::CurrentPalette_0_get_mut() = bytes;
    }
}

// SurfaceMonitorClass methods on the AllSurfaces global.
pub fn monitor_add(p: *mut DirectDrawSurfaceStub) {
    unsafe {
        SurfaceMonitorClass::Add_DD_Surface(all_surfaces(), p);
    }
}
pub fn monitor_remove(p: *mut DirectDrawSurfaceStub) {
    unsafe {
        SurfaceMonitorClass::Remove_DD_Surface(all_surfaces(), p);
    }
}
pub fn monitor_got(p: *mut DirectDrawSurfaceStub) -> i32 {
    unsafe { SurfaceMonitorClass::Got_Surface_Already(all_surfaces(), p) }
}
pub fn monitor_restore() {
    unsafe {
        SurfaceMonitorClass::Restore_Surfaces(all_surfaces());
    }
}
pub fn monitor_set_focus(v: i32) {
    unsafe {
        SurfaceMonitorClass::Set_Surface_Focus(all_surfaces(), v);
    }
}
pub fn monitor_release() {
    unsafe {
        SurfaceMonitorClass::Release(all_surfaces());
    }
}
pub fn monitor_in_focus() -> i32 {
    unsafe { (*all_surfaces()).InFocus }
}
pub fn monitor_restored() -> i32 {
    unsafe { (*all_surfaces()).SurfacesRestored }
}
pub fn monitor_slot(i: usize) -> *mut DirectDrawSurfaceStub {
    unsafe { (*all_surfaces()).Surface[i] }
}
pub fn monitor_count() -> usize {
    unsafe {
        (*all_surfaces())
            .Surface
            .iter()
            .filter(|p| !p.is_null())
            .count()
    }
}

// Recorder controls (generated stub TU).
pub fn recorder_reset() {
    unsafe {
        generated::CNC_DDRAW_W32_TD_Reset_29();
    }
}
pub fn recorder_new_surface() -> *mut DirectDrawSurfaceStub {
    unsafe { generated::CNC_DDRAW_W32_TD_NewSurface_30() }
}
pub fn recorder_new_palette() -> *mut DirectDrawPaletteStub {
    Box::leak(Box::new(DirectDrawPaletteStub { StubId: 22 }))
}
pub fn recorder_dd() -> *mut DirectDrawStub {
    unsafe { generated::CNC_DDRAW_W32_TD_GetDD_31() }
}
pub fn recorder_set_get_caps_result(v: i64) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetGetCapsResult_32(v as i32);
    }
}
pub fn recorder_set_caps(caps: u64, vid_mem_free: u64) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetCaps_33(caps as u32, vid_mem_free as u32);
    }
}
pub fn recorder_set_wait_result(v: i64) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetWaitResult_34(v as i32);
    }
}
pub fn recorder_set_restore_result(v: i64) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetRestoreResult_35(v as i32);
    }
}
pub fn recorder_set_blt_busy(v: i64) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetBltStatusBusy_36(v as i32);
    }
}
pub fn recorder_set_blt_lost(v: i32) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetBltStatusLost_37(v);
    }
}
pub fn recorder_set_blit_smear(v: i32) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetBlitSmear_38(v);
    }
}
pub fn recorder_set_screen_width(v: i32) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetScreenWidth_39(v);
    }
}
pub fn recorder_message_box_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_MessageBoxCalls_40() }
}
pub fn recorder_message_box_text(buf: *mut c_char, cap: i32) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_MessageBoxLastText_41(buf, cap);
    }
}
pub fn recorder_message_box_caption(buf: *mut c_char, cap: i32) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_MessageBoxLastCaption_42(buf, cap);
    }
}
pub fn recorder_message_box_type() -> u32 {
    unsafe { generated::CNC_DDRAW_W32_TD_MessageBoxLastType_43() }
}
pub fn recorder_restore_display_mode_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_RestoreDisplayModeCalls_44() }
}
pub fn recorder_release_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_ReleaseCalls_45() }
}
pub fn recorder_get_caps_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_GetCapsCalls_46() }
}
pub fn recorder_wait_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_WaitCalls_47() }
}
pub fn recorder_wait_flags() -> u64 {
    unsafe { generated::CNC_DDRAW_W32_TD_WaitFlags_48().into() }
}
pub fn recorder_set_palette_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_SetPaletteCalls_49() }
}
pub fn recorder_set_entries_calls() -> i32 {
    unsafe { generated::CNC_DDRAW_W32_TD_SetEntriesCalls_50() }
}
pub fn recorder_set_entries_last(out: *mut PALETTEENTRY) {
    unsafe {
        generated::CNC_DDRAW_W32_TD_SetEntriesLast_51(out);
    }
}
pub fn recorder_blt_status_calls() -> i64 {
    unsafe { (*generated::BltStatusCalls_7_get()).into() }
}

#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_reset_state() {
    reset_state();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_process_dd_result(result: i64, display_ok_msg: i32) {
    process_dd_result(result, display_ok_msg);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_check_overlapped() {
    check_overlapped_blit_capability();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_video_mode(
    hwnd: *mut c_void,
    w: i32,
    h: i32,
    bpp: i32,
) -> i32 {
    set_video_mode(hwnd, w, h, bpp)
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_reset_video_mode() {
    reset_video_mode();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_get_free_video_memory() -> u32 {
    get_free_video_memory()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_get_video_hardware_capabilities() -> u32 {
    get_video_hardware_capabilities()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_wait_vert_blank() {
    wait_vert_blank();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_dd_palette(palette: *mut c_void) {
    set_dd_palette(palette);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_wait_blit() {
    wait_blit();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_direct_draw_object(p: *mut DirectDrawStub) {
    set_direct_draw_object(p);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_direct_draw_object() -> *mut DirectDrawStub {
    direct_draw_object()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_palette_surface(p: *mut DirectDrawSurfaceStub) {
    set_palette_surface(p);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_palette_ptr(p: *mut DirectDrawPaletteStub) {
    set_palette_ptr(p);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_first_palette_set() -> i32 {
    first_palette_set()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_can_vblank_sync() -> i32 {
    can_vblank_sync()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_overlapped() -> i32 {
    overlapped_video_blits()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_add(p: *mut DirectDrawSurfaceStub) {
    monitor_add(p);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_remove(p: *mut DirectDrawSurfaceStub) {
    monitor_remove(p);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_got(p: *mut DirectDrawSurfaceStub) -> i32 {
    monitor_got(p)
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_restore() {
    monitor_restore();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_set_focus(v: i32) {
    monitor_set_focus(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_release() {
    monitor_release();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_in_focus() -> i32 {
    monitor_in_focus()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_restored() -> i32 {
    monitor_restored()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_count() -> usize {
    monitor_count()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_monitor_slot(i: usize) -> *mut DirectDrawSurfaceStub {
    monitor_slot(i)
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_recorder_reset() {
    recorder_reset();
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_new_surface() -> *mut DirectDrawSurfaceStub {
    recorder_new_surface()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_new_palette() -> *mut DirectDrawPaletteStub {
    recorder_new_palette()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_dd() -> *mut DirectDrawStub {
    recorder_dd()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_get_caps_result(v: i64) {
    recorder_set_get_caps_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_caps(caps: u64, vid: u64) {
    recorder_set_caps(caps, vid);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_wait_result(v: i64) {
    recorder_set_wait_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_restore_result(v: i64) {
    recorder_set_restore_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_blt_busy(v: i64) {
    recorder_set_blt_busy(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_blt_lost(v: i32) {
    recorder_set_blt_lost(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_blit_smear(v: i32) {
    recorder_set_blit_smear(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_screen_width(v: i32) {
    recorder_set_screen_width(v);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_message_box_calls() -> i32 {
    recorder_message_box_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_message_box_text(buf: *mut c_char, cap: i32) {
    if buf.is_null() {
        return;
    }
    recorder_message_box_text(buf, cap);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_message_box_caption(buf: *mut c_char, cap: i32) {
    if buf.is_null() {
        return;
    }
    recorder_message_box_caption(buf, cap);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_message_box_type() -> u32 {
    recorder_message_box_type()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_restore_display_mode_calls() -> i32 {
    recorder_restore_display_mode_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_release_calls() -> i32 {
    recorder_release_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_get_caps_calls() -> i32 {
    recorder_get_caps_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_wait_calls() -> i32 {
    recorder_wait_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_wait_flags() -> u64 {
    recorder_wait_flags()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_palette_calls() -> i32 {
    recorder_set_palette_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_entries_calls() -> i32 {
    recorder_set_entries_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_entries_last(out: *mut PALETTEENTRY) {
    if out.is_null() {
        return;
    }
    recorder_set_entries_last(out);
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_blt_status_calls() -> i64 {
    recorder_blt_status_calls()
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_palette_entry(i: usize) -> PALETTEENTRY {
    palette_entries()[i]
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_focus_loss_fn(f: Option<unsafe extern "C" fn()>) {
    set_focus_loss_fn(unsafe { std::mem::transmute(f) });
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_set_focus_restore_fn(f: Option<unsafe extern "C" fn()>) {
    set_focus_restore_fn(unsafe { std::mem::transmute(f) });
}
#[no_mangle]
pub extern "C" fn cnc_ddraw_w32_td_current_palette_set(bytes: *const u8) {
    if bytes.is_null() {
        return;
    }
    unsafe {
        let mut a = [0u8; 768];
        std::ptr::copy_nonoverlapping(bytes, a.as_mut_ptr(), 768);
        current_palette_set(a);
    }
}
