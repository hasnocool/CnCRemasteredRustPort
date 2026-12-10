//! `INIClass` from `REDALERT/INI.CPP` / `INI.H`.
//!
//! The INI database every other module reads its settings from, and the first
//! closure with **two** dispatch families in it: `Load` reads through the straw
//! chain, `Save` writes through the pipe chain.
//!
//! The closure is trimmed to its stream half. The original also accepts a
//! `FileClass`, but those overloads are adapters that bind a `FileStraw(file)`
//! temporary to a non-const reference -- an MSVC-ism modern clang rejects -- and
//! they are the only reason the whole `wwfile.h` closure is in the header. Every
//! call site in the game feeds a straw, so the stream overloads they delegate
//! to are the ones that matter, and `tools/prepare_ini.py` drops the rest.
//! `PKey` (`Put_PKey`/`Get_PKey`) and `fixed` (`Get_Fixed`/`Put_Fixed`) ride
//! along because the INI format stores both.
//!
//! Dispatch note: both bases get a `Kind` tag from `patch_pipe_dispatch.py` --
//! `straw_dispatch_Get` for the read side, `pipe_dispatch_Put` for the write
//! side -- and each derived segment's `Kind` is written by its constructor.
//!
//! The closure is 16 translation units, and `int.cpp` is one of them: it
//! defines `Int::Error` (and `Carry`, `Borrow`, `Remainder`) for the `bignum`
//! instantiation, which only parses after `tools/fix_template_specialization.py`
//! adds the `template<>` prefix the shipped file leaves off.
//!
//! Note `Line_Count` and `Size` are declared in `ini.h` but defined nowhere in
//! the shipped source, so no translation of them exists to lose.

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
    // `INIClass()` is the default constructor, and the class has no explicit
    // one in the shipped source, so cpp2rust emits no `construct` for it. Its
    // default has to build the section list the way `GenericList()` does.
    impl Default for INIClass {
        fn default() -> Self {
            // Both members are zeroed first, then the section list is linked
            // in place: `GenericList()` is a constructor that links its
            // sentinels, and a `Default` that linked a local would return
            // links into a dead stack frame.
            let mut v: Self = unsafe { std::mem::zeroed() };
            unsafe {
                List_INIClass_INISection_::construct_list(&raw mut v.SectionList);
            }
            v
        }
    }

    use crate::postfix::*;
    use cnc_support::libcshim::*;
    include!("generated.rs");

    // The `fixed` half of the closure: `Get_Fixed` / `Put_Fixed` compare fixed
    // values, and cpp2rust dropped the runtime traits that carried
    // `operator<` / `operator==` for the type. Re-add them in terms of the same
    // 32-bit `Raw` field the original operators compared, exactly as
    // `cnc_fixed` does for its own closure.
    impl std::clone::Clone for fixed {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for fixed {}

    impl std::cmp::PartialEq for fixed {
        fn eq(&self, other: &Self) -> bool {
            unsafe { (*self).Data.Raw == (*other).Data.Raw }
        }
    }
    impl std::cmp::Eq for fixed {}

    impl std::cmp::PartialOrd for fixed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            unsafe { (*self).Data.Raw.partial_cmp(&(*other).Data.Raw) }
        }
    }
    impl std::cmp::Ord for fixed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            unsafe { (*self).Data.Raw.cmp(&(*other).Data.Raw) }
        }
    }
}

/// The maximum line length the reader accepts, and the reader's buffer size.
pub const MAX_LINE_LENGTH: usize = 128;

/// An INI database: a list of sections, each holding its own list of entries.
pub struct Ini {
    /// Boxed, because the section list links its own sentinels to each other:
    /// those links are addresses inside the object, and the object must not
    /// move after they are made.
    raw: Box<generated::INIClass>,
}

impl Ini {
    /// An empty database (`INIClass()`).
    ///
    /// The class's only state is its section list and index, and `GenericList`'s
    /// constructor links its two sentinels into a closed ring -- so the default
    /// is the constructor, not a zeroed struct.
    pub fn new() -> Self {
        let mut raw: Box<generated::INIClass> = Box::new(unsafe { std::mem::zeroed() });
        unsafe {
            generated::List_INIClass_INISection_::construct_list(&raw mut raw.SectionList);
        }
        Self { raw }
    }

    /// Erase the whole database, or one section, or one entry (`Clear`).
    pub fn clear(&mut self, section: Option<&str>, entry: Option<&str>) {
        unsafe {
            let sec = section.map(null_terminated).unwrap_or(std::ptr::null_mut());
            let ent = entry.map(null_terminated).unwrap_or(std::ptr::null_mut());
            generated::INIClass::Clear(&mut *self.raw, sec, ent);
        }
    }

    /// `Load`: build the database from a straw's bytes.
    ///
    /// # Safety
    /// `source` must outlive `self`, because the object stores nothing but the
    /// parsed result -- the call is safe once the straw has been read.
    pub fn load<S: AsStraw>(&mut self, source: &mut S) -> bool {
        let straw = source.straw_ptr();
        unsafe { generated::INIClass::Load(&mut *self.raw, straw) }
    }

    /// `Save`: write the database to a pipe. Returns the number of bytes written.
    pub fn save<P: AsPipe>(&mut self, dest: &mut P) -> i32 {
        let pipe = dest.pipe_ptr();
        unsafe { generated::INIClass::Save(&*self.raw, pipe) }
    }

    /// `Is_Loaded`: whether any section has been read.
    pub fn is_loaded(&self) -> bool {
        unsafe { generated::INIClass::Is_Loaded(&*self.raw) }
    }

    /// `Section_Count`.
    pub fn section_count(&self) -> i32 {
        unsafe { generated::INIClass::Section_Count(&*self.raw) }
    }

    /// `Entry_Count`.
    pub fn entry_count(&self, section: &str) -> i32 {
        self.entry_count_raw(section.as_bytes())
    }

    /// `Entry_Count` over raw bytes.
    pub fn entry_count_raw(&self, section: &[u8]) -> i32 {
        let sec = nul_terminated(section);
        unsafe { generated::INIClass::Entry_Count(&*self.raw, sec) }
    }

    /// `Get_Entry`: the entry at `index` in `section`.
    pub fn get_entry(&self, section: &str, index: i32) -> Option<String> {
        self.get_entry_bytes(section, index)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }

    /// `Get_Entry`, byte-exact.
    ///
    /// The entry names are whatever bytes the file held: the reader splits on
    /// `=` and trims whitespace, and nothing says the result is UTF-8. The
    /// lossy spelling above rewrites non-UTF-8 bytes as U+FFFD, which is fine
    /// for the game's own settings files and wrong for a byte-level
    /// comparison -- so the differential harness uses this one.
    pub fn get_entry_bytes(&self, section: &str, index: i32) -> Option<Vec<u8>> {
        self.get_entry_raw(section.as_bytes(), index)
    }

    /// `Get_Entry` over raw bytes, for names that are not valid UTF-8.
    pub fn get_entry_raw(&self, section: &[u8], index: i32) -> Option<Vec<u8>> {
        let sec = nul_terminated(section);
        unsafe {
            let ptr = generated::INIClass::Get_Entry(&*self.raw, sec, index);
            (!ptr.is_null()).then(|| read_c_bytes(ptr))
        }
    }

    /// `Section_Present`.
    pub fn section_present(&self, section: &str) -> bool {
        self.section_present_raw(section.as_bytes())
    }

    /// `Section_Present` over raw bytes.
    pub fn section_present_raw(&self, section: &[u8]) -> bool {
        let sec = nul_terminated(section);
        unsafe { generated::INIClass::Section_Present(&*self.raw, sec) }
    }

    /// `Is_Present`: whether the entry (or the whole section) exists.
    pub fn is_present(&self, section: &str, entry: Option<&str>) -> bool {
        let sec = null_terminated(section);
        let ent = entry.map(null_terminated).unwrap_or(std::ptr::null_mut());
        unsafe { generated::INIClass::Is_Present(&*self.raw, sec, ent) }
    }

    /// `Get_String`: the entry's value, or `defvalue` when it is absent.
    pub fn get_string(&self, section: &str, entry: &str, defvalue: &str, size: usize) -> String {
        String::from_utf8_lossy(&self.get_string_bytes(section, entry, defvalue, size)).into_owned()
    }

    /// `Get_String`, byte-exact: see `get_entry_bytes` for why this exists.
    pub fn get_string_bytes(
        &self,
        section: &str,
        entry: &str,
        defvalue: &str,
        size: usize,
    ) -> Vec<u8> {
        self.get_string_raw(
            section.as_bytes(),
            entry.as_bytes(),
            defvalue.as_bytes(),
            size,
        )
    }

    /// `Get_String` over raw bytes.
    pub fn get_string_raw(
        &self,
        section: &[u8],
        entry: &[u8],
        defvalue: &[u8],
        size: usize,
    ) -> Vec<u8> {
        let sec = nul_terminated(section);
        let ent = nul_terminated(entry);
        let def = nul_terminated(defvalue);
        let mut buffer = vec![0 as c_char; size.max(1) + 1];
        unsafe {
            let _ = generated::INIClass::Get_String(
                &*self.raw,
                sec,
                ent,
                def,
                buffer.as_mut_ptr(),
                size as i32,
            );
        }
        unsafe { read_c_bytes(buffer.as_ptr()) }
    }

    /// `Get_Int`.
    pub fn get_int(&self, section: &str, entry: &str, defvalue: i32) -> i32 {
        let (sec, ent) = pair(section, entry);
        unsafe { generated::INIClass::Get_Int(&*self.raw, sec, ent, defvalue) }
    }

    /// `Get_Hex`.
    pub fn get_hex(&self, section: &str, entry: &str, defvalue: i32) -> i32 {
        let (sec, ent) = pair(section, entry);
        unsafe { generated::INIClass::Get_Hex(&*self.raw, sec, ent, defvalue) }
    }

    /// `Get_Bool`.
    pub fn get_bool(&self, section: &str, entry: &str, defvalue: bool) -> bool {
        let (sec, ent) = pair(section, entry);
        unsafe { generated::INIClass::Get_Bool(&*self.raw, sec, ent, defvalue) }
    }

    /// `Put_String`.
    pub fn put_string(&mut self, section: &str, entry: &str, value: &str) -> bool {
        let sec = null_terminated(section);
        let ent = null_terminated(entry);
        let val = null_terminated(value);
        unsafe { generated::INIClass::Put_String(&mut *self.raw, sec, ent, val) }
    }

    /// `Put_Int`. `format` picks the original's ASCII/decimal/hex spellings.
    pub fn put_int(&mut self, section: &str, entry: &str, value: i32, format: i32) -> bool {
        let sec = null_terminated(section);
        let ent = null_terminated(entry);
        unsafe { generated::INIClass::Put_Int(&mut *self.raw, sec, ent, value, format) }
    }

    /// `Put_Hex`.
    pub fn put_hex(&mut self, section: &str, entry: &str, value: i32) -> bool {
        let sec = null_terminated(section);
        let ent = null_terminated(entry);
        unsafe { generated::INIClass::Put_Hex(&mut *self.raw, sec, ent, value) }
    }

    /// `Put_Bool`.
    pub fn put_bool(&mut self, section: &str, entry: &str, value: bool) -> bool {
        let sec = null_terminated(section);
        let ent = null_terminated(entry);
        unsafe { generated::INIClass::Put_Bool(&mut *self.raw, sec, ent, value) }
    }

    /// `Get_TextBlock`: a `@`-delimited block of lines, as one string.
    pub fn get_text_block(&self, section: &str, buffer: &mut [c_char]) -> i32 {
        let sec = null_terminated(section);
        unsafe {
            generated::INIClass::Get_TextBlock(
                &*self.raw,
                sec,
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        }
    }

    /// `Put_TextBlock`.
    pub fn put_text_block(&mut self, section: &str, text: &str) -> bool {
        let sec = null_terminated(section);
        unsafe { generated::INIClass::Put_TextBlock(&mut *self.raw, sec, null_terminated(text)) }
    }
}

impl Default for Ini {
    fn default() -> Self {
        Self::new()
    }
}

/// `Read_Line`: one line from the straw, whitespace-trimmed, as raw bytes.
///
/// The reader's own line splitter, exposed so a divergence in the parsed
/// database can be traced back to the line that produced it. `len` is the
/// reader's buffer size (`MAX_LINE_LENGTH`), and what comes back is whatever the
/// line held -- the splitter drops `\r` and stops at `\n`, and nothing says the
/// rest is UTF-8.
pub fn read_line<S: AsStraw>(source: &mut S, buffer: &mut [u8]) -> Option<(usize, bool)> {
    if buffer.is_empty() {
        return Some((0, false));
    }
    let straw = source.straw_ptr();
    let mut eof = false;
    unsafe {
        let n = generated::Read_Line_48(
            straw,
            buffer.as_mut_ptr().cast(),
            buffer.len() as i32,
            &mut eof,
        );
        if n < 0 {
            return None;
        }
        Some((n as usize, eof))
    }
}

/// Something that can stand in for the straw the reader pulls its bytes from.
///
/// # Safety
/// The pointer must name a live `Straw`-prefixed segment.
pub unsafe trait AsStraw {
    /// The base-prefix pointer to hand to `INIClass::Load`.
    fn straw_ptr(&mut self) -> *mut generated::Straw;
}

/// Something that can stand in for the pipe the writer pushes its bytes to.
///
/// # Safety
/// The pointer must name a live `Pipe`-prefixed segment.
pub unsafe trait AsPipe {
    /// The base-prefix pointer to hand to `INIClass::Save`.
    fn pipe_ptr(&mut self) -> *mut generated::Pipe;
}

// ---------------------------------------------------------------------------
// A source straw and a sink pipe.
//
// `INIClass` is a database, not a filter: it consumes the whole input before it
// can answer anything, and it produces the whole output in one go. Both chains
// therefore need an end this crate provides -- a `Source` straw that serves a
// fixed buffer, and a `Sink` pipe that stores what is pushed through it. Both
// are ordinary API, not migrated code.
// ---------------------------------------------------------------------------

/// The state a source straw serves from. Refcounted, because the segment
/// outlives any single borrow of the buffer.
struct SourceState {
    data: Box<[u8]>,
    offset: usize,
    requests: usize,
}

/// Dispatch target for `StrawKind::Source`.
///
/// # Safety
/// `p` must point at a live segment whose `Source` is a live `Rc<SourceState>`.
pub(crate) unsafe fn source_get(p: *mut generated::Straw, dest: *mut c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Source.is_null() || len <= 0 {
            return 0;
        }
        let state = &mut *(*p).Source.cast::<SourceState>();
        state.requests += 1;
        if state.offset >= state.data.len() {
            return 0;
        }
        let take = std::cmp::min(len as usize, state.data.len() - state.offset);
        std::ptr::copy_nonoverlapping(
            state.data.as_ptr().add(state.offset),
            dest.cast::<u8>(),
            take,
        );
        state.offset += take;
        take as i32
    }
}

/// A straw that serves a fixed buffer, then reports end-of-stream.
///
/// `#[repr(C)]` matters: the segment is handed to the chain as a `*mut Straw`
/// via a prefix cast, so `raw` must be the first field at a known offset.
#[repr(C)]
pub struct SourceStraw {
    pub(crate) raw: generated::Straw,
    state: std::rc::Rc<SourceState>,
}

impl SourceStraw {
    /// Serve `data` once, from the beginning.
    pub fn new(data: Vec<u8>) -> Self {
        let mut raw: generated::Straw = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SourceState {
            data: data.into(),
            offset: 0,
            requests: 0,
        });

        raw.Source = (std::rc::Rc::into_raw(state.clone()) as *mut SourceState).cast::<c_void>();
        raw.Kind = generated::StrawKind::Source;

        Self { raw, state }
    }

    /// Everything not yet served.
    pub fn remaining(&self) -> usize {
        self.state.data.len() - self.state.offset
    }

    /// How many times the chain has asked this source for data.
    pub fn requests(&self) -> usize {
        self.state.requests
    }

    /// Serve the next bytes directly (`Straw::Get` through the dispatch).
    pub fn get(&mut self, dest: &mut [u8]) -> i32 {
        unsafe {
            generated::straw_dispatch_Get(
                &mut self.raw as *mut generated::Straw,
                dest.as_mut_ptr().cast(),
                dest.len() as i32,
            )
        }
    }
}

unsafe impl AsStraw for SourceStraw {
    fn straw_ptr(&mut self) -> *mut generated::Straw {
        &mut self.raw as *mut generated::Straw
    }
}

impl Drop for SourceStraw {
    fn drop(&mut self) {
        if !self.raw.Source.is_null() {
            unsafe {
                std::rc::Rc::decrement_strong_count(self.raw.Source.cast::<SourceState>());
            }
            self.raw.Source = std::ptr::null_mut();
        }
    }
}

/// The state a sink pipe fills. Refcounted, like the source's.
struct SinkState {
    data: Box<[u8]>,
    offset: usize,
    pushed: usize,
}

/// Dispatch target for `PipeKind::Sink`.
///
/// # Safety
/// `p` must point at a live segment whose `Sink` is a live `Rc<SinkState>`.
pub(crate) unsafe fn sink_put(p: *mut generated::Pipe, source: *const c_void, len: i32) -> i32 {
    unsafe {
        if (*p).Sink.is_null() || len <= 0 {
            return 0;
        }
        let state = &mut *(*p).Sink.cast::<SinkState>();
        state.pushed += len as usize;
        let space = state.data.len() - state.offset;
        if space == 0 {
            return 0;
        }
        let take = std::cmp::min(len as usize, space);
        std::ptr::copy_nonoverlapping(
            source.cast::<u8>(),
            state.data.as_mut_ptr().add(state.offset),
            take,
        );
        state.offset += take;
        take as i32
    }
}

/// A pipe that stores what is pushed through it.
#[repr(C)]
pub struct SinkPipe {
    pub(crate) raw: generated::Pipe,
    state: std::rc::Rc<SinkState>,
}

impl SinkPipe {
    /// Store up to `capacity` bytes.
    pub fn new(capacity: usize) -> Self {
        let mut raw: generated::Pipe = unsafe { std::mem::zeroed() };
        let state = std::rc::Rc::new(SinkState {
            data: vec![0_u8; capacity].into(),
            offset: 0,
            pushed: 0,
        });

        raw.Sink = (std::rc::Rc::into_raw(state.clone()) as *mut SinkState).cast::<c_void>();
        raw.Kind = generated::PipeKind::Sink;

        Self { raw, state }
    }

    /// Everything stored so far.
    pub fn stored(&self) -> &[u8] {
        &self.state.data[..self.state.offset]
    }

    /// Everything pushed through, including what would not fit.
    pub fn pushed(&self) -> usize {
        self.state.pushed
    }

    /// Push bytes in directly (`Pipe::Put` through the dispatch).
    pub fn put(&mut self, source: &[u8]) -> i32 {
        unsafe {
            generated::pipe_dispatch_Put(
                self.pipe_ptr(),
                source.as_ptr().cast(),
                source.len() as i32,
            )
        }
    }
}

unsafe impl AsPipe for SinkPipe {
    fn pipe_ptr(&mut self) -> *mut generated::Pipe {
        &mut self.raw as *mut generated::Pipe
    }
}

impl Drop for SinkPipe {
    fn drop(&mut self) {
        if !self.raw.Sink.is_null() {
            unsafe {
                std::rc::Rc::decrement_strong_count(self.raw.Sink.cast::<SinkState>());
            }
            self.raw.Sink = std::ptr::null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// Shared helpers.
// ---------------------------------------------------------------------------

fn nul_terminated(bytes: &[u8]) -> *mut c_char {
    let mut owned = bytes.to_vec();
    owned.push(0);
    let ptr = owned.as_mut_ptr().cast::<c_char>();
    std::mem::forget(owned);
    ptr
}

fn null_terminated(text: &str) -> *mut c_char {
    // The original hands its section/entry strings to `strlen`, and the crate's
    // strings are Rust's, so a NUL-terminated copy is what crosses.
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    let ptr = bytes.as_mut_ptr().cast::<c_char>();
    std::mem::forget(bytes);
    ptr
}

fn pair(section: &str, entry: &str) -> (*mut c_char, *mut c_char) {
    (null_terminated(section), null_terminated(entry))
}

/// The NUL-terminated bytes at `ptr`, as they are.
unsafe fn read_c_bytes(ptr: *const c_char) -> Vec<u8> {
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        std::slice::from_raw_parts(ptr.cast::<u8>(), len).to_vec()
    }
}

/// A C string borrowed from the caller, or null.
fn borrowed(text: *const c_char) -> Option<&'static str> {
    if text.is_null() {
        return None;
    }
    unsafe {
        let mut len = 0usize;
        while *text.add(len) != 0 {
            len += 1;
        }
        Some(std::str::from_utf8_unchecked(std::slice::from_raw_parts(
            text.cast::<u8>(),
            len,
        )))
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
//
// The harness compares the original `INIClass` against this crate over the
// same bytes, so every entry point it needs is exported here: the database
// itself, the source straw and the sink pipe it reads and writes through, and
// each reader in the exact shape the original has it -- including `Get_String`'s
// caller-supplied buffer, because truncation against that buffer is part of the
// behaviour being compared.
// ---------------------------------------------------------------------------

/// An opaque handle to an INI database, for the C++ side.
#[repr(C)]
pub struct IniHandle {
    ini: Ini,
}

/// # Safety
/// `section`, `entry` and `defvalue` must be valid C strings or null.
unsafe fn read_int(ini: &Ini, s: *const c_char, e: *const c_char, defvalue: i32) -> i32 {
    match (borrowed(s), borrowed(e)) {
        (Some(section), Some(entry)) => ini.get_int(section, entry, defvalue),
        _ => defvalue,
    }
}

/// # Safety
/// `handle` must come from `cnc_ini_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_create() -> *mut IniHandle {
    Box::into_raw(Box::new(IniHandle { ini: Ini::new() }))
}

/// # Safety
/// `handle` must come from `cnc_ini_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_destroy(handle: *mut IniHandle) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `INIClass::Load`. The `source` is a straw segment this crate created.
///
/// # Safety
/// `handle` must be a live database and `source` a live `SourceStraw`'s base
/// prefix.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_load(handle: *mut IniHandle, source: *mut c_void) -> i32 {
    let Some(h) = handle.as_mut() else { return 0 };
    if source.is_null() {
        return 0;
    }
    let straw = source.cast::<generated::Straw>();
    i32::from(unsafe { generated::INIClass::Load(&mut *h.ini.raw, straw) })
}

/// `INIClass::Save`.
///
/// # Safety
/// `handle` must be a live database and `sink` a live `SinkPipe`'s base prefix.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_save(handle: *mut IniHandle, sink: *mut c_void) -> i32 {
    let Some(h) = handle.as_mut() else { return 0 };
    if sink.is_null() {
        return 0;
    }
    let pipe = sink.cast::<generated::Pipe>();
    unsafe { generated::INIClass::Save(&*h.ini.raw, pipe) }
}

/// `INIClass::Is_Loaded`.
///
/// # Safety
/// `handle` must be a live database, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_is_loaded(handle: *const IniHandle) -> i32 {
    match handle.as_ref() {
        Some(h) => i32::from(h.ini.is_loaded()),
        None => 0,
    }
}

/// `INIClass::Section_Count`.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_section_count(handle: *const IniHandle) -> i32 {
    match handle.as_ref() {
        Some(h) => h.ini.section_count(),
        None => 0,
    }
}

/// `INIClass::Entry_Count`; -1 when the section is absent, as the original does.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_entry_count(
    handle: *const IniHandle,
    section: *const c_char,
) -> i32 {
    match (handle.as_ref(), borrowed(section)) {
        (Some(h), Some(section)) => h.ini.entry_count(section),
        _ => -1,
    }
}

/// `INIClass::Get_Int`.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_get_int(
    handle: *const IniHandle,
    section: *const c_char,
    entry: *const c_char,
    defvalue: i32,
) -> i32 {
    let Some(h) = handle.as_ref() else {
        return defvalue;
    };
    unsafe { read_int(&h.ini, section, entry, defvalue) }
}

/// `INIClass::Get_Entry`: the entry at `index` in `section`, or null.
///
/// The differential harness walks both sides' entry lists side by side, so a
/// count difference can be read as a list difference.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_get_entry(
    handle: *const IniHandle,
    section: *const c_char,
    index: i32,
) -> *const c_char {
    let (Some(h), Some(section)) = (handle.as_ref(), borrowed(section)) else {
        return std::ptr::null();
    };
    let ptr =
        unsafe { generated::INIClass::Get_Entry(&*h.ini.raw, section.as_ptr().cast(), index) };
    ptr as *const c_char
}

/// `INIClass::Get_Hex`.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_get_hex(
    handle: *const IniHandle,
    section: *const c_char,
    entry: *const c_char,
    defvalue: i32,
) -> i32 {
    let (Some(h), Some(section), Some(entry)) =
        (handle.as_ref(), borrowed(section), borrowed(entry))
    else {
        return defvalue;
    };
    h.ini.get_hex(section, entry, defvalue)
}

/// `INIClass::Get_String`, into the caller's buffer exactly as the original
/// spells it: the value, truncated to `size - 1` characters and always
/// NUL-terminated.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_get_string(
    handle: *const IniHandle,
    section: *const c_char,
    entry: *const c_char,
    defvalue: *const c_char,
    buffer: *mut c_char,
    size: i32,
) -> i32 {
    let (Some(h), Some(section), Some(entry), Some(defvalue)) = (
        handle.as_ref(),
        borrowed(section),
        borrowed(entry),
        borrowed(defvalue),
    ) else {
        return 0;
    };
    if buffer.is_null() || size <= 0 {
        return 0;
    }
    // The generated method writes into the caller's buffer exactly as the
    // original does (`strncpy`-style, at most `size - 1` bytes plus a
    // terminator), and its return value is the length. The bytes are handed
    // back untouched: the INI reader is byte-oriented -- values on the wire
    // are not UTF-8, and any lossy conversion would silently rewrite them.
    unsafe {
        generated::INIClass::Get_String(
            &*h.ini.raw,
            section.as_ptr().cast::<c_char>(),
            entry.as_ptr().cast::<c_char>(),
            defvalue.as_ptr().cast::<c_char>(),
            buffer,
            size,
        )
    }
}

/// `INIClass::Get_Bool`.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_get_bool(
    handle: *const IniHandle,
    section: *const c_char,
    entry: *const c_char,
    defvalue: i32,
) -> i32 {
    let (Some(h), Some(section), Some(entry)) =
        (handle.as_ref(), borrowed(section), borrowed(entry))
    else {
        return defvalue;
    };
    i32::from(h.ini.get_bool(section, entry, defvalue != 0))
}

/// A source straw as an opaque handle.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_source_create(
    data: *const c_void,
    length: i32,
) -> *mut SourceStraw {
    let bytes = if data.is_null() || length <= 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length as usize).to_vec() }
    };
    Box::into_raw(Box::new(SourceStraw::new(bytes)))
}

/// # Safety
/// `handle` must come from `cnc_ini_source_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_source_destroy(handle: *mut SourceStraw) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// A sink pipe as an opaque handle.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_sink_create(capacity: i32) -> *mut SinkPipe {
    Box::into_raw(Box::new(SinkPipe::new(capacity.max(0) as usize)))
}

/// # Safety
/// `handle` must come from `cnc_ini_sink_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_ini_sink_destroy(handle: *mut SinkPipe) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// How many bytes the sink has stored.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_sink_stored(handle: *const SinkPipe) -> i32 {
    match handle.as_ref() {
        Some(s) => s.stored().len() as i32,
        None => 0,
    }
}

/// Copy the stored bytes out.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_ini_sink_copy(
    handle: *const SinkPipe,
    dest: *mut c_void,
    capacity: i32,
) -> i32 {
    let Some(s) = handle.as_ref() else { return 0 };
    if dest.is_null() || capacity <= 0 {
        return 0;
    }
    let stored = s.stored();
    let take = std::cmp::min(capacity as usize, stored.len());
    unsafe { std::ptr::copy_nonoverlapping(stored.as_ptr(), dest.cast::<u8>(), take) };
    take as i32
}
