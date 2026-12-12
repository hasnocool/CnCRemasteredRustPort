use cnc_wsa_w32_td::*;
use std::ffi::{c_char, CString};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

// Geometry (Win32 pinned): SysAnimHeaderType is 56 bytes, EXTRA is 6
// (sizeof(i16) + sizeof(u32)), delta buffer is 1028 bytes, sys
// largest_frame_size is 972, so frame 0 (972 bytes) back-loads exactly
// at the delta buffer start. The offset table stores u32 entries:
// [frame0_offset=32, frame0_end=off2, off4, off4] at file bytes 16..32.
fn geometry() -> (usize, usize, usize, usize) {
    let sys = {
        let v: SysAnimHeaderType = unsafe { std::mem::zeroed() };
        std::mem::size_of_val(&v)
    };
    let delta_size = 1022usize + 6;
    let sys_largest = delta_size - sys;
    let off2 = 32 + sys_largest;
    let off4 = off2 + 32;
    (sys_largest, off2, off4, delta_size)
}

fn make_file(palette: bool) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let (frame0_size, off2, off4, _) = geometry();
    let mut frame0 = vec![0u8; frame0_size];
    for (i, slot) in frame0.iter_mut().enumerate().skip(16) {
        *slot = 0xA0 + (i % 16) as u8;
    }
    let mut frame1 = vec![0u8; 32];
    for (i, slot) in frame1.iter_mut().enumerate().skip(8) {
        *slot = 0x30 + i as u8;
    }
    frame1[0..8].copy_from_slice(&(off4 as u64).to_le_bytes());

    let (len, frame0_at, header_flags): (usize, usize, u16) = if palette {
        (800 + frame0_size + 32, 800, 1)
    } else {
        frame0[0..4].copy_from_slice(&(off4 as u32).to_le_bytes());
        frame0[8..12].copy_from_slice(&(off4 as u32).to_le_bytes());
        (off4, 32, 0)
    };
    if palette {
        for b in &mut frame0[0..16] {
            *b = 0xAB;
        }
    }
    let mut file = vec![0u8; len];
    let put16 =
        |f: &mut Vec<u8>, at: usize, v: u16| f[at..at + 2].copy_from_slice(&v.to_le_bytes());
    put16(&mut file, 0, 2); // total_frames
    put16(&mut file, 2, 3); // pixel_x
    put16(&mut file, 4, 4); // pixel_y
    put16(&mut file, 6, 4); // pixel_width
    put16(&mut file, 8, 2); // pixel_height
    put16(&mut file, 10, 1022); // largest_frame_size
    put16(&mut file, 12, header_flags);
    let put32 =
        |f: &mut Vec<u8>, at: usize, v: u32| f[at..at + 4].copy_from_slice(&v.to_le_bytes());
    put32(&mut file, 16, 32);
    put32(&mut file, 20, off2 as u32);
    put32(&mut file, 24, off4 as u32);
    put32(&mut file, 28, off4 as u32);
    if palette {
        for b in &mut file[32..816] {
            *b = 0xAB;
        }
    }
    file[frame0_at..frame0_at + frame0_size].copy_from_slice(&frame0);
    let frame1_at = frame0_at + frame0_size;
    file[frame1_at..frame1_at + 32].copy_from_slice(&frame1);
    (file, frame0, frame1)
}

fn register(file: &[u8]) {
    let name = CString::new("test.wsa").unwrap();
    set_file(
        name.as_ptr(),
        file.as_ptr() as *const std::ffi::c_void,
        file.len() as i32,
    );
}
fn name_ptr() -> CString {
    CString::new("test.wsa").unwrap()
}

fn page_buffer() -> *mut u8 {
    extern "C" {
        fn mmap(
            addr: *mut std::ffi::c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut std::ffi::c_void;
        fn munmap(addr: *mut std::ffi::c_void, len: usize) -> i32;
    }
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    loop {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let hint = (0x1000_0000usize + n * 0x1_0000) as *mut std::ffi::c_void;
        let p = unsafe { mmap(hint, 4096, 3, 0x22, -1, 0) };
        if !p.is_null() && (p as isize) != -1 && ((p as usize) & 0x8000_0000) == 0 {
            return p as *mut u8;
        }
        if !p.is_null() && (p as isize) != -1 {
            unsafe { munmap(p, 4096) };
        }
    }
}
fn page_slice(page: *mut u8) -> &'static [u8] {
    unsafe { std::slice::from_raw_parts(page, 4096) }
}
fn make_view(page: *mut u8) -> GraphicViewPortClass {
    GraphicViewPortClass {
        Offset: page as i32,
        Width: 16,
        Height: 16,
        XAdd: 4,
        Pitch: 0,
    }
}
#[test]
fn sys_alloc_resident_open_getters_close() {
    let _g = lock();
    reset();
    let (file, _, _) = make_file(false);
    register(&file);
    let name = name_ptr();
    let (_, _, _, delta_size) = geometry();
    let expected_size = (8 + delta_size + 48) as i32;
    let handle = open_animation(
        name.as_ptr(),
        std::ptr::null_mut(),
        0,
        0,
        std::ptr::null_mut(),
    );
    assert!(!handle.is_null());
    assert_eq!(alloc_count(), 1);
    assert_eq!(last_alloc_size(), expected_size as u32);
    assert_eq!(open_count(), 1);
    assert_eq!(close_count(), 1); // resident: closed at open
    assert_eq!(lcw_count(), 1);
    assert_eq!(frame_count(handle), 2);
    assert_eq!(anim_x(handle as *const _), 3);
    assert_eq!(anim_y(handle as *const _), 4);
    assert_eq!(anim_width(handle as *const _), 4);
    assert_eq!(anim_height(handle as *const _), 2);
    assert_eq!(anim_palette(handle as *const _), 0);
    assert_eq!(anim_size(handle as *const _), expected_size as u32);
    close_animation(handle);
    assert_eq!(free_count(), 1);
    assert_eq!(close_count(), 1);
}

#[test]
fn small_user_buffer_and_no_ram_fail() {
    let _g = lock();
    let (file, _, _) = make_file(false);
    let name = name_ptr();
    reset();
    register(&file);
    let mut buf = vec![0u8; 100];
    let h = open_animation(
        name.as_ptr(),
        buf.as_mut_ptr() as *mut c_char,
        100,
        0,
        std::ptr::null_mut(),
    );
    assert!(h.is_null());
    assert_eq!(alloc_count(), 0);
    assert_eq!(close_count(), 1);
    reset();
    register(&file);
    set_ram_free(0);
    let h = open_animation(
        name.as_ptr(),
        std::ptr::null_mut(),
        0,
        0,
        std::ptr::null_mut(),
    );
    assert!(h.is_null());
    assert_eq!(alloc_count(), 0);
    assert_eq!(close_count(), 1);
}

#[test]
fn animate_target_in_buffer_resident() {
    let _g = lock();
    reset();
    let (file, frame0, frame1) = make_file(false);
    register(&file);
    let name = name_ptr();
    let mut buf = vec![0u8; 65536];
    let handle = open_animation(
        name.as_ptr(),
        buf.as_mut_ptr() as *mut c_char,
        65536,
        0,
        std::ptr::null_mut(),
    );
    assert!(!handle.is_null());
    assert_eq!(handle, buf.as_mut_ptr() as *mut std::ffi::c_void);
    set_frame_pixels(8);
    let page = page_buffer();
    let mut view = make_view(page);
    let null = std::ptr::null_mut();
    assert_eq!(animate_frame(handle, &mut view, 0, 0, 0, 0, null, null), 1);
    assert_eq!(xor_count(), 1);
    assert_eq!(buffer_to_page_count(), 1);
    assert_eq!(lock_count(), 2);
    assert_eq!(unlock_count(), 2);
    assert_eq!(&page_slice(page)[83..87], &frame0[0..4]);
    assert_eq!(&page_slice(page)[103..107], &frame0[4..8]);
    // Frame 1 delta XORs the frame-0 bytes back to zero (identical first 8).
    assert_eq!(animate_frame(handle, &mut view, 1, 0, 0, 0, null, null), 1);
    assert_eq!(xor_count(), 2);
    assert_eq!(lcw_count(), 2);
    assert_eq!(&page_slice(page)[83..87], &[0u8; 4][..]);
    // Backwards to frame 0 applies the frame-1 delta again, restoring frame 0.
    assert_eq!(animate_frame(handle, &mut view, 0, 0, 0, 0, null, null), 1);
    assert_eq!(xor_count(), 3);
    assert_eq!(&page_slice(page)[83..87], &frame0[0..4]);
    assert_eq!(&page_slice(page)[83..87], &frame0[0..4]);
    let _ = frame1;
    // Out-of-range frame fails before locking.
    let locks = lock_count();
    assert_eq!(animate_frame(handle, &mut view, 2, 0, 0, 0, null, null), 0);
    assert_eq!(lock_count(), locks);
    close_animation(handle);
    assert_eq!(free_count(), 0);
}

#[test]
fn animate_direct_to_page() {
    let _g = lock();
    reset();
    let (file, frame0, frame1) = make_file(false);
    register(&file);
    let name = name_ptr();
    let mut buf = vec![0u8; 65536];
    let handle = open_animation(
        name.as_ptr(),
        buf.as_mut_ptr() as *mut c_char,
        65536,
        WSAOpenType_WSA_OPEN_DIRECT,
        std::ptr::null_mut(),
    );
    assert!(!handle.is_null());
    set_frame_pixels(8);
    let page = page_buffer();
    let mut view = make_view(page);
    let null = std::ptr::null_mut();
    assert_eq!(animate_frame(handle, &mut view, 0, 1, 1, 0, null, null), 1);
    assert_eq!(xor_page_count(), 1);
    assert_eq!(last_xor_copy(), 1); // DO_COPY for frame 0
    assert_eq!(&page_slice(page)[104..112], &frame0[0..8]);
    assert_eq!(animate_frame(handle, &mut view, 1, 1, 1, 0, null, null), 1);
    assert_eq!(xor_page_count(), 2);
    assert_eq!(last_xor_copy(), 0); // DO_XOR for deltas
    let expected: Vec<u8> = frame0[0..8]
        .iter()
        .zip(frame1[0..8].iter())
        .map(|(a, b)| a ^ b)
        .collect();
    assert_eq!(&page_slice(page)[104..112], &expected[..]);
    close_animation(handle);
}

#[test]
fn disk_based_file_path() {
    let _g = lock();
    reset();
    let (file, frame0, _) = make_file(false);
    register(&file);
    let name = name_ptr();
    let mut buf = vec![0u8; 65536];
    let handle = open_animation(
        name.as_ptr(),
        buf.as_mut_ptr() as *mut c_char,
        65536,
        WSAOpenType_WSA_OPEN_FROM_DISK,
        std::ptr::null_mut(),
    );
    assert!(!handle.is_null());
    let (_, _, _, delta_size) = geometry();
    assert_eq!(anim_size(handle as *const _), (8 + delta_size) as u32); // min size
    assert_eq!(close_count(), 0); // file kept open
    set_frame_pixels(8);
    let page = page_buffer();
    let mut view = make_view(page);
    let null = std::ptr::null_mut();
    assert_eq!(animate_frame(handle, &mut view, 0, 0, 0, 0, null, null), 1);
    assert_eq!(&page_slice(page)[83..87], &frame0[0..4]);
    // Pinned u32 Get_File_Frame_Offset reads the offset table exactly, so
    // the frame-1 fetch succeeds: LCW/XOR run and the frame-1 delta XORs
    // the frame-0 bytes back to zero (identical first 8 bytes).
    assert_eq!(animate_frame(handle, &mut view, 1, 0, 0, 0, null, null), 1);
    assert_eq!(xor_count(), 2);
    assert_eq!(lcw_count(), 2);
    assert_eq!(&page_slice(page)[83..87], &[0u8; 4][..]);
    close_animation(handle);
    assert_eq!(close_count(), 1);
    assert_eq!(free_count(), 0);
}

#[test]
fn palette_file_reads_palette() {
    let _g = lock();
    reset();
    let (file, _, _) = make_file(true);
    register(&file);
    let name = name_ptr();
    let mut pal = vec![0u8; 768];
    let handle = open_animation(name.as_ptr(), std::ptr::null_mut(), 0, 0, pal.as_mut_ptr());
    assert!(!handle.is_null());
    assert!(pal.iter().all(|b| *b == 0xAB));
    assert_eq!(anim_palette(handle as *const _), 256);
    close_animation(handle);
    assert_eq!(free_count(), 1);
}

#[test]
fn null_handle_getters_return_zero() {
    let _g = lock();
    reset();
    let null = std::ptr::null();
    assert_eq!(frame_count(std::ptr::null_mut()), 0);
    assert_eq!(anim_x(null), 0);
    assert_eq!(anim_y(null), 0);
    assert_eq!(anim_width(null), 0);
    assert_eq!(anim_height(null), 0);
    assert_eq!(anim_palette(null), 0);
    assert_eq!(anim_size(null), 0);
}
