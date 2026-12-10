//! `REDALERT/PROFILE.CPP` reference tests.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! the values were produced by the shipped C++ compiled over
//! `cpp/extracted/profile/profilestub.h`, and `cpp/harness/profile_diff.cpp`
//! drives that same code and this translation through identical buffers.
//!
//! The unit is the private-profile INI scanner plus the binary serialisation
//! helpers. It is worth pinning because the shipped reader has three behaviours
//! a first reading gets wrong:
//!
//! * a missing entry returns **NULL** even though the default was copied into the
//!   caller's buffer, so the buffer answer and the found/not-found answer differ;
//! * the writers erase by copying the tail over the entry's own start, so a
//!   write is an in-place insertion at the first entry of the section, not an
//!   append to the end of the file;
//! * the binary readers and writers keep one file-static cursor each, so a call
//!   sequence is stateful and the pointer identity of the buffer decides whether
//!   a call is accepted.

use cnc_profile::*;
use std::ffi::CStr;
use std::sync::Mutex;

/// The binary helpers share file-static cursors; tests that drive them must not
/// interleave with each other.
static BIN_LOCK: Mutex<()> = Mutex::new(());

fn bin_guard() -> std::sync::MutexGuard<'static, ()> {
    BIN_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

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

/// The decimal reader is `atoi`, but its default is **lost**: the shipped code
/// passes the same buffer as both `def` and `retbuffer`, and
/// `WWGetPrivateProfileString` writes `retbuffer[0] = '\0'` *before* the
/// `strncpy(retbuffer, def, ...)`, so the copy reads the NUL it just wrote. A
/// missing entry therefore answers 0, not the default — unlike the Tiberian
/// Dawn twin, whose prologue copies the default first.
#[test]
fn the_decimal_reader_is_atoi_and_the_aliased_default_is_lost() {
    assert_eq!(read_int(c"Sound", c"IRQ", 0, INITIAL), 5);
    assert_eq!(read_int(c"Sound", c"DMA", 0, INITIAL), 1);
    assert_eq!(
        read_int(c"Absent", c"IRQ", 13, INITIAL),
        0,
        "the default shares the buffer and is zeroed before it is copied"
    );
    assert_eq!(read_int(c"Absent", c"X", 42, INITIAL), 0);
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

/// The read cursor: `Read_Bin_Num` refuses `pos + length >= size` (strictly
/// less room than the writer needs), advances on success, and records the
/// furthest position in `Read_Bin_Length`.
#[test]
fn the_read_cursor_advances_and_records_its_high_water_mark() {
    let _guard = bin_guard();
    let mut buf = [0u8; 8];
    buf[..4].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
    assert!(read_bin_init(&mut buf));
    assert_eq!(read_bin_length(&mut buf), 0);

    let mut word = [0u8; 4];
    assert!(read_bin_num(&mut buf, &mut word, 2));
    assert_eq!(word[..2], [0x11, 0x22]);
    assert_eq!(read_bin_pos(&mut buf), 2);
    assert_eq!(read_bin_length(&mut buf), 2);

    assert_eq!(read_bin_pos_set(&mut buf, 6), 6);
    assert!(!read_bin_num(&mut buf, &mut word, 2), "6 + 2 is not < 8");
    assert_eq!(read_bin_pos(&mut buf), 6);
    assert_eq!(
        read_bin_length(&mut buf),
        2,
        "a refused read does not move the high-water mark"
    );
}

/// `Read_Bin_String` reads a length byte, copies `length + 1` bytes (the NUL
/// included), and advances by `length + 2`.
#[test]
fn the_read_string_is_length_prefixed_and_advances_by_length_plus_two() {
    let _guard = bin_guard();
    let mut buf = [0u8; 8];
    buf[..4].copy_from_slice(&[3, b'a', b'b', b'c']);
    assert!(read_bin_init(&mut buf));

    let mut out = [0u8; 256];
    assert!(read_bin_string(&mut buf, &mut out));
    assert_eq!(&out[..4], b"abc\0");
    assert_eq!(read_bin_pos(&mut buf), 5);
}

/// A buffer that is not the bound buffer is rejected by every cursor call, as
/// the shipped pointer-identity check does.
#[test]
fn a_foreign_buffer_is_rejected_by_the_cursor_calls() {
    let _guard = bin_guard();
    let mut bound = [0u8; 4];
    let mut other = [0u8; 4];
    assert!(read_bin_init(&mut bound));
    assert_eq!(read_bin_pos(&mut other), -1);
    assert_eq!(read_bin_length(&mut other), -1);
    assert_eq!(read_bin_pos_set(&mut other, 1), -1);
    let mut word = [0u8; 4];
    assert!(!read_bin_num(&mut other, &mut word, 1));
}

/// The write cursor mirrors the read cursor, except that it accepts a write
/// that ends exactly at the buffer end (`pos + length > size` is the refusal).
#[test]
fn the_write_cursor_accepts_a_write_that_ends_at_the_buffer_end() {
    let _guard = bin_guard();
    let mut buf = [0u8; 8];
    assert!(write_bin_init(&mut buf));

    let word = [0xaa, 0xbb, 0xcc, 0xdd];
    assert!(write_bin_num(&mut buf, &word, 4));
    assert_eq!(buf[..4], word);
    assert_eq!(write_bin_pos(&mut buf), 4);

    assert_eq!(write_bin_pos_set(&mut buf, 4), 4);
    assert!(write_bin_num(&mut buf, &word, 4), "4 + 4 is not > 8");
    assert_eq!(buf[4..], word);
    assert_eq!(write_bin_length(&mut buf), 8);

    assert!(
        !write_bin_num(&mut buf, &word, 1),
        "the cursor is at the end"
    );
    assert_eq!(write_bin_pos(&mut buf), 8);
}

/// `Write_Bin_String` writes the length byte, the payload and the byte after it
/// (the NUL), and advances by `length + 2`.
#[test]
fn the_write_string_stores_the_length_byte_and_the_nul() {
    let _guard = bin_guard();
    let mut buf = [0u8; 8];
    assert!(write_bin_init(&mut buf));

    assert!(write_bin_string(&mut buf, b"abc\0", 3));
    assert_eq!(buf[..5], [3, b'a', b'b', b'c', 0]);
    assert_eq!(write_bin_pos(&mut buf), 5);
    assert_eq!(write_bin_length(&mut buf), 5);
}

/// `Read_Bin_Buffer` / `Write_Bin_Buffer` answer the bound buffer pointer.
#[test]
fn the_buffer_getters_answer_the_bound_buffer() {
    let _guard = bin_guard();
    let mut buf = [0u8; 4];
    assert!(read_bin_init(&mut buf));
    assert_eq!(read_bin_buffer(), buf.as_mut_ptr() as *mut std::ffi::c_char);
    assert!(write_bin_init(&mut buf));
    assert_eq!(
        write_bin_buffer(),
        buf.as_mut_ptr() as *mut std::ffi::c_char
    );
}
