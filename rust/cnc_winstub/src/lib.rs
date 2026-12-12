//! Win32 stubs from `REDALERT/WINSTUB.CPP`, translated under the
//! shipped defines (ENGLISH, WIN32, NDEBUG -- `Assert_Failure` is
//! compiled out as shipped).
//!
//! The live surface: focus loss/restore hooks, the debug-string and
//! main-window stubs, palette flagging (`Flag_To_Set_Palette` /
//! `Check_VQ_Palette_Set` / `SetPalette`), `Any_Locked`,
//! `Memory_Error_Handler`, and the PCX title loader
//! (`Load_Title_Screen` / `Read_PCX_File`). Leaves (sound, theme, map,
//! mouse, keyboard, message box) are recorders in `winstubstub.cpp`,
//! translated with the unit; the stub `ExitProcess` records instead
//! of terminating and `KeyboardStub::Check` flips `ReadyToQuit` after
//! a scripted count so the handler loop can return.
//!
//! Snapshot layout (80 i64 cells) is documented on
//! `cnc_winstub_snapshot`; `cpp/harness/winstub_diff.cpp` mirrors it.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};
use std::sync::Mutex;

pub use cnc_support::libcshim;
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
pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

use generated as g;
pub use generated::*;

static FILE_STORAGE: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
static MOUSE_OBJ: Mutex<Option<usize>> = Mutex::new(None);
static KEYBOARD_OBJ: Mutex<Option<usize>> = Mutex::new(None);

fn alloc<T: Default>() -> *mut T {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<T>() }))
}

// ---------------------------------------------------------------- safe API

pub fn reset_recorders() {
    unsafe { g::CNC_Winstub_ResetRecorders_44() };
}

pub fn register_file(name: &str, data: Vec<u8>) {
    let mut storage = FILE_STORAGE.lock().unwrap();
    let len = data.len() as i32;
    storage.push(data);
    let stored = storage.last().unwrap();
    let cname = std::ffi::CString::new(name).unwrap_or_default();
    unsafe { g::CNC_Winstub_RegisterFile_45(cname.as_ptr(), stored.as_ptr(), len) };
}

pub fn snapshot() -> Vec<i64> {
    let mut buf = vec![0i64; 80];
    let n = unsafe { cnc_winstub_snapshot(buf.as_mut_ptr(), 80) };
    buf.truncate(n as usize);
    buf
}

// ---------------------------------------------------------------- C ABI: module functions

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_output(a: i16, b: i16) {
    g::output_55(a, b);
}

#[no_mangle]
pub extern "C" fn cnc_winstub_focus_loss() {
    unsafe { g::Focus_Loss_57() };
}

#[no_mangle]
pub extern "C" fn cnc_winstub_focus_restore() {
    unsafe { g::Focus_Restore_58() };
}

#[no_mangle]
pub extern "C" fn cnc_winstub_check_for_focus_loss() {
    unsafe { g::Check_For_Focus_Loss_59() };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_wwdebug_string(s: *mut c_char) {
    g::WWDebugString_62(s);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_create_main_window(
    instance: *mut c_void,
    cmd: i32,
    w: i32,
    h: i32,
) {
    g::Create_Main_Window_63(instance, cmd, w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_window_dialog_box(
    hinst: *mut c_void,
    tmpl: *const c_char,
    owner: *mut c_void,
    dlg: *mut c_void,
) {
    g::Window_Dialog_Box_64(hinst, tmpl, owner, dlg);
}

#[no_mangle]
pub extern "C" fn cnc_winstub_colour_debug(n: i32) {
    unsafe { g::Colour_Debug_67(n) };
}

#[no_mangle]
pub extern "C" fn cnc_winstub_any_locked() -> i32 {
    unsafe { g::Any_Locked_68() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_flag_to_set_palette(
    palette: *mut u8,
    numbytes: i32,
    slowpal: u32,
) {
    g::Flag_To_Set_Palette_73(palette, numbytes, slowpal);
}

#[no_mangle]
pub extern "C" fn cnc_winstub_check_vq_palette_set() {
    unsafe { g::Check_VQ_Palette_Set_74() };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_palette(palette: *mut u8, numbytes: i32, slowpal: u32) {
    g::SetPalette_75(palette, numbytes, slowpal);
}

#[no_mangle]
pub extern "C" fn cnc_winstub_memory_error_handler() {
    unsafe { g::Memory_Error_Handler_76() };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_load_title_screen(
    name: *mut c_char,
    viewport: *mut c_void,
    palette: *mut u8,
) {
    g::Load_Title_Screen_77(name, viewport as *mut g::GraphicViewPortClass, palette);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_read_pcx_file(
    name: *mut c_char,
    palette: *mut c_char,
    buff: *mut c_void,
    size: i32,
) -> *mut c_void {
    g::Read_PCX_File_78(name, palette, buff, size) as *mut c_void
}

// ---------------------------------------------------------------- C ABI: objects

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_pic_buffer(pic: *mut c_void) -> *mut u8 {
    if pic.is_null() {
        return std::ptr::null_mut();
    }
    g::GraphicBufferClass::Get_Buffer(pic as *mut g::GraphicBufferClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_pic_width(pic: *mut c_void) -> i32 {
    if pic.is_null() {
        -1
    } else {
        (*(pic as *mut g::GraphicBufferClass)).Width
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_pic_height(pic: *mut c_void) -> i32 {
    if pic.is_null() {
        -1
    } else {
        (*(pic as *mut g::GraphicBufferClass)).Height
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_pic_destroy(pic: *mut c_void) {
    if !pic.is_null() {
        drop(Box::from_raw(pic as *mut g::GraphicBufferClass));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_viewport_new(width: i32, height: i32) -> *mut c_void {
    let p = alloc::<g::GraphicViewPortClass>();
    (*p).Width = width;
    (*p).Height = height;
    let n = (width.max(0) * height.max(0)) as usize;
    let mut buf: Vec<u8> = Vec::with_capacity(n);
    buf.resize(n, 0);
    let data = buf.as_mut_ptr();
    std::mem::forget(buf);
    (*p).Buffer = data;
    p as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_viewport_destroy(vp: *mut c_void) {
    if !vp.is_null() {
        let p = vp as *mut g::GraphicViewPortClass;
        let n = ((*p).Width.max(0) * (*p).Height.max(0)) as usize;
        if !(*p).Buffer.is_null() {
            let _ = Vec::from_raw_parts((*p).Buffer, n, n);
        }
        drop(Box::from_raw(p));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_viewport_buffer(vp: *mut c_void) -> *mut u8 {
    if vp.is_null() {
        std::ptr::null_mut()
    } else {
        (*(vp as *mut g::GraphicViewPortClass)).Buffer
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_viewport_blit_calls(vp: *mut c_void) -> i32 {
    if vp.is_null() {
        -1
    } else {
        (*(vp as *const g::GraphicViewPortClass)).BlitCalls
    }
}

// ---------------------------------------------------------------- C ABI: setup

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_mouse(present: i32) {
    let mut slot = MOUSE_OBJ.lock().unwrap();
    if present != 0 {
        if slot.is_none() {
            *slot = Some(alloc::<g::MouseClass>() as usize);
        }
        *g::WWMouse_7_get_mut() = slot.unwrap() as *mut g::MouseClass;
    } else {
        *g::WWMouse_7_get_mut() = std::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_keyboard(present: i32) {
    let mut slot = KEYBOARD_OBJ.lock().unwrap();
    if present != 0 {
        if slot.is_none() {
            *slot = Some(alloc::<g::KeyboardStub>() as usize);
        }
        *g::Keyboard_13_get_mut() = slot.unwrap() as *mut g::KeyboardStub;
    } else {
        *g::Keyboard_13_get_mut() = std::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_main_window(v: *mut c_void) {
    *g::MainWindow_15_get_mut() = v;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_ready_to_quit(v: i32) {
    *g::ReadyToQuit_14_get_mut() = v;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_get_ready_to_quit() -> i32 {
    *g::ReadyToQuit_14_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_lock_counts(seen: i32, hid: i32) {
    (*g::SeenBuff_10_get_mut()).LockCount = seen;
    (*g::HidPage_11_get_mut()).LockCount = hid;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_palettes_read(v: i32) {
    *g::PalettesRead_18_get_mut() = v;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_palette_counter(v: u32) {
    *g::PaletteCounter_19_get_mut() = v;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_get_palette_counter() -> u32 {
    *g::PaletteCounter_19_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_interp(index: i32, bytes: *mut u8) {
    if index >= 0 && index < 100 {
        (*g::InterpolatedPalettes_17_get_mut())[index as usize] = bytes;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_interp_table_copy(out: *mut u8, cap: i32) -> i32 {
    let table = &*g::PaletteInterpolationTable_16_get();
    let flat = table.as_ptr() as *const u8;
    if !out.is_null() && cap > 0 {
        let n = std::cmp::min(65536usize, cap as usize);
        std::ptr::copy_nonoverlapping(flat, out, n);
    }
    65536
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_register_file(name: *const c_char, data: *const u8, len: i32) {
    g::CNC_Winstub_RegisterFile_45(name, data, len);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_reset_recorders() {
    g::CNC_Winstub_ResetRecorders_44();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_mouse_true_remaining(n: i32) {
    *g::CNC_Winstub_MouseTrueRemaining_30_get_mut() = n;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_quit_after(n: i32) {
    *g::CNC_Winstub_QuitAfter_43_get_mut() = n;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_vq_palette() -> *mut u8 {
    *g::VQPalette_69_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_increase_palette() -> *mut u8 {
    *g::CNC_Winstub_IncreasePalette_26_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_set_palette_last() -> *mut u8 {
    *g::CNC_Winstub_SetPaletteLast_28_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_ccfocus_message() -> u64 {
    *g::CCFocusMessage_56_get() as u64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_debug_file() -> u64 {
    *g::DebugFile_61_get() as usize as u64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_msgbox_copy_a(out: *mut c_char, cap: i32) -> i32 {
    copy_cstr(&*g::CNC_Winstub_MsgBoxA_40_get(), out, cap)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_msgbox_copy_b(out: *mut c_char, cap: i32) -> i32 {
    copy_cstr(&*g::CNC_Winstub_MsgBoxB_41_get(), out, cap)
}

fn copy_cstr(src: &[c_char], out: *mut c_char, cap: i32) -> i32 {
    let len = src.iter().position(|&c| c == 0).unwrap_or(src.len());
    if !out.is_null() && cap > 0 {
        let n = std::cmp::min(len, (cap - 1) as usize);
        unsafe {
            std::ptr::copy_nonoverlapping(src.as_ptr(), out, n);
            *out.add(n) = 0;
        }
    }
    len as i32
}

// ---------------------------------------------------------------- snapshot

/// 80-cell snapshot (see crate docs). Pointer cells are encoded as
/// presence/equality flags so both sides compare without addresses.
#[no_mangle]
pub unsafe extern "C" fn cnc_winstub_snapshot(out: *mut i64, len: i32) -> i32 {
    let mouse = *g::WWMouse_7_get();
    let keyboard = *g::Keyboard_13_get();
    let main_window = *g::MainWindow_15_get();
    let mut cells: Vec<i64> = Vec::with_capacity(80);
    cells.push(*g::CCFocusMessage_56_get() as i64);
    cells.push(*g::DebugFile_61_get() as usize as i64);
    cells.push(*g::DebugColour_66_get() as i64);
    cells.push((!(*g::VQPalette_69_get()).is_null()) as i64);
    cells.push(*g::VQNumBytes_70_get() as i64);
    cells.push(*g::VQSlowpal_71_get() as i64);
    cells.push((*g::VQPaletteChange_72_get()) as i64);
    for e in g::ColourLookup_65_get().iter() {
        cells.push(e.Red as i64);
        cells.push(e.Green as i64);
        cells.push(e.Blue as i64);
    }
    cells.push((*g::Theme_5_get()).SuspendCalls as i64);
    cells.push((*g::Map_6_get()).FlagCalls as i64);
    cells.push((*g::Map_6_get()).LastFlag as i64);
    cells.push((!mouse.is_null()) as i64);
    cells.push(if mouse.is_null() {
        -1
    } else {
        (*mouse).ClearCalls as i64
    });
    cells.push(if mouse.is_null() {
        -1
    } else {
        (*mouse).SetCalls as i64
    });
    cells.push((*g::VisiblePage_8_get()).ClearCalls as i64);
    cells.push((*g::HiddenPage_9_get()).ClearCalls as i64);
    cells.push((*g::SeenBuff_10_get()).LockCount as i64);
    cells.push((*g::HidPage_11_get()).LockCount as i64);
    cells.push((*g::CCPalette_12_get()).SetCalls as i64);
    cells.push((!keyboard.is_null()) as i64);
    cells.push(if keyboard.is_null() {
        -1
    } else {
        (*keyboard).CheckCalls as i64
    });
    cells.push(*g::ReadyToQuit_14_get() as i64);
    cells.push((!main_window.is_null()) as i64);
    cells.push(*g::PalettesRead_18_get() as i64);
    cells.push(*g::PaletteCounter_19_get() as i64);
    cells.push(*g::CNC_Winstub_StopSoundCalls_20_get() as i64);
    cells.push(*g::CNC_Winstub_StartSoundCalls_21_get() as i64);
    cells.push(*g::CNC_Winstub_StartSoundLastArg_22_get() as i64);
    cells.push(*g::CNC_Winstub_RestoreIconsCalls_23_get() as i64);
    cells.push(*g::CNC_Winstub_IncreaseCalls_24_get() as i64);
    for i in 0..4 {
        cells.push((*g::CNC_Winstub_IncreaseLast_25_get())[i] as i64);
    }
    cells.push((!(*g::CNC_Winstub_IncreasePalette_26_get()).is_null()) as i64);
    cells.push(*g::CNC_Winstub_SetPaletteCalls_27_get() as i64);
    cells.push((!(*g::CNC_Winstub_SetPaletteLast_28_get()).is_null()) as i64);
    cells.push(*g::CNC_Winstub_MouseStateCalls_29_get() as i64);
    cells.push(*g::CNC_Winstub_MouseTrueRemaining_30_get() as i64);
    cells.push(*g::CNC_Winstub_ShowMouseCalls_31_get() as i64);
    cells.push(*g::CNC_Winstub_PostMessageCalls_32_get() as i64);
    cells.push(*g::CNC_Winstub_PostLastMsg_33_get() as i64);
    cells.push(*g::CNC_Winstub_PostLastW_34_get() as i64);
    cells.push(*g::CNC_Winstub_PostLastL_35_get() as i64);
    cells.push((!(*g::CNC_Winstub_PostLastHwnd_36_get()).is_null()) as i64);
    cells.push(((*g::CNC_Winstub_PostLastHwnd_36_get()) == main_window) as i64);
    cells.push(*g::CNC_Winstub_ExitCalls_37_get() as i64);
    cells.push(*g::CNC_Winstub_ExitCode_38_get() as i64);
    cells.push(*g::CNC_Winstub_MsgBoxCalls_39_get() as i64);
    cells.push(*g::CNC_Winstub_MsgBoxC_42_get() as i64);
    cells.push(*g::CNC_Winstub_QuitAfter_43_get() as i64);
    cells.push((*g::VisiblePage_8_get()).BlitCalls as i64);
    cells.push((*g::VisiblePage_8_get()).LastSrcW as i64);
    cells.push((*g::VisiblePage_8_get()).LastSrcH as i64);
    let needed = cells.len() as i32;
    if !out.is_null() && len > 0 {
        let n = std::cmp::min(cells.len(), len as usize);
        std::ptr::copy_nonoverlapping(cells.as_ptr(), out, n);
    }
    needed
}
