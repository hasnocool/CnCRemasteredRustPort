//! `READLINE.CPP` reference tests.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the splitter stops at `\n`, drops `\r`, clamps at `len - 1` bytes, trims
//! `isspace` from both ends, and answers the trimmed length. The one that is
//! easy to guess wrong is the EOF path: a short read sets `eof`, writes
//! `buffer[0] = '\0'`, and **discards the partial line**, so a final line with
//! no newline is lost. The differential harness
//! (`cpp/harness/readline_diff.cpp`) drives the same cases through the
//! extracted C++.

use std::ffi::{c_char, c_void};

use cnc_readline::{read_line, read_line_file, strtrim, FileClass, Source};

/// A `FileClass` over a byte buffer, enough for `FileStraw`.
struct MemoryFile {
    data: Vec<u8>,
    pos: usize,
    open: bool,
    available: bool,
    allow_open: bool,
    stop_after: Option<usize>,
    opens: usize,
    closes: usize,
}

impl MemoryFile {
    fn new(data: &[u8]) -> Self {
        Self {
            data: data.to_vec(),
            pos: 0,
            open: false,
            available: true,
            allow_open: true,
            stop_after: None,
            opens: 0,
            closes: 0,
        }
    }
}

unsafe impl FileClass for MemoryFile {
    unsafe fn File_Name(&self) -> *const c_char {
        std::ptr::null()
    }
    unsafe fn Set_Name(&mut self, _filename: *const c_char) -> *const c_char {
        std::ptr::null()
    }
    unsafe fn Create(&mut self) -> i32 {
        0
    }
    unsafe fn Delete(&mut self) -> i32 {
        0
    }
    unsafe fn Is_Available(&mut self, _forced: i32) -> i32 {
        i32::from(self.available)
    }
    unsafe fn Is_Open(&self) -> i32 {
        i32::from(self.open)
    }
    unsafe fn Open_8(&mut self, _filename: *const c_char, _rights: i32) -> i32 {
        0
    }
    unsafe fn Open_9(&mut self, _rights: i32) -> i32 {
        self.opens += 1;
        if self.allow_open {
            self.open = true;
            1
        } else {
            0
        }
    }
    unsafe fn Read(&mut self, buffer: *mut c_void, size: i64) -> i64 {
        if !self.open || size <= 0 {
            return 0;
        }
        if let Some(stop) = self.stop_after {
            if self.pos >= stop {
                return 0;
            }
        }
        let remaining = self.data.len() - self.pos;
        let n = (size as usize).min(remaining);
        if n != 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(
                    self.data.as_ptr().add(self.pos),
                    buffer.cast::<u8>(),
                    n,
                )
            };
            self.pos += n;
        }
        n as i64
    }
    unsafe fn Seek(&mut self, _pos: i64, _dir: i32) -> i64 {
        0
    }
    unsafe fn Size(&mut self) -> i64 {
        self.data.len() as i64
    }
    unsafe fn Write(&mut self, _buffer: *const c_void, _size: i64) -> i64 {
        0
    }
    unsafe fn Close(&mut self) {
        self.closes += 1;
        self.open = false;
    }
    unsafe fn Error(&mut self, _error: i32, _canretry: i32, _filename: *const c_char) {}
}

/// A NUL-terminated buffer for `strtrim`.
fn cbuf(text: &[u8]) -> Vec<u8> {
    let mut v = text.to_vec();
    v.push(0);
    v
}

fn trimmed(text: &[u8]) -> Vec<u8> {
    let mut buf = cbuf(text);
    let n = unsafe { strtrim(buf.as_mut_ptr().cast()) };
    assert_eq!(n as usize, buf.iter().position(|b| *b == 0).unwrap());
    buf[..n as usize].to_vec()
}

fn line(data: &[u8], len: usize) -> (i32, bool, Vec<u8>) {
    let mut source = Source::new(data.to_vec());
    let mut buffer = vec![0x7fu8; len];
    let (n, eof) = read_line(&mut source, &mut buffer);
    (n, eof, buffer)
}

#[test]
fn strtrim_strips_both_ends_and_leaves_the_middle_alone() {
    assert_eq!(trimmed(b"  hello  "), b"hello");
    assert_eq!(trimmed(b"\t\r\n hello \t\r\n"), b"hello");
    assert_eq!(trimmed(b"a b\tc"), b"a b\tc");
    assert_eq!(trimmed(b"x"), b"x");
    // All whitespace: the leading loop walks to the NUL, and the trailing loop
    // then starts at strlen - 1 == -1, so it does not run.
    assert_eq!(trimmed(b"   \t\r\n"), b"");
    assert_eq!(trimmed(b""), b"");
    // The shipped `isspace` is the C one: vertical tab and form feed count.
    assert_eq!(trimmed(b"\x0b\x0c payload \x0b\x0c"), b"payload");
    // A null buffer is a no-op, and the translation answers 0.
    assert_eq!(unsafe { strtrim(std::ptr::null_mut()) }, 0);
}

#[test]
fn a_line_stops_at_newline_and_drops_carriage_returns() {
    let (n, eof, buf) = line(b"hello\r\n", 16);
    assert_eq!((n, eof), (5, false));
    assert_eq!(&buf[..6], b"hello\0");
    assert_eq!(line(b"  hi  \n", 16).0, 2);
    assert_eq!(&line(b"  hi  \n", 16).2[..2], b"hi");
    // Only `\n` ends the line; every `\r` anywhere is dropped.
    assert_eq!(&line(b"a\rb\r\n", 16).2[..2], b"ab");
    // The trailing CRLF is not part of the trimmed line either way.
    assert_eq!(&line(b"x \t\n", 16).2[..1], b"x");
}

#[test]
fn consecutive_calls_read_consecutive_lines() {
    let mut source = Source::new(b"one\ntwo\nthree\n".to_vec());
    let mut buf = [0u8; 16];
    assert_eq!(read_line(&mut source, &mut buf), (3, false));
    assert_eq!(&buf[..4], b"one\0");
    assert_eq!(read_line(&mut source, &mut buf), (3, false));
    assert_eq!(&buf[..4], b"two\0");
    assert_eq!(read_line(&mut source, &mut buf), (5, false));
    assert_eq!(&buf[..6], b"three\0");
} 

#[test]
fn eof_discards_a_partial_line() {
    // No newline: the byte is read, then the next read comes up short and the
    // shipped code resets buffer[0] -- the line is lost and eof is set.
    // The bytes read before the short read stay where they landed; only
    // `buffer[0]` is reset, so the NUL at `buffer[count]` leaves them behind
    // the empty C string.
    let (n, eof, buf) = line(b"tail", 16);
    assert_eq!((n, eof), (0, true));
    assert_eq!(&buf[..5], b"\0ail\0");
    // With the newline the same bytes are a normal line and eof stays clear.
    assert_eq!(&line(b"tail\n", 16).2[..4], b"tail");
    // A completely empty stream is the same short read: eof, empty line.
    let (n, eof, buf) = line(b"", 16);
    assert_eq!((n, eof), (0, true));
    assert_eq!(buf[0], 0);
    // Partial data followed by a short read is discarded even after content.
    let mut source = Source::new(b"ab".to_vec());
    let mut buf = [0x7fu8; 8];
    assert_eq!(read_line(&mut source, &mut buf), (0, true));
    assert_eq!(buf[0], 0);
}

#[test]
fn the_length_clamps_at_len_minus_one_and_zero_is_a_noop() {
    // `count + 1 < len` is the gate, so at most len - 1 bytes survive.
    let (n, eof, buf) = line(b"abcdef\n", 4);
    assert_eq!((n, eof), (3, false));
    assert_eq!(&buf[..4], b"abc\0");

    // len == 1 stores nothing but still consumes through the newline.
    let (n, eof, buf) = line(b"abc\n", 1);
    assert_eq!((n, eof), (0, false));
    assert_eq!(buf, vec![0u8]);

    // len == 0 returns before touching anything; the source is not advanced.
    let mut source = Source::new(b"abc\n".to_vec());
    let (n, eof) = read_line(&mut source, &mut []);
    assert_eq!((n, eof), (0, false));
    let mut buf = [0u8; 8];
    assert_eq!(read_line(&mut source, &mut buf), (3, false));
    assert_eq!(&buf[..4], b"abc\0");
}

#[test]
fn a_whitespace_only_line_answers_zero() {
    let (n, eof, buf) = line(b"   \r\n", 16);
    assert_eq!((n, eof), (0, false));
    assert_eq!(buf[0], 0);
}

#[test]
fn the_file_overload_opens_reads_and_closes_once() {
    let mut file = MemoryFile::new(b"  value  \r\n");
    let mut buf = [0u8; 16];
    let (n, eof) = read_line_file(&mut file, &mut buf);
    assert_eq!((n, eof), (5, false));
    assert_eq!(&buf[..6], b"value\0");
    // `FileStraw` opened the file (READ) and its destructor closed it.
    assert_eq!((file.opens, file.closes), (1, 1));
    assert!(!file.open);
    assert_eq!(file.pos, 11, "the newline was consumed too");
}

#[test]
fn an_already_open_file_is_neither_opened_nor_closed() {
    let mut file = MemoryFile::new(b"row\n");
    file.open = true;
    let mut buf = [0u8; 8];
    assert_eq!(read_line_file(&mut file, &mut buf), (3, false));
    assert_eq!((file.opens, file.closes), (0, 0));
    assert!(file.open);
}

#[test]
fn a_file_that_cannot_open_is_still_closed_by_the_destructor() {
    // `HasOpened` is set before `Is_Available` / `Open`, exactly as shipped.
    let mut file = MemoryFile::new(b"row\n");
    file.allow_open = false;
    let mut buf = [0u8; 8];
    let (n, eof) = read_line_file(&mut file, &mut buf);
    assert_eq!((n, eof), (0, true));
    assert_eq!((file.opens, file.closes), (1, 1));
    assert!(!file.open);

    let mut unavailable = MemoryFile::new(b"row\n");
    unavailable.available = false;
    let (n, eof) = read_line_file(&mut unavailable, &mut buf);
    assert_eq!((n, eof), (0, true));
    assert_eq!((unavailable.opens, unavailable.closes), (0, 1));
}

#[test]
fn a_short_file_read_is_the_same_eof_path() {
    let mut file = MemoryFile::new(b"abcdef\n");
    file.stop_after = Some(2);
    let mut buf = [0u8; 16];
    let (n, eof) = read_line_file(&mut file, &mut buf);
    assert_eq!((n, eof), (0, true));
    assert_eq!(buf[0], 0, "the partial line is reset away");
    assert_eq!(buf[1], b'b', "the second byte stays behind the terminator");
    assert_eq!((file.opens, file.closes), (1, 1));
}
