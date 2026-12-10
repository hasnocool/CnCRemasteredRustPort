//! `FieldClass` from `TIBERIANDAWN/FIELD.CPP` / `FIELD.H`.
//!
//! One typed field of the network packet wire: a four-character id, a
//! data-type tag, a size, and the value itself -- plus the two conversions the
//! packet format is serialised with (`Host_To_Net`, `FIELD.CPP:129-164`,
//! going out; `Net_To_Host`, `FIELD.CPP:175-213`, coming in). The header the
//! ids, the tags and the sizes are converted too (`FIELD.CPP:162-163` and
//! `181-183`), because those are part of the wire record, and they are
//! `unsigned short` (`FIELD.H:76-77`), so the Win32 `long` the data half
//! carries for `TYPE_LONG` (`FIELD.CPP:78-86`) is pinned to 32 bits -- the
//! wire format carries four bytes.
//!
//! The wire constants are the shipped header's: `FIELD_HEADER_SIZE`
//! (`FIELD.H:40`), and the eight `TYPE_*` tags (`FIELD.H:42-49`), with
//! `TYPE_CHUNK` valued 20. The value block is the `new char[Size]` each typed
//! constructor allocates (`FIELD.CPP:43` and friends), so `Drop` frees it with
//! the length its `new[]` made.
//!
//! The closure is one translation unit. `tools/prepare_field_td.py` asserts
//! the TD provenance (the TD-only `#pragma warning(disable:4996)`, the header
//! size, the tags), routes the byte-order dependency at `<arpa/inet.h>`, and
//! pins the width.
//!
//! This is the Tiberian Dawn half of the pair; the Red Alert copy of the same
//! class lives in `cnc_field`. The TD `PacketClass` that walks the list these
//! fields make is migrated in `cnc_packet_td`.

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

/// The wire header's size in bytes: everything but the data pointer and the
/// list link (`sizeof(FieldClass) - sizeof(void *) * 2`).
pub const HEADER_SIZE: usize = 8;

/// A field's data type, as the wire carries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum DataType {
    Char = 1,
    UnsignedChar = 2,
    Short = 3,
    UnsignedShort = 4,
    Long = 5,
    UnsignedLong = 6,
    String = 7,
    Chunk = 20,
}

impl DataType {
    /// The tag as the wire carries it.
    pub fn tag(self) -> u16 {
        self as u16
    }

    /// The tag as the wire carries it, in its stored form.
    pub fn from_tag(tag: u16) -> Option<Self> {
        match tag {
            1 => Some(DataType::Char),
            2 => Some(DataType::UnsignedChar),
            3 => Some(DataType::Short),
            4 => Some(DataType::UnsignedShort),
            5 => Some(DataType::Long),
            6 => Some(DataType::UnsignedLong),
            7 => Some(DataType::String),
            20 => Some(DataType::Chunk),
            _ => None,
        }
    }
}

/// One typed field.
///
/// `Host_To_Net` and `Net_To_Host` convert the whole wire record in place,
/// including the type tag and the size, so a field that is mid-flight reads
/// back in byte-swapped form. The wrapper tracks which way the record is
/// currently oriented and reports the *host* view either way.
pub struct Field {
    raw: generated::FieldClass,
    wire_order: bool,
}

impl Field {
    /// An empty field: the original's default constructor.
    pub fn new() -> Self {
        let raw = unsafe { std::mem::zeroed() };
        Self {
            raw,
            wire_order: false,
        }
    }

    /// `FieldClass(id, char)`.
    pub fn i8(id: &[u8; 4], data: i8) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FieldClass::new_i8(&mut raw, id.as_ptr().cast(), data);
        }
        Self {
            raw,
            wire_order: false,
        }
    }

    /// `FieldClass(id, unsigned char)`.
    pub fn u8(id: &[u8; 4], data: u8) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FieldClass::new_u8(&mut raw, id.as_ptr().cast(), data);
        }
        Self {
            raw,
            wire_order: false,
        }
    }

    /// `FieldClass(id, short)`.
    pub fn i16(id: &[u8; 4], data: i16) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FieldClass::new_i16(&mut raw, id.as_ptr().cast(), data);
        }
        Self {
            raw,
            wire_order: false,
        }
    }

    /// `FieldClass(id, unsigned short)`.
    pub fn u16(id: &[u8; 4], data: u16) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FieldClass::new_u16(&mut raw, id.as_ptr().cast(), data);
        }
        Self {
            raw,
            wire_order: false,
        }
    }

    /// `FieldClass(id, long)`: Win32 `long` is 32 bits, so the value is pinned.
    pub fn i32(id: &[u8; 4], data: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FieldClass::new_i32(&mut raw, id.as_ptr().cast(), data);
        }
        Self {
            raw,
            wire_order: false,
        }
    }

    /// `FieldClass(id, unsigned long)`.
    pub fn u32(id: &[u8; 4], data: u32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::FieldClass::new_u32(&mut raw, id.as_ptr().cast(), data);
        }
        Self {
            raw,
            wire_order: false,
        }
    }

    /// The field's id (four characters; not null-terminated by contract).
    pub fn id(&self) -> [c_char; 4] {
        unsafe {
            generated::FieldClass::id(&self.raw)
                .cast::<[c_char; 4]>()
                .read()
        }
    }

    /// The data type tag, in the host's byte order.
    pub fn data_type(&self) -> u16 {
        let tag = unsafe { generated::FieldClass::data_type(&self.raw) };
        if self.wire_order {
            tag.swap_bytes()
        } else {
            tag
        }
    }

    /// The data size, in bytes, in the host's byte order.
    pub fn size(&self) -> u16 {
        let size = unsafe { generated::FieldClass::size(&self.raw) };
        if self.wire_order {
            size.swap_bytes()
        } else {
            size
        }
    }

    /// The data bytes, as the field carries them: `size` of them, which is a
    /// host-order length even while the record itself is in wire order.
    pub fn data(&self) -> &[u8] {
        let ptr = unsafe { generated::FieldClass::data(&self.raw) };
        unsafe {
            if ptr.is_null() || self.size() == 0 {
                &[]
            } else {
                std::slice::from_raw_parts(ptr.cast::<u8>(), self.size() as usize)
            }
        }
    }

    /// The raw wire record: the eight header bytes, in whatever order the
    /// record is currently oriented, plus the value bytes untouched (they are
    /// converted by the same two methods, in the same place).
    pub fn raw_wire(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_SIZE + self.size() as usize);
        unsafe {
            let base = &self.raw as *const generated::FieldClass as *const u8;
            out.extend_from_slice(std::slice::from_raw_parts(base, 8));
        }
        out.extend_from_slice(self.data());
        out
    }

    /// `Host_To_Net`: convert the field to wire (big-endian) order in place.
    pub fn host_to_net(&mut self) {
        unsafe { generated::FieldClass::Host_To_Net(&mut self.raw) }
        self.wire_order = true;
    }

    /// `Net_To_Host`: convert the field back from wire order, in place.
    pub fn net_to_host(&mut self) {
        unsafe { generated::FieldClass::Net_To_Host(&mut self.raw) }
        self.wire_order = false;
    }

    /// The host-order field image: the eight header bytes plus the value. This
    /// is what a caller builds before handing it to `host_to_net`, and what it
    /// gets back after `net_to_host` -- the two are equal, which is the round
    /// trip the packet format depends on.
    pub fn wire(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_SIZE + self.size() as usize);
        out.extend_from_slice(&self.id_bytes());
        out.extend_from_slice(&self.data_type().to_ne_bytes());
        out.extend_from_slice(&self.size().to_ne_bytes());
        out.extend_from_slice(self.data());
        out
    }

    /// The id as plain bytes (four of them, not null-terminated by contract).
    pub fn id_bytes(&self) -> [u8; 4] {
        self.id().map(|c| c as u8)
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        // The C++ destructor frees the value the constructor allocated; the
        // translation keeps the allocation, so it is released here.
        unsafe {
            generated::FieldClass::destroy_shim(&mut self.raw);
        }
    }
}

/// Byte-swap a `u16`, the way `htons` does on a little-endian host.
///
/// The original reaches this through the byte-order helpers the win32shim's
/// `<arpa/inet.h>` provides; the crate exposes it because a wire-format test
/// needs to say what it expects.
pub fn swap_u16(value: u16) -> u16 {
    value.swap_bytes()
}

/// Byte-swap a `u32`, the way `htonl` does on a little-endian host.
pub fn swap_u32(value: u32) -> u32 {
    value.swap_bytes()
}

/// Round-trip a field through the wire: convert out, convert back.
///
/// This is the property the packet format depends on -- the same helper is what
/// the differential harness compares against the original C++.
pub fn round_trip(field: &mut Field) {
    field.host_to_net();
    field.net_to_host();
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
// ---------------------------------------------------------------------------

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_create_i8(id: *const u8, data: i8) -> *mut Field {
    let id: [u8; 4] = std::slice::from_raw_parts(id, 4)
        .try_into()
        .unwrap_or([0; 4]);
    Box::into_raw(Box::new(Field::i8(&id, data)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_create_u8(id: *const u8, data: u8) -> *mut Field {
    let id: [u8; 4] = std::slice::from_raw_parts(id, 4)
        .try_into()
        .unwrap_or([0; 4]);
    Box::into_raw(Box::new(Field::u8(&id, data)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_create_i16(id: *const u8, data: i16) -> *mut Field {
    let id: [u8; 4] = std::slice::from_raw_parts(id, 4)
        .try_into()
        .unwrap_or([0; 4]);
    Box::into_raw(Box::new(Field::i16(&id, data)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_create_u16(id: *const u8, data: u16) -> *mut Field {
    let id: [u8; 4] = std::slice::from_raw_parts(id, 4)
        .try_into()
        .unwrap_or([0; 4]);
    Box::into_raw(Box::new(Field::u16(&id, data)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_create_i32(id: *const u8, data: i32) -> *mut Field {
    let id: [u8; 4] = std::slice::from_raw_parts(id, 4)
        .try_into()
        .unwrap_or([0; 4]);
    Box::into_raw(Box::new(Field::i32(&id, data)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_create_u32(id: *const u8, data: u32) -> *mut Field {
    let id: [u8; 4] = std::slice::from_raw_parts(id, 4)
        .try_into()
        .unwrap_or([0; 4]);
    Box::into_raw(Box::new(Field::u32(&id, data)))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_destroy(handle: *mut Field) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_host_to_net(handle: *mut Field) {
    if let Some(f) = handle.as_mut() {
        f.host_to_net();
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_field_td_net_to_host(handle: *mut Field) {
    if let Some(f) = handle.as_mut() {
        f.net_to_host();
    }
}

/// The host-order wire record: the eight header bytes plus the value. The
/// pointer-shaped fields are excluded, which is what the wire is.
///
/// # Safety
/// `handle` must be a live field and `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_field_td_wire(
    handle: *const Field,
    out: *mut u8,
    capacity: i32,
) -> i32 {
    match handle.as_ref() {
        Some(f) => {
            let wire = f.wire();
            let take = std::cmp::min(capacity.max(0) as usize, wire.len());
            std::ptr::copy_nonoverlapping(wire.as_ptr(), out, take);
            take as i32
        }
        None => 0,
    }
}

/// `FieldClass::Size`, in the host's byte order.
///
/// # Safety
/// `handle` must be a live field, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_field_td_size(handle: *const Field) -> i32 {
    handle.as_ref().map_or(0, |f| f.size() as i32)
}

/// `FieldClass::DataType`, in the host's byte order.
///
/// # Safety
/// `handle` must be a live field, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_field_td_data_type(handle: *const Field) -> i32 {
    handle.as_ref().map_or(0, |f| f.data_type() as i32)
}

/// The wire record in whatever order the field is currently oriented: the eight
/// header bytes as they stand, plus the value. This is what crosses the wire,
/// and it is what a differential comparison against the original C++ needs.
///
/// # Safety
/// `handle` must be a live field and `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_field_td_wire_raw(
    handle: *const Field,
    out: *mut u8,
    capacity: i32,
) -> i32 {
    match handle.as_ref() {
        Some(f) => {
            let wire = f.raw_wire();
            let take = std::cmp::min(capacity.max(0) as usize, wire.len());
            std::ptr::copy_nonoverlapping(wire.as_ptr(), out, take);
            take as i32
        }
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The eight header bytes are the id, the type tag and the size, in that
    /// order, and the wire record is those plus the value.
    #[test]
    fn the_wire_record_is_header_then_value() {
        let f = Field::i16(b"abcd", 0x1234);
        assert_eq!(
            f.id(),
            [
                b'a' as c_char,
                b'b' as c_char,
                b'c' as c_char,
                b'd' as c_char
            ]
        );
        assert_eq!(f.data_type(), DataType::Short.tag());
        assert_eq!(f.size(), 2);
        let mut wire = f.wire();
        assert_eq!(wire.len(), HEADER_SIZE + 2);
        assert_eq!(&wire[..4], b"abcd");
        assert_eq!(&wire[8..], &0x1234_i16.to_ne_bytes()[..]);
        wire[8..].copy_from_slice(&0x3412_i16.to_ne_bytes()[..]);
        assert_eq!(wire.len(), 10);
    }

    /// A short goes to the wire big-endian and comes back the same, which is
    /// the round trip the packet format depends on. The type tag and the size
    /// ride along in the header, so they are converted too -- which is why the
    /// wrapper reports the host view of both either way.
    #[test]
    fn a_short_round_trips_through_the_wire() {
        let mut f = Field::i16(b"siz1", 0x1234);
        let before = f.wire();
        f.host_to_net();
        assert_eq!(f.size(), 2);
        assert_eq!(f.data_type(), DataType::Short.tag());
        assert_eq!(f.data(), &0x1234_u16.to_be_bytes()[..]);
        // The raw record, in wire order, is the host one byte-swapped.
        let mut wire = before.clone();
        wire[4..6].reverse();
        wire[6..8].reverse();
        wire[8..].reverse();
        assert_eq!(f.raw_wire(), wire);
        f.net_to_host();
        assert_eq!(f.wire(), before);
    }

    /// A `long` is four bytes on the wire, because Win32 `long` is 32 bits.
    /// `tools/prepare_field.py` pins it, and the size the field records is the
    /// reason: an unpinned field would be eight bytes wide and the packet
    /// format is four.
    #[test]
    fn a_long_is_four_wire_bytes() {
        let mut f = Field::i32(b"lng1", 0x0102_0304);
        assert_eq!(f.size(), 4);
        let before = f.wire();
        f.host_to_net();
        assert_eq!(f.size(), 4);
        assert_eq!(f.data(), &0x0102_0304_u32.to_be_bytes()[..]);
        f.net_to_host();
        assert_eq!(f.wire(), before);
    }

    /// A one-byte field is byte-order neutral: `Host_To_Net` skips the value's
    /// conversion for the character types, but still converts the header.
    #[test]
    fn a_byte_field_only_converts_its_header() {
        let mut f = Field::u8(b"byt1", 0x7f);
        let before = f.wire();
        f.host_to_net();
        assert_eq!(f.data(), &[0x7f]);
        assert_eq!(f.data_type(), DataType::UnsignedChar.tag());
        // The header is swapped, so the raw record differs in the tag and size
        // only.
        assert_eq!(&f.raw_wire()[..4], &before[..4]);
        assert_eq!(f.raw_wire()[8], before[8]);
        f.net_to_host();
        assert_eq!(f.wire(), before);
    }

    /// An empty field converts nothing and crashes on nothing: the default
    /// constructor leaves no data and no link, and the conversions no-op.
    #[test]
    fn an_empty_field_converts_to_itself() {
        let mut f = Field::new();
        round_trip(&mut f);
        assert_eq!(f.size(), 0);
        assert!(f.data().is_empty());
    }

    /// The tags the wire carries, and the ones it does not.
    #[test]
    fn the_tags_the_wire_carries() {
        assert_eq!(DataType::from_tag(1), Some(DataType::Char));
        assert_eq!(DataType::from_tag(6), Some(DataType::UnsignedLong));
        assert_eq!(DataType::from_tag(20), Some(DataType::Chunk));
        assert_eq!(DataType::from_tag(0), None);
        assert_eq!(DataType::from_tag(255), None);
    }
}
