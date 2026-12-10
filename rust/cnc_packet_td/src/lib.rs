//! `PacketClass` from `TIBERIANDAWN/PACKET.CPP` / `PACKET.H` — the COMMS
//! packet, the live half of the pair (the Red Alert copy compiles itself out
//! with `#if (0)`; this is the copy the comms API actually runs).
//!
//! A packet is a linked list of `FieldClass` entries with a four-byte header
//! (a big-endian size and id — read at `PACKET.CPP:103-108`, written at
//! `202-205`), and it has two directions:
//!
//! * `Create_Comms_Packet` (`PACKET.CPP:173-250`) walks the list and **writes**
//!   the linear form — header, then per field the eight-byte wire record (the
//!   `FIELD_HEADER_SIZE` image, `221`), the value (`227`), and the
//!   dword-alignment padding the format asks for (`233-241`), converting each
//!   field to network order on the way through and back again afterwards;
//! * `PacketClass(char *curbuf)` (`PACKET.CPP:97-160`) **parses** that linear
//!   form back into the list, reading the header, then each field's record
//!   (`127`), value (`136`) and pad (`142-143`).
//!
//! Together they are the round trip the comms API depends on, and both halves
//! are here: what the wrapper writes, the wrapper can read back.
//!
//! The field list it walks is `cnc_field_td`'s struct; the packet reaches the
//! fields through the friendship `FIELD.H:56` spells, which
//! `tools/prepare_packet_td.py` publishes (access is not layout, and nothing
//! on the wire changes). The class has no inheritance and no virtuals; the
//! only platform dependency it has is the byte-order convention its wire
//! format is spelled with, which is routed at `<arpa/inet.h>` the same way the
//! field crate does.
//!
//! The field's value block is a `new char[Size]` allocation with one-byte
//! alignment, so every typed read and write of it — and of the wire buffer the
//! caller owns — goes through `read_unaligned`/`write_unaligned`
//! (`tools/patch_packet_td_output.py`).

use cnc_support::libcshim::cnc_free;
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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

/// The wire record's header size: everything but the data pointer and the list
/// link (`sizeof(FieldClass) - sizeof(void *) * 2`). Re-exported from the field
/// crate that carries the same struct, because both halves have to agree on it.
pub use cnc_field_td::HEADER_SIZE as FIELD_HEADER_SIZE;

/// One embedded field of a packet, in the packet's own translation.
///
/// The C++ object owns the value block its constructor allocated, and the
/// packet owns the field — so moving a `Field` into a packet hands that
/// ownership over, and dropping the packet reclaims both.
#[repr(C)]
pub struct Field {
    raw: generated::FieldClass,
}

impl Field {
    /// `FieldClass(id, char)`.
    pub fn i8(id: [u8; 4], data: i8) -> Self {
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_1(raw, id, data) },
            data,
        )
    }

    /// `FieldClass(id, unsigned char)`.
    pub fn u8(id: [u8; 4], data: u8) -> Self {
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_2(raw, id, data) },
            data,
        )
    }

    /// `FieldClass(id, short)`.
    pub fn i16(id: [u8; 4], data: i16) -> Self {
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_3(raw, id, data) },
            data,
        )
    }

    /// `FieldClass(id, unsigned short)`.
    pub fn u16(id: [u8; 4], data: u16) -> Self {
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_4(raw, id, data) },
            data,
        )
    }

    /// `FieldClass(id, long)`: Win32 `long` is 32 bits, so the value is pinned.
    pub fn i32(id: [u8; 4], data: i32) -> Self {
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_5(raw, id, data) },
            data,
        )
    }

    /// `FieldClass(id, unsigned long)`.
    pub fn u32(id: [u8; 4], data: u32) -> Self {
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_6(raw, id, data) },
            data,
        )
    }

    /// `FieldClass(id, char *)`: a NUL-terminated string field.
    pub fn string(id: [u8; 4], data: &str) -> Self {
        let mut bytes = data.as_bytes().to_vec();
        bytes.push(0);
        Self::typed(
            id,
            |raw, id, data| unsafe { generated::FieldClass::construct_7(raw, id, data) },
            c_string(bytes),
        )
    }

    /// `FieldClass(id, void *, int)`: a chunk of `length` opaque bytes.
    pub fn chunk(id: [u8; 4], data: &[u8]) -> Self {
        // The C++ overload takes a raw pointer and a length, and stores the
        // bytes verbatim; the crate's own `c_string` helper is only a way to
        // hand the generated code a pointer that outlives the call.
        let bytes = data.to_vec();
        let len = bytes.len() as i32;
        let ptr = c_string(bytes);
        let unit = ();
        Self::typed(
            id,
            |raw, id, _| unsafe {
                generated::FieldClass::construct_8(raw, id, ptr as *mut c_void, len)
            },
            unit,
        )
    }

    fn typed<T>(
        id: [u8; 4],
        make: impl FnOnce(*mut generated::FieldClass, *mut c_char, T),
        data: T,
    ) -> Self {
        let mut raw: generated::FieldClass = unsafe { std::mem::zeroed() };
        let name = nul_terminated(&id);
        unsafe {
            make(&mut raw, name, data);
            // The constructor linked a value block it keeps; the name is a
            // short-lived buffer for the four id characters.
            cnc_free(name as *mut c_void);
        }
        Self { raw }
    }

    /// The field's id: four characters, not NUL-terminated by contract.
    pub fn id(&self) -> [u8; 4] {
        self.raw.ID.map(|c| c as u8)
    }

    /// The data type tag the record carries (`TYPE_CHAR`, `TYPE_CHUNK`, …).
    pub fn data_type(&self) -> u16 {
        self.raw.DataType
    }

    /// The size of the value, in bytes.
    pub fn size(&self) -> u16 {
        self.raw.Size
    }

    /// The value, as the field carries it.
    pub fn data(&self) -> &[u8] {
        if self.raw.Data.is_null() || self.raw.Size == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.raw.Data as *const u8, self.raw.Size as usize) }
    }

    /// The raw wire record: the eight header bytes, in whatever order the field
    /// is currently oriented.
    pub fn raw_wire(&self) -> Vec<u8> {
        let mut out = vec![0u8; FIELD_HEADER_SIZE + self.size() as usize];
        unsafe {
            let base = &self.raw as *const generated::FieldClass as *const u8;
            std::ptr::copy_nonoverlapping(base, out.as_mut_ptr(), FIELD_HEADER_SIZE);
        }
        out[FIELD_HEADER_SIZE..].copy_from_slice(self.data());
        out
    }

    /// `Host_To_Net`: convert the whole record to wire order in place.
    pub fn host_to_net(&mut self) {
        unsafe { generated::FieldClass::Host_To_Net(&mut self.raw) }
    }

    /// `Net_To_Host`: convert the record back, in place.
    pub fn net_to_host(&mut self) {
        unsafe { generated::FieldClass::Net_To_Host(&mut self.raw) }
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        // `~FieldClass` frees the value block the constructor allocated; the
        // allocation is `new char[Size]`, so it is reclaimed as a slice of that
        // length -- the same shape `delete[]` has.
        unsafe {
            if !self.raw.Data.is_null() {
                drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
                    self.raw.Data as *mut c_char,
                    self.raw.Size as usize,
                )));
                self.raw.Data = std::ptr::null_mut();
            }
        }
    }
}

/// A packet: its id and its field list.
///
/// The C++ object owns the fields in its list, so this one does too: the fields
/// moved in with `add_field` (or allocated by the typed `add_*` helpers) are
/// reclaimed when the packet is dropped, and `parse` hands the fields its
/// constructor built to the same list.
pub struct Packet {
    raw: generated::PacketClass,
    /// Every field the packet owns: the destructor's `delete` list, as Rust
    /// sees it. The C++ list links them through their own `Next`, which is why
    /// each one is a heap allocation the wrapper keeps a pointer to.
    owned: Vec<*mut generated::FieldClass>,
}

impl Packet {
    /// `PacketClass(short id = 0)`: an empty packet.
    pub fn new(id: i16) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::PacketClass::construct_1(&mut raw, id) };
        Self {
            raw,
            owned: Vec::new(),
        }
    }

    /// `PacketClass(char *curbuf)`: parse the linear wire form.
    ///
    /// The buffer is the packet the wire carries: a four-byte header (a
    /// big-endian size and id) and then the fields, each with its pad. A buffer
    /// that is too short parses to whatever is there, exactly as the original
    /// does -- the caller's size is what the header claims.
    pub fn parse(bytes: &[u8]) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        let buffer = nul_terminated(bytes);
        unsafe {
            generated::PacketClass::construct_2(&mut raw, buffer);
            cnc_free(buffer as *mut c_void);
        }
        // The constructor's fields are the ones it allocated and linked: the
        // wrapper takes ownership of the whole list so the destructor has
        // something to walk. They are heap allocations of the generated code's
        // own making, so `Drop` reclaims them through `Box::from_raw`.
        let mut owned = Vec::new();
        let mut current = raw.Head;
        while !current.is_null() {
            owned.push(current);
            current = unsafe { (*current).Next };
        }
        Self { raw, owned }
    }

    /// The packet's id.
    pub fn id(&self) -> i16 {
        self.raw.ID
    }

    /// The fields, in the order the list holds them.
    ///
    /// The shipped `Add_Field` *prepends* — it writes `field->Next = Head; Head
    /// = field` — so the list order is the reverse of the order the fields were
    /// added in, and that is the order the wire is written in. The class's own
    /// comment says it makes no difference which end a field goes on; the wire
    /// disagrees, and this API reports the order the round trip actually uses.
    pub fn fields(&self) -> Vec<&Field> {
        let mut out = Vec::new();
        let mut current = self.raw.Head;
        while !current.is_null() {
            out.push(unsafe { &*(current as *const Field) });
            current = unsafe { (*current).Next };
        }
        out
    }

    /// The fields this packet owns, in ownership order (newest last), so the
    /// destructor's walk has something to free.
    fn owned(&self) -> &[*mut generated::FieldClass] {
        &self.owned
    }

    /// `Add_Field(FieldClass *)`: add one field, taking ownership of it.
    pub fn add_field(&mut self, field: Field) -> &mut Self {
        // The list link is the field's own `Next`, which the C++ list surgery
        // writes through the struct -- so the field is unlinked from whatever
        // wrapper list it was in before (it is moved here, so there is none),
        // and the packet's `Head` is handed to it.
        // The object has to be a heap allocation whose address never moves,
        // because the C++ list surgery writes the field's own `Next` and the
        // packet's destructor walks those links. The pointer this hands back is
        // what the wrapper keeps, and it is what `Drop` frees -- through the
        // field's own destructor, which releases the value block.
        let ptr = Box::into_raw(Box::new(field)) as *mut generated::FieldClass;
        unsafe {
            generated::PacketClass::Add_Field_4(&mut self.raw, ptr);
        }
        self.owned.push(ptr);
        self
    }

    /// `Add_Field(id, char)` and its seven siblings: add one typed field.
    pub fn add_i8(&mut self, id: [u8; 4], data: i8) -> &mut Self {
        self.add_field(Field::i8(id, data))
    }
    /// `Add_Field(id, unsigned char)`.
    pub fn add_u8(&mut self, id: [u8; 4], data: u8) -> &mut Self {
        self.add_field(Field::u8(id, data))
    }
    /// `Add_Field(id, short)`.
    pub fn add_i16(&mut self, id: [u8; 4], data: i16) -> &mut Self {
        self.add_field(Field::i16(id, data))
    }
    /// `Add_Field(id, unsigned short)`.
    pub fn add_u16(&mut self, id: [u8; 4], data: u16) -> &mut Self {
        self.add_field(Field::u16(id, data))
    }
    /// `Add_Field(id, long)`.
    pub fn add_i32(&mut self, id: [u8; 4], data: i32) -> &mut Self {
        self.add_field(Field::i32(id, data))
    }
    /// `Add_Field(id, unsigned long)`.
    pub fn add_u32(&mut self, id: [u8; 4], data: u32) -> &mut Self {
        self.add_field(Field::u32(id, data))
    }
    /// `Add_Field(id, char *)`.
    pub fn add_string(&mut self, id: [u8; 4], data: &str) -> &mut Self {
        self.add_field(Field::string(id, data))
    }
    /// `Add_Field(id, void *, int)`.
    pub fn add_chunk(&mut self, id: [u8; 4], data: &[u8]) -> &mut Self {
        self.add_field(Field::chunk(id, data))
    }

    /// `Find_Field`: which field carries this id, if any.
    pub fn find(&self, id: [u8; 4]) -> Option<&Field> {
        let name = nul_terminated(&id);
        let found = unsafe {
            let ptr = generated::PacketClass::Find_Field(
                &self.raw as *const generated::PacketClass as *mut generated::PacketClass,
                name,
            );
            cnc_free(name as *mut c_void);
            ptr
        };
        if found.is_null() {
            return None;
        }
        // The pointer names one of the fields in this packet's list.
        self.fields()
            .into_iter()
            .find(|f| std::ptr::eq(*f as *const Field as *const generated::FieldClass, found))
    }

    /// The eight `Get_Field` overloads, as one accessor per data type. Each
    /// returns `None` when no field carries the id — the original's `false`,
    /// and the reason it leaves its output argument untouched.
    pub fn get_i8(&self, id: [u8; 4]) -> Option<i8> {
        let mut out = 0i8;
        self.get(id, &mut out, |this, id, out| unsafe {
            generated::PacketClass::Get_Field_14(this, id, out)
        })
    }

    /// `Get_Field(id, unsigned char &)`.
    pub fn get_u8(&self, id: [u8; 4]) -> Option<u8> {
        let mut out = 0u8;
        self.get(id, &mut out, |this, id, out| unsafe {
            generated::PacketClass::Get_Field_15(this, id, out)
        })
    }

    /// `Get_Field(id, short &)`.
    pub fn get_i16(&self, id: [u8; 4]) -> Option<i16> {
        let mut out = 0i16;
        self.get(id, &mut out, |this, id, out| unsafe {
            generated::PacketClass::Get_Field_16(this, id, out)
        })
    }

    /// `Get_Field(id, unsigned short &)`.
    pub fn get_u16(&self, id: [u8; 4]) -> Option<u16> {
        let mut out = 0u16;
        self.get(id, &mut out, |this, id, out| unsafe {
            generated::PacketClass::Get_Field_17(this, id, out)
        })
    }

    /// `Get_Field(id, long &)`.
    pub fn get_i32(&self, id: [u8; 4]) -> Option<i32> {
        let mut out = 0i32;
        self.get(id, &mut out, |this, id, out| unsafe {
            generated::PacketClass::Get_Field_18(this, id, out)
        })
    }

    /// `Get_Field(id, unsigned long &)`.
    pub fn get_u32(&self, id: [u8; 4]) -> Option<u32> {
        let mut out = 0u32;
        self.get(id, &mut out, |this, id, out| unsafe {
            generated::PacketClass::Get_Field_19(this, id, out)
        })
    }

    /// `Get_Field(id, char *&)`: a string field, copied out of its block.
    pub fn get_string(&self, id: [u8; 4]) -> Option<String> {
        let mut out = vec![0u8; 256];
        let mut len = out.len() as i32;
        let found = unsafe {
            let name = nul_terminated(&id);
            let ok = generated::PacketClass::Get_Field_21(
                &self.raw as *const generated::PacketClass as *mut generated::PacketClass,
                name,
                out.as_mut_ptr() as *mut c_void,
                &raw mut len,
            );
            cnc_free(name as *mut c_void);
            ok
        };
        if !found {
            return None;
        }
        let end = out.iter().position(|&b| b == 0).unwrap_or(out.len());
        Some(String::from_utf8_lossy(&out[..end]).into_owned())
    }

    /// `Get_Field(id, void *&, int &)`: a chunk field, copied out of its block,
    /// with the length the field really holds.
    pub fn get_chunk(&self, id: [u8; 4], out: &mut [u8]) -> Option<usize> {
        let mut len = out.len() as i32;
        let found = unsafe {
            let name = nul_terminated(&id);
            let ok = generated::PacketClass::Get_Field_21(
                &self.raw as *const generated::PacketClass as *mut generated::PacketClass,
                name,
                out.as_mut_ptr() as *mut c_void,
                &raw mut len,
            );
            cnc_free(name as *mut c_void);
            ok
        };
        found.then_some(len.max(0) as usize)
    }

    /// The shared shape of the typed getters: the generated call takes the
    /// packet, the field id and an output pointer, and reports whether the
    /// field was there.
    fn get<T: Copy>(
        &self,
        id: [u8; 4],
        out: &mut T,
        call: impl FnOnce(*mut generated::PacketClass, *mut c_char, *mut T) -> bool,
    ) -> Option<T> {
        unsafe {
            let name = nul_terminated(&id);
            let found = call(
                &self.raw as *const generated::PacketClass as *mut generated::PacketClass,
                name,
                out,
            );
            cnc_free(name as *mut c_void);
            if !found {
                return None;
            }
        }
        Some(unsafe { std::ptr::read(out as *const T) })
    }

    /// `Create_Comms_Packet`: the linear wire form, and its byte length.
    ///
    /// The buffer is `new char[size]` in the original, and the caller owns it;
    /// here it is handed back as a `Vec<u8>`, freed with the length it was
    /// allocated with.
    pub fn to_comms_packet(&self) -> Vec<u8> {
        let mut size = 0i32;
        unsafe {
            let ptr = generated::PacketClass::Create_Comms_Packet(
                &self.raw as *const generated::PacketClass as *mut generated::PacketClass,
                &raw mut size,
            );
            if ptr.is_null() {
                return Vec::new();
            }
            let bytes = std::slice::from_raw_parts(ptr as *const u8, size.max(0) as usize).to_vec();
            // The serialiser's buffer is `Vec::from_elem(_, size)` leaked, so the
            // allocation is reclaimed with exactly that shape.
            drop(Vec::from_raw_parts(
                ptr,
                size.max(0) as usize,
                size.max(0) as usize,
            ));
            bytes
        }
    }

    /// `Create_Comms_Packet`'s size, without building the buffer: the walk the
    /// serialiser does first (a four-byte header, then each field's record,
    /// value and pad).
    pub fn wire_size(&self) -> i32 {
        // The same walk `Create_Comms_Packet` does before it builds the buffer:
        // a four-byte header, then each field's record, value and pad, in list
        // order -- the pad is a function of the running size, so the order is
        // part of the answer.
        let mut size = 4i32;
        for field in self.fields() {
            size += FIELD_HEADER_SIZE as i32;
            size += field.size() as i32;
            size += (4 - (size & 3)) & 3;
        }
        size
    }
}

impl Drop for Packet {
    fn drop(&mut self) {
        // `~PacketClass` walks the field list and `delete`s every entry, and
        // `~FieldClass` releases the value block its constructor allocated. The
        // fields were moved into this wrapper's ownership when they were added
        // (or when the parse constructor built them), so both halves of that
        // pair happen here, and the list is torn down afterwards so nothing
        // walks a dangling chain.
        for ptr in self.owned() {
            unsafe { drop(Box::from_raw(*ptr as *mut Field)) };
        }
        self.owned.clear();
        self.raw.Head = std::ptr::null_mut();
        self.raw.Current = std::ptr::null_mut();
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// `id` must point at four readable bytes; the rest is this crate's business.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_create(id: i16) -> *mut Packet {
    Box::into_raw(Box::new(Packet::new(id)))
}

/// # Safety
/// `bytes` must be readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_parse(bytes: *const u8, len: i32) -> *mut Packet {
    let slice = std::slice::from_raw_parts(bytes, len.max(0) as usize);
    Box::into_raw(Box::new(Packet::parse(slice)))
}

/// # Safety
/// `handle` must come from one of the constructors, or be null.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_destroy(handle: *mut Packet) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// `PacketClass::ID`.
///
/// # Safety
/// `handle` must be a live packet, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_id(handle: *const Packet) -> i16 {
    handle.as_ref().map_or(0, |p| p.id())
}

/// The field count.
///
/// # Safety
/// `handle` must be a live packet, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_field_count(handle: *const Packet) -> i32 {
    handle.as_ref().map_or(0, |p| p.fields().len() as i32)
}

/// One field's id, at `index`.
///
/// # Safety
/// `handle` must be a live packet and `out` writable for four bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_field_id(
    handle: *const Packet,
    index: i32,
    out: *mut u8,
) -> i32 {
    let Some(p) = handle.as_ref() else { return 0 };
    let binding = p.fields();
    let Some(f) = binding.get(index as usize) else {
        return 0;
    };
    unsafe { std::ptr::copy_nonoverlapping(f.id().as_ptr(), out, 4) };
    1
}

/// One field's data tag and size, at `index`.
///
/// # Safety
/// `handle` must be a live packet, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_field_header(
    handle: *const Packet,
    index: i32,
    data_type: *mut u16,
    size: *mut u16,
) -> i32 {
    let Some(p) = handle.as_ref() else { return 0 };
    let binding = p.fields();
    let Some(f) = binding.get(index as usize) else {
        return 0;
    };
    unsafe {
        *data_type = f.data_type();
        *size = f.size();
    }
    1
}

/// One field's value bytes, at `index`.
///
/// # Safety
/// `handle` must be a live packet and `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_field_data(
    handle: *const Packet,
    index: i32,
    out: *mut u8,
    capacity: i32,
) -> i32 {
    let Some(p) = handle.as_ref() else { return 0 };
    let binding = p.fields();
    let Some(f) = binding.get(index as usize) else {
        return 0;
    };
    let data = f.data();
    let take = std::cmp::min(capacity.max(0) as usize, data.len());
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, take) };
    take as i32
}

/// `Create_Comms_Packet`, with its length written to `size`.
///
/// # Safety
/// `handle` must be a live packet and `out` writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_to_comms(
    handle: *const Packet,
    out: *mut u8,
    capacity: i32,
    size: *mut i32,
) -> i32 {
    let Some(p) = handle.as_ref() else { return 0 };
    let bytes = p.to_comms_packet();
    let take = std::cmp::min(capacity.max(0) as usize, bytes.len());
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, take);
        *size = bytes.len() as i32;
    }
    take as i32
}

/// The typed `Add_Field` overloads, through the C ABI. Each adds one field to
/// the packet, exactly as the shipped convenience constructors do.
///
/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes; for the
/// string and chunk forms, `data` must be readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_i8(handle: *mut Packet, id: *const u8, data: i8) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        p.add_i8(id, data);
    }
}

/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_u8(handle: *mut Packet, id: *const u8, data: u8) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        p.add_u8(id, data);
    }
}

/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_i16(handle: *mut Packet, id: *const u8, data: i16) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        p.add_i16(id, data);
    }
}

/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_u16(handle: *mut Packet, id: *const u8, data: u16) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        p.add_u16(id, data);
    }
}

/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_i32(handle: *mut Packet, id: *const u8, data: i32) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        p.add_i32(id, data);
    }
}

/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_u32(handle: *mut Packet, id: *const u8, data: u32) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        p.add_u32(id, data);
    }
}

/// # Safety
/// `handle` must be a live packet, `id` readable for four bytes and `data`
/// readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_string(
    handle: *mut Packet,
    id: *const u8,
    data: *const c_char,
) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        let text = unsafe { cstr_to_string(data) };
        p.add_string(id, &text);
    }
}

/// # Safety
/// `handle` must be a live packet, `id` readable for four bytes and `data`
/// readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_add_chunk(
    handle: *mut Packet,
    id: *const u8,
    data: *const u8,
    len: i32,
) {
    if let Some(p) = handle.as_mut() {
        let id = unsafe { id_bytes(id) };
        let bytes = unsafe { std::slice::from_raw_parts(data, len.max(0) as usize) };
        p.add_chunk(id, bytes);
    }
}

/// The typed `Get_Field` overloads, through the same ABI: each reports whether
/// the field was there and writes its value.
///
/// # Safety
/// `handle` must be a live packet, `id` readable for four bytes, and `out`
/// writable for the value.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_i8(
    handle: *const Packet,
    id: *const u8,
    out: *mut i8,
) -> i32 {
    match handle.as_ref() {
        Some(p) => match p.get_i8(unsafe { id_bytes(id) }) {
            Some(v) => {
                unsafe { *out = v };
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// # Safety
/// `handle` must be a live packet and `id` readable for four bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_u8(
    handle: *const Packet,
    id: *const u8,
    out: *mut u8,
) -> i32 {
    match handle.as_ref() {
        Some(p) => match p.get_u8(unsafe { id_bytes(id) }) {
            Some(v) => {
                unsafe { *out = v };
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// # Safety
/// `handle` must be a live packet and `id` readable for four bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_i16(
    handle: *const Packet,
    id: *const u8,
    out: *mut i16,
) -> i32 {
    match handle.as_ref() {
        Some(p) => match p.get_i16(unsafe { id_bytes(id) }) {
            Some(v) => {
                unsafe { *out = v };
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// # Safety
/// `handle` must be a live packet and `id` readable for four bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_u16(
    handle: *const Packet,
    id: *const u8,
    out: *mut u16,
) -> i32 {
    match handle.as_ref() {
        Some(p) => match p.get_u16(unsafe { id_bytes(id) }) {
            Some(v) => {
                unsafe { *out = v };
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// # Safety
/// `handle` must be a live packet and `id` readable for four bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_i32(
    handle: *const Packet,
    id: *const u8,
    out: *mut i32,
) -> i32 {
    match handle.as_ref() {
        Some(p) => match p.get_i32(unsafe { id_bytes(id) }) {
            Some(v) => {
                unsafe { *out = v };
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// # Safety
/// `handle` must be a live packet and `id` readable for four bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_u32(
    handle: *const Packet,
    id: *const u8,
    out: *mut u32,
) -> i32 {
    match handle.as_ref() {
        Some(p) => match p.get_u32(unsafe { id_bytes(id) }) {
            Some(v) => {
                unsafe { *out = v };
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// # Safety
/// `handle` must be a live packet, `id` readable for four bytes, and `out`
/// writable for `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_get_chunk(
    handle: *const Packet,
    id: *const u8,
    out: *mut u8,
    capacity: i32,
    len: *mut i32,
) -> i32 {
    let Some(p) = handle.as_ref() else { return 0 };
    let id = unsafe { id_bytes(id) };
    let mut buffer = vec![0u8; capacity.max(0) as usize];
    match p.get_chunk(id, &mut buffer) {
        Some(n) => {
            unsafe {
                std::ptr::copy_nonoverlapping(buffer.as_ptr(), out, n);
                *len = n as i32;
            }
            1
        }
        None => 0,
    }
}

/// `PacketClass::wire_size`, the walk the serialiser does first.
///
/// # Safety
/// `handle` must be a live packet, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_wire_size(handle: *const Packet) -> i32 {
    handle.as_ref().map_or(0, |p| p.wire_size())
}

/// `PacketClass::Find_Field`, as an index into the field list.
///
/// # Safety
/// `handle` must be a live packet and `id` point at four readable bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_packet_td_find(handle: *const Packet, id: *const u8) -> i32 {
    let Some(p) = handle.as_ref() else { return -1 };
    let id = unsafe { std::slice::from_raw_parts(id, 4) };
    match p.find([id[0], id[1], id[2], id[3]]) {
        Some(found) => p
            .fields()
            .iter()
            .position(|f| std::ptr::eq(&f.raw as *const _, &found.raw as *const _))
            .map_or(-1, |i| i as i32),
        None => -1,
    }
}

fn nul_terminated(bytes: &[u8]) -> *mut c_char {
    let mut owned = bytes.to_vec();
    owned.push(0);
    let ptr = owned.as_mut_ptr().cast::<c_char>();
    std::mem::forget(owned);
    ptr
}

fn c_string(mut bytes: Vec<u8>) -> *mut c_char {
    bytes.push(0);
    let ptr = bytes.as_mut_ptr().cast::<c_char>();
    std::mem::forget(bytes);
    ptr
}

/// Four id bytes from the ABI's pointer, defaulting to nothing when it is null.
///
/// # Safety
/// `id` must be readable for four bytes, or null.
unsafe fn id_bytes(id: *const u8) -> [u8; 4] {
    if id.is_null() {
        return [0; 4];
    }
    unsafe { *(id as *const [u8; 4]) }
}

/// # Safety
/// `ptr` must be a NUL-terminated string, or null.
unsafe fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(ptr.cast::<u8>(), len)).into_owned()
    }
}
