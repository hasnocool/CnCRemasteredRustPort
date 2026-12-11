//! The Tiberian Dawn `FuseClass`, translated from `TIBERIANDAWN/FUSE.CPP`.
//!
//! The shipped unit includes only `function.h`, the umbrella that pulls in the
//! whole object model. Measured, the umbrella was supplying eight names, not the
//! object model: `COORDINATE`, `Distance`, `MAX`, `MIN`, `ICON_LEPTON_W`,
//! `Coord_X`, `Coord_Y` and the save-game `FileClass`. `cpp/extracted/fuse_td/`
//! supplies exactly that closure, and this crate wraps the translation.
//!
//! Two things are deliberately *not* duplicated here:
//!
//! * `Distance(COORDINATE, COORDINATE)` is routed onto the already-migrated
//!   `cnc_coord` crate, which owns `COORD.CPP`'s near-metric.
//! * `FileClass` is the non-virtual POSIX spelling from the extraction's stub,
//!   over stdio, not the vtable-bearing Windows base.
//!
//! This is not the Red Alert twin: the TD source passes its arguments to
//! `WIN32LIB/WWSTD.H`'s upper-case `MAX`/`MIN` templates, and its `Fuse_Checkup`
//! carries the same three counter-intuitive rules -- an unarmed fuse reports
//! true, the frame that exhausts arming returns false, and the closeness test
//! fires when the distance is *larger* than the one last recorded.
use std::ffi::{c_char, c_void};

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

/// A `COORDINATE`: the game's packed coordinate, X and Y as two leptons.
///
/// The shipped `DEFINES.H` spells it `unsigned long`, which on Win32 is 32 bits
/// and on this host is 64. It is pinned in the stub to 32 bits, and
/// `patch_fuse_td_output.py` refuses a translation whose `HeadTo` is not a `u32`.
pub type Coordinate = u32;

/// The lepton type `Defines.H` spells `LEPTON`.
pub type Lepton = u16;

/// Build a coordinate from its two lepton halves: X low, Y high.
pub fn make_coordinate(x: Lepton, y: Lepton) -> Coordinate {
    (u32::from(x)) | (u32::from(y) << 16)
}

/// `Coord_X`: the X lepton half of a coordinate, as the shipped `short`.
pub fn coord_x(coord: Coordinate) -> i32 {
    unsafe { generated::Coord_X_0(coord) }
}

/// `Coord_Y`: the Y lepton half of a coordinate, as the shipped `short`.
pub fn coord_y(coord: Coordinate) -> i32 {
    unsafe { generated::Coord_Y_1(coord) }
}

/// `Distance(COORDINATE, COORDINATE)`: the shipped near-metric -- the larger
/// axis plus half the smaller. Routed onto `cnc_coord`, which owns `COORD.CPP`.
pub fn distance(from: Coordinate, to: Coordinate) -> i32 {
    cnc_coord::distance(from, to)
}

/// A fuse: a countdown, an arming delay, a target coordinate and the closeness
/// last seen.
pub struct Fuse {
    raw: generated::FuseClass,
}

impl Fuse {
    /// `FuseClass(void)`: every field zero.
    pub fn new() -> Self {
        Self {
            raw: generated::FuseClass::default(),
        }
    }

    /// `Timer`: frames until the fuse fires, or zero.
    pub fn timer(&self) -> u8 {
        self.raw.Timer
    }

    /// `Arming`: frames before the fuse starts looking for closeness.
    pub fn arming(&self) -> u8 {
        self.raw.Arming
    }

    /// `HeadTo`: the coordinate the fuse is watching.
    pub fn head_to(&self) -> Coordinate {
        self.raw.HeadTo
    }

    /// `Proximity`: the closeness last seen, as a signed 16-bit value.
    pub fn proximity(&self) -> i16 {
        self.raw.Proximity
    }

    /// `Arm_Fuse`: set the countdown and the target.
    ///
    /// The shipped clamping is worth pinning: the time is raised to the arming
    /// delay when it is shorter, and both are clamped to a byte. So a fuse armed
    /// with a short time and a long arming delay ends up arming for the arming
    /// delay, and its timer is the arming delay too.
    pub fn arm_fuse(&mut self, location: Coordinate, target: Coordinate, timeto: i32, arming: i32) {
        unsafe { generated::FuseClass::Arm_Fuse(&mut self.raw, location, target, timeto, arming) }
    }

    /// `Fuse_Checkup`: one frame. Reports whether the fuse has fired.
    ///
    /// The shipped order is: the timer walks down on *every* frame, arming walks
    /// down first if it is still counting, and only once arming is exhausted does
    /// the closeness test run. So a fuse that is still arming cannot fire however
    /// near the target is.
    pub fn checkup(&mut self, newlocation: Coordinate) -> bool {
        unsafe { generated::FuseClass::Fuse_Checkup(&mut self.raw, newlocation) }
    }

    /// `Fuse_Write`: stream the fuse's four fields through a file, in the shipped
    /// order.
    pub fn write(&mut self, file: &mut FileObject) {
        unsafe {
            generated::FuseClass::Fuse_Write(
                &mut self.raw,
                &mut file.raw as *mut generated::FileClass,
            )
        };
    }

    /// `Fuse_Read`: read them back, in the same order.
    pub fn read(&mut self, file: &mut FileObject) {
        unsafe {
            generated::FuseClass::Fuse_Read(
                &mut self.raw,
                &mut file.raw as *mut generated::FileClass,
            )
        };
    }

    /// `Fuse_Target`: the coordinate the fuse is watching.
    pub fn target(&self) -> Coordinate {
        self.raw.HeadTo
    }
}

impl Default for Fuse {
    fn default() -> Self {
        Self::new()
    }
}

/// The file object the `Fuse_Write`/`Fuse_Read` pair streams through: a complete
/// `FileClass` over a file, the POSIX spelling the extraction's stub carries.
pub struct FileObject {
    pub(crate) raw: generated::FileClass,
}

impl FileObject {
    /// `FileClass(char const *)`.
    pub fn with_name(filename: &str) -> Self {
        let owned = std::ffi::CString::new(filename.split('\0').next().unwrap_or(""))
            .expect("a filename with no NUL");
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FileClass::construct_1(&mut raw, owned.as_ptr()) };
        Self { raw }
    }

    /// `FileClass(void)`.
    pub fn new() -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::FileClass::construct_1(&mut raw, std::ptr::null()) };
        Self { raw }
    }

    /// `Is_Open`.
    pub fn is_open(&self) -> bool {
        unsafe { generated::FileClass::Is_Open(&self.raw as *const _ as *mut _) != 0 }
    }

    /// `Is_Available`.
    pub fn is_available(&self) -> bool {
        unsafe { generated::FileClass::Is_Available(&self.raw as *const _ as *mut _, 0) != 0 }
    }

    /// `Open(int)`.
    pub fn open(&mut self, rights: i32) -> bool {
        unsafe { generated::FileClass::Open_8(&mut self.raw, rights) != 0 }
    }

    /// `Read`.
    pub fn read(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::FileClass::Read(
                &mut self.raw,
                dest.as_mut_ptr() as *mut c_void,
                dest.len() as i32,
            )
        }
    }

    /// `Write`.
    pub fn write(&mut self, src: &[u8]) -> i32 {
        unsafe {
            generated::FileClass::Write(
                &mut self.raw,
                src.as_ptr() as *const c_void,
                src.len() as i32,
            )
        }
    }

    /// `Seek`.
    pub fn seek(&mut self, pos: i32, dir: i32) -> i32 {
        unsafe { generated::FileClass::Seek(&mut self.raw, pos, dir) }
    }

    /// `Size`.
    pub fn size(&self) -> i32 {
        unsafe { generated::FileClass::Size(&self.raw as *const _ as *mut _) }
    }

    /// `Close`.
    pub fn close(&mut self) {
        unsafe { generated::FileClass::Close(&mut self.raw) }
    }
}

impl Default for FileObject {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for FileObject {
    fn drop(&mut self) {
        // `~FileClass`: `Close()`, then release the name it allocated. The free
        // spells the allocation's own length (`strlen + 1`), which is the shape
        // `cnc_ramfile` and `cnc_bfiofile` spell.
        unsafe {
            generated::FileClass::Close(&mut self.raw);
            if self.raw.Allocated && !self.raw.Filename.is_null() {
                let name = self.raw.Filename as *mut c_char;
                cnc_support::libcshim::cnc_free(name as *mut c_void);
                self.raw.Filename = std::ptr::null();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// The access modes `Open` takes, as the DOS headers spelt them.
pub const READ: i32 = 1;
/// Write access.
pub const WRITE: i32 = 2;

/// # Safety
/// `filename` must be a NUL-terminated string, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_object(filename: *const c_char) -> *mut FileObject {
    let name = if filename.is_null() {
        ""
    } else {
        let mut len = 0usize;
        while *filename.add(len) != 0 {
            len += 1;
        }
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(filename.cast::<u8>(), len))
    };
    Box::into_raw(Box::new(FileObject::with_name(name)))
}

/// # Safety
/// `handle` must come from `cnc_fuse_td_file_object`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_destroy(handle: *mut FileObject) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `FileClass::Is_Open`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_is_open(handle: *const FileObject) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_open()))
}

/// `FileClass::Is_Available`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_is_available(handle: *const FileObject) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.is_available()))
}

/// `FileClass::Open(int)`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_open(handle: *mut FileObject, rights: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.open(rights)),
        None => 0,
    }
}

/// `FileClass::Read`.
///
/// # Safety
/// `handle` must be live and `out` writable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_read(
    handle: *mut FileObject,
    out: *mut c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let bytes = std::slice::from_raw_parts_mut(out as *mut u8, len.max(0) as usize);
            f.read(bytes)
        }
        None => 0,
    }
}

/// `FileClass::Write`.
///
/// # Safety
/// `handle` must be live and `src` readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_write(
    handle: *mut FileObject,
    src: *const c_void,
    len: i32,
) -> i32 {
    match handle.as_mut() {
        Some(f) => {
            let bytes = std::slice::from_raw_parts(src as *const u8, len.max(0) as usize);
            f.write(bytes)
        }
        None => 0,
    }
}

/// `FileClass::Seek`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_seek(handle: *mut FileObject, pos: i32, dir: i32) -> i32 {
    match handle.as_mut() {
        Some(f) => f.seek(pos, dir),
        None => 0,
    }
}

/// `FileClass::Size`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_size(handle: *const FileObject) -> i32 {
    handle.as_ref().map_or(0, |f| f.size())
}

/// `FileClass::Close`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_file_close(handle: *mut FileObject) {
    if let Some(f) = handle.as_mut() {
        f.close();
    }
}

/// `FuseClass(void)`.
#[no_mangle]
pub extern "C" fn cnc_fuse_td_create() -> *mut Fuse {
    Box::into_raw(Box::new(Fuse::new()))
}

/// # Safety
/// `handle` must come from `cnc_fuse_td_create`, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_destroy(handle: *mut Fuse) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `Timer`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_timer(handle: *const Fuse) -> u8 {
    handle.as_ref().map_or(0, |f| f.timer())
}

/// `Arming`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_arming(handle: *const Fuse) -> u8 {
    handle.as_ref().map_or(0, |f| f.arming())
}

/// `HeadTo`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_head_to(handle: *const Fuse) -> u32 {
    handle.as_ref().map_or(0, |f| f.head_to())
}

/// `Proximity`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_proximity(handle: *const Fuse) -> i32 {
    handle.as_ref().map_or(0, |f| i32::from(f.proximity()))
}

/// `Fuse_Target`.
///
/// # Safety
/// `handle` must be live, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_target(handle: *const Fuse) -> u32 {
    handle.as_ref().map_or(0, |f| f.target())
}

/// `Arm_Fuse`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_arm(
    handle: *mut Fuse,
    location: u32,
    target: u32,
    timeto: i32,
    arming: i32,
) {
    if let Some(f) = handle.as_mut() {
        f.arm_fuse(location, target, timeto, arming);
    }
}

/// `Fuse_Checkup`.
///
/// # Safety
/// `handle` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_checkup(handle: *mut Fuse, newlocation: u32) -> i32 {
    match handle.as_mut() {
        Some(f) => i32::from(f.checkup(newlocation)),
        None => 0,
    }
}

/// `Fuse_Write`.
///
/// # Safety
/// `handle` must be live and `file` a live file object.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_write(handle: *mut Fuse, file: *mut FileObject) -> i32 {
    match (handle.as_mut(), file.as_mut()) {
        (Some(f), Some(g)) => {
            f.write(g);
            1
        }
        _ => 0,
    }
}

/// `Fuse_Read`.
///
/// # Safety
/// `handle` must be live and `file` a live file object.
#[no_mangle]
pub unsafe extern "C" fn cnc_fuse_td_read(handle: *mut Fuse, file: *mut FileObject) -> i32 {
    match (handle.as_mut(), file.as_mut()) {
        (Some(f), Some(g)) => {
            f.read(g);
            1
        }
        _ => 0,
    }
}

/// `Distance(COORDINATE, COORDINATE)`.
#[no_mangle]
pub extern "C" fn cnc_fuse_td_distance(from: u32, to: u32) -> i32 {
    distance(from, to)
}

/// `Coord_X`.
#[no_mangle]
pub extern "C" fn cnc_fuse_td_coord_x(coord: u32) -> i32 {
    coord_x(coord)
}

/// `Coord_Y`.
#[no_mangle]
pub extern "C" fn cnc_fuse_td_coord_y(coord: u32) -> i32 {
    coord_y(coord)
}
