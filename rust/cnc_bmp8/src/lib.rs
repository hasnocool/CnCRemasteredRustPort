//! `BMP8` from `REDALERT/BMP8.CPP`.
//!
//! An 8-bit BMP loader: it reads the file header, the info header, the colour
//! table and the pixel bytes, builds a `LOGPALETTE` from the colour table, and
//! hands the lot to `CreateDIBitmap`. The reading and the palette transform are
//! the module; everything after `GetDC` is the Windows GDI, which is the GDI
//! blocker the disposition records.
//!
//! `mixfilestub.h` set the shape of the fix: the archive reader's own parsing is
//! the module, the file object it is instantiated over is a stub, and the harness
//! compares the module. The same split applies here. `bmp8stub.h` spells that
//! GDI surface over stdio and a *recorder* -- `ReadFile` records each request
//! and the bytes that came back, `CreatePalette` records the 256 entries it was
//! handed, and `CreateDIBitmap` records the info header -- so the module's own
//! output is observable and therefore differentially comparable. Both halves
//! compile the same extraction, so what is compared is `BMP8::Init`'s own logic.
//!
//! Two deviations from the shipped source, both recorded rather than hidden:
//!
//! * **`~BMP8` spells `hBitmap`, but the class declares `hBMP`** -- so the
//!   shipped file does not compile at all. It is a typo, the fix changes no
//!   behaviour, and both halves of the differential harness compile the same
//!   corrected file.
//! * `drawBmp` is GDI end to end (`InvalidateRect`, `BeginPaint`,
//!   `CreateCompatibleDC`, `GetObject`, `StretchBlt`), and with the surface
//!   recorded there is nothing left of it to compare, so it is cut.
//!
//! One shipped surprise the tests pin rather than assume: the module assigns
//! `RGBQUAD`'s **first** byte -- whose field is `rgbBlue` -- to `peRed`, and
//! the third to `peBlue`, so the palette's red and blue are swapped relative to
//! the file. That is what the shipped transform does, it is what both halves do,
//! and a translation that "fixed" it would fail the differential.

use std::ffi::c_char;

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

/// The access modes `Open` takes, as the DOS headers spelt them.
pub const READ: i32 = 1;
/// Write access.
pub const WRITE: i32 = 2;

/// An 8-bit BMP, loaded through the module's own reading.
///
/// The wrapper owns the C++ object and nothing else: the handles it holds are
/// the stub's, and the palette and the pixel bytes were read into buffers the
/// object owns.
pub struct Bmp8 {
    raw: generated::BMP8,
}

impl Bmp8 {
    /// A file object with no name yet.
    ///
    /// The shipped constructor initialises all three handles to `NULL`, and the
    /// normaliser strips the module's own constructor with the rest of the
    /// `libcc2rs` runtime traits -- so a zeroed struct is the shipped ctor's
    /// effect, spelled directly rather than reached for.
    pub fn new() -> Self {
        let raw = unsafe { std::mem::zeroed() };
        Self { raw }
    }

    /// `BMP8::Init(const char *szFile, HWND hWnd)`: load the file, read its
    /// header, its colour table and its pixels, build the palette, and record
    /// the DIB the module would have handed the GDI.
    ///
    /// The window handle is the stub's: `GetDC` hands back a device context that
    /// records rather than draws, which is the whole of what the module does with
    /// it after the reads are done.
    pub fn init(&mut self, filename: &str) -> bool {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        unsafe { generated::BMP8::Init(&mut self.raw, owned.as_ptr(), std::ptr::null_mut()) }
    }

    /// The `BITMAPINFOHEADER` the module handed `CreateDIBitmap`, or `None` when
    /// the module never got that far.
    pub fn dib_header(&self) -> Option<Bmp8InfoHeader> {
        unsafe {
            let rec = generated::bmp8_recorder_0_get();
            if rec.dib_valid == 0 {
                return None;
            }
            Some(Bmp8InfoHeader {
                size: rec.dib_header.biSize,
                width: rec.dib_header.biWidth,
                height: rec.dib_header.biHeight,
                planes: rec.dib_header.biPlanes,
                bit_count: rec.dib_header.biBitCount,
                compression: rec.dib_header.biCompression,
                size_image: rec.dib_header.biSizeImage,
                clr_used: rec.dib_header.biClrUsed,
            })
        }
    }

    /// The `LOGPALETTE` the module handed `CreatePalette`: its version word, its
    /// entry count, and the 256 entries as the module built them.
    pub fn palette(&self) -> Option<Bmp8Palette> {
        unsafe {
            let rec = generated::bmp8_recorder_0_get();
            if rec.pal_entries == 0 {
                return None;
            }
            let mut entries = [[0u8; 4]; 256];
            for i in 0..256usize {
                let e = &rec.pal[i];
                entries[i] = [e.peRed, e.peGreen, e.peBlue, e.peFlags];
            }
            Some(Bmp8Palette {
                version: rec.pal_version,
                entries: rec.pal_entries,
                colors: entries,
            })
        }
    }

    /// The reads the module made, in order: the request, the count reported read,
    /// and the bytes.
    pub fn reads(&self) -> Vec<Bmp8Read> {
        unsafe {
            let rec = generated::bmp8_recorder_0_get();
            let mut out = Vec::new();
            for r in rec.reads.iter().take(rec.read_count as usize) {
                out.push(Bmp8Read {
                    requested: r.requested,
                    count: r.count,
                    bytes: (0..r.count as usize).map(|k| r.bytes[k]).collect(),
                });
            }
            out
        }
    }
}

impl Default for Bmp8 {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Bmp8 {
    fn drop(&mut self) {
        // `~BMP8`: `DeleteObject` on the two handles it was handed. The stub's
        // `DeleteObject` is a no-op that always reports success, and the
        // normaliser strips the module's own destructor with the rest of the
        // `libcc2rs` runtime traits -- so the destructor has nothing to do here,
        // which is what the shipped one does with a no-op `DeleteObject`.
    }
}

/// The `BITMAPINFOHEADER` the module built.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bmp8InfoHeader {
    /// `biSize`.
    pub size: u32,
    /// `biWidth`.
    pub width: i32,
    /// `biHeight`.
    pub height: i32,
    /// `biPlanes`.
    pub planes: u16,
    /// `biBitCount` -- 8 for this loader.
    pub bit_count: u16,
    /// `biCompression`.
    pub compression: u32,
    /// `biSizeImage`.
    pub size_image: u32,
    /// `biClrUsed`.
    pub clr_used: u32,
}

/// The `LOGPALETTE` the module built from the colour table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bmp8Palette {
    /// `palVersion`, which the module sets to `0x300`.
    pub version: u16,
    /// `palNumEntries`, which the module sets to 256.
    pub entries: u16,
    /// The 256 entries, as `peRed`, `peGreen`, `peBlue`, `peFlags`.
    pub colors: [[u8; 4]; 256],
}

/// One `ReadFile` the module made, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bmp8Read {
    /// What the module asked for.
    pub requested: u32,
    /// What `ReadFile` reported as read.
    pub count: u32,
    /// The bytes, up to the count.
    pub bytes: Vec<u8>,
}

/// Clear the recorder.
///
/// The recorder is a process-wide pair of globals, exactly as the C++ side's
/// are, and it accumulates across loads. The differential harness drives one
/// load per process so it never needs this; the Rust tests run in parallel
/// threads in one process, so they do.
pub fn reset_recorder() {
    unsafe {
        let rec = generated::bmp8_recorder_0_get_mut();
        *rec = std::mem::zeroed();
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `BMP8::Init`, and the module's own outputs, for the harness to compare
/// against the original C++'s.
/// Clear the recorder: the C++ side has the same global, and a harness that
/// loads more than once in one process would need it.
#[no_mangle]
pub extern "C" fn cnc_bmp8_reset_recorder() {
    reset_recorder();
}

/// An empty loader, for the differential harness to drive.
#[no_mangle]
pub extern "C" fn cnc_bmp8_create() -> *mut Bmp8 {
    Box::into_raw(Box::new(Bmp8::new()))
}

/// # Safety
/// `handle` must come from `cnc_bmp8_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_destroy(handle: *mut Bmp8) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// # Safety
/// `filename` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_init(handle: *mut Bmp8, filename: *const c_char) -> i32 {
    let Some(f) = handle.as_mut() else { return 0 };
    let name = if filename.is_null() {
        ""
    } else {
        let mut len = 0usize;
        while *filename.add(len) != 0 {
            len += 1;
        }
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(filename.cast::<u8>(), len))
    };
    i32::from(f.init(name))
}

/// The DIB header, field by field, in the shipped order.
///
/// # Safety
/// `handle` must be a live file, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_dib_header(handle: *const Bmp8, out: *mut u32) -> i32 {
    let Some(f) = handle.as_ref() else { return 0 };
    match f.dib_header() {
        Some(h) => {
            let fields = [h.size, h.compression, h.size_image, h.clr_used];
            unsafe {
                for (i, v) in fields.iter().enumerate() {
                    *out.add(i) = *v;
                }
                // The 32-bit fields, then the 32-bit `LONG`s, then the `WORD`s.
                *out.add(0) = h.size;
                *out.add(1) = h.width as u32;
                *out.add(2) = h.height as u32;
                *out.add(3) = h.planes as u32;
                *out.add(4) = h.bit_count as u32;
                *out.add(5) = h.compression;
                *out.add(6) = h.size_image;
                *out.add(7) = h.clr_used;
                let _ = fields;
            }
            1
        }
        None => 0,
    }
}

/// `palNumEntries` and `palVersion`.
///
/// # Safety
/// `handle` must be a live file, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_palette_version(handle: *const Bmp8) -> u32 {
    let Some(f) = handle.as_ref() else { return 0 };
    match f.palette() {
        Some(p) => ((p.version as u32) << 16) | p.entries as u32,
        None => 0,
    }
}

/// One palette entry's four bytes.
///
/// # Safety
/// `handle` must be a live file and `index` in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_palette_entry(handle: *const Bmp8, index: i32) -> u32 {
    let Some(f) = handle.as_ref() else { return 0 };
    let Some(p) = f.palette() else { return 0 };
    if !(0..256).contains(&index) {
        return 0;
    }
    let e = p.colors[index as usize];
    u32::from_le_bytes(e)
}

/// How many reads the module made.
///
/// # Safety
/// `handle` must be a live file, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_read_count(handle: *const Bmp8) -> i32 {
    handle.as_ref().map_or(0, |f| f.reads().len() as i32)
}

/// One read's request and reported count.
///
/// # Safety
/// `handle` must be a live file and `index` in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_read_meta(handle: *const Bmp8, index: i32) -> u32 {
    let Some(f) = handle.as_ref() else { return 0 };
    let reads = f.reads();
    if index < 0 || index >= reads.len() as i32 {
        return 0;
    }
    let r = &reads[index as usize];
    // The request in the high half, the count reported in the low half.
    (r.requested << 16) | (r.count & 0xFFFF)
}

/// One read's byte at `offset`.
///
/// # Safety
/// `handle` must be a live file and `index`/`offset` in range.
#[no_mangle]
pub unsafe extern "C" fn cnc_bmp8_read_byte(handle: *const Bmp8, index: i32, offset: i32) -> i32 {
    let Some(f) = handle.as_ref() else { return -1 };
    let reads = f.reads();
    if index < 0 || index >= reads.len() as i32 || offset < 0 {
        return -1;
    }
    let r = &reads[index as usize];
    match r.bytes.get(offset as usize) {
        Some(b) => *b as i32,
        None => -1,
    }
}
