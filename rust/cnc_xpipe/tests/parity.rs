//! Parity pins for `BufferPipe`/`FilePipe` (`REDALERT/XPIPE.CPP` /
//! `XPIPE.H`), read off the shipped source. The C++ differential
//! harness (`cpp/harness/xpipe_diff.cpp`) compares the same behaviour
//! against the extraction over the shared `Pipe`/`Buffer`/`FileClass`
//! closure.
//!
//! The file layer is shared state on disk, so the scenario runs as one
//! sequential test over unique temp files.

use cnc_xpipe::{
    buffer_create, buffer_create_alloc, buffer_destroy, buffer_get_buffer, buffer_get_size,
    buffer_is_valid, buffer_pipe_create, buffer_pipe_create_buffer, buffer_pipe_destroy,
    buffer_pipe_index, buffer_pipe_is_valid, buffer_pipe_put, file_create, file_destroy,
    file_is_open, file_pipe_create, file_pipe_destroy, file_pipe_end, file_pipe_has_opened,
    file_pipe_put, file_pipe_valid_file,
};
use std::ffi::c_void;
use std::path::PathBuf;

fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "cnc_xpipe_parity_{}_{}.txt",
        std::process::id(),
        tag
    ))
}

#[test]
fn sequential_scenario() {
    // --- BufferPipe over a caller buffer (XPIPE.CPP:67-88) ---
    let mut backing = vec![0u8; 16];
    let pipe = buffer_pipe_create(backing.as_mut_ptr() as *mut c_void, 16);
    assert!(buffer_pipe_is_valid(pipe));
    assert_eq!(buffer_pipe_index(pipe), 0);

    // Partial put: copies all, Index advances.
    assert_eq!(
        buffer_pipe_put(pipe, b"hello".as_ptr() as *const c_void, 5),
        5
    );
    assert_eq!(&backing[..5], b"hello");
    assert_eq!(buffer_pipe_index(pipe), 5);

    // Overflow put: clamped to the room left (16 - 5 = 11).
    let big = [b'X'; 32];
    assert_eq!(buffer_pipe_put(pipe, big.as_ptr() as *const c_void, 32), 11);
    assert_eq!(buffer_pipe_index(pipe), 16);
    assert!(backing[5..].iter().all(|&b| b == b'X'));

    // Full: further puts write nothing.
    assert_eq!(
        buffer_pipe_put(pipe, b"more".as_ptr() as *const c_void, 4),
        0
    );
    assert_eq!(buffer_pipe_index(pipe), 16);

    // Null source / non-positive length: 0, Index untouched.
    assert_eq!(buffer_pipe_put(pipe, std::ptr::null(), 4), 0);
    assert_eq!(buffer_pipe_put(pipe, b"x".as_ptr() as *const c_void, 0), 0);
    assert_eq!(buffer_pipe_put(pipe, b"x".as_ptr() as *const c_void, -3), 0);
    assert_eq!(buffer_pipe_index(pipe), 16);
    buffer_pipe_destroy(pipe);

    // --- BufferPipe over a Buffer object (XPIPE.H:50) ---
    let mut backing2 = vec![0u8; 8];
    let buffer = buffer_create(backing2.as_mut_ptr() as *mut c_void, 8);
    assert!(buffer_is_valid(buffer));
    assert_eq!(buffer_get_size(buffer), 8);
    assert_eq!(
        buffer_get_buffer(buffer),
        backing2.as_mut_ptr() as *mut c_void
    );
    let pipe2 = buffer_pipe_create_buffer(buffer);
    assert_eq!(
        buffer_pipe_put(pipe2, b"abc".as_ptr() as *const c_void, 3),
        3
    );
    assert_eq!(&backing2[..3], b"abc");
    buffer_pipe_destroy(pipe2);
    buffer_destroy(buffer);

    // --- BufferPipe with a zero-size buffer: no clamp (XPIPE.CPP:75-79) ---
    // Get_Size() == 0 skips the clamp, so Put copies slen bytes at
    // Index even though the declared size is 0. The backing store is
    // oversized here so the shipped write stays in bounds.
    let mut backing3 = vec![0u8; 16];
    let pipe3 = buffer_pipe_create(backing3.as_mut_ptr() as *mut c_void, 0);
    assert_eq!(
        buffer_pipe_put(pipe3, b"four".as_ptr() as *const c_void, 4),
        4
    );
    assert_eq!(&backing3[..4], b"four");
    assert_eq!(buffer_pipe_index(pipe3), 4);
    buffer_pipe_destroy(pipe3);

    // --- Invalid buffer pipe: Put is 0 (Is_Valid false) ---
    let pipe4 = buffer_pipe_create(std::ptr::null_mut(), 0);
    assert!(!buffer_pipe_is_valid(pipe4));
    assert_eq!(buffer_pipe_put(pipe4, b"x".as_ptr() as *const c_void, 1), 0);
    buffer_pipe_destroy(pipe4);

    // --- Allocating Buffer (closure) round-trip ---
    let alloc = buffer_create_alloc(4);
    assert!(buffer_is_valid(alloc));
    assert_eq!(buffer_get_size(alloc), 4);
    buffer_destroy(alloc);

    // --- FilePipe (XPIPE.CPP:95-102,124-163) ---
    let path = temp_path("filepipe");
    let _ = std::fs::remove_file(&path);
    let name = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
    let file = file_create(name.as_ptr());
    assert_eq!(file_is_open(file), 0);

    let fpipe = file_pipe_create(file);
    assert!(file_pipe_valid_file(fpipe));
    assert!(!file_pipe_has_opened(fpipe));

    // Null/empty puts do not open the file.
    assert_eq!(file_pipe_put(fpipe, std::ptr::null(), 3), 0);
    assert_eq!(file_pipe_put(fpipe, b"x".as_ptr() as *const c_void, 0), 0);
    assert!(!file_pipe_has_opened(fpipe));
    assert_eq!(file_is_open(file), 0);

    // First real Put opens for write and leaves the handle open.
    assert_eq!(
        file_pipe_put(fpipe, b"first".as_ptr() as *const c_void, 5),
        5
    );
    assert!(file_pipe_has_opened(fpipe));
    assert_eq!(file_is_open(file), 1);

    // Second Put writes without reopening.
    assert_eq!(
        file_pipe_put(fpipe, b"-second".as_ptr() as *const c_void, 7),
        7
    );
    assert!(file_pipe_has_opened(fpipe));

    // End: Pipe::End flushes the (empty) chain -> 0, then closes.
    assert_eq!(file_pipe_end(fpipe), 0);
    assert!(!file_pipe_has_opened(fpipe));
    assert_eq!(file_is_open(file), 0);

    // Contents reached the file.
    assert_eq!(std::fs::read(&path).unwrap(), b"first-second");

    // A fresh Put after End reopens the file for writing, which
    // truncates it (the stub's `Open(WRITE)` is `fopen(..., "wb")`,
    // as the shipped DOS open truncates).
    assert_eq!(file_pipe_put(fpipe, b"!".as_ptr() as *const c_void, 1), 1);
    assert!(file_pipe_has_opened(fpipe));
    assert_eq!(std::fs::read(&path).unwrap(), b"!");
    file_pipe_destroy(fpipe);
    assert_eq!(file_is_open(file), 0);
    assert_eq!(std::fs::read(&path).unwrap(), b"!");

    // --- ~FilePipe closes what Put opened (XPIPE.CPP:95-102) ---
    let path2 = temp_path("filepipe_dtor");
    let _ = std::fs::remove_file(&path2);
    let name2 = std::ffi::CString::new(path2.to_str().unwrap()).unwrap();
    let file2 = file_create(name2.as_ptr());
    let fpipe2 = file_pipe_create(file2);
    assert_eq!(
        file_pipe_put(fpipe2, b"data".as_ptr() as *const c_void, 4),
        4
    );
    assert!(file_pipe_has_opened(fpipe2));
    assert_eq!(file_is_open(file2), 1);
    file_pipe_destroy(fpipe2);
    assert_eq!(file_is_open(file2), 0);
    assert_eq!(std::fs::read(&path2).unwrap(), b"data");
    file_destroy(file2);
    let _ = std::fs::remove_file(&path2);

    // --- FilePipe over a null file: everything is a no-op ---
    let npipe = file_pipe_create(std::ptr::null_mut());
    assert!(!file_pipe_valid_file(npipe));
    assert_eq!(file_pipe_put(npipe, b"x".as_ptr() as *const c_void, 1), 0);
    assert_eq!(file_pipe_end(npipe), 0);
    file_pipe_destroy(npipe);

    file_destroy(file);
    let _ = std::fs::remove_file(&path);
}
