//! `Surface` from `REDALERT/SURFACE.CPP`, translated.
//!
//! The shipped file is compiled out (`#if (0)//PG` wraps it whole; measured
//! 0 own live lines), so the extraction resurrects its bodies verbatim
//! against stub `Buffer` / `Rect` classes (`cpp/extracted/surface/`). The
//! shipped quirks are kept, because the harness compares every byte:
//!
//! * the buffer constructor shrinks `Height` (or `Width`, when `Height`
//!   would be 0) when the supplied buffer is smaller than the surface
//!   (`SURFACE.CPP:55-62`);
//! * the sub-surface constructor sets `Pitch = Bytes_Per_Line() % w` and
//!   points `SurfaceData` into the parent's pixels (`:73-79`);
//! * `Copy_To` **widens** `tocopy` to the destination buffer's size when
//!   that size is known and larger (`:124-127`) -- the comparison is the
//!   shipped one, inverted sense and all;
//! * the fast path copies `tocopy` bytes in one `memmove` when the pitch
//!   remainder is 0, else row by row (`:145-158`).
//!
//! `Buffer::Size` (`long` in the shipped header) is pinned to `i32`, the
//! Win32 width; see `surfacestub.h`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

pub mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// One `Buffer`: a byte pointer plus its known size (0 = unknown).
pub struct Buffer {
    raw: *mut generated::Buffer,
}

impl Buffer {
    /// `Buffer(char *ptr, long size)` over caller memory (`BUFF.CPP:74`).
    ///
    /// # Safety
    /// `ptr` must stay valid for `size` bytes while the buffer is in use.
    pub unsafe fn from_raw(ptr: *mut c_char, size: i32) -> Self {
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<generated::Buffer>() }));
        generated::Buffer::construct_3(raw, ptr, size);
        Self { raw }
    }

    /// `Buffer(long size)`: owning allocation (`BUFF.CPP:108`).
    pub fn owned(size: i32) -> Self {
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<generated::Buffer>() }));
        unsafe { generated::Buffer::construct_1(raw, size) };
        Self { raw }
    }

    pub fn ptr(&self) -> *mut c_char {
        unsafe { generated::Buffer::Get_Buffer(&*self.raw) as *mut c_char }
    }

    pub fn size(&self) -> i32 {
        unsafe { generated::Buffer::Get_Size(&*self.raw) }
    }

    pub fn is_valid(&self) -> bool {
        unsafe { generated::Buffer::Is_Valid(&*self.raw) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            generated::Buffer::Reset(self.raw);
            let _ = Box::from_raw(self.raw);
        }
    }
}

/// One `Rect` (`RECT.H`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, width: w, height: h }
    }

    fn to_generated(&self) -> generated::Rect {
        let mut r: generated::Rect = unsafe { std::mem::zeroed() };
        unsafe { generated::Rect::construct(&mut r, self.x, self.y, self.width, self.height) };
        r
    }
}

/// One `Surface` (`SURFACE.H`).
pub struct Surface {
    raw: *mut generated::Surface,
}

impl Surface {
    fn zeroed() -> Self {
        Self { raw: Box::into_raw(Box::new(unsafe { std::mem::zeroed::<generated::Surface>() })) }
    }

    /// `Surface()` (`SURFACE.H:53`): all-zero geometry, null buffer.
    pub fn new_empty() -> Self {
        let s = Self::zeroed();
        unsafe {
            (*s.raw).Width = 0;
            (*s.raw).Height = 0;
            (*s.raw).Pitch = 0;
            generated::Buffer::construct_2(&mut (*s.raw).SurfaceData, std::ptr::null_mut(), 0);
        }
        s
    }

    /// `Surface(w, h, buffer, pitch)` (`SURFACE.CPP:39-70`). With
    /// `buffer = None` the surface owns a fresh `Logical_Size()` allocation.
    pub fn new(w: i32, h: i32, buffer: Option<&Buffer>, pitch: i32) -> Self {
        let s = Self::zeroed();
        unsafe {
            generated::Surface::construct_1(
                s.raw,
                w,
                h,
                buffer.map_or(std::ptr::null(), |b| &*b.raw),
                pitch,
            )
        };
        s
    }

    /// `Surface(surface, x, y, w, h)` (`SURFACE.CPP:73-79`): a window into
    /// the parent's pixels.
    pub fn sub_surface(parent: &Surface, x: i32, y: i32, w: i32, h: i32) -> Self {
        let s = Self::zeroed();
        unsafe { generated::Surface::construct_2(s.raw, &*parent.raw, x, y, w, h) };
        s
    }

    pub fn width(&self) -> i32 {
        unsafe { generated::Surface::Get_Width(&*self.raw) }
    }

    pub fn height(&self) -> i32 {
        unsafe { generated::Surface::Get_Height(&*self.raw) }
    }

    pub fn pitch(&self) -> i32 {
        unsafe { generated::Surface::Get_Pitch(&*self.raw) }
    }

    pub fn size(&self) -> i32 {
        unsafe { generated::Surface::Get_Size(&*self.raw) }
    }

    pub fn buffer_ptr(&self) -> *mut c_void {
        unsafe { generated::Surface::Get_Buffer(&*self.raw) }
    }

    /// `Copy_To(Buffer &, x, y, w, h)` (`SURFACE.CPP:82-103`); `w`/`h` of -1
    /// mean the surface's own width/height.
    pub fn copy_to(&self, buffer: &mut Buffer, x: i32, y: i32, w: i32, h: i32) {
        unsafe { generated::Surface::Copy_To_7(&*self.raw, buffer.raw, x, y, w, h) }
    }

    /// `Copy_To(Rect const &, Buffer &)` (`SURFACE.CPP:106-159`).
    pub fn copy_to_rect(&self, from: &Rect, buffer: &mut Buffer) {
        let r = from.to_generated();
        unsafe { generated::Surface::Copy_To_6(&*self.raw, &r, buffer.raw) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            generated::Buffer::Reset(&mut (*self.raw).SurfaceData);
            let _ = Box::from_raw(self.raw);
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// `ptr` must hold `size` bytes, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_buffer_new(ptr: *mut c_char, size: i32) -> *mut Buffer {
    Box::into_raw(Box::new(Buffer::from_raw(ptr, size)))
}

/// # Safety
/// `buffer` must come from `cnc_surface_buffer_new`/`_owned`.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_buffer_destroy(buffer: *mut Buffer) {
    if !buffer.is_null() {
        let _ = Box::from_raw(buffer);
    }
}

/// Owning `Buffer(size)`.
#[no_mangle]
pub extern "C" fn cnc_surface_buffer_owned(size: i32) -> *mut Buffer {
    Box::into_raw(Box::new(Buffer::owned(size)))
}

/// # Safety
/// `buffer` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_buffer_ptr(buffer: *mut Buffer) -> *mut c_char {
    (*buffer).ptr()
}

/// # Safety
/// `buffer` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_buffer_size(buffer: *mut Buffer) -> i32 {
    (*buffer).size()
}

/// # Safety
/// `buffer` may be null (owning surface); otherwise it must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_new(
    w: i32,
    h: i32,
    buffer: *mut Buffer,
    pitch: i32,
) -> *mut Surface {
    let b = if buffer.is_null() { None } else { Some(&*buffer) };
    Box::into_raw(Box::new(Surface::new(w, h, b, pitch)))
}

/// # Safety
/// `parent` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_new_sub(
    parent: *mut Surface,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut Surface {
    Box::into_raw(Box::new(Surface::sub_surface(&*parent, x, y, w, h)))
}

/// # Safety
/// `surface` must come from `cnc_surface_new`/`_new_sub`.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_destroy(surface: *mut Surface) {
    if !surface.is_null() {
        let _ = Box::from_raw(surface);
    }
}

/// # Safety
/// `surface` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_width(surface: *mut Surface) -> i32 {
    (*surface).width()
}

/// # Safety
/// `surface` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_height(surface: *mut Surface) -> i32 {
    (*surface).height()
}

/// # Safety
/// `surface` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_pitch(surface: *mut Surface) -> i32 {
    (*surface).pitch()
}

/// # Safety
/// `surface` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_size(surface: *mut Surface) -> i32 {
    (*surface).size()
}

/// # Safety
/// `surface` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_buffer_data(surface: *mut Surface) -> *mut c_void {
    (*surface).buffer_ptr()
}

/// # Safety
/// `surface` and `buffer` must be live; `buffer` must hold the copy.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_copy_to(
    surface: *mut Surface,
    buffer: *mut Buffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    (*surface).copy_to(&mut *buffer, x, y, w, h)
}

/// # Safety
/// `surface` and `buffer` must be live; `buffer` must hold the copy.
#[no_mangle]
pub unsafe extern "C" fn cnc_surface_copy_to_rect(
    surface: *mut Surface,
    buffer: *mut Buffer,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    let rect = Rect::new(x, y, w, h);
    (*surface).copy_to_rect(&rect, &mut *buffer)
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(std::mem::size_of::<i32>(), 4);
}
