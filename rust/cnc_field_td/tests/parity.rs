//! Reference-value tests for `cnc_field_td`, one typed field of the network
//! packet wire, read off the shipped `TIBERIANDAWN/FIELD.CPP` / `FIELD.H`.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/field_td_diff.cpp`), which drives the original C++ over the
//! same record: the eight-byte header (`FIELD.H:40`, `FIELD_HEADER_SIZE` ==
//! `sizeof(FieldClass) - sizeof(void *) * 2`; layout `FIELD.H:75-79` -- the
//! four id bytes, the type tag, the size, then the value pointer), the value
//! in host and wire order, and the two conversions the packet format is
//! serialised with (`FIELD.CPP:129-164`, `175-213`).
//!
//! The `long` is four bytes because `FieldClass(char *id, long data)` records
//! `sizeof(data)` (`FIELD.CPP:82`) and Win32 `long` is 32 bits, which is what
//! `tools/prepare_field_td.py` pins.
//!
//! The crate also carries unit tests over its internals; what is here is the
//! public surface, which is what a packet reader uses.

use cnc_field_td::{round_trip, swap_u16, swap_u32, DataType, Field, HEADER_SIZE};

/// The wire record is the eight header bytes and then the value: the four id
/// characters (`FIELD.CPP:40` copies `sizeof(ID)` -- `ID[4]`, `FIELD.H:75`),
/// the type tag, the size, and the data itself.
#[test]
fn the_wire_record_is_the_header_then_the_value() {
    let f = Field::i16(b"abcd", 0x1234);
    assert_eq!(f.id_bytes(), *b"abcd");
    // `TYPE_SHORT` is tag 3 (`FIELD.H:44`), and a `short` records
    // `sizeof(data)` == 2 (`FIELD.CPP:58-66`).
    assert_eq!(f.data_type(), DataType::Short.tag());
    assert_eq!(f.size(), 2);
    let wire = f.wire();
    assert_eq!(wire.len(), HEADER_SIZE + 2);
    assert_eq!(&wire[..4], b"abcd");
    assert_eq!(&wire[4..6], &(DataType::Short.tag()).to_ne_bytes()[..]);
    assert_eq!(&wire[6..8], &2u16.to_ne_bytes()[..]);
    assert_eq!(&wire[8..], &0x1234_i16.to_ne_bytes()[..]);
}

/// Every data type the wire carries, with the size the record reports for it.
/// Each typed constructor records `sizeof(data)` (`FIELD.CPP:42,52,62,72,82,92`
/// -- one, one, two, two, four, four on Win32; the `long` overloads at
/// `FIELD.CPP:78-96` are the width pin).
#[test]
fn every_data_type_reports_its_size() {
    assert_eq!(Field::i8(b"chr1", -5).size(), 1);
    assert_eq!(Field::u8(b"byt1", 250).size(), 1);
    assert_eq!(Field::i16(b"sh01", -300).size(), 2);
    assert_eq!(Field::u16(b"us01", 60000).size(), 2);
    assert_eq!(Field::i32(b"ln01", -123456).size(), 4);
    assert_eq!(Field::u32(b"ul01", 4000000000).size(), 4);
}

/// The tag the record carries, for each of the types it knows: the shipped
/// `#define` block pins them all (`FIELD.H:42-49`, `TYPE_STRING` 7 and
/// `TYPE_CHUNK` 20 included).
#[test]
fn the_tags_the_record_carries() {
    assert_eq!(Field::i8(b"chr1", 1).data_type(), DataType::Char.tag());
    assert_eq!(
        Field::u8(b"byt1", 1).data_type(),
        DataType::UnsignedChar.tag()
    );
    assert_eq!(Field::i16(b"sh01", 1).data_type(), DataType::Short.tag());
    assert_eq!(
        Field::u16(b"us01", 1).data_type(),
        DataType::UnsignedShort.tag()
    );
    assert_eq!(Field::i32(b"ln01", 1).data_type(), DataType::Long.tag());
    assert_eq!(
        Field::u32(b"ul01", 1).data_type(),
        DataType::UnsignedLong.tag()
    );
    // The two container tags: no constructor of their own, but the tags round
    // trip through the header like any other.
    assert_eq!(DataType::from_tag(7), Some(DataType::String));
    assert_eq!(DataType::from_tag(20), Some(DataType::Chunk));
    assert_eq!(DataType::from_tag(0), None);
    assert_eq!(DataType::from_tag(255), None);
}

/// `Host_To_Net` converts the whole record in place -- the value first
/// (`FIELD.CPP:135-158`), then the header's tag and size
/// (`FIELD.CPP:162-163`) -- so the record mid-flight reads back byte-swapped,
/// and the wrapper reports the host view of both either way. `Net_To_Host`
/// converts the header first (`FIELD.CPP:181-183`) so the switch can read the
/// tag, then the value (`FIELD.CPP:189-212`). That is the property the packet
/// format depends on: what goes out is what comes back.
#[test]
fn a_short_round_trips_through_the_wire() {
    let mut f = Field::i16(b"siz1", 0x1234);
    let host = f.wire();
    f.host_to_net();
    // The raw record, in wire order, is the host one byte-swapped.
    let mut wire = host.clone();
    wire[4..6].reverse();
    wire[6..8].reverse();
    wire[8..].reverse();
    assert_eq!(f.raw_wire(), wire);
    // The host view is unchanged either way.
    assert_eq!(f.size(), 2);
    assert_eq!(f.data_type(), DataType::Short.tag());
    assert_eq!(f.data(), &0x1234_u16.to_be_bytes()[..]);
    f.net_to_host();
    assert_eq!(f.wire(), host);
}

/// A `long` is four wire bytes (`FIELD.CPP:78-86` records `sizeof(data)` from
/// the pinned 32-bit `long`; the swap at `FIELD.CPP:149` moves four), and it
/// converts verbatim: the header's tag and size travel with it and are
/// byte-swapped with it.
#[test]
fn a_long_is_four_swapped_wire_bytes() {
    let mut f = Field::i32(b"lng1", 0x0102_0304);
    assert_eq!(f.size(), 4);
    let host = f.wire();
    f.host_to_net();
    assert_eq!(f.size(), 4, "the size is a host-order number either way");
    assert_eq!(f.data(), &0x0102_0304_u32.to_be_bytes()[..]);
    let mut wire = host.clone();
    wire[4..6].reverse();
    wire[6..8].reverse();
    wire[8..].reverse();
    assert_eq!(f.raw_wire(), wire);
    f.net_to_host();
    assert_eq!(f.wire(), host);
}

/// A one-byte field is byte-order neutral: the value does not convert
/// (`FIELD.CPP:136-140` -- `TYPE_CHAR`/`TYPE_UNSIGNED_CHAR` fall through the
/// switch), but the header still does (`FIELD.CPP:162-163`).
#[test]
fn a_one_byte_field_only_converts_its_header() {
    let mut f = Field::u8(b"byt1", 0x7f);
    let host = f.wire();
    f.host_to_net();
    assert_eq!(f.data(), &[0x7f]);
    assert_eq!(f.data_type(), DataType::UnsignedChar.tag());
    // The id and the value are untouched; the tag and the size are swapped.
    assert_eq!(&f.raw_wire()[..4], &host[..4]);
    assert_eq!(f.raw_wire()[8], host[8]);
    f.net_to_host();
    assert_eq!(f.wire(), host);
}

/// An empty field converts to itself: the default constructor `FieldClass(void)`
/// leaves no data and no link (`FIELD.H:61`), so both conversions are no-ops.
#[test]
fn an_empty_field_converts_to_itself() {
    let mut f = Field::new();
    round_trip(&mut f);
    assert_eq!(f.size(), 0);
    assert!(f.data().is_empty());
    assert_eq!(f.wire().len(), HEADER_SIZE);
}

/// The byte-order helpers the wire is spelled with (`htons`/`htonl` come from
/// the routed `<arpa/inet.h>`; the shipped include is `FIELD.H:38`), exposed by
/// the crate because a wire-format test needs to say what it expects.
#[test]
fn the_byte_order_helpers() {
    assert_eq!(swap_u16(0x1234), 0x3412);
    assert_eq!(swap_u32(0x0102_0304), 0x0403_0201);
    // And they undo each other.
    assert_eq!(swap_u16(swap_u16(0x1234)), 0x1234);
    assert_eq!(swap_u32(swap_u32(0x0102_0304)), 0x0102_0304);
}
