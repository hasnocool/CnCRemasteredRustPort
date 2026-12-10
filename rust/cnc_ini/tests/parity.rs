//! `INIClass` reference tests.
//!
//! Every expected value here was produced by the original C++ and is pinned by
//! the differential harness (`cpp/harness/ini_diff.cpp`), which drives both
//! implementations over the same INI text -- including the on-disk
//! `REDALERT.INI` / `RULES.INI` from the installed game.
//!
//! The class reads the whole database from a straw before it can answer, so the
//! interesting cases are the parse itself (sections, entries, the value types)
//! and the round trip through `Save`.

use cnc_ini::{Ini, SinkPipe, SourceStraw};

const SAMPLE: &[u8] =
    b"[General]\r\nSpeed=7\r\nName=Bob\r\nGood=yes\r\nHex=$1F4\r\n\r\n[Scores]\r\nA=1\r\n";

fn load(text: &[u8]) -> Ini {
    let mut source = SourceStraw::new(text.to_vec());
    let mut ini = Ini::new();
    assert!(ini.load(&mut source), "the sample must parse");
    ini
}

#[test]
fn the_sections_and_entries_are_counted() {
    let ini = load(SAMPLE);
    assert!(ini.is_loaded());
    assert_eq!(ini.section_count(), 2);
    assert_eq!(ini.entry_count("General"), 4);
    assert_eq!(ini.entry_count("Scores"), 1);
    assert_eq!(ini.entry_count("Missing"), 0);
}

#[test]
fn the_entries_are_listed_in_order() {
    let ini = load(SAMPLE);
    assert_eq!(ini.get_entry("General", 0).as_deref(), Some("Speed"));
    assert_eq!(ini.get_entry("General", 1).as_deref(), Some("Name"));
    assert_eq!(ini.get_entry("General", 2).as_deref(), Some("Good"));
    assert_eq!(ini.get_entry("General", 3).as_deref(), Some("Hex"));
    assert_eq!(ini.get_entry("General", 4), None);
}

#[test]
fn the_value_types_read_back() {
    let ini = load(SAMPLE);
    assert_eq!(ini.get_int("General", "Speed", -1), 7);
    assert_eq!(ini.get_int("General", "Speed", 0), 7);
    // An absent entry keeps the default.
    assert_eq!(ini.get_int("General", "Nope", -1), -1);
    assert_eq!(ini.get_string("General", "Name", "?", 64), "Bob");
    assert_eq!(ini.get_bool("General", "Good", false), true);
    assert_eq!(ini.get_bool("General", "Speed", true), true);
    // `$1F4` is the original's hex spelling.
    assert_eq!(ini.get_hex("General", "Hex", 0), 500);
    assert_eq!(ini.get_hex("General", "Speed", 0), 7);
}

#[test]
fn presence_is_reported_by_section_and_entry() {
    let ini = load(SAMPLE);
    assert!(ini.section_present("General"));
    assert!(!ini.section_present("Nope"));
    assert!(ini.is_present("General", Some("Speed")));
    assert!(!ini.is_present("General", Some("Nope")));
    // With no entry named, the question is about the section.
    assert!(ini.is_present("General", None));
    assert!(!ini.is_present("Nope", None));
}

/// `Save` writes the database back out as INI text, which is the whole point of
/// a settings file: what comes out can be read again, by this or by the game.
/// The original closes every section with a blank line, so the text is the
/// sample plus one trailing CRLF.
#[test]
fn a_round_trip_reproduces_the_database() {
    let mut ini = load(SAMPLE);
    let mut sink = SinkPipe::new(4096);
    let mut expected = SAMPLE.to_vec();
    expected.extend_from_slice(b"\r\n");
    assert_eq!(ini.save(&mut sink), expected.len() as i32);
    assert_eq!(sink.stored(), expected.as_slice());
}

/// Writing an entry into a fresh database and reading it back is the same as
/// reading one that was parsed, which is what the game's own settings do.
#[test]
fn a_written_entry_reads_back() {
    let mut ini = Ini::new();
    assert!(!ini.is_loaded());
    assert!(ini.put_string("Net", "IP", "10.0.0.1"));
    assert_eq!(ini.get_string("Net", "IP", "?", 64), "10.0.0.1");
    assert!(ini.put_int("Net", "Port", 1234, 0));
    assert_eq!(ini.get_int("Net", "Port", -1), 1234);
    assert!(ini.put_bool("Net", "Use", true));
    assert!(ini.get_bool("Net", "Use", false));

    // And it survives the round trip through Save.
    let mut sink = SinkPipe::new(4096);
    assert!(ini.save(&mut sink) > 0);
    let mut reread = Ini::new();
    let mut source = SourceStraw::new(sink.stored().to_vec());
    assert!(reread.load(&mut source));
    assert_eq!(reread.get_int("Net", "Port", -1), 1234);
    assert_eq!(reread.get_string("Net", "IP", "?", 64), "10.0.0.1");
}

/// `Clear` erases a section, an entry, or the whole database.
#[test]
fn clear_erases_what_it_names() {
    let mut ini = load(SAMPLE);
    ini.clear(Some("Scores"), None);
    assert!(!ini.section_present("Scores"));
    assert_eq!(ini.section_count(), 1);

    ini.clear(Some("General"), Some("Name"));
    assert!(ini.section_present("General"));
    assert_eq!(ini.get_string("General", "Name", "?", 64), "?");
    assert_eq!(ini.entry_count("General"), 3);

    ini.clear(None, None);
    assert!(!ini.is_loaded());
    assert_eq!(ini.section_count(), 0);
}

/// Comments and blank lines are not entries, and a section's closing bracket is
/// optional -- the reader takes whole lines and strips what the original strips.
#[test]
fn comments_and_blank_lines_are_not_entries() {
    let text = b"; a comment\r\n[Section]\r\n; another\r\n\r\nKey=1\r\n\"; trailing\r\n";
    let ini = load(text);
    assert_eq!(ini.entry_count("Section"), 1);
    assert_eq!(ini.get_int("Section", "Key", -1), 1);
}

/// A sink with no room left reports end-of-stream rather than block, which is
/// what stops a save from looping forever.
#[test]
fn a_full_sink_reports_end_of_stream() {
    let mut sink = SinkPipe::new(4);
    assert_eq!(sink.put(&[1, 2, 3, 4, 5]), 4);
    assert_eq!(sink.put(&[6, 7]), 0);
    assert_eq!(sink.stored(), &[1, 2, 3, 4]);
}
/// A vertical tab (0x0B) is whitespace to C's `isspace`, and the reader trims
/// with `isspace` -- so a line whose leading byte is one loses it, exactly as
/// the original does. This is the case that separated the two implementations:
/// `u8::is_ascii_whitespace` leaves the vertical tab out, and the entry name
/// kept the byte where the original dropped it. The value is pinned by the
/// differential harness over the shipped INI files.
#[test]
fn a_vertical_tab_is_whitespace_and_is_trimmed() {
    let text = b"[Section]\r\n\x0BKey=1\r\n";
    let ini = load(text);
    assert_eq!(ini.entry_count("Section"), 1);
    assert_eq!(ini.get_entry("Section", 0).as_deref(), Some("Key"));
    assert_eq!(ini.get_int("Section", "Key", -1), 1);
}

/// The entry names and values are the file's bytes, not UTF-8: a value that is
/// not valid UTF-8 comes back unchanged rather than as U+FFFD.
#[test]
fn values_are_the_files_bytes_not_utf8() {
    let text = b"[Section]\r\nKey=\xC0\x6C\r\n";
    let ini = load(text);
    assert_eq!(
        ini.get_string_bytes("Section", "Key", "?", 64),
        vec![0xC0, 0x6C]
    );
    // The lookup by raw bytes works, too, for names that are not UTF-8.
    let text = b"[S\xC0]\r\n\x84=7\r\n";
    let ini = load(text);
    assert_eq!(ini.entry_count_raw(b"S\xC0"), 1);
    assert_eq!(
        ini.get_entry_raw(b"S\xC0", 0).as_deref(),
        Some(&b"\x84"[..])
    );
    assert_eq!(ini.get_string_raw(b"S\xC0", b"\x84", b"?", 64), vec![b'7']);
}

/// `Read_Line` is the reader's own splitter: it stops at the newline, drops the
/// carriage return, and caps the line at the buffer it is given.
#[test]
fn read_line_splits_the_way_the_reader_does() {
    let text = b"[A]\r\nKey=1\r\n";
    let mut source = SourceStraw::new(text.to_vec());
    let mut buf = [0u8; cnc_ini::MAX_LINE_LENGTH];
    let (len, eof) = cnc_ini::read_line(&mut source, &mut buf).unwrap();
    assert!(!eof);
    assert_eq!(&buf[..len], b"[A]");
    let (len, eof) = cnc_ini::read_line(&mut source, &mut buf).unwrap();
    assert!(!eof);
    assert_eq!(&buf[..len], b"Key=1");
    let (len, _) = cnc_ini::read_line(&mut source, &mut buf).unwrap();
    assert_eq!(len, 0);
}
