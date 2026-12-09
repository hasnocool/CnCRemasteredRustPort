//! `PacketClass` reference tests — the COMMS wire packet, read off the shipped
//! `TIBERIANDAWN/PACKET.CPP` / `PACKET.H`.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/packet_td_diff.cpp`), which drives the original C++ over the
//! same bytes: the linear form `Create_Comms_Packet` builds
//! (`PACKET.CPP:173-250`), the parse `PacketClass(char *)` does of it
//! (`PACKET.CPP:97-160`), and the getters (`PACKET.CPP:284-457`).
//!
//! The two properties the tests are built around are the ones the wire depends
//! on: the header and each field are network-ordered (the header swap at
//! `PACKET.CPP:105,108` and `202,204`; each field's `Host_To_Net` before its
//! record is copied, `PACKET.CPP:216-228`), and the fields are dword-aligned
//! by a pad that is a function of the *running* size
//! (`PACKET.CPP:233-241`; the parser's mirror at `142-143`). The third is a
//! surprise the shipped code carries — `Add_Field` prepends
//! (`PACKET.CPP:79-83`, `field->Next = Head; Head = field;`), so a round trip
//! reverses the field order — and it is pinned here rather than papered over.

use cnc_packet_td::{Field, Packet};

/// One field's wire record: eight header bytes in network order, then the value.
fn record(id: [u8; 4], data_type: u16, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&id);
    out.extend_from_slice(&data_type.to_be_bytes());
    out.extend_from_slice(&(data.len() as u16).to_be_bytes());
    out.extend_from_slice(data);
    // The pad that brings the running total to a four-byte boundary.
    let pad = (4 - (data.len() & 3)) & 3;
    out.extend(std::iter::repeat(0u8).take(pad));
    out
}

#[test]
fn the_wire_is_the_header_then_the_fields() {
    let mut p = Packet::new(0x1234);
    p.add_i8(*b"byt1", 0x7f);
    p.add_i32(*b"num1", 0x0102_0304);

    let wire = p.to_comms_packet();
    // The shipped `Add_Field` prepends, so the list order is the reverse of the
    // order the fields were added in, and that is the order the wire is written
    // in.
    let mut expected = Vec::new();
    expected.extend_from_slice(&(wire.len() as u16).to_be_bytes());
    expected.extend_from_slice(&0x1234i16.to_be_bytes());
    expected.extend_from_slice(&record(*b"num1", 5, &0x0102_0304u32.to_be_bytes()));
    expected.extend_from_slice(&record(*b"byt1", 1, &[0x7f]));
    assert_eq!(wire, expected, "the wire is the header and then the list");
    assert_eq!(
        p.wire_size(),
        wire.len() as i32,
        "the size walk matches the bytes it describes"
    );
}

/// A string field carries its terminator, because the shipped constructor
/// measures with `strlen` and stores that many bytes
/// (`FIELD.CPP:102`, `(unsigned short)(strlen(data)+1)`).
#[test]
fn a_string_field_carries_its_terminator() {
    let mut p = Packet::new(1);
    p.add_string(*b"str1", "hello");
    let wire = p.to_comms_packet();
    let mut expected = Vec::new();
    expected.extend_from_slice(&(wire.len() as u16).to_be_bytes());
    expected.extend_from_slice(&1i16.to_be_bytes());
    expected.extend_from_slice(&record(*b"str1", 7, b"hello\0"));
    assert_eq!(wire, expected);
    assert_eq!(p.get_string(*b"str1").as_deref(), Some("hello"));
}

/// Parsing the linear form: the header (`PACKET.CPP:103-108`), then each
/// field's record (`127`), value (`136`) and pad (`142-143`).
#[test]
fn the_linear_form_parses_back_into_fields() {
    // Hand-built, so the test does not depend on the serialiser.
    // A four-byte header, then the two fields: 8 + 4 record+value for `num1`
    // (no pad -- 12 is already aligned), 8 + 1 + 3 for `byt1`.
    let mut wire = Vec::new();
    let body = [
        record(*b"num1", 5, &0x0102_0304u32.to_be_bytes()),
        record(*b"byt1", 1, &[0x7f]),
    ]
    .concat();
    wire.extend_from_slice(&((4 + body.len()) as u16).to_be_bytes());
    wire.extend_from_slice(&0x00a5i16.to_be_bytes());
    wire.extend_from_slice(&body);

    let p = Packet::parse(&wire);
    assert_eq!(p.id(), 0x00a5);
    let fields = p.fields();
    assert_eq!(fields.len(), 2);
    // The parser prepends too, so the list order is the wire order reversed.
    assert_eq!(fields[0].id(), *b"byt1");
    assert_eq!(fields[1].id(), *b"num1");
    assert_eq!(fields[1].data_type(), 5);
    assert_eq!(fields[1].size(), 4);
    // The parser converts the header *and* the value back to host order, so
    // what a parsed field holds is the host-order bytes -- the same shape the
    // field was added with.
    assert_eq!(fields[1].data(), &0x0102_0304u32.to_ne_bytes()[..]);
    assert_eq!(fields[0].data(), &[0x7f]);
}

/// The round trip: every field survives, and the pad arithmetic puts them back
/// where they were — modulo the order reversal the shipped `Add_Field` causes
/// (`PACKET.CPP:79-83` prepends; the parser's `Add_Field(field)` at `155`
/// prepends again), which is pinned here because the serialiser and the parser
/// disagree about which end of the list a field belongs at.
#[test]
fn a_round_trip_reverses_the_field_order() {
    let mut p = Packet::new(0x0bad);
    p.add_i8(*b"byt1", 0x7f);
    p.add_i16(*b"sh01", -300);
    p.add_u32(*b"ul01", 4000000000);
    p.add_chunk(*b"chk1", b"twelve byt");

    let wire = p.to_comms_packet();
    let back = Packet::parse(&wire);
    assert_eq!(back.id(), 0x0bad);

    let got: Vec<([u8; 4], Vec<u8>)> = back
        .fields()
        .iter()
        .map(|f| (f.id(), f.data().to_vec()))
        .collect();
    let want: Vec<([u8; 4], Vec<u8>)> = p
        .fields()
        .iter()
        .map(|f| (f.id(), f.data().to_vec()))
        .collect();
    // The field *set* is exactly preserved...
    assert_eq!(got.len(), want.len());
    for entry in &want {
        assert!(got.contains(entry), "{:?} survived the round trip", entry);
    }
    // ...and the order is the shipped one: added in reverse, reversed again by
    // the parse.
    let mut reversed = want.clone();
    reversed.reverse();
    assert_eq!(got, reversed);

    // A second round trip restores the original order, because the reversal
    // happens once more.
    let again = Packet::parse(&back.to_comms_packet());
    let got2: Vec<([u8; 4], Vec<u8>)> = again
        .fields()
        .iter()
        .map(|f| (f.id(), f.data().to_vec()))
        .collect();
    assert_eq!(got2, want, "the second round trip restores the order");
}

/// Every data type the packet carries, in both directions: the eight typed
/// `Add_Field` overloads (`PACKET.H:65-72`) go out through the matching typed
/// constructors (`FIELD.CPP:38-116`), and the eight `Get_Field` overloads
/// (`PACKET.H:79-86`, bodies at `PACKET.CPP:284-457`) read them back.
#[test]
fn every_data_type_round_trips() {
    let mut p = Packet::new(7);
    p.add_i8(*b"chr1", -5);
    p.add_u8(*b"byt1", 250);
    p.add_i16(*b"sh01", -300);
    p.add_u16(*b"us01", 60000);
    p.add_i32(*b"ln01", -123456);
    p.add_u32(*b"ul01", 4000000000);
    p.add_chunk(*b"chk1", b"twelve byt");
    p.add_string(*b"str1", "hello");

    assert_eq!(p.get_i8(*b"chr1"), Some(-5));
    assert_eq!(p.get_u8(*b"byt1"), Some(250));
    assert_eq!(p.get_i16(*b"sh01"), Some(-300));
    assert_eq!(p.get_u16(*b"us01"), Some(60000));
    assert_eq!(p.get_i32(*b"ln01"), Some(-123456));
    assert_eq!(p.get_u32(*b"ul01"), Some(4000000000));
    assert_eq!(p.get_string(*b"str1").as_deref(), Some("hello"));
    let mut chunk = [0u8; 16];
    assert_eq!(p.get_chunk(*b"chk1", &mut chunk), Some(10));
    assert_eq!(&chunk[..10], b"twelve byt");
}

/// A `long` field is four bytes on the wire, which is why `long` is pinned:
/// `prepare_packet_td.py` pins every spelling of it, and the field's recorded
/// size is the reason (`FIELD.CPP:82`, `sizeof(data)` of the pinned 32-bit
/// `long`).
#[test]
fn a_long_field_is_four_wire_bytes() {
    let mut p = Packet::new(1);
    p.add_i32(*b"ln01", -123456);
    assert_eq!(p.fields()[0].size(), 4);
    let wire = p.to_comms_packet();
    assert_eq!(
        &wire[4 + 8..4 + 8 + 4],
        &0xfffe_1dc0u32.to_be_bytes()[..],
        "the value is four network-ordered bytes"
    );
}

/// `Find_Field` (`PACKET.CPP:259-268`, a four-byte `strncmp` per entry)
/// reports which field carries the id, and the getters return `None` for one
/// that is not there — the original's `false`, and the reason it leaves its
/// output argument untouched (`PACKET.CPP:28-30` documents that contract).
#[test]
fn an_absent_field_is_absent() {
    let mut p = Packet::new(1);
    p.add_i32(*b"num1", 42);
    assert!(p.find(*b"num1").is_some());
    assert!(p.find(*b"nope").is_none());
    assert_eq!(p.get_i32(*b"nope"), None);
    assert_eq!(p.get_string(*b"nope"), None);
    let mut nothing = [0u8; 4];
    assert_eq!(
        p.get_chunk(*b"nope", &mut nothing),
        None,
        "a chunk lookup for an absent field reports the absence"
    );
}

/// The pad arithmetic: a field whose value leaves the running size off a
/// four-byte boundary gets the pad that brings it back. The walk is the
/// shipped one: `size = 4` (`PACKET.CPP:180`), then per field the header
/// image, the value, and `(4 - (size & 3)) & 3` (`PACKET.CPP:187-189`).
#[test]
fn the_pad_aligns_every_field() {
    let mut p = Packet::new(1);
    // `Add_Field` prepends, so the list order is `num1` then `byt1`: the long
    // field's four-value bytes need no pad, and the one-byte field leaves the
    // running size at 25, which takes three bytes of pad to reach 28.
    p.add_i8(*b"byt1", 0x7f);
    p.add_i32(*b"num1", 0x0102_0304);
    let wire = p.to_comms_packet();
    assert_eq!(wire.len(), 4 + (8 + 4) + (8 + 1 + 3));
    // The pad bytes are zero, which is what the serialiser writes.
    let pad_at = 4 + (8 + 4) + (8 + 1);
    assert_eq!(
        &wire[pad_at..pad_at + 3],
        &[0, 0, 0],
        "the pad that brings the running size to a four-byte boundary"
    );
    assert_eq!(p.wire_size(), wire.len() as i32);
}

/// Real asset bytes travel through a chunk field and come back unchanged: the
/// payloads are the game's own, not a repeated byte.
#[test]
fn real_asset_bytes_round_trip() {
    let root = match std::env::var("CNC_STEAM_DATA") {
        Ok(dir) => dir,
        Err(_) => {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{home}/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA")
        }
    };
    let path = std::path::PathBuf::from(&root).join("TIBERIAN_DAWN/CD1/GENERAL.MIX");
    let Ok(file) = std::fs::read(&path) else {
        println!(
            "(no installed archive at {}; set CNC_STEAM_DATA)",
            path.display()
        );
        return;
    };
    let count = i16::from_le_bytes([file[0], file[1]]) as usize;
    let header = 6 + count * 12;
    // The field's recorded size is an `unsigned short`, so a chunk field cannot
    // carry more than 65535 bytes -- the wire format's own cap, pinned here by
    // keeping the payload well inside it.
    let payload = &file[header..std::cmp::min(header + 4096, file.len())];

    let mut p = Packet::new(0x0abc);
    p.add_chunk(*b"blb1", payload);
    p.add_i32(*b"num1", 7);
    let wire = p.to_comms_packet();
    let back = Packet::parse(&wire);
    let mut out = vec![0u8; payload.len() + 16];
    assert_eq!(back.get_chunk(*b"blb1", &mut out), Some(payload.len()));
    assert_eq!(
        back.fields()
            .iter()
            .find(|f| f.id() == *b"blb1")
            .unwrap()
            .data(),
        payload,
        "the real bytes survive the round trip"
    );
    assert_eq!(back.get_i32(*b"num1"), Some(7));
}

/// The field the packet carries is one object with one value block, and moving
/// it in hands the ownership over: dropping the packet releases both.
#[test]
fn a_field_moved_in_is_owned() {
    let field = Field::i32(*b"num1", 7);
    {
        let mut p = Packet::new(1);
        p.add_field(field);
        assert_eq!(p.fields().len(), 1);
        assert_eq!(p.get_i32(*b"num1"), Some(7));
    }
    // The packet is gone, and the process is still standing -- which is the
    // assertion: a mismatched `new`/`delete` pair aborts in the allocator
    // rather than failing a test.
    let mut again = Packet::new(2);
    again.add_i8(*b"byt1", 1);
    assert_eq!(again.get_i8(*b"byt1"), Some(1));
}
