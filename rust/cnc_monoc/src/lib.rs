//! `MonoClass` from `REDALERT/MONOC.CPP`, translated.
//!
//! `MONOC.CPP` includes `function.h`, the umbrella over the whole
//! game. Measured with `tools/measure_units.py --defines shipped`:
//! **423 own live lines**, reaching only `MonoClass`. The closure is
//! two harness inputs, spelled identically on both sides of the
//! differential harness (`cpp/harness/monoc_diff.cpp`):
//!
//! * the monochrome RAM. The shipped `Raw_Ptr` (`MONOC.H:208-210`)
//!   points at physical `0xB0000`; the extraction routes it at
//!   `MonoStub_Page`, a 16-page backing store
//!   ([`monoc_page`]/`MonoStub_Page` on the C++ side);
//! * `Text_String` (`INLINE.H:921`), a harness-driven string table
//!   ([`set_text_string`]/`MonoStub_Set_Text_String`).
//!
//! Shipped quirks preserved verbatim (all pinned in
//! `cpp/harness/monoc_diff.cpp` and `tests/parity.rs`):
//!
//! * `Clear` indexes `Data[rows+SubX][cols+SubY]` -- the sub-window
//!   offsets are transposed (`MONOC.CPP:432`);
//! * `Mono_Y` returns `Get_X()`, not `Get_Y()` (`MONOC.CPP:1091`);
//! * `Fill_Attrib`'s guard tests `h >= SubH` where `y >= SubH` was
//!   meant (`MONOC.CPP:460`);
//! * the copy constructor is declared (`MONOC.H:119`) but never
//!   defined, so it is not restored (cpp2rust's raw body is
//!   `unreachable!()`);
//! * the constructor `delete this` when all 16 pages are taken
//!   (`MONOC.CPP:124-127`): the C++ `new` then dangles. The safe
//!   wrapper panics instead of handing out the freed object.
//!
//! The `Printf` varargs ride the crate-local `cnc_vsprintf` shim
//! (the `cnc_dialog` precedent): `%d %i %u %x %X %c %s %%`, width
//! ignored, no `%f`.
//!
//! `tools/patch_monoc_output.py` restores the constructor,
//! destructor and copy-assignment the normaliser drops, puts the
//! `construct` call back into the nine C-wrapper `new MonoClass()`
//! sites, and reroutes the two harness inputs above.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::{libcshim, postfix};

use std::cell::UnsafeCell;
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::Mutex;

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
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::{cnc_vsprintf, VaArg};
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// C varargs, lowered by cpp2rust to a `Box<[VaArg]>` (the `cnc_dialog`
// precedent). The safe wrapper takes `&[VaArg]`; the C ABI takes the
// explicit kinds/ints/strs arrays below.
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self {
        VaArg::Str(value as *const c_char)
    }
}

pub trait FromVaArg {
    unsafe fn from_va(arg: &VaArg) -> Self;
}

impl FromVaArg for i32 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as i32,
            VaArg::UInt(v) => v as i32,
            VaArg::Str(p) => p as i64 as i32,
            VaArg::Ptr(p) => p as i64 as i32,
            VaArg::Float(v) => v as i32,
        }
    }
}

impl FromVaArg for i64 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v,
            VaArg::UInt(v) => v as i64,
            VaArg::Str(p) => p as i64,
            VaArg::Ptr(p) => p as i64,
            VaArg::Float(v) => v as i64,
        }
    }
}

impl FromVaArg for u32 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as u32,
            VaArg::UInt(v) => v as u32,
            VaArg::Str(p) => p as u64 as u32,
            VaArg::Ptr(p) => p as u64 as u32,
            VaArg::Float(v) => v as u32,
        }
    }
}

impl FromVaArg for u64 {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Int(v) => v as u64,
            VaArg::UInt(v) => v,
            VaArg::Str(p) => p as u64,
            VaArg::Ptr(p) => p as u64,
            VaArg::Float(v) => v as u64,
        }
    }
}

impl FromVaArg for usize {
    unsafe fn from_va(arg: &VaArg) -> Self {
        <u64 as FromVaArg>::from_va(arg) as usize
    }
}

impl FromVaArg for *const c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p,
            VaArg::Ptr(p) => p as *const c_char,
            VaArg::Int(v) => v as usize as *const c_char,
            VaArg::UInt(v) => v as usize as *const c_char,
            VaArg::Float(_) => std::ptr::null(),
        }
    }
}

impl FromVaArg for *mut c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        <*const c_char as FromVaArg>::from_va(arg) as *mut c_char
    }
}

pub trait VaArgAccess {
    fn arg<T: FromVaArg>(&self) -> T;
}

impl VaArgAccess for *const VaArg {
    fn arg<T: FromVaArg>(&self) -> T {
        unsafe { T::from_va(&**self) }
    }
}

unsafe fn out_write(out: *mut c_char, pos: &mut usize, byte: u8) {
    *out.add(*pos) = byte as c_char;
    *pos += 1;
}

/// The `vsprintf` the four `Printf`/`Mono_Printf` bodies call.
/// Supports `%d`, `%i`, `%u`, `%x`, `%X`, `%c`, `%s`, `%ld`, `%lu`,
/// with `%%` and ignored width/flags.
///
/// # Safety
/// `dest` must have room for the result; `fmt` NUL-terminated; `args`
/// must carry one `VaArg` per conversion.
#[no_mangle]
pub unsafe extern "C" fn cnc_vsprintf(
    dest: *mut c_char,
    fmt: *const c_char,
    args: *const VaArg,
) -> i32 {
    let mut pos = 0usize;
    let mut argi = 0usize;
    let mut i = 0usize;
    loop {
        let byte = *fmt.add(i) as u8;
        if byte == 0 {
            break;
        }
        if byte != b'%' {
            out_write(dest, &mut pos, byte);
            i += 1;
            continue;
        }
        i += 1;
        if *fmt.add(i) as u8 == b'%' {
            out_write(dest, &mut pos, b'%');
            i += 1;
            continue;
        }
        let mut long = false;
        loop {
            let spec = *fmt.add(i) as u8;
            if spec == b'l' {
                long = true;
                i += 1;
            } else if spec.is_ascii_digit() || spec == b'+' || spec == b'-' || spec == b'#' {
                i += 1;
            } else {
                break;
            }
        }
        let spec = *fmt.add(i) as u8;
        i += 1;
        let arg = if args.is_null() {
            VaArg::Int(0)
        } else {
            *args.add(argi)
        };
        argi += 1;
        match spec {
            b'd' | b'i' => {
                let value = <i64 as FromVaArg>::from_va(&arg);
                write_signed(dest, &mut pos, value, long);
            }
            b'u' => {
                let value = <u64 as FromVaArg>::from_va(&arg);
                write_unsigned(dest, &mut pos, value, 10, false);
            }
            b'x' | b'X' => {
                let value = <u64 as FromVaArg>::from_va(&arg);
                write_unsigned(dest, &mut pos, value, 16, spec == b'X');
            }
            b'c' => {
                let value = <i32 as FromVaArg>::from_va(&arg) as u8;
                out_write(dest, &mut pos, value);
            }
            b's' => {
                let text = <*const c_char as FromVaArg>::from_va(&arg);
                if !text.is_null() {
                    let bytes = CStr::from_ptr(text).to_bytes();
                    for b in bytes {
                        out_write(dest, &mut pos, *b);
                    }
                }
            }
            _ => {
                out_write(dest, &mut pos, b'%');
                out_write(dest, &mut pos, spec);
            }
        }
    }
    *dest.add(pos) = 0;
    pos as i32
}

unsafe fn write_signed(out: *mut c_char, pos: &mut usize, value: i64, _long: bool) {
    if value < 0 {
        out_write(out, pos, b'-');
    }
    let magnitude = if value < 0 {
        (value as i128).unsigned_abs() as u64
    } else {
        value as u64
    };
    write_unsigned(out, pos, magnitude, 10, false);
}

unsafe fn write_unsigned(out: *mut c_char, pos: &mut usize, value: u64, base: u64, upper: bool) {
    let mut digits = [0u8; 24];
    let mut n = 0usize;
    if value == 0 {
        digits[0] = b'0';
        n = 1;
    }
    let mut v = value;
    while v != 0 {
        let d = (v % base) as u8;
        digits[n] = if d < 10 {
            b'0' + d
        } else if upper {
            b'A' + (d - 10)
        } else {
            b'a' + (d - 10)
        };
        n += 1;
        v /= base;
    }
    while n > 0 {
        n -= 1;
        out_write(out, pos, digits[n]);
    }
}

// ---------------------------------------------------------------------------
// The harness inputs: the 16-page RAM backing store and the string
// table. The C++ side spells the same tables in `monocstub.cpp`.
// ---------------------------------------------------------------------------

struct PageStore(UnsafeCell<[[u8; 4000]; 16]>);

// SAFETY: the game is single-threaded; the store is the shipped
// static RAM image, addressed by raw pointer exactly as `0xB0000` was.
unsafe impl Sync for PageStore {}

static PAGES: PageStore = PageStore(UnsafeCell::new([[0; 4000]; 16]));

/// The backing page `Raw_Ptr(page)` addresses (the `0xB0000` slice).
pub(crate) fn monoc_page(page: i32) -> *mut u8 {
    unsafe { (*PAGES.0.get())[page as usize].as_mut_ptr() }
}

/// Zero all 16 pages.
pub fn reset_pages() {
    unsafe {
        std::ptr::write_bytes((*PAGES.0.get()).as_mut_ptr() as *mut u8, 0, 16 * 4000);
    }
}

/// Copy page `page` (4000 bytes) into `out`.
pub fn snapshot_page(page: i32, out: &mut [u8; 4000]) {
    out.copy_from_slice(&unsafe { &*PAGES.0.get() }[page as usize]);
}

/// One cell of page `page`: `(character, attribute)`.
pub fn page_cell(page: i32, row: usize, col: usize) -> (u8, u8) {
    let bytes = unsafe { &*PAGES.0.get() }[page as usize];
    let index = (row * 80 + col) * 2;
    (bytes[index], bytes[index + 1])
}

static TEXT_TABLE: Mutex<[usize; 4096]> = Mutex::new([0; 4096]);
static EMPTY_TEXT: [u8; 1] = [0];

/// `INLINE.H:921`'s lookup over the harness table; empty string for
/// unset or out-of-range ids.
pub(crate) fn monoc_text_string(id: i32) -> *const c_char {
    if id < 0 || id >= 4096 {
        return EMPTY_TEXT.as_ptr() as *const c_char;
    }
    let p = TEXT_TABLE.lock().unwrap()[id as usize];
    if p == 0 {
        EMPTY_TEXT.as_ptr() as *const c_char
    } else {
        p as *const c_char
    }
}

/// Set the string `Text_String(id)` returns. The text is leaked (the
/// harness sets each id once).
pub fn set_text_string(id: i32, text: &str) {
    if !(0..4096).contains(&id) {
        return;
    }
    let raw = CString::new(text).unwrap_or_default().into_raw();
    TEXT_TABLE.lock().unwrap()[id as usize] = raw as usize;
}

/// Clear every string-table entry.
pub fn clear_text_strings() {
    *TEXT_TABLE.lock().unwrap() = [0; 4096];
}

// ---------------------------------------------------------------------------
// The safe wrapper.
// ---------------------------------------------------------------------------

/// One `MonoClass` object (one monochrome page).
pub struct Mono {
    raw: *mut generated::MonoClass,
}

impl Mono {
    /// `MonoClass::MonoClass` (`MONOC.CPP:120-128`): claim the first
    /// free page. Panics when all 16 pages are taken -- the shipped
    /// constructor `delete this` there, which dangles the C++ `new`.
    pub fn new() -> Mono {
        let raw = Box::leak(Box::new(unsafe {
            std::mem::zeroed::<generated::MonoClass>()
        }));
        unsafe { generated::MonoClass::construct(raw) };
        let claimed = unsafe {
            (*generated::PageUsage_1_get_mut())
                .iter()
                .any(|p| *p == raw)
        };
        if !claimed {
            panic!("cnc_monoc: all 16 mono pages in use");
        }
        Mono { raw }
    }

    /// The wrapped object (for the C-ABI current-page checks).
    pub fn raw(&self) -> *mut generated::MonoClass {
        self.raw
    }

    /// `MonoClass::Enable` (`MONOC.H:84`).
    pub fn enable() {
        unsafe { generated::MonoClass::Enable() }
    }

    /// `MonoClass::Disable` (`MONOC.H:85`).
    pub fn disable() {
        unsafe { generated::MonoClass::Disable() }
    }

    /// `MonoClass::Is_Enabled` (`MONOC.H:86`).
    pub fn is_enabled() -> bool {
        unsafe { generated::MonoClass::Is_Enabled() }
    }

    /// `MonoClass::Get_Current` (`MONOC.H:87`): the page of the
    /// visible object, or -1 when no page is visible.
    pub fn current_page() -> i32 {
        let current = unsafe { generated::MonoClass::Get_Current() };
        if current.is_null() {
            -1
        } else {
            unsafe { (*current).Page }
        }
    }

    /// Whether this object is the visible one.
    pub fn is_current(&self) -> bool {
        (unsafe { generated::MonoClass::Get_Current() }) == self.raw
    }

    /// `MonoClass::Sub_Window` (`MONOC.CPP:241`).
    pub fn sub_window(&mut self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { generated::MonoClass::Sub_Window(self.raw, x, y, w, h) }
    }

    /// `MonoClass::Fill_Attrib` (`MONOC.CPP:458`).
    pub fn fill_attrib(&mut self, x: i32, y: i32, w: i32, h: i32, attrib: u32) {
        unsafe { generated::MonoClass::Fill_Attrib(self.raw, x, y, w, h, attrib) }
    }

    /// `MonoClass::Draw_Box` (`MONOC.CPP:303`).
    pub fn draw_box(&mut self, x: i32, y: i32, w: i32, h: i32, attrib: u32, thick: u32) {
        unsafe { generated::MonoClass::Draw_Box(self.raw, x, y, w, h, attrib, thick) }
    }

    /// `MonoClass::Set_Default_Attribute` (`MONOC.H:92`).
    pub fn set_default_attribute(&mut self, attrib: u32) {
        unsafe { generated::MonoClass::Set_Default_Attribute(self.raw, attrib) }
    }

    /// `MonoClass::Clear` (`MONOC.CPP:420`).
    pub fn clear(&mut self) {
        unsafe { generated::MonoClass::Clear(self.raw) }
    }

    /// `MonoClass::Set_Cursor` (`MONOC.CPP:379`).
    pub fn set_cursor(&mut self, x: i32, y: i32) {
        unsafe { generated::MonoClass::Set_Cursor(self.raw, x, y) }
    }

    /// `MonoClass::Print(char const *)` (`MONOC.CPP:618`).
    pub fn print_str(&mut self, text: &str) {
        let text = CString::new(text).unwrap_or_default();
        unsafe { generated::MonoClass::Print_13(self.raw, text.as_ptr()) }
    }

    /// `MonoClass::Print(int)` (`MONOC.CPP:775`).
    pub fn print_id(&mut self, text: i32) {
        unsafe { generated::MonoClass::Print_14(self.raw, text) }
    }

    /// `MonoClass::Printf(char const *, ...)` (`MONOC.CPP:541`).
    pub fn printf_str(&mut self, fmt: &str, args: &[VaArg]) {
        let fmt = CString::new(fmt).unwrap_or_default();
        unsafe {
            generated::MonoClass::Printf_15(
                self.raw,
                fmt.as_ptr(),
                args.to_vec().into_boxed_slice(),
            )
        }
    }

    /// `MonoClass::Printf(int, ...)` (`MONOC.CPP:580`).
    pub fn printf_id(&mut self, text: i32, args: &[VaArg]) {
        unsafe { generated::MonoClass::Printf_16(self.raw, text, args.to_vec().into_boxed_slice()) }
    }

    /// `MonoClass::Text_Print(char const *, ...)` (`MONOC.CPP:710`).
    pub fn text_print_str(&mut self, text: &str, x: i32, y: i32, attrib: u32) {
        let text = CString::new(text).unwrap_or_default();
        unsafe { generated::MonoClass::Text_Print_17(self.raw, text.as_ptr(), x, y, attrib) }
    }

    /// `MonoClass::Text_Print(int, ...)` (`MONOC.CPP:744`).
    pub fn text_print_id(&mut self, text: i32, x: i32, y: i32, attrib: u32) {
        unsafe { generated::MonoClass::Text_Print_18(self.raw, text, x, y, attrib) }
    }

    /// `MonoClass::View` (`MONOC.CPP:823`).
    pub fn view(&mut self) {
        unsafe { generated::MonoClass::View(self.raw) }
    }

    /// `MonoClass::Scroll` (`MONOC.CPP:487`).
    pub fn scroll(&mut self, lines: i32) {
        unsafe { generated::MonoClass::Scroll(self.raw, lines) }
    }

    /// `MonoClass::Pan` (`MONOC.CPP:191`).
    pub fn pan(&mut self, cols: i32) {
        unsafe { generated::MonoClass::Pan(self.raw, cols) }
    }

    /// `MonoClass::operator=` (`MONOC.CPP:796`): copy `src`'s page
    /// imagery and cursor into this object.
    pub fn assign(&mut self, src: &Mono) {
        unsafe { generated::MonoClass::copy_assign(self.raw, src.raw) };
    }

    /// `MonoClass::Get_X` (`MONOC.H:104`).
    pub fn get_x(&self) -> i32 {
        unsafe { generated::MonoClass::Get_X(self.raw) }
    }

    /// `MonoClass::Get_Y` (`MONOC.H:105`).
    pub fn get_y(&self) -> i32 {
        unsafe { generated::MonoClass::Get_Y(self.raw) }
    }

    /// `MonoClass::Get_Width` (`MONOC.H:106`).
    pub fn get_width(&self) -> i32 {
        unsafe { generated::MonoClass::Get_Width(self.raw) }
    }

    /// `MonoClass::Get_Height` (`MONOC.H:107`).
    pub fn get_height(&self) -> i32 {
        unsafe { generated::MonoClass::Get_Height(self.raw) }
    }

    /// The physical page this object owns (`MONOC.H:137`).
    pub fn page(&self) -> i32 {
        unsafe { (*self.raw).Page }
    }

    /// The default attribute (`MONOC.H:132`).
    pub fn attrib(&self) -> u32 {
        unsafe { (*self.raw).Attrib }
    }

    /// Sub-window origin X (`MONOC.H:142`).
    pub fn sub_x(&self) -> i32 {
        unsafe { (*self.raw).SubX }
    }

    /// Sub-window origin Y (`MONOC.H:143`).
    pub fn sub_y(&self) -> i32 {
        unsafe { (*self.raw).SubY }
    }

    /// Sub-window width (`MONOC.H:144`).
    pub fn sub_w(&self) -> i32 {
        unsafe { (*self.raw).SubW }
    }

    /// Sub-window height (`MONOC.H:145`).
    pub fn sub_h(&self) -> i32 {
        unsafe { (*self.raw).SubH }
    }
}

impl Drop for Mono {
    fn drop(&mut self) {
        unsafe {
            generated::MonoClass::destroy(self.raw);
            drop(Box::from_raw(self.raw));
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// Varargs ride explicit arrays: `kinds[i]` selects the lane for
// argument i (0 = signed `ints[i]`, 1 = unsigned, 2 = string
// `strs[i]`, 3 = float bits in `ints[i]`).
// ---------------------------------------------------------------------------

fn va_args(
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) -> Box<[VaArg]> {
    let mut args = Vec::new();
    for i in 0..n.max(0) as usize {
        args.push(match unsafe { *kinds.add(i) } {
            1 => VaArg::UInt(unsafe { *ints.add(i) } as u64),
            2 => VaArg::Str(unsafe { *strs.add(i) }),
            3 => VaArg::Float(f64::from_bits(unsafe { *ints.add(i) } as u64)),
            _ => VaArg::Int(unsafe { *ints.add(i) }),
        });
    }
    args.into_boxed_slice()
}

#[no_mangle]
pub extern "C" fn cnc_monoc_stub_reset_pages() {
    reset_pages();
}

#[no_mangle]
pub extern "C" fn cnc_monoc_stub_clear_text_strings() {
    clear_text_strings();
}

/// # Safety
/// `text` must be NUL-terminated, or null (clears the entry to "").
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_stub_set_text_string(id: i32, text: *const c_char) {
    let text = if text.is_null() {
        ""
    } else {
        CStr::from_ptr(text).to_str().unwrap_or("")
    };
    set_text_string(id, text);
}

/// # Safety
/// `out` must hold 4000 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_stub_page_snapshot(page: i32, out: *mut u8) {
    let mut buf = [0u8; 4000];
    snapshot_page(page, &mut buf);
    std::ptr::copy_nonoverlapping(buf.as_ptr(), out, 4000);
}

#[no_mangle]
pub extern "C" fn cnc_monoc_enable() {
    Mono::enable();
}

#[no_mangle]
pub extern "C" fn cnc_monoc_disable() {
    Mono::disable();
}

#[no_mangle]
pub extern "C" fn cnc_monoc_is_enabled() -> i32 {
    Mono::is_enabled() as i32
}

#[no_mangle]
pub extern "C" fn cnc_monoc_new() -> *mut Mono {
    Box::into_raw(Box::new(Mono::new()))
}

/// # Safety
/// `m` must come from `cnc_monoc_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_destroy(m: *mut Mono) {
    drop(Box::from_raw(m));
}

/// # Safety
/// Both handles must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_assign(dst: *mut Mono, src: *mut Mono) {
    (*dst).assign(&*src);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_sub_window(m: *mut Mono, x: i32, y: i32, w: i32, h: i32) {
    (*m).sub_window(x, y, w, h);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_fill_attrib(
    m: *mut Mono,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    attrib: u32,
) {
    (*m).fill_attrib(x, y, w, h, attrib);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_draw_box(
    m: *mut Mono,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    attrib: u32,
    thick: u32,
) {
    (*m).draw_box(x, y, w, h, attrib, thick);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_set_default_attribute(m: *mut Mono, attrib: u32) {
    (*m).set_default_attribute(attrib);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_clear(m: *mut Mono) {
    (*m).clear();
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_set_cursor(m: *mut Mono, x: i32, y: i32) {
    (*m).set_cursor(x, y);
}

/// # Safety
/// `m` must be live; `text` NUL-terminated or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_print(m: *mut Mono, text: *const c_char) {
    let text = if text.is_null() {
        ""
    } else {
        CStr::from_ptr(text).to_str().unwrap_or("")
    };
    (*m).print_str(text);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_print_id(m: *mut Mono, id: i32) {
    (*m).print_id(id);
}

/// # Safety
/// `m` must be live; `fmt` NUL-terminated; the arrays carry `n`
/// entries in the lane each kind selects.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_printf(
    m: *mut Mono,
    fmt: *const c_char,
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) {
    let args = va_args(kinds, ints, strs, n);
    let fmt = CStr::from_ptr(fmt).to_str().unwrap_or("");
    (*m).printf_str(fmt, &args);
}

/// # Safety
/// `m` must be live; the arrays carry `n` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_printf_id(
    m: *mut Mono,
    id: i32,
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) {
    let args = va_args(kinds, ints, strs, n);
    (*m).printf_id(id, &args);
}

/// # Safety
/// `m` must be live; `text` NUL-terminated or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_text_print(
    m: *mut Mono,
    text: *const c_char,
    x: i32,
    y: i32,
    attrib: u32,
) {
    let text = if text.is_null() {
        ""
    } else {
        CStr::from_ptr(text).to_str().unwrap_or("")
    };
    (*m).text_print_str(text, x, y, attrib);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_text_print_id(
    m: *mut Mono,
    id: i32,
    x: i32,
    y: i32,
    attrib: u32,
) {
    (*m).text_print_id(id, x, y, attrib);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_view(m: *mut Mono) {
    (*m).view();
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_scroll(m: *mut Mono, lines: i32) {
    (*m).scroll(lines);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_pan(m: *mut Mono, cols: i32) {
    (*m).pan(cols);
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_get_x(m: *mut Mono) -> i32 {
    (*m).get_x()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_get_y(m: *mut Mono) -> i32 {
    (*m).get_y()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_get_width(m: *mut Mono) -> i32 {
    (*m).get_width()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_get_height(m: *mut Mono) -> i32 {
    (*m).get_height()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_page(m: *mut Mono) -> i32 {
    (*m).page()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_attrib(m: *mut Mono) -> i32 {
    (*m).attrib() as i32
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_sub_x(m: *mut Mono) -> i32 {
    (*m).sub_x()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_sub_y(m: *mut Mono) -> i32 {
    (*m).sub_y()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_sub_w(m: *mut Mono) -> i32 {
    (*m).sub_w()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_sub_h(m: *mut Mono) -> i32 {
    (*m).sub_h()
}

#[no_mangle]
pub extern "C" fn cnc_monoc_current_page() -> i32 {
    Mono::current_page()
}

/// # Safety
/// `m` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_current_is(m: *mut Mono) -> i32 {
    (*m).is_current() as i32
}

// The shipped C wrappers (`MONOC.CPP:867-1130`), over the generated
// free functions. Their `new MonoClass()` leaks by design.

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_set_cursor(x: i32, y: i32) {
    unsafe { generated::Mono_Set_Cursor_6(x, y) }
}

/// # Safety
/// `fmt` NUL-terminated; the arrays carry `n` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_mono_printf(
    fmt: *const c_char,
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) -> i32 {
    generated::Mono_Printf_7(fmt, va_args(kinds, ints, strs, n))
}

/// # Safety
/// The arrays carry `n` entries.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_mono_printf_id(
    id: i32,
    kinds: *const i32,
    ints: *const i64,
    strs: *const *const c_char,
    n: i32,
) -> i32 {
    generated::Mono_Printf_17(id, va_args(kinds, ints, strs, n))
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_clear_screen() {
    unsafe { generated::Mono_Clear_Screen_8() }
}

/// # Safety
/// `text` points at a NUL-terminated string or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_mono_text_print(
    text: *const c_void,
    x: i32,
    y: i32,
    attrib: i32,
) {
    generated::Mono_Text_Print_9(text, x, y, attrib)
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_draw_rect(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    attrib: i32,
    thick: i32,
) {
    unsafe { generated::Mono_Draw_Rect_10(x, y, w, h, attrib, thick) }
}

/// # Safety
/// `text` points at a NUL-terminated string or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_monoc_mono_print(text: *const c_void) {
    generated::Mono_Print_11(text)
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_x() -> i32 {
    unsafe { generated::Mono_X_12() }
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_y() -> i32 {
    unsafe { generated::Mono_Y_13() }
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_put_char(c: c_char, attrib: i32) {
    unsafe { generated::Mono_Put_Char_14(c, attrib) }
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_scroll(lines: i32) {
    unsafe { generated::Mono_Scroll_15(lines) }
}

#[no_mangle]
pub extern "C" fn cnc_monoc_mono_view_page(page: i32) {
    unsafe { generated::Mono_View_Page_16(page) }
}

#[test]
fn the_crate_is_wired() {
    Mono::disable();
    assert!(!Mono::is_enabled());
    assert_eq!(Mono::current_page(), -1);
}
