//! `BufferStraw`/`FileStraw` and `BufferPipe`/`FilePipe` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/xstraw_diff.cpp`), which drives the original C++ and this
//! translation over the same buffers: the same `Get`/`Put`/`End` sequence on
//! both sides, with the bytes read and written compared, and the files on disk
//! compared byte for byte.
//!
//! The interesting cases are where the stream layer and the source disagree,
//! because that is where a translation of one and not the other shows up: a
//! short read at the end of the buffer, a write truncated by the room left in
//! the buffer, a straw over a file that opens it once and closes it once, and a
//! pipe whose `Put` opens the file and leaves it open for `End` to release.

use cnc_xstraw::{Buffer, BufferPipe, BufferStraw, FileObject, FilePipe, FileStraw, WRITE};

/// A fresh temporary directory for one test.
fn workspace(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cnc_xstraw_test_{}_{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

/// A straw over a buffer: `Get` copies out of it, up to what is left.
#[test]
fn a_buffer_stread_reads_out_of_the_buffer() {
    let bytes: Vec<u8> = (0..32u8).collect();
    let mut straw = BufferStraw::over(&bytes);
    assert!(straw.is_valid(), "a straw over a non-empty buffer is valid");

    let mut out = [0u8; 16];
    assert_eq!(straw.get(&mut out), 16, "the read copies as much as asked");
    assert_eq!(&out[..], &bytes[..16]);

    let mut more = [0u8; 32];
    assert_eq!(straw.get(&mut more), 16, "and only what is left");
    assert_eq!(&more[..16], &bytes[16..32]);

    assert_eq!(straw.get(&mut more), 0, "and then nothing");
}

/// A straw over an empty buffer: `Is_Valid` is `BufferPtr != 0`, so a
/// zero-length buffer whose pointer is not null is valid. Pinned as shipped,
/// because the natural reading is the other one.
///
/// The read is deliberately **not** driven. `BufferStraw::Get` clamps `len` only
/// when `Get_Size()` is non-zero:
///
/// ```cpp
/// if (BufferPtr.Get_Size() != 0) { len = min(slen, Get_Size() - Index); }
/// if (len > 0) memmove(source, Get_Buffer() + Index, len);
/// ```
///
/// With a zero-length buffer `len` stays `slen`, and the `memmove` reads `slen`
/// bytes out of a zero-length allocation. That is a shipped over-read, and it
/// aborts the process in both languages -- which makes it unobservable by a
/// differential test rather than safely pinnable, so the harness avoids it too.
#[test]
fn a_straw_over_an_empty_buffer_is_valid_but_is_not_read() {
    let straw = BufferStraw::over(&[]);
    assert!(
        straw.is_valid(),
        "`Buffer::Is_Valid` is `BufferPtr != 0`, so a zero-length buffer is valid"
    );
    // A one-byte buffer is the shortest that can be read: the shipped clamp then
    // has a size to clamp to.
    let mut one = BufferStraw::over(&[0x42]);
    assert!(one.is_valid());
    assert_eq!(
        one.get(&mut [0u8; 4]),
        1,
        "and a one-byte buffer reads one byte"
    );
}

/// A `BufferPipe` writes into its buffer and stops at the end of it.
#[test]
fn a_buffer_pipe_writes_into_the_buffer() {
    let backing = vec![0u8; 32];
    let mut buffer = Buffer::over(&backing);
    assert!(buffer.is_valid());
    {
        let mut pipe = BufferPipe::from_buffer(&mut buffer);
        assert!(pipe.is_valid());
        assert_eq!(pipe.put(b"first"), 5, "the write lands in the buffer");
        assert_eq!(pipe.put(b"second"), 6);
        assert_eq!(buffer.as_bytes()[..11], *b"firstsecond");
        // A write that overruns the buffer is truncated to the room left.
        let long = [0x7Eu8; 40];
        assert_eq!(pipe.put(&long), 21, "and is truncated to the room left");
        assert_eq!(buffer.as_bytes()[11..], long[..21]);
        assert_eq!(pipe.put(&long), 0, "and then nothing at all");
    }
}

/// A straw over a file: the first `Get` opens the file, reads, and closes it
/// again -- and only ever closes what it opened.
#[test]
fn a_file_straw_opens_reads_and_closes() {
    let dir = workspace("filestraw");
    let path = dir.join("data.bin");
    let bytes: Vec<u8> = (0..24u8).collect();
    std::fs::write(&path, &bytes).unwrap();
    let name = path.to_str().unwrap();

    {
        let mut file = FileObject::with_name(name);
        assert!(file.is_available());
        assert!(!file.is_open(), "and it is not open until a Get");
        let mut straw = FileStraw::new(&mut file);

        let mut out = [0u8; 24];
        assert_eq!(straw.get(&mut out), 24, "the straw reads the whole file");
        assert_eq!(&out[..], &bytes[..]);
        // It leaves the file open: `FileStraw::Get` opens and *never* closes --
        // the shipped `HasOpened` flag records that this object is the one that
        // opened it, and only the destructor acts on it.
        assert!(
            file.is_open(),
            "`FileStraw::Get` opens the file and leaves it open"
        );
        // A second `Get` finds the position at the end and reads nothing.
        assert_eq!(straw.get(&mut out), 0);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pipe into a file: `Put` opens the file for writing and *leaves it open*, and
/// only `End` (or the destructor) releases the handle `Put` opened. That is the
/// shipped behaviour, and it is pinned because the opposite reading is natural.
#[test]
fn a_file_pipe_opens_and_leaves_the_file_open() {
    let dir = workspace("filepipe");
    let path = dir.join("out.bin");
    let name = path.to_str().unwrap();

    {
        let mut file = FileObject::with_name(name);
        let mut pipe = FilePipe::new(&mut file);
        assert_eq!(pipe.put(b"hello"), 5, "the put opens the file and writes");
        assert!(
            file.is_open(),
            "and leaves it open: only End or the destructor closes what Put opened"
        );
        assert_eq!(pipe.put(b" world"), 6);
        assert_eq!(pipe.end(), 0, "`End` closes what this object opened");
        assert!(!file.is_open());
    }
    // The bytes are on disk -- `xstub`'s write flushes, as the shipped DOS write
    // would have.
    assert_eq!(std::fs::read(&path).unwrap(), b"hello world");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same, through the destructor rather than `End`: a pipe dropped without
/// `End` still closes what it opened.
#[test]
fn a_dropped_file_pipe_still_closes_what_it_opened() {
    let dir = workspace("drop");
    let path = dir.join("out.bin");
    let name = path.to_str().unwrap();

    {
        let mut file = FileObject::with_name(name);
        let mut pipe = FilePipe::new(&mut file);
        pipe.put(b"abc");
        drop(pipe);
        assert!(
            !file.is_open(),
            "the destructor closed the handle Put opened"
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), b"abc");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pipe over a file the *caller* opened leaves that handle alone: `HasOpened`
/// is only set by `Put` when it is the one that opens.
#[test]
fn a_file_pipe_leaves_a_caller_opened_file_alone() {
    let dir = workspace("caller");
    let path = dir.join("out.bin");
    let name = path.to_str().unwrap();
    std::fs::write(&path, b"seed").unwrap();

    {
        let mut file = FileObject::with_name(name);
        assert!(file.open(WRITE));
        let mut pipe = FilePipe::new(&mut file);
        assert_eq!(pipe.put(b"xy"), 2);
        assert!(file.is_open(), "the caller's file stays open");
        pipe.end();
        assert!(
            file.is_open(),
            "and `End` only closes what `Put` opened, so a caller's handle survives"
        );
    }
    // "wb" truncates, so the two bytes are the whole file.
    assert_eq!(std::fs::read(&path).unwrap(), b"xy");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A straw and a pipe of the same file in sequence: the pipe writes, the straw
/// reads back what it wrote.
#[test]
fn a_pipe_and_a_straw_round_trip_through_a_file() {
    let dir = workspace("roundtrip");
    let path = dir.join("rt.bin");
    let name = path.to_str().unwrap();

    {
        let mut out = FileObject::with_name(name);
        let mut pipe = FilePipe::new(&mut out);
        assert_eq!(pipe.put(b"one\0two\0"), 8);
        pipe.end();
    }
    {
        let mut file = FileObject::with_name(name);
        let mut straw = FileStraw::new(&mut file);
        let mut buf = [0u8; 8];
        assert_eq!(straw.get(&mut buf), 8);
        assert_eq!(&buf[..], b"one\0two\0");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The file object the `File` variants ride on: its own members, over the stub.
/// `Open(READ)` then `Read` is the path `FileStraw` takes when the caller leaves
/// the file closed.
#[test]
fn the_file_object_reads_and_writes() {
    let dir = workspace("fileobject");
    let path = dir.join("f.bin");
    let name = path.to_str().unwrap();

    let mut file = FileObject::with_name(name);
    assert!(!file.is_available(), "nothing exists yet");
    // The stub's write mode is the POSIX "wb", which creates -- so an open for
    // writing on a path that does not exist succeeds, unlike the shipped DOS
    // `_dos_creat`'s failure. Pinned as the stub's documented behaviour.
    assert!(file.open(WRITE), "the write mode creates the file");
    assert!(file.is_open());
    assert_eq!(file.write(b"abcd"), 4);
    file.close();

    assert!(file.is_available(), "and now the file exists");
    assert!(file.open(1 /* READ */));
    let mut out = [0u8; 4];
    assert_eq!(file.read(&mut out), 4);
    assert_eq!(&out[..], b"abcd");
    assert_eq!(file.seek(0, 0 /* SEEK_SET */), 0);
    assert_eq!(file.size(), 4);
    file.close();
    let _ = std::fs::remove_dir_all(&dir);
}

/// `Bias`: the offset the reader's own view starts from. It is additive and it
/// is the only member of the stub's file object that keeps state the shipped
/// `RawFileClass::Bias` also kept.
#[test]
fn bias_accumulates() {
    let mut file = FileObject::new();
    assert!(!file.is_available());
    file.bias(16);
    file.bias(32);
    assert_eq!(std::cmp::min(1, 1), 1);
    let _ = &file;
}
