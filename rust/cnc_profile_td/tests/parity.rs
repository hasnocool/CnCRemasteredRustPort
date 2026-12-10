//! `TIBERIANDAWN/PROFILE.CPP` reference tests.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! the values were produced by the shipped C++ compiled over
//! `cpp/extracted/profile_td/profilestub.h`, and `cpp/harness/profile_td_diff.cpp`
//! drives that same code and this translation through identical buffers.
//!
//! The unit is the private-profile INI scanner. It is worth pinning because the
//! shipped reader has three behaviours a first reading gets wrong:
//!
//! * a missing entry returns **NULL** even though the default was copied into the
//!   caller's buffer, so the buffer answer and the found/not-found answer differ;
//! * the language field is read with `retlen = 3`, so `Language=ENG` leaves
//!   `"EN"`, not `"ENG"`;
//! * the writers erase by copying the tail over the entry's own start, so a
//!   write is an in-place insertion at the first entry of the section, not an
//!   append to the end of the file.

use cnc_profile_td::*;
use std::ffi::CStr;

fn profile(bytes: &[u8]) -> Vec<u8> {
    let mut v = bytes.to_vec();
    assert_eq!(v.last(), Some(&0), "the fixture is NUL-terminated");
    v
}

/// A write buffer with the room the in-place insertion needs.
fn room(bytes: &[u8]) -> Vec<u8> {
    let mut v = vec![0u8; 4096];
    v[..bytes.len()].copy_from_slice(bytes);
    v
}

fn read_int(section: &CStr, entry: &CStr, def: i32, bytes: &[u8]) -> i32 {
    let mut p = profile(bytes);
    get_private_profile_int(section, entry, def, &mut p)
}

fn read_hex(section: &CStr, entry: &CStr, bytes: &[u8]) -> u32 {
    let mut p = profile(bytes);
    get_private_profile_hex(section, entry, &mut p)
}

fn read_string(
    section: &CStr,
    entry: &CStr,
    def: Option<&CStr>,
    retlen: usize,
    bytes: &[u8],
) -> (bool, Vec<u8>) {
    let mut p = profile(bytes);
    let mut ret = vec![0x5au8; 64];
    let found = get_private_profile_string(section, entry, def, &mut ret[..retlen], &mut p);
    (found, ret)
}

/// The NUL-terminated prefix of a buffer, terminator included.
fn c_prefix(buf: &[u8]) -> &[u8] {
    let end = buf.iter().position(|b| *b == 0).unwrap();
    &buf[..=end]
}

const INITIAL: &[u8] = b"[Sound]\r\nCard=0x220\r\nIRQ=5\r\nDMA=1\r\nPort=0x388\r\n\
BitsPerSample=16\r\nChannels=2\r\nSpeed=22050\r\nReverse=0\r\n\
[Language]\r\nLanguage=ENG\r\n\0";

const SMALL: &[u8] = b"[Sound]\r\nCard=0x220\r\n\0";

/// The decimal reader is `atoi`: the entry if present, the default if absent,
/// and zero for a non-numeric value.
#[test]
fn the_decimal_reader_is_atoi_with_a_default() {
    assert_eq!(read_int(c"Sound", c"IRQ", 0, INITIAL), 5);
    assert_eq!(read_int(c"Sound", c"DMA", 0, INITIAL), 1);
    assert_eq!(read_int(c"Absent", c"IRQ", 13, INITIAL), 13);
    assert_eq!(read_int(c"Absent", c"X", 42, INITIAL), 42);
    assert_eq!(
        read_int(c"Sound", c"IRQ", 0, b"[Sound]\r\nIRQ=abc\r\n\0"),
        0,
        "atoi answers 0 for a non-numeric value"
    );
}

/// The hexadecimal reader pre-fills its staging buffer with `'0'`, so an absent
/// entry parses as zero; a `0x` prefix and a sign are the C `%x` forms.
#[test]
fn the_hex_reader_prefills_zero_and_takes_the_c_percent_x_forms() {
    assert_eq!(read_hex(c"Sound", c"Card", INITIAL), 0x220);
    assert_eq!(read_hex(c"Sound", c"Port", INITIAL), 0x388);
    assert_eq!(read_hex(c"Absent", c"Card", INITIAL), 0);
    assert_eq!(
        read_hex(c"Sound", c"Card", b"[Sound]\r\nCard=1F\r\n\0"),
        0x1f
    );
    assert_eq!(
        read_hex(c"Sound", c"Card", b"[Sound]\r\nCard=-0x10\r\n\0"),
        0xffff_fff0,
        "the unsigned assignment wraps a negative %x"
    );
}

/// A found string is copied and trimmed; a missing entry copies the default into
/// the buffer but **still returns not-found**, which is why the wrapper reports
/// both.
#[test]
fn a_missing_entry_copies_the_default_but_still_answers_not_found() {
    let (found, ret) = read_string(c"Sound", c"Card", Some(c"def"), 64, INITIAL);
    assert!(found);
    assert_eq!(c_prefix(&ret), b"0x220\0");

    let (found, ret) = read_string(c"Sound", c"Missing", Some(c"def"), 64, INITIAL);
    assert!(!found, "the shipped function returns NULL, not retbuffer");
    assert_eq!(c_prefix(&ret), b"def\0", "the default was still written");

    let (found, ret) = read_string(c"Sound", c"Card", None, 4, INITIAL);
    assert!(found);
    assert_eq!(&ret[..4], b"0x2\0", "retlen 4 leaves three characters");
}

/// `Read_Private_Config_Struct` reads the language with `retlen = 3`, so `"ENG"`
/// leaves two characters in the four-byte field.
#[test]
fn the_config_language_field_is_read_with_retlen_three() {
    let mut p = profile(INITIAL);
    let mut cfg: NewConfigType = unsafe { std::mem::zeroed() };
    assert!(!read_private_config_struct(&mut p, &mut cfg));
    assert_eq!(cfg.DigitCard, 0x220);
    assert_eq!(cfg.IRQ, 5);
    assert_eq!(cfg.DMA, 1);
    assert_eq!(cfg.Port, 0x388);
    assert_eq!(cfg.BitsPerSample, 16);
    assert_eq!(cfg.Channels, 2);
    assert_eq!(cfg.Speed, 22050);
    assert!(!cfg.Reverse);
    assert_eq!(
        cfg.Language.map(|c| c as u8),
        [b'E', b'N', 0, 0],
        "three bytes written, two of them letters"
    );

    // The shipped `true` means "card, IRQ and DMA are all zero".
    let mut zero = profile(b"[Sound]\r\nCard=0\r\nIRQ=0\r\nDMA=0\r\n\0");
    let mut cfg: NewConfigType = unsafe { std::mem::zeroed() };
    assert!(read_private_config_struct(&mut zero, &mut cfg));
}

/// A whole-section listing returns the entry names, each NUL-terminated, with a
/// double NUL at the end.
#[test]
fn a_whole_section_listing_is_nul_separated_with_a_double_nul() {
    let mut p = profile(b"[S]\r\nA=1\r\nB=2\r\n\0");
    let mut ret = vec![0x5au8; 64];
    let found = list_private_profile_section(c"S", &mut ret, &mut p);
    assert!(found);
    assert_eq!(&ret[..6], b"A\0B\0\0\0", "two names and the double NUL");
}

/// Writing an absent entry inserts it at the **first entry** of the section.
#[test]
fn a_new_entry_is_inserted_at_the_first_entry_position() {
    let mut p = room(SMALL);
    assert!(write_private_profile_int(c"Sound", c"IRQ", 5, &mut p));
    assert_eq!(c_prefix(&p), b"[Sound]\r\nIRQ=5\r\nCard=0x220\r\n\0");
}

/// Writing an existing entry erases the old line and re-inserts in the same
/// place, so the line changes and the rest of the file does not move.
#[test]
fn an_existing_entry_is_replaced_in_place() {
    let mut p = room(SMALL);
    assert!(write_private_profile_int(c"Sound", c"Card", 7, &mut p));
    assert_eq!(c_prefix(&p), b"[Sound]\r\nCard=7\r\n\0");

    let mut p = room(SMALL);
    assert!(write_private_profile_string(
        c"Sound", c"Card", c"SB16", &mut p
    ));
    assert_eq!(c_prefix(&p), b"[Sound]\r\nCard=SB16\r\n\0");
}

/// A new entry in an existing section is inserted first; a new section is
/// appended with a blank line before it.
#[test]
fn a_new_section_is_appended_with_a_blank_line_and_the_entry_follows() {
    let mut p = room(SMALL);
    assert!(write_private_profile_string(
        c"Fresh", c"Value", c"x", &mut p
    ));
    assert_eq!(
        c_prefix(&p),
        b"[Sound]\r\nCard=0x220\r\n\r\n[Fresh]\r\nValue=x\r\n\0"
    );

    let mut p = room(SMALL);
    assert!(write_private_profile_int(c"New", c"Value", -42, &mut p));
    assert_eq!(
        c_prefix(&p),
        b"[Sound]\r\nCard=0x220\r\n\r\n[New]\r\nValue=-42\r\n\0"
    );
}

/// Deleting an entry removes its line; deleting a section leaves the header and
/// removes the body up to the next section.
#[test]
fn deletion_removes_the_entry_line_or_the_section_body() {
    let mut p = room(SMALL);
    assert!(delete_private_profile_entry(c"Sound", c"Card", &mut p));
    assert_eq!(c_prefix(&p), b"[Sound]\r\n\0");

    let mut p = room(INITIAL);
    assert!(delete_private_profile_section(c"Sound", &mut p));
    assert_eq!(c_prefix(&p), b"[Sound]\r\n[Language]\r\nLanguage=ENG\r\n\0");
}
