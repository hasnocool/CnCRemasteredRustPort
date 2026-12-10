use cnc_gbuffer_w32_td::*;
use std::ffi::c_void;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn gb(p: *mut GraphicBufferClass) -> &'static mut GraphicBufferClass {
    unsafe { &mut *p }
}
fn vp(p: *mut GraphicViewPortClass) -> &'static mut GraphicViewPortClass {
    unsafe { &mut *p }
}
static mut FOCUS_CALLS: i64 = 0;
unsafe fn count_focus() {
    unsafe {
        FOCUS_CALLS += 1;
    }
}
const DDERR_SURFACELOST: i64 = (1i64 << 31) | (0x876i64 << 16) | 450;

#[test]
fn user_and_alloc_init() {
    let _g = lock();
    recorder_reset();
    let mut buf = vec![0u8; 64000];
    let g = new_graphic_buffer_user(320, 200, buf.as_mut_ptr() as *mut c_void, 64000);
    assert_eq!(gb(g).Width, 320);
    assert_eq!(gb(g).Height, 200);
    assert_eq!(gb(g).Size, 64000);
    assert_eq!(gb(g).Buffer, buf.as_mut_ptr() as *mut c_void);
    assert_eq!(gb(g).Allocated, 0);
    assert_eq!(gb(g).Offset, buf.as_ptr() as i64);
    assert_eq!(gb(g).IsDirectDraw, 0);
    assert_eq!(gb(g).Pitch, 0);
    assert_eq!(gb(g).GraphicBuff, g);
    assert_eq!(
        unsafe { GraphicViewPortClass::Get_Width(g as *mut GraphicViewPortClass) },
        320
    );

    let g2 = new_graphic_buffer(16, 16, std::ptr::null_mut());
    assert_eq!(gb(g2).Size, 256);
    assert_eq!(gb(g2).Allocated, 1);
    assert!(!gb(g2).Buffer.is_null());
    assert_eq!(gb(g2).Offset, gb(g2).Buffer as i64);
    destroy_graphic_buffer(g2);
}

#[test]
fn attach_clamps_and_change() {
    let _g = lock();
    recorder_reset();
    let mut buf = vec![0u8; 64000];
    let g = new_graphic_buffer_user(320, 200, buf.as_mut_ptr() as *mut c_void, 64000);
    let v = new_viewport(g, 10, 20, 50, 40);
    assert_eq!(vp(v).XPos, 10);
    assert_eq!(vp(v).YPos, 20);
    assert_eq!(vp(v).Width, 50);
    assert_eq!(vp(v).Height, 40);
    assert_eq!(vp(v).XAdd, 270);
    assert_eq!(vp(v).Offset, buf.as_ptr() as i64 + 320 * 20 + 10);

    let v2 = new_viewport(g, -5, 9999, 9999, 9999);
    assert_eq!(vp(v2).XPos, 0);
    assert_eq!(vp(v2).YPos, 199);
    assert_eq!(vp(v2).Width, 320);
    assert_eq!(vp(v2).Height, 1);

    // Change on the buffer itself is refused (this == GraphicBuff).
    assert_eq!(
        viewport_change(g as *mut GraphicViewPortClass, 1, 1, 10, 10),
        0
    );
    assert_eq!(gb(g).Width, 320);
    // Change on a viewport re-attaches.
    assert_eq!(viewport_change(v, 5, 5, 100, 100), 1);
    assert_eq!(vp(v).XPos, 5);
    assert_eq!(vp(v).Width, 100);
    assert_eq!(vp(v).XAdd, 220);
}

#[test]
fn logic_page_both_overloads() {
    let _g = lock();
    recorder_reset();
    assert!(logic_page().is_null());
    let mut buf = vec![0u8; 1024];
    let g = new_graphic_buffer_user(32, 32, buf.as_mut_ptr() as *mut c_void, 1024);
    let v = new_viewport(g, 0, 0, 32, 32);
    assert!(set_logic_page_ptr(v).is_null());
    assert_eq!(logic_page(), v);
    let v2 = new_viewport(g, 1, 1, 8, 8);
    assert_eq!(set_logic_page_ref(v2), v);
    assert_eq!(logic_page(), v2);
}

#[test]
fn dd_visible_init_lock_unlock_cycle() {
    let _g = lock();
    recorder_reset();
    // TotalLocks is a main-TU global the recorder reset does not clear and
    // it only ever increments; assert relative to the pre-test baseline.
    let locks_base = total_locks();
    recorder_set_surface_ptr(0x5000usize as *mut c_void);
    recorder_set_pitch(999);
    let g = new_graphic_buffer_flags(320, 200, GBC_VISIBLE);
    assert_eq!(gb(g).IsDirectDraw, 1);
    assert_eq!(gb(g).Offset, 0);
    assert_eq!(gb(g).LockCount, 0);
    assert_eq!(gb(g).Allocated, 0);
    assert!(!gb(g).VideoSurfacePtr.is_null());
    assert_eq!(palette_surface(), gb(g).VideoSurfacePtr);
    assert_eq!(recorder_create_calls(), 1);
    assert_eq!(recorder_add_calls(), 1);
    let desc = &gb(g).VideoSurfaceDescription;
    assert_eq!(desc.dwSize as usize, std::mem::size_of::<DDSURFACEDESC>());
    assert_eq!(desc.dwFlags, 0x1); // DDSD_CAPS
    assert_eq!(desc.ddsCaps.dwCaps, 0x200 | 0x200000); // PRIMARYSURFACE|MODEX

    assert_eq!(gb_lock(g), 1);
    assert_eq!(recorder_block_calls(), 1);
    assert_eq!(recorder_surface_lock_calls(), 1);
    assert_eq!(gb(g).LockCount, 1);
    assert_eq!(total_locks(), locks_base + 1);
    assert_eq!(gb(g).Offset, 0x5000);
    assert_eq!(gb(g).Pitch, 999 - 320);
    assert_eq!(gb_lock(g), 1);
    assert_eq!(gb(g).LockCount, 2);
    assert_eq!(total_locks(), locks_base + 1);
    assert_eq!(gb_unlock(g), 1);
    assert_eq!(gb(g).LockCount, 1);
    assert_eq!(recorder_surface_unlock_calls(), 0);
    assert_eq!(gb_unlock(g), 1);
    assert_eq!(gb(g).LockCount, 0);
    assert_eq!(recorder_surface_unlock_calls(), 1);
    assert_eq!(gb(g).Offset, 0);
    assert_eq!(gb_unlock(g), 1);
    assert_eq!(recorder_surface_unlock_calls(), 1);

    gb_uninit(g);
    assert_eq!(recorder_remove_calls(), 1);
    assert_eq!(recorder_release_calls(), 1);
    assert!(gb(g).VideoSurfacePtr.is_null());
}

#[test]
fn dd_nonvisible_init_caps_and_size() {
    let _g = lock();
    recorder_reset();
    let g = new_graphic_buffer_flags(100, 50, GBC_VIDEOMEM);
    let desc = &gb(g).VideoSurfaceDescription;
    assert_eq!(desc.dw_caps_check(), 0x40); // OFFSCREENPLAIN via helper below
    assert_eq!(desc.dwFlags, 0x1 | 0x2 | 0x4);
    assert_eq!(desc.dwHeight, 50);
    assert_eq!(desc.dwWidth, 100);
    assert!(palette_surface().is_null());
}

#[test]
fn lock_failures_focus_and_surface_lost() {
    let _g = lock();
    recorder_reset();
    recorder_set_surface_ptr(0x6000usize as *mut c_void);
    recorder_set_pitch(320);
    let g = new_graphic_buffer_flags(320, 200, GBC_VISIBLE);
    // No focus: immediate FALSE, no block call.
    recorder_set_game_in_focus(0);
    let blocks = recorder_block_calls();
    assert_eq!(gb_lock(g), 0);
    assert_eq!(recorder_block_calls(), blocks);
    recorder_set_game_in_focus(1);
    // Null surface pointer.
    let saved = gb(g).VideoSurfacePtr;
    gb(g).VideoSurfacePtr = std::ptr::null_mut();
    assert_eq!(gb_lock(g), 0);
    gb(g).VideoSurfacePtr = saved;
    // Surface lost twice: focus callback + restore each attempt, then FALSE.
    unsafe {
        FOCUS_CALLS = 0;
    }
    set_focus_loss_function(Some(count_focus));
    recorder_set_lock_result(DDERR_SURFACELOST);
    let restores = recorder_restore_calls();
    assert_eq!(gb_lock(g), 0);
    assert_eq!(unsafe { FOCUS_CALLS }, 2);
    assert_eq!(recorder_restore_calls(), restores + 2);
    assert_eq!(gb(g).LockCount, 0);
    recorder_set_lock_result(0);
    assert_eq!(gb_lock(g), 1);
    assert_eq!(gb_unlock(g), 1);
}

#[test]
fn viewport_lock_unlock_and_blit() {
    let _g = lock();
    recorder_reset();
    recorder_set_surface_ptr(0x7000usize as *mut c_void);
    recorder_set_pitch(999);
    let g = new_graphic_buffer_flags(320, 200, GBC_VISIBLE);
    let v = new_viewport(g, 10, 20, 50, 40);
    assert_eq!(vp_lock(v), 1);
    assert_eq!(gb(g).LockCount, 1);
    // Re-attach after lock uses the locked pitch (999-320=679).
    assert_eq!(vp(v).Offset, 0x7000 + (320 + 679) * 20 + 10);
    assert_eq!(vp_unlock(v), 1);
    assert_eq!(gb(g).LockCount, 0);
    assert_eq!(vp(v).Offset, 0);

    let g2 = new_graphic_buffer_flags(320, 200, GBC_VISIBLE);
    let dest = new_viewport(g2, 0, 0, 320, 200);
    let rc = dd_linear_blit(v, dest, 1, 2, 3, 4, 10, 20, 1);
    assert_eq!(rc, 0);
    assert_eq!(recorder_blt_calls(), 1);
    assert_eq!(recorder_blt_flags(), 0x8000 | 0x1000000 | 0x200);
    assert_eq!(recorder_blt_dest_rect(), (3, 4, 13, 24));
    assert_eq!(recorder_blt_src_rect(), (1, 2, 11, 22));
    let rc2 = dd_linear_blit(v, dest, 0, 0, 0, 0, 5, 5, 0);
    assert_eq!(rc2, 0);
    assert_eq!(recorder_blt_flags(), 0x1000000 | 0x200);
}

#[test]
fn globals_and_default_ctor() {
    let _g = lock();
    recorder_reset();
    assert_eq!(allow_hardware_blit_fills(), 1);
    let g = new_graphic_buffer_default();
    assert_eq!(gb(g).GraphicBuff, g);
    assert!(gb(g).VideoSurfacePtr.is_null());
    assert_eq!(gb(g).VideoSurfaceDescription.dwSize, 0);
    assert_eq!(gb(g).Width, 0);
}

trait CapsCheck {
    fn dw_caps_check(&self) -> u64;
}
impl CapsCheck for DDSURFACEDESC {
    fn dw_caps_check(&self) -> u64 {
        self.ddsCaps.dwCaps
    }
}
